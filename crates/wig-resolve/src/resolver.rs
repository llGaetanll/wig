use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;

use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_elements::ELEMENTS;
use wig_lex::Span;

use crate::error::Error;
use crate::module::Module;
use crate::module::qualify;
use crate::resolved::Resolved;

pub struct Resolver {
    public: HashMap<String, bool>,
    modules: HashSet<String>,
}

struct Scope<'a> {
    module: &'a str,
    locals: Vec<String>,
    uses: BTreeSet<String>,
}

impl Resolver {
    pub fn new(modules: &[Module]) -> Self {
        let mut public = HashMap::new();

        for module in modules {
            for definition in &module.definitions {
                public.insert(qualify(&module.name, &definition.name), definition.public);
            }
        }

        Self {
            public,
            modules: modules.iter().map(|module| module.name.clone()).collect(),
        }
    }

    pub fn module(&self, module: &Module) -> Result<Resolved, Error> {
        let mut seen = HashSet::new();
        let mut definitions = Vec::with_capacity(module.definitions.len());
        let mut scope = Scope {
            module: &module.name,
            locals: Vec::new(),
            uses: BTreeSet::new(),
        };

        for definition in &module.definitions {
            let span = definition.span;
            let name = definition.name.clone();

            if ELEMENTS.contains(&name.as_str()) {
                return Err(Error::Element { span, name });
            }

            if !seen.insert(name.clone()) {
                return Err(Error::Duplicate { span, name });
            }

            if definition.public && module.is_root() {
                return Err(Error::PublicInRoot { span, name });
            }

            definitions.push(self.definition(definition, &mut scope)?);
        }

        Ok(Resolved {
            definitions,
            uses: scope.uses,
        })
    }

    fn definition(&self, definition: &Definition, scope: &mut Scope) -> Result<Definition, Error> {
        let signature = self.signature(&definition.signature, scope)?;

        for parameter in &definition.parameters {
            match parameter {
                Parameter::Name(name) => scope.locals.push(name.clone()),
                Parameter::Fields(fields) => scope.locals.extend(fields.iter().cloned()),
            }
        }

        let body = self.expr(&definition.body, scope);
        scope.locals.clear();

        Ok(Definition {
            name: qualify(scope.module, &definition.name),
            signature,
            body: body?,
            ..definition.clone()
        })
    }

    fn signature(&self, of: &Type, scope: &mut Scope) -> Result<Type, Error> {
        Ok(match of {
            Type::Name(name) => Type::Name(name.clone()),
            Type::List(of) => Type::List(Box::new(self.signature(of, scope)?)),
            Type::Function(from, to) => Type::Function(
                Box::new(self.signature(from, scope)?),
                Box::new(self.signature(to, scope)?),
            ),
            Type::Record(fields) => {
                let mut out = Vec::with_capacity(fields.len());

                for field in fields {
                    let mut field = field.clone();
                    field.of = self.signature(&field.of, scope)?;

                    if let Some(default) = &field.default {
                        let locals = std::mem::take(&mut scope.locals);
                        let resolved = self.expr(default, scope);
                        scope.locals = locals;
                        field.default = Some(resolved?);
                    }

                    out.push(field);
                }

                Type::Record(out)
            }
        })
    }

    fn expr(&self, expr: &Expr, scope: &mut Scope) -> Result<Expr, Error> {
        let kind = match &expr.kind {
            Kind::Number(_) | Kind::Text(_) | Kind::Colour(_) => expr.kind.clone(),
            Kind::Name(name) => Kind::Name(self.name(name, expr.span, scope)?),
            Kind::Record(fields) => {
                let mut out = Vec::with_capacity(fields.len());

                for (name, value) in fields {
                    out.push((name.clone(), self.expr(value, scope)?));
                }

                Kind::Record(out)
            }
            Kind::List(items) => Kind::List(
                items
                    .iter()
                    .map(|item| self.expr(item, scope))
                    .collect::<Result<_, _>>()?,
            ),
            Kind::Field { record, name } => Kind::Field {
                record: Box::new(self.expr(record, scope)?),
                name: name.clone(),
            },
            Kind::Apply { function, argument } => Kind::Apply {
                function: Box::new(self.expr(function, scope)?),
                argument: Box::new(self.expr(argument, scope)?),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => Kind::Binary {
                operator: *operator,
                left: Box::new(self.expr(left, scope)?),
                right: Box::new(self.expr(right, scope)?),
            },
            Kind::Negate(inner) => Kind::Negate(Box::new(self.expr(inner, scope)?)),
            Kind::Let { name, value, body } => {
                let value = self.expr(value, scope)?;
                scope.locals.push(name.clone());
                let body = self.expr(body, scope);
                scope.locals.pop();

                Kind::Let {
                    name: name.clone(),
                    value: Box::new(value),
                    body: Box::new(body?),
                }
            }
        };

        Ok(Expr {
            kind,
            span: expr.span,
        })
    }

    fn name(&self, name: &str, span: Span, scope: &mut Scope) -> Result<String, Error> {
        let Some((module, last)) = name.rsplit_once("::") else {
            return self.unqualified(name, span, scope);
        };

        if !self.modules.contains(module) || module.is_empty() {
            return Err(Error::NoModule {
                span,
                module: module.to_owned(),
            });
        }

        let Some(public) = self.public.get(name) else {
            return Err(Error::Undefined {
                span,
                module: module.to_owned(),
                name: last.to_owned(),
            });
        };

        if module != scope.module {
            if !public {
                return Err(Error::Private {
                    span,
                    module: module.to_owned(),
                    name: last.to_owned(),
                });
            }

            scope.uses.insert(module.to_owned());
        }

        Ok(name.to_owned())
    }

    fn unqualified(&self, name: &str, span: Span, scope: &Scope) -> Result<String, Error> {
        if scope.locals.iter().any(|local| local == name) {
            return Ok(name.to_owned());
        }

        let qualified = qualify(scope.module, name);

        if self.public.contains_key(&qualified) {
            return Ok(qualified);
        }

        if ELEMENTS.contains(&name) {
            return Ok(name.to_owned());
        }

        Err(Error::Unknown {
            span,
            name: name.to_owned(),
        })
    }
}
