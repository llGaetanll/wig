use std::collections::HashMap;
use std::collections::HashSet;

use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Impl;
use wig_ast::Kind;
use wig_ast::Operator;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_check::Checked;
use wig_check::Instance;
use wig_check::Ty;
use wig_check::display_class;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_resolve::fallback;
use wig_resolve::implementation;
use wig_resolve::key;

use crate::error::Error;

pub struct Specialiser<'a> {
    definitions: &'a HashMap<String, Definition>,
    checked: &'a Checked,
    heads: HashMap<String, Type>,
    done: HashSet<String>,
    stack: Vec<(String, String, usize)>,
    out: Vec<Definition>,
}

type Substitution = HashMap<usize, Ty>;

impl<'a> Specialiser<'a> {
    pub fn new(
        definitions: &'a HashMap<String, Definition>,
        impls: &[Impl],
        checked: &'a Checked,
    ) -> Self {
        let heads = impls
            .iter()
            .filter_map(|given| {
                let found = key(&given.head)?;

                Some((format!("{}@{found}", given.class), given.head.clone()))
            })
            .collect();

        Self {
            definitions,
            checked,
            heads,
            done: HashSet::new(),
            stack: Vec::new(),
            out: Vec::new(),
        }
    }

    pub fn specialise(mut self) -> Result<Vec<Definition>, (String, Error)> {
        let mut roots: Vec<&String> = self
            .definitions
            .keys()
            .filter(|name| self.frame(name).is_empty())
            .collect();
        roots.sort_unstable();

        for name in roots {
            self.definition(name, Vec::new(), Span::default())?;
        }

        Ok(self.out)
    }

    fn frame(&self, name: &str) -> &[usize] {
        self.checked
            .frames
            .get(name)
            .map_or(&[], |frame| frame.vars.as_slice())
    }

    fn definition(
        &mut self,
        name: &str,
        args: Vec<Ty>,
        span: Span,
    ) -> Result<String, (String, Error)> {
        let Some(definition) = self.definitions.get(name) else {
            return Ok(name.to_owned());
        };

        if let Some(intrinsic) = forwarded(definition) {
            return Ok(intrinsic);
        }

        let written: Vec<String> = args.iter().map(written).collect();
        let target = match written.is_empty() {
            true => name.to_owned(),
            false => format!("{name}<{}>", written.join(", ")),
        };

        if self.done.contains(&target) {
            return Ok(target);
        }

        let keyed = written.join(", ");
        let size: usize = args.iter().map(size).sum();
        let running = self.stack.iter().filter(|(running, _, _)| running == name);

        if running.clone().any(|(_, other, _)| *other == keyed) {
            return Ok(target);
        }

        if running.clone().any(|(_, _, smaller)| size > *smaller) {
            let owner = self.stack.last().map(|(owner, _, _)| owner.clone());

            return Err((
                owner.unwrap_or_else(|| name.to_owned()),
                Error::Recursive {
                    span,
                    name: name.to_owned(),
                },
            ));
        }

        let substitution: Substitution = self.frame(name).iter().copied().zip(args).collect();

        self.stack.push((name.to_owned(), keyed, size));

        let body = self.expr(&definition.body, name, &substitution)?;
        let signature = match &definition.signature {
            Some(signature) => Some(self.signature(signature, name, &substitution)?),
            None => None,
        };

        self.stack.pop();
        self.done.insert(target.clone());
        self.out.push(Definition {
            name: target.clone(),
            signature,
            body,
            ..definition.clone()
        });

        Ok(target)
    }

    fn instance(
        &mut self,
        instance: &Instance,
        span: Span,
        substitution: &Substitution,
    ) -> Result<String, (String, Error)> {
        let args: Vec<Ty> = instance
            .args
            .iter()
            .map(|arg| apply(arg, substitution))
            .collect();

        let Some(class) = &instance.class else {
            return self.definition(&instance.name, args, span);
        };

        let owner = || {
            self.stack
                .last()
                .map(|(owner, _, _)| owner.clone())
                .unwrap_or_default()
        };
        let at = args.first().cloned().unwrap_or(Ty::Var(0));
        let head = match &at {
            Ty::Name(name) => name.clone(),
            Ty::List(_) => "[]".to_owned(),
            Ty::Var(_) => {
                return Err((
                    owner(),
                    Error::Ambiguous {
                        span,
                        class: display_class(class).to_owned(),
                    },
                ));
            }
            found => {
                return Err((
                    owner(),
                    Error::NoImpl {
                        span,
                        class: display_class(class).to_owned(),
                        found: written(found),
                    },
                ));
            }
        };

        let chosen = implementation(&instance.name, &head);

        if !self.definitions.contains_key(&chosen) {
            let default = fallback(&instance.name);

            if !self.definitions.contains_key(&default) {
                return Err((
                    owner(),
                    Error::NoImpl {
                        span,
                        class: display_class(class).to_owned(),
                        found: written(&at),
                    },
                ));
            }

            return self.definition(&default, vec![at], span);
        }

        let names = self
            .checked
            .frames
            .get(&chosen)
            .map(|frame| frame.names.clone())
            .unwrap_or_default();
        let mut matched = HashMap::new();

        if let Some(declared) = self.heads.get(&format!("{class}@{head}")) {
            bind(declared, &at, &mut matched);
        }

        let args = names
            .iter()
            .map(|name| matched.get(name).cloned().unwrap_or(Ty::Var(0)))
            .collect();

        self.definition(&chosen, args, span)
    }

    fn signature(
        &mut self,
        of: &Type,
        owner: &str,
        substitution: &Substitution,
    ) -> Result<Type, (String, Error)> {
        Ok(match of {
            Type::Name(_) | Type::Var(_) => of.clone(),
            Type::List(of) => Type::List(Box::new(self.signature(of, owner, substitution)?)),
            Type::Function(from, to) => Type::Function(
                Box::new(self.signature(from, owner, substitution)?),
                Box::new(self.signature(to, owner, substitution)?),
            ),
            Type::Record(fields, rest) => {
                let mut out = Vec::with_capacity(fields.len());

                for field in fields {
                    let mut field = field.clone();
                    field.of = self.signature(&field.of, owner, substitution)?;

                    if let Some(default) = &field.default {
                        field.default = Some(self.expr(default, owner, substitution)?);
                    }

                    out.push(field);
                }

                Type::Record(out, rest.clone())
            }
        })
    }

    fn expr(
        &mut self,
        expr: &Expr,
        owner: &str,
        substitution: &Substitution,
    ) -> Result<Expr, (String, Error)> {
        let span = expr.span;
        let found = self
            .checked
            .instances
            .get(&(owner.to_owned(), span))
            .cloned();

        let kind = match (&expr.kind, found) {
            (Kind::Name(_), Some(instance)) => {
                Kind::Name(self.instance(&instance, span, substitution)?)
            }
            (
                Kind::Binary {
                    operator,
                    left,
                    right,
                },
                Some(instance),
            ) => {
                let method = self.instance(&instance, span, substitution)?;
                let left = self.expr(left, owner, substitution)?;
                let right = self.expr(right, owner, substitution)?;

                return Ok(operation(*operator, method, left, right, span));
            }
            (Kind::Negate(inner), Some(instance)) => {
                let method = self.instance(&instance, span, substitution)?;
                let inner = self.expr(inner, owner, substitution)?;

                return Ok(call(method, vec![inner], span));
            }
            (Kind::Record(fields), _) => {
                let mut out = Vec::with_capacity(fields.len());

                for (name, value) in fields {
                    out.push((name.clone(), self.expr(value, owner, substitution)?));
                }

                Kind::Record(out)
            }
            (Kind::List(items), _) => Kind::List(
                items
                    .iter()
                    .map(|item| self.expr(item, owner, substitution))
                    .collect::<Result<_, _>>()?,
            ),
            (Kind::Field { record, name }, _) => Kind::Field {
                record: Box::new(self.expr(record, owner, substitution)?),
                name: name.clone(),
            },
            (Kind::Apply { function, argument }, _) => Kind::Apply {
                function: Box::new(self.expr(function, owner, substitution)?),
                argument: Box::new(self.expr(argument, owner, substitution)?),
            },
            (
                Kind::Binary {
                    operator,
                    left,
                    right,
                },
                None,
            ) => Kind::Binary {
                operator: *operator,
                left: Box::new(self.expr(left, owner, substitution)?),
                right: Box::new(self.expr(right, owner, substitution)?),
            },
            (Kind::Negate(inner), None) => {
                Kind::Negate(Box::new(self.expr(inner, owner, substitution)?))
            }
            (Kind::Not(inner), _) => Kind::Not(Box::new(self.expr(inner, owner, substitution)?)),
            (
                Kind::If {
                    condition,
                    then,
                    otherwise,
                },
                _,
            ) => Kind::If {
                condition: Box::new(self.expr(condition, owner, substitution)?),
                then: Box::new(self.expr(then, owner, substitution)?),
                otherwise: Box::new(self.expr(otherwise, owner, substitution)?),
            },
            (Kind::Name(name), None) => Kind::Name(
                self.definitions
                    .get(name)
                    .and_then(forwarded)
                    .unwrap_or_else(|| name.clone()),
            ),
            (kind, _) => kind.clone(),
        };

        Ok(Expr { kind, span })
    }
}

fn operation(operator: Operator, method: String, left: Expr, right: Expr, span: Span) -> Expr {
    let applied = match operator {
        Operator::Greater | Operator::GreaterEqual => call(method, vec![right, left], span),
        _ => call(method, vec![left, right], span),
    };

    match operator {
        Operator::NotEqual => Expr {
            kind: Kind::Not(Box::new(applied)),
            span,
        },
        _ => applied,
    }
}

fn call(method: String, arguments: Vec<Expr>, span: Span) -> Expr {
    let head = Expr {
        kind: Kind::Name(method),
        span,
    };

    arguments.into_iter().fold(head, |function, argument| Expr {
        kind: Kind::Apply {
            function: Box::new(function),
            argument: Box::new(argument),
        },
        span,
    })
}

fn forwarded(definition: &Definition) -> Option<String> {
    let mut arguments = Vec::new();
    let head = wig_ast::spine(&definition.body, &mut arguments);

    let Kind::Name(name) = &head.kind else {
        return None;
    };

    let intrinsic = name
        .strip_prefix(INTRINSIC)
        .is_some_and(|rest| rest.starts_with("::"));

    if !intrinsic || arguments.len() != definition.parameters.len() {
        return None;
    }

    let passed = definition
        .parameters
        .iter()
        .zip(&arguments)
        .all(|(parameter, argument)| match (parameter, &argument.kind) {
            (Parameter::Name(given), Kind::Name(used)) => given.text == *used,
            _ => false,
        });

    passed.then(|| name.clone())
}

fn bind(declared: &Type, at: &Ty, matched: &mut HashMap<String, Ty>) {
    match (declared, at) {
        (Type::Var(name), found) => {
            matched.insert(name.clone(), found.clone());
        }
        (Type::List(of), Ty::List(found)) => bind(of, found, matched),
        _ => {}
    }
}

fn apply(ty: &Ty, substitution: &Substitution) -> Ty {
    match ty {
        Ty::Var(id) => substitution.get(id).cloned().unwrap_or(Ty::Var(*id)),
        Ty::Name(_) => ty.clone(),
        Ty::Function(from, to) => Ty::Function(
            Box::new(apply(from, substitution)),
            Box::new(apply(to, substitution)),
        ),
        Ty::List(of) => Ty::List(Box::new(apply(of, substitution))),
        Ty::Record(row) => {
            let mut row = row.clone();

            for (_, field) in &mut row.fields {
                field.of = apply(&field.of, substitution);
            }

            Ty::Record(row)
        }
    }
}

fn size(ty: &Ty) -> usize {
    match ty {
        Ty::Name(_) | Ty::Var(_) => 1,
        Ty::List(of) => 1 + size(of),
        Ty::Function(from, to) => 1 + size(from) + size(to),
        Ty::Record(row) => {
            1 + row
                .fields
                .iter()
                .map(|(_, field)| size(&field.of))
                .sum::<usize>()
        }
    }
}

fn written(ty: &Ty) -> String {
    match ty {
        Ty::Name(name) => name.clone(),
        Ty::Var(_) => "_".to_owned(),
        Ty::List(of) => format!("[{}]", written(of)),
        Ty::Function(from, to) => format!("({} -> {})", written(from), written(to)),
        Ty::Record(row) => {
            let fields: Vec<String> = row
                .fields
                .iter()
                .map(|(name, field)| format!("{name} : {}", written(&field.of)))
                .collect();

            format!("{{ {} }}", fields.join(", "))
        }
    }
}
