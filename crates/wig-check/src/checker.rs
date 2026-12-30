use std::collections::HashMap;

use wig_ast::Class;
use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Impl;
use wig_ast::Kind;
use wig_ast::Operator;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_elements::signature;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_prelude::MODULE as PRELUDE;
use wig_prelude::intrinsic;
use wig_resolve::instance as instance_name;
use wig_resolve::key;
use wig_resolve::qualify;

use crate::checked::Checked;
use crate::clash::Clash;
use crate::error::Error;
use crate::field::Field;
use crate::frame::Frame;
use crate::instance::Instance;
use crate::lowering::Lowering;
use crate::order::order;
use crate::row::Row;
use crate::scheme::Scheme;
use crate::solver::Solver;
use crate::ty::Ty;
use crate::typed::Typed;
use crate::wanted::Wanted;

const BASES: [&str; 8] = [
    "Num",
    "Bool",
    "Str",
    "Color",
    "Node",
    "Size",
    "Direction",
    "Align",
];

pub const ENTRY: &str = "main";

pub struct Checker<'a> {
    definitions: &'a HashMap<String, Definition>,
    classes: &'a [Class],
    impls: &'a [Impl],
    solver: Solver,
    env: HashMap<String, Scheme>,
    methods: HashMap<String, String>,
    known_impls: HashMap<(String, String), Vec<String>>,
    owner: String,
    seen: Vec<(String, Span, Ty)>,
    wanted: Vec<Wanted>,
    group: Vec<String>,
    instances: Vec<((String, Span), Instance)>,
    pending: Vec<(String, Span, String)>,
    frames: HashMap<String, Frame>,
    declared: Vec<(String, usize)>,
}

type Locals = Vec<(String, Ty)>;

impl<'a> Checker<'a> {
    pub fn new(
        definitions: &'a HashMap<String, Definition>,
        classes: &'a [Class],
        impls: &'a [Impl],
    ) -> Self {
        Self {
            definitions,
            classes,
            impls,
            solver: Solver::default(),
            env: HashMap::new(),
            methods: HashMap::new(),
            known_impls: HashMap::new(),
            owner: String::new(),
            seen: Vec::new(),
            wanted: Vec::new(),
            group: Vec::new(),
            instances: Vec::new(),
            pending: Vec::new(),
            frames: HashMap::new(),
            declared: Vec::new(),
        }
    }

    pub fn check(mut self) -> Result<Checked, (String, Error)> {
        self.register_classes()?;
        self.register_impls()?;

        let definitions = self.definitions;
        let mut names: Vec<&String> = definitions.keys().collect();
        names.sort_unstable();

        for name in names {
            let definition = &definitions[name];

            if let Some(signature) = &definition.signature {
                known(signature, definition.span).map_err(|err| (name.clone(), err))?;
                let mut lowering = Lowering::default();
                let declared = self.lower(signature, &mut lowering);
                let mut scheme = self.solver.generalize(&declared);
                scheme.constraints = constrained(&definition.constraints, &lowering);
                self.env.insert(name.clone(), scheme);
            }
        }

        for group in order(definitions) {
            let inferred: Vec<String> = group
                .iter()
                .filter(|name| definitions[*name].signature.is_none())
                .cloned()
                .collect();

            for name in &inferred {
                let ty = self.solver.fresh();
                self.env.insert(name.clone(), Scheme::mono(ty));
            }

            self.group = inferred.clone();
            self.wanted.clear();

            for name in &group {
                self.definition(&definitions[name])
                    .map_err(|err| (name.clone(), err))?;

                if definitions[name].signature.is_some() {
                    self.entail().map_err(|err| (name.clone(), err))?;
                }
            }

            if let Some(first) = inferred.first() {
                self.generalise(&inferred)
                    .map_err(|err| (first.clone(), err))?;
            }
        }

        self.group.clear();
        self.entry().map_err(|err| (ENTRY.to_owned(), err))?;

        for (owner, span, target) in std::mem::take(&mut self.pending) {
            let vars = self
                .frames
                .get(&target)
                .map(|frame| frame.vars.clone())
                .unwrap_or_default();

            if !vars.is_empty() {
                let args = vars.into_iter().map(Ty::Var).collect();
                self.instances.push((
                    (owner, span),
                    Instance {
                        name: target,
                        class: None,
                        args,
                    },
                ));
            }
        }

        let mut typed: Vec<Typed> = self
            .seen
            .iter()
            .map(|(owner, span, ty)| Typed {
                owner: owner.clone(),
                span: *span,
                ty: self.solver.show(ty),
            })
            .collect();

        for (name, definition) in definitions {
            let scheme = &self.env[name];
            typed.push(Typed {
                owner: name.clone(),
                span: definition.site,
                ty: self
                    .solver
                    .show_constrained(&scheme.ty, &scheme.constraints),
            });
        }

        for class in self.classes {
            for method in &class.methods {
                let scheme = &self.env[&method.name];
                typed.push(Typed {
                    owner: method.name.clone(),
                    span: method.site,
                    ty: self
                        .solver
                        .show_constrained(&scheme.ty, &scheme.constraints),
                });
            }
        }

        let instances = self
            .instances
            .iter()
            .map(|(at, instance)| {
                let args = instance
                    .args
                    .iter()
                    .map(|arg| self.solver.resolve(arg))
                    .collect();

                (
                    at.clone(),
                    Instance {
                        args,
                        ..instance.clone()
                    },
                )
            })
            .collect();

        Ok(Checked {
            typed,
            instances,
            frames: self.frames,
        })
    }

    fn register_classes(&mut self) -> Result<(), (String, Error)> {
        for class in self.classes {
            for method in &class.methods {
                known(&method.signature, method.span).map_err(|err| (method.name.clone(), err))?;
                let mut lowering = Lowering::default();
                let ty = self.lower(&method.signature, &mut lowering);
                let mut scheme = self.solver.generalize(&ty);

                if let Some(Ty::Var(var)) = lowering.types.get(&class.var) {
                    scheme.constraints = vec![(class.name.clone(), *var)];
                }

                self.env.insert(method.name.clone(), scheme);
                self.methods.insert(method.name.clone(), class.name.clone());
            }
        }

        Ok(())
    }

    fn register_impls(&mut self) -> Result<(), (String, Error)> {
        for given in self.impls {
            let found = key(&given.head).unwrap_or_default();
            let owner = instance_name(&given.class, &found);
            known(&given.head, given.site).map_err(|err| (owner.clone(), err))?;

            let context = given
                .context
                .iter()
                .map(|constraint| constraint.class.clone())
                .collect();

            if self
                .known_impls
                .insert((given.class.clone(), found), context)
                .is_some()
            {
                return Err((
                    owner,
                    Error::Overlap {
                        span: given.site,
                        class: display_class(&given.class).to_owned(),
                        head: given.head.to_string(),
                    },
                ));
            }
        }

        Ok(())
    }

    fn entail(&mut self) -> Result<(), Error> {
        let wanted = std::mem::take(&mut self.wanted);

        for (class, var, span) in self.reduce(wanted)? {
            if self.declared.contains(&(class.clone(), var)) {
                continue;
            }

            return Err(match self.solver.rigid_name(var) {
                Some(name) => Error::MissingConstraint {
                    span,
                    constraint: format!("{} {name}", display_class(&class)),
                },
                None => Error::Ambiguous {
                    span,
                    class: display_class(&class).to_owned(),
                },
            });
        }

        Ok(())
    }

    fn generalise(&mut self, inferred: &[String]) -> Result<(), Error> {
        let wanted = std::mem::take(&mut self.wanted);
        let reduced = self.reduce(wanted)?;
        let mut schemes: Vec<Scheme> = inferred
            .iter()
            .map(|name| self.solver.generalize(&self.env[name].ty))
            .collect();

        for (class, var, span) in reduced {
            let mut placed = false;

            for scheme in &mut schemes {
                if scheme.types.contains(&var) {
                    scheme.constraints.push((class.clone(), var));
                    placed = true;
                }
            }

            if !placed {
                return Err(Error::Ambiguous {
                    span,
                    class: display_class(&class).to_owned(),
                });
            }
        }

        for (name, scheme) in inferred.iter().zip(schemes) {
            let frame = Frame {
                vars: scheme.bound(),
                names: Vec::new(),
            };
            self.frames.insert(name.clone(), frame);
            self.env.insert(name.clone(), scheme);
        }

        Ok(())
    }

    fn reduce(&mut self, wanted: Vec<Wanted>) -> Result<Vec<(String, usize, Span)>, Error> {
        let mut out: Vec<(String, usize, Span)> = Vec::new();
        let mut work = wanted;

        while let Some(wanted) = work.pop() {
            let found = self.solver.shallow(&wanted.ty);
            let head = match &found {
                Ty::Var(var) => {
                    if !out
                        .iter()
                        .any(|(class, other, _)| *class == wanted.class && other == var)
                    {
                        out.push((wanted.class, *var, wanted.span));
                    }

                    continue;
                }
                Ty::Name(name) => Some(name.clone()),
                Ty::List(_) => Some("[]".to_owned()),
                Ty::Function(_, _) | Ty::Record(_) => None,
            };

            let Some(context) =
                head.and_then(|head| self.known_impls.get(&(wanted.class.clone(), head)).cloned())
            else {
                return Err(Error::NoImpl {
                    span: wanted.span,
                    class: display_class(&wanted.class).to_owned(),
                    found: self.solver.show(&found),
                });
            };

            if let Ty::List(of) = found {
                for class in context {
                    work.push(Wanted {
                        class,
                        ty: (*of).clone(),
                        span: wanted.span,
                    });
                }
            }
        }

        out.sort_by_key(|(class, var, _)| (*var, class.clone()));

        Ok(out)
    }

    fn see(&mut self, span: Span, ty: &Ty) {
        self.seen.push((self.owner.clone(), span, ty.clone()));
    }

    fn entry(&mut self) -> Result<(), Error> {
        let Some(definition) = self.definitions.get(ENTRY) else {
            return Ok(());
        };

        let scheme = self.env[ENTRY].clone();
        let found = self.solver.instantiate(&scheme);

        match self.solver.unify(&Ty::named("Node"), &found) {
            Ok(()) => Ok(()),
            Err(_) => Err(Error::Entry {
                span: definition.span,
                found: self.solver.show(&found),
            }),
        }
    }

    fn definition(&mut self, definition: &Definition) -> Result<(), Error> {
        let span = definition.span;
        self.owner = definition.name.clone();
        let mut locals = Vec::new();

        let Some(signature) = &definition.signature else {
            let mut parameters = Vec::new();

            for parameter in &definition.parameters {
                let ty = self.solver.fresh();
                self.parameter(parameter, &ty, span, &mut locals)?;
                parameters.push(ty);
            }

            let body = self.infer(&definition.body, &mut locals)?;
            let whole = parameters
                .into_iter()
                .rev()
                .fold(body, |to, from| Ty::Function(Box::new(from), Box::new(to)));
            let own = self.env[&definition.name].ty.clone();

            return self.unify(&own, &whole, span);
        };

        let mut lowering = Lowering::rigid();
        let declared = self.lower(signature, &mut lowering);
        self.declared = constrained(&definition.constraints, &lowering);
        self.frames.insert(
            definition.name.clone(),
            frame(&definition.constraints, &lowering),
        );
        self.defaults(&declared)?;

        let mut result = declared;

        for parameter in &definition.parameters {
            let Ty::Function(from, to) = result else {
                return Err(Error::Arity {
                    span,
                    name: definition.name.clone(),
                    wanted: signature.arguments().len(),
                    found: definition.parameters.len(),
                });
            };

            self.parameter(parameter, &from, span, &mut locals)?;
            result = *to;
        }

        self.expect(&definition.body, &result, &mut locals)
    }

    fn defaults(&mut self, of: &Ty) -> Result<(), Error> {
        match of {
            Ty::Function(from, to) => {
                self.defaults(from)?;

                self.defaults(to)
            }
            Ty::List(of) => self.defaults(of),
            Ty::Record(row) => {
                for (_, field) in &row.fields {
                    self.defaults(&field.of)?;

                    if let Some(default) = &field.default {
                        self.expect(default, &field.of, &mut Vec::new())?;
                    }
                }

                Ok(())
            }
            Ty::Name(_) | Ty::Var(_) => Ok(()),
        }
    }

    fn parameter(
        &mut self,
        parameter: &Parameter,
        declared: &Ty,
        span: Span,
        locals: &mut Locals,
    ) -> Result<(), Error> {
        let names = match parameter {
            Parameter::Name(name) => {
                self.see(name.span, declared);
                locals.push((name.text.clone(), declared.clone()));

                return Ok(());
            }
            Parameter::Fields(names) => names,
        };

        let fields: Vec<(String, Field)> = names
            .iter()
            .map(|name| (name.text.clone(), Field::of(self.solver.fresh())))
            .collect();
        let rest = self.solver.fresh_row();
        let pattern = Ty::Record(Row {
            fields: fields.clone(),
            rest: Some(rest),
        });

        self.unify(&pattern, declared, span)?;

        for ((name, field), given) in fields.into_iter().zip(names) {
            self.see(given.span, &field.of);
            locals.push((name, field.of));
        }

        Ok(())
    }

    fn expect(&mut self, expr: &Expr, wanted: &Ty, locals: &mut Locals) -> Result<(), Error> {
        if matches!(expr.kind, Kind::Record(_) | Kind::List(_)) {
            self.see(expr.span, wanted);
        }

        match (&expr.kind, self.solver.shallow(wanted)) {
            (Kind::Record(given), Ty::Record(row)) => self.record(given, &row, expr.span, locals),
            (Kind::List(items), Ty::List(of)) => {
                for item in items {
                    self.expect(item, &of, locals)?;
                }

                Ok(())
            }
            (
                Kind::If {
                    condition,
                    then,
                    otherwise,
                },
                _,
            ) => {
                self.see(expr.span, wanted);
                self.expect(condition, &Ty::named("Bool"), locals)?;
                self.expect(then, wanted, locals)?;

                self.expect(otherwise, wanted, locals)
            }
            _ => {
                let found = self.infer(expr, locals)?;

                self.unify(wanted, &found, expr.span)
            }
        }
    }

    fn record(
        &mut self,
        given: &[(String, Expr)],
        wanted: &Row,
        span: Span,
        locals: &mut Locals,
    ) -> Result<(), Error> {
        let wanted = self.solver.flatten(wanted);
        let mut extra = Vec::new();

        for (name, value) in given {
            match wanted.field(name) {
                Some(field) => {
                    let of = field.of.clone();
                    self.expect(value, &of, locals)?;
                }
                None if wanted.rest.is_some() => {
                    let of = self.infer(value, locals)?;
                    extra.push((name.clone(), Field::of(of)));
                }
                None => {
                    return Err(Error::ExtraField {
                        span: value.span,
                        field: name.clone(),
                    });
                }
            }
        }

        for (name, field) in &wanted.fields {
            let named = given.iter().any(|(given, _)| given == name);

            if !named && field.default.is_none() {
                return Err(Error::MissingArgument {
                    span,
                    field: name.clone(),
                });
            }
        }

        let Some(rest) = wanted.rest else {
            return Ok(());
        };

        let open = Ty::Record(Row {
            fields: Vec::new(),
            rest: Some(rest),
        });

        self.unify(&open, &Ty::Record(Row::closed(extra)), span)
    }

    fn infer(&mut self, expr: &Expr, locals: &mut Locals) -> Result<Ty, Error> {
        let ty = self.synthesise(expr, locals)?;
        self.see(expr.span, &ty);

        Ok(ty)
    }

    fn synthesise(&mut self, expr: &Expr, locals: &mut Locals) -> Result<Ty, Error> {
        match &expr.kind {
            Kind::Number(_) => Ok(Ty::named("Num")),
            Kind::Bool(_) => Ok(Ty::named("Bool")),
            Kind::Text(_) => Ok(Ty::named("Str")),
            Kind::Colour(_) => Ok(Ty::named("Color")),
            Kind::Name(name) => self.name(name, expr.span, locals),
            Kind::Record(given) => {
                let mut fields = Vec::with_capacity(given.len());

                for (name, value) in given {
                    fields.push((name.clone(), Field::of(self.infer(value, locals)?)));
                }

                Ok(Ty::Record(Row::closed(fields)))
            }
            Kind::List(items) => {
                let of = self.solver.fresh();

                for item in items {
                    self.expect(item, &of, locals)?;
                }

                Ok(Ty::List(Box::new(of)))
            }
            Kind::Field { record, name } => self.field(record, name, expr.span, locals),
            Kind::Apply { .. } => self.apply(expr, locals),
            Kind::Binary {
                operator,
                left,
                right,
            } => self.binary(*operator, left, right, expr.span, locals),
            Kind::Negate(inner) => self.negate(inner, expr.span, locals),
            Kind::Not(inner) => {
                self.expect(inner, &Ty::named("Bool"), locals)?;

                Ok(Ty::named("Bool"))
            }
            Kind::If {
                condition,
                then,
                otherwise,
            } => {
                self.expect(condition, &Ty::named("Bool"), locals)?;
                let ty = self.infer(then, locals)?;
                self.expect(otherwise, &ty, locals)?;

                Ok(ty)
            }
        }
    }

    fn binary(
        &mut self,
        operator: Operator,
        left: &Expr,
        right: &Expr,
        span: Span,
        locals: &mut Locals,
    ) -> Result<Ty, Error> {
        let Some(method) = method_of(operator) else {
            self.expect(left, &Ty::named("Bool"), locals)?;
            self.expect(right, &Ty::named("Bool"), locals)?;

            return Ok(Ty::named("Bool"));
        };

        let ty = self.reference(&qualify(PRELUDE, method), span)?;
        let Ty::Function(first, rest) = ty else {
            return Ok(ty);
        };
        let Ty::Function(second, result) = *rest else {
            return Ok(*rest);
        };

        self.expect(left, &first, locals)?;
        self.expect(right, &second, locals)?;

        Ok(*result)
    }

    fn negate(&mut self, inner: &Expr, span: Span, locals: &mut Locals) -> Result<Ty, Error> {
        let ty = self.reference(&qualify(PRELUDE, "neg"), span)?;
        let Ty::Function(from, to) = ty else {
            return Ok(ty);
        };

        self.expect(inner, &from, locals)?;

        Ok(*to)
    }

    fn reference(&mut self, name: &str, span: Span) -> Result<Ty, Error> {
        let Some(scheme) = self.env.get(name).cloned() else {
            return Err(Error::Unknown {
                span,
                name: name.to_owned(),
            });
        };

        if self.group.iter().any(|member| member == name) {
            self.pending
                .push((self.owner.clone(), span, name.to_owned()));

            return Ok(scheme.ty);
        }

        let (ty, map) = self.solver.instantiated(&scheme);

        for (class, var) in &scheme.constraints {
            self.wanted.push(Wanted {
                class: class.clone(),
                ty: at(&map, *var),
                span,
            });
        }

        let bound = scheme.bound();

        if !bound.is_empty() {
            self.instances.push((
                (self.owner.clone(), span),
                Instance {
                    name: name.to_owned(),
                    class: self.methods.get(name).cloned(),
                    args: bound.iter().map(|var| at(&map, *var)).collect(),
                },
            ));
        }

        Ok(ty)
    }

    fn name(&mut self, name: &str, span: Span, locals: &Locals) -> Result<Ty, Error> {
        if let Some((_, ty)) = locals.iter().rev().find(|(bound, _)| bound == name) {
            return Ok(ty.clone());
        }

        if self.env.contains_key(name) {
            return self.reference(name, span);
        }

        if let Some(of) = name
            .strip_prefix(INTRINSIC)
            .and_then(|rest| rest.strip_prefix("::"))
            .and_then(intrinsic)
        {
            return Ok(self.lower(&of, &mut Lowering::default()));
        }

        if let Some(of) = signature(name) {
            return Ok(self.lower(&of, &mut Lowering::default()));
        }

        Err(Error::Unknown {
            span,
            name: name.to_owned(),
        })
    }

    fn field(
        &mut self,
        record: &Expr,
        name: &str,
        span: Span,
        locals: &mut Locals,
    ) -> Result<Ty, Error> {
        let found = self.infer(record, locals)?;

        if matches!(
            self.solver.shallow(&found),
            Ty::Name(_) | Ty::List(_) | Ty::Function(_, _)
        ) {
            return Err(Error::Mismatch {
                span,
                wanted: "a record".to_owned(),
                found: self.solver.show(&found),
            });
        }

        let of = self.solver.fresh();
        let rest = self.solver.fresh_row();
        let wanted = Ty::Record(Row {
            fields: vec![(name.to_owned(), Field::of(of.clone()))],
            rest: Some(rest),
        });

        self.unify(&wanted, &found, span)?;

        Ok(of)
    }

    fn apply(&mut self, expr: &Expr, locals: &mut Locals) -> Result<Ty, Error> {
        let mut arguments = Vec::new();
        let function = spine(expr, &mut arguments);
        let mut rest = self.infer(function, locals)?;

        for argument in &arguments {
            let (from, to) = match self.solver.shallow(&rest) {
                Ty::Function(from, to) => (*from, *to),
                Ty::Var(_) => {
                    let from = self.solver.fresh();
                    let to = self.solver.fresh();
                    let shape = Ty::Function(Box::new(from.clone()), Box::new(to.clone()));
                    self.unify(&shape, &rest, argument.span)?;

                    (from, to)
                }
                found => {
                    return Err(Error::Mismatch {
                        span: argument.span,
                        wanted: "a function".to_owned(),
                        found: self.solver.show(&found),
                    });
                }
            };

            self.expect(argument, &from, locals)?;
            rest = to;
        }

        Ok(rest)
    }

    fn unify(&mut self, wanted: &Ty, found: &Ty, span: Span) -> Result<(), Error> {
        let clash = match self.solver.unify(wanted, found) {
            Ok(()) => return Ok(()),
            Err(clash) => clash,
        };

        Err(match clash {
            Clash::Mismatch(wanted, found) => Error::Mismatch {
                span,
                wanted: self.solver.show(&wanted),
                found: self.solver.show(&found),
            },
            Clash::Missing(field) => Error::MissingArgument { span, field },
            Clash::Extra(field) => Error::ExtraField { span, field },
            Clash::Recursive => Error::Recursive { span },
        })
    }

    fn lower(&mut self, of: &Type, lowering: &mut Lowering) -> Ty {
        match of {
            Type::Name(name) => Ty::Name(name.clone()),
            Type::Var(name) => {
                if let Some(ty) = lowering.types.get(name) {
                    return ty.clone();
                }

                let ty = match lowering.rigid {
                    true => self.solver.rigid(name),
                    false => self.solver.fresh(),
                };
                lowering.types.insert(name.clone(), ty.clone());

                ty
            }
            Type::Function(from, to) => Ty::Function(
                Box::new(self.lower(from, lowering)),
                Box::new(self.lower(to, lowering)),
            ),
            Type::List(of) => Ty::List(Box::new(self.lower(of, lowering))),
            Type::Record(fields, rest) => {
                let fields = fields
                    .iter()
                    .map(|field| {
                        let of = self.lower(&field.of, lowering);

                        (
                            field.name.clone(),
                            Field {
                                of,
                                default: field.default.clone(),
                            },
                        )
                    })
                    .collect();

                let rest = rest.as_ref().map(|name| match lowering.rows.get(name) {
                    Some(id) => *id,
                    None => {
                        let id = match lowering.rigid {
                            true => self.solver.rigid_row(name),
                            false => self.solver.fresh_row(),
                        };
                        lowering.rows.insert(name.clone(), id);

                        id
                    }
                });

                Ty::Record(Row { fields, rest })
            }
        }
    }
}

fn at(map: &HashMap<usize, Ty>, var: usize) -> Ty {
    map.get(&var).cloned().unwrap_or(Ty::Var(var))
}

pub fn display_class(class: &str) -> &str {
    class
        .strip_prefix(PRELUDE)
        .and_then(|rest| rest.strip_prefix("::"))
        .unwrap_or(class)
}

pub fn method_of(operator: Operator) -> Option<&'static str> {
    Some(match operator {
        Operator::Add => "add",
        Operator::Subtract => "sub",
        Operator::Multiply => "mul",
        Operator::Divide => "div",
        Operator::Equal | Operator::NotEqual => "eq",
        Operator::Less | Operator::Greater => "lt",
        Operator::LessEqual | Operator::GreaterEqual => "le",
        Operator::And | Operator::Or => return None,
    })
}

fn constrained(constraints: &[wig_ast::Constraint], lowering: &Lowering) -> Vec<(String, usize)> {
    constraints
        .iter()
        .filter_map(|constraint| match lowering.types.get(&constraint.var) {
            Some(Ty::Var(var)) => Some((constraint.class.clone(), *var)),
            _ => None,
        })
        .collect()
}

fn frame(constraints: &[wig_ast::Constraint], lowering: &Lowering) -> Frame {
    let mut out = Frame::default();

    for constraint in constraints {
        if out.names.contains(&constraint.var) {
            continue;
        }

        if let Some(Ty::Var(var)) = lowering.types.get(&constraint.var) {
            out.vars.push(*var);
            out.names.push(constraint.var.clone());
        }
    }

    out
}

fn known(of: &Type, span: Span) -> Result<(), Error> {
    match of {
        Type::Name(name) if BASES.contains(&name.as_str()) => Ok(()),
        Type::Name(name) => Err(Error::UnknownType {
            span,
            name: name.clone(),
        }),
        Type::Var(_) => Ok(()),
        Type::List(of) => known(of, span),
        Type::Function(from, to) => {
            known(from, span)?;

            known(to, span)
        }
        Type::Record(fields, _) => fields.iter().try_for_each(|field| known(&field.of, span)),
    }
}

fn spine<'a>(expr: &'a Expr, arguments: &mut Vec<&'a Expr>) -> &'a Expr {
    match &expr.kind {
        Kind::Apply { function, argument } => {
            let head = spine(function, arguments);
            arguments.push(argument);

            head
        }
        _ => expr,
    }
}
