use std::collections::HashMap;

use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Operator;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_elements::signature;
use wig_lex::Span;

use crate::clash::Clash;
use crate::error::Error;
use crate::field::Field;
use crate::lowering::Lowering;
use crate::order::order;
use crate::row::Row;
use crate::scheme::Scheme;
use crate::solver::Solver;
use crate::ty::Ty;
use crate::typed::Typed;

const BASES: [&str; 5] = ["Num", "Bool", "Str", "Color", "Node"];

pub const ENTRY: &str = "main";

pub struct Checker<'a> {
    definitions: &'a HashMap<String, Definition>,
    solver: Solver,
    env: HashMap<String, Scheme>,
    owner: String,
    seen: Vec<(String, Span, Ty)>,
}

type Locals = Vec<(String, Ty)>;

impl<'a> Checker<'a> {
    pub fn new(definitions: &'a HashMap<String, Definition>) -> Self {
        Self {
            definitions,
            solver: Solver::default(),
            env: HashMap::new(),
            owner: String::new(),
            seen: Vec::new(),
        }
    }

    pub fn check(mut self) -> Result<Vec<Typed>, (String, Error)> {
        let definitions = self.definitions;
        let mut names: Vec<&String> = definitions.keys().collect();
        names.sort_unstable();

        for name in names {
            let definition = &definitions[name];

            if let Some(signature) = &definition.signature {
                known(signature, definition.span).map_err(|err| (name.clone(), err))?;
                let declared = self.lower(signature, &mut Lowering::default());
                let scheme = self.solver.generalize(&declared);
                self.env.insert(name.clone(), scheme);
            }
        }

        for group in order(definitions) {
            let inferred: Vec<&String> = group
                .iter()
                .filter(|name| definitions[*name].signature.is_none())
                .collect();

            for name in &inferred {
                let ty = self.solver.fresh();
                self.env.insert((*name).clone(), Scheme::mono(ty));
            }

            for name in &group {
                self.definition(&definitions[name])
                    .map_err(|err| (name.clone(), err))?;
            }

            for name in inferred {
                let ty = self.env[name].ty.clone();
                let scheme = self.solver.generalize(&ty);
                self.env.insert(name.clone(), scheme);
            }
        }

        self.entry().map_err(|err| (ENTRY.to_owned(), err))?;

        for (name, definition) in definitions {
            let ty = self.env[name].ty.clone();
            self.seen.push((name.clone(), definition.site, ty));
        }

        Ok(self
            .seen
            .iter()
            .map(|(owner, span, ty)| Typed {
                owner: owner.clone(),
                span: *span,
                ty: self.solver.show(ty),
            })
            .collect())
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

        let declared = self.lower(signature, &mut Lowering::rigid());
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
            Kind::Negate(inner) => {
                self.expect(inner, &Ty::named("Num"), locals)?;

                Ok(Ty::named("Num"))
            }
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
        let (operands, result) = match operator {
            Operator::Add | Operator::Subtract | Operator::Multiply | Operator::Divide => {
                (Ty::named("Num"), Ty::named("Num"))
            }
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual => {
                (Ty::named("Num"), Ty::named("Bool"))
            }
            Operator::And | Operator::Or => (Ty::named("Bool"), Ty::named("Bool")),
            Operator::Equal | Operator::NotEqual => (self.solver.fresh(), Ty::named("Bool")),
        };

        self.expect(left, &operands, locals)?;
        self.expect(right, &operands, locals)?;

        if let Ty::Function(_, _) = self.solver.shallow(&operands) {
            return Err(Error::Incomparable {
                span,
                found: self.solver.show(&operands),
            });
        }

        Ok(result)
    }

    fn name(&mut self, name: &str, span: Span, locals: &Locals) -> Result<Ty, Error> {
        if let Some((_, ty)) = locals.iter().rev().find(|(bound, _)| bound == name) {
            return Ok(ty.clone());
        }

        if let Some(scheme) = self.env.get(name).cloned() {
            return Ok(self.solver.instantiate(&scheme));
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

        if let Some(wanted) = self.parameters(function, locals)
            && arguments.len() > wanted
        {
            return Err(Error::Arity {
                span: expr.span,
                name: name_of(function),
                wanted,
                found: arguments.len(),
            });
        }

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

        if let Ty::Function(_, _) = self.solver.shallow(&rest) {
            return Err(Error::Arity {
                span: expr.span,
                name: name_of(function),
                wanted: arguments.len() + 1,
                found: arguments.len(),
            });
        }

        Ok(rest)
    }

    fn parameters(&self, function: &Expr, locals: &Locals) -> Option<usize> {
        let Kind::Name(name) = &function.kind else {
            return None;
        };

        if locals.iter().any(|(bound, _)| bound == name) {
            return None;
        }

        let definition = self.definitions.get(name)?;

        (!definition.parameters.is_empty()).then_some(definition.parameters.len())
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

fn name_of(expr: &Expr) -> String {
    match &expr.kind {
        Kind::Name(name) => name.clone(),
        _ => "this".to_owned(),
    }
}
