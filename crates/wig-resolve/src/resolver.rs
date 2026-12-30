use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;

use wig_ast::Alias;
use wig_ast::Class;
use wig_ast::Constraint;
use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Impl;
use wig_ast::Item;
use wig_ast::Kind;
use wig_ast::Method;
use wig_ast::Type;
use wig_elements::ELEMENTS;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_prelude::INTRINSICS;
use wig_prelude::MODULE as PRELUDE;
use wig_prelude::TYPES;

use crate::error::Error;
use crate::expansion::Expansion;
use crate::module::Module;
use crate::module::qualify;
use crate::naming::fallback;
use crate::naming::implementation;
use crate::naming::key;
use crate::reference::Reference;
use crate::resolved::Resolved;
use crate::target::Target;

pub struct Resolver {
    public: HashMap<String, bool>,
    classes: HashMap<String, (String, Class)>,
    aliases: HashMap<String, (String, Alias)>,
    expansions: HashMap<String, Expansion>,
    modules: HashSet<String>,
}

struct Scope<'a> {
    module: &'a str,
    locals: Vec<(String, Span)>,
    uses: BTreeSet<String>,
    references: Vec<Reference>,
    within: Span,
    alias: Option<Alias>,
    expanding: Vec<String>,
    path: Vec<String>,
    defaults: Vec<Definition>,
}

impl<'a> Scope<'a> {
    fn new(module: &'a str) -> Self {
        Self {
            module,
            locals: Vec::new(),
            uses: BTreeSet::new(),
            references: Vec::new(),
            within: Span::default(),
            alias: None,
            expanding: Vec::new(),
            path: Vec::new(),
            defaults: Vec::new(),
        }
    }
}

impl Resolver {
    pub fn new(modules: &[Module]) -> Result<Self, (String, Error)> {
        let mut public = HashMap::new();
        let mut classes = HashMap::new();
        let mut aliases = HashMap::new();

        for module in modules {
            for item in &module.items {
                match item {
                    Item::Definition(definition) => {
                        public.insert(qualify(&module.name, &definition.name), definition.public);
                    }
                    Item::Alias(alias) => {
                        aliases.insert(
                            qualify(&module.name, &alias.name),
                            (module.name.clone(), alias.clone()),
                        );
                    }
                    Item::Class(class) => {
                        for method in &class.methods {
                            public.insert(qualify(&module.name, &method.name), class.public);
                        }

                        classes.insert(
                            qualify(&module.name, &class.name),
                            (module.name.clone(), class.clone()),
                        );
                    }
                    Item::Impl(_) => {}
                }
            }
        }

        let mut resolver = Self {
            public,
            classes,
            aliases,
            expansions: HashMap::new(),
            modules: modules.iter().map(|module| module.name.clone()).collect(),
        };

        for module in modules {
            for item in &module.items {
                let Item::Alias(alias) = item else {
                    continue;
                };

                let path = qualify(&module.name, &alias.name);
                let expansion = resolver.expand(&path, &[])?;
                resolver.expansions.insert(path, expansion);
            }
        }

        Ok(resolver)
    }

    fn expand(&self, path: &str, expanding: &[String]) -> Result<Expansion, (String, Error)> {
        if let Some(found) = self.expansions.get(path) {
            return Ok(found.clone());
        }

        let (home, alias) = &self.aliases[path];
        let refused = |err| (home.clone(), err);

        if expanding.iter().any(|started| started == path) {
            return Err(refused(Error::AliasCycle {
                span: alias.site,
                name: alias.name.clone(),
            }));
        }

        if let Some(var) = open(&alias.of) {
            return Err(refused(Error::AliasVar {
                span: alias.site,
                name: alias.name.clone(),
                var,
            }));
        }

        let mut scope = Scope::new(home);
        scope.alias = Some(alias.clone());
        scope.path.push(alias.name.clone());
        scope.expanding = expanding.to_vec();
        scope.expanding.push(path.to_owned());

        let of = self.typed(&alias.of, &mut scope)?;

        Ok(Expansion {
            of,
            defaults: scope.defaults,
            uses: scope.uses,
            references: scope.references,
        })
    }

    pub fn module(&self, module: &Module) -> Result<Resolved, Error> {
        let mut values = HashSet::new();
        let mut types = HashSet::new();
        let mut scope = Scope::new(&module.name);
        let mut definitions = Vec::new();
        let mut classes = Vec::new();
        let mut impls = Vec::new();

        for item in &module.items {
            scope.within = item.span();

            match item {
                Item::Definition(definition) => {
                    self.claim(&definition.name, definition.span, &mut values, module)?;
                    public_in_root(definition.public, &definition.name, definition.span, module)?;

                    let signature = self.written(definition, &mut scope)?;
                    let constraints = self.constraints(&definition.constraints, &mut scope)?;
                    let name = qualify(&module.name, &definition.name);
                    definitions.push(self.definition(
                        definition,
                        name,
                        signature,
                        constraints,
                        &mut scope,
                    )?);
                }
                Item::Alias(alias) => {
                    if TYPES.contains(&alias.name.as_str()) {
                        return Err(Error::Prelude {
                            span: alias.site,
                            name: alias.name.clone(),
                        });
                    }

                    self.claim(&alias.name, alias.site, &mut types, module)?;
                    public_in_root(alias.public, &alias.name, alias.span, module)?;

                    let found = &self.expansions[&qualify(&module.name, &alias.name)];
                    definitions.extend(found.defaults.iter().cloned());
                    scope.uses.extend(found.uses.iter().cloned());
                    scope.references.extend(found.references.iter().cloned());
                }
                Item::Class(class) => {
                    self.claim(&class.name, class.span, &mut types, module)?;
                    public_in_root(class.public, &class.name, class.span, module)?;

                    for method in &class.methods {
                        self.claim(&method.name, method.span, &mut values, module)?;
                    }

                    let (class, defaults) = self.class(class, &mut scope)?;
                    classes.push(class);
                    definitions.extend(defaults);
                }
                Item::Impl(given) => {
                    let (given, methods) = self.implementation(given, &mut scope)?;
                    impls.push(given);
                    definitions.extend(methods);
                }
            }
        }

        Ok(Resolved {
            definitions,
            classes,
            impls,
            uses: scope.uses,
            references: scope.references,
        })
    }

    fn claim(
        &self,
        name: &str,
        span: Span,
        seen: &mut HashSet<String>,
        module: &Module,
    ) -> Result<(), Error> {
        let name = name.to_owned();

        if ELEMENTS.contains(&name.as_str()) {
            return Err(Error::Element { span, name });
        }

        if !seen.insert(name.clone()) {
            return Err(Error::Duplicate { span, name });
        }

        let prelude = qualify(PRELUDE, &name);

        if module.name != PRELUDE
            && (self.public.contains_key(&prelude) || self.classes.contains_key(&prelude))
        {
            return Err(Error::Prelude { span, name });
        }

        Ok(())
    }

    fn written(&self, definition: &Definition, scope: &mut Scope) -> Result<Option<Type>, Error> {
        let Some(signature) = &definition.signature else {
            return Ok(None);
        };

        let mentioned = vars(signature);

        for constraint in &definition.constraints {
            if !mentioned.contains(&constraint.var) {
                return Err(Error::ConstraintVar {
                    span: constraint.span,
                    var: constraint.var.clone(),
                });
            }
        }

        Ok(Some(self.signature(signature, scope)?))
    }

    fn definition(
        &self,
        definition: &Definition,
        name: String,
        signature: Option<Type>,
        constraints: Vec<Constraint>,
        scope: &mut Scope,
    ) -> Result<Definition, Error> {
        scope.references.push(Reference {
            span: definition.site,
            target: Target::Definition(name.clone()),
        });

        for parameter in &definition.parameters {
            for local in parameter.names() {
                scope.locals.push((local.text.clone(), local.span));
                scope.references.push(Reference {
                    span: local.span,
                    target: Target::Local(local.span),
                });
            }
        }

        let body = self.expr(&definition.body, scope);
        scope.locals.clear();

        Ok(Definition {
            name,
            public: definition.public,
            constraints,
            signature,
            body: body?,
            ..definition.clone()
        })
    }

    fn class(&self, class: &Class, scope: &mut Scope) -> Result<(Class, Vec<Definition>), Error> {
        let qualified = qualify(scope.module, &class.name);
        scope.references.push(Reference {
            span: class.site,
            target: Target::Definition(qualified.clone()),
        });

        let mut methods = Vec::with_capacity(class.methods.len());

        for method in &class.methods {
            if !vars(&method.signature).contains(&class.var) {
                return Err(Error::MethodVar {
                    span: method.span,
                    method: method.name.clone(),
                    var: class.var.clone(),
                });
            }

            let name = qualify(scope.module, &method.name);
            scope.references.push(Reference {
                span: method.site,
                target: Target::Definition(name.clone()),
            });

            methods.push(Method {
                name,
                signature: self.signature(&method.signature, scope)?,
                ..method.clone()
            });
        }

        let mut defaulted = HashSet::new();
        let mut defaults = Vec::with_capacity(class.defaults.len());

        for default in &class.defaults {
            let Some(method) = methods
                .iter()
                .find(|method| method.name == qualify(scope.module, &default.name))
            else {
                return Err(Error::NotMethod {
                    span: default.span,
                    class: class.name.clone(),
                    name: default.name.clone(),
                });
            };

            if !defaulted.insert(default.name.clone()) {
                return Err(Error::Duplicate {
                    span: default.span,
                    name: default.name.clone(),
                });
            }

            let constraint = Constraint {
                class: qualified.clone(),
                var: class.var.clone(),
                span: class.site,
            };
            defaults.push(self.definition(
                default,
                fallback(&method.name),
                Some(method.signature.clone()),
                vec![constraint],
                scope,
            )?);
        }

        let resolved = Class {
            name: qualified,
            methods,
            defaults: Vec::new(),
            ..class.clone()
        };

        Ok((resolved, defaults))
    }

    fn implementation(
        &self,
        given: &Impl,
        scope: &mut Scope,
    ) -> Result<(Impl, Vec<Definition>), Error> {
        let qualified = self.class_name(&given.class, given.site, scope)?;
        let (home, class) = &self.classes[&qualified];
        scope.references.push(Reference {
            span: given.site,
            target: Target::Definition(qualified.clone()),
        });

        let head = self.signature(&given.head, scope)?;

        let (Some(found), true) = (key(&head), head_shape(&head)) else {
            return Err(Error::Head {
                span: given.site,
                head: head.to_string(),
            });
        };

        let bound = vars(&head);
        let context = self.constraints(&given.context, scope)?;

        for constraint in &context {
            if !bound.contains(&constraint.var) {
                return Err(Error::ConstraintVar {
                    span: constraint.span,
                    var: constraint.var.clone(),
                });
            }
        }

        let mut home_scope = Scope::new(home);
        let mut seen = HashSet::new();
        let mut methods = Vec::with_capacity(given.methods.len());

        for method in &given.methods {
            let Some(declared) = class.methods.iter().find(|other| other.name == method.name)
            else {
                return Err(Error::NotMethod {
                    span: method.span,
                    class: class.name.clone(),
                    name: method.name.clone(),
                });
            };

            if !seen.insert(method.name.clone()) {
                return Err(Error::Duplicate {
                    span: method.span,
                    name: method.name.clone(),
                });
            }

            let signature = self.signature(&declared.signature, &mut home_scope)?;
            let signature = substitute(&signature, &class.var, &head);
            let name = implementation(&qualify(home, &method.name), &found);

            methods.push(self.definition(method, name, Some(signature), context.clone(), scope)?);
        }

        for method in &class.methods {
            let defaulted = class
                .defaults
                .iter()
                .any(|default| default.name == method.name);

            if !seen.contains(&method.name) && !defaulted {
                return Err(Error::Missing {
                    span: given.site,
                    class: class.name.clone(),
                    method: method.name.clone(),
                });
            }
        }

        let resolved = Impl {
            context,
            class: qualified,
            site: given.site,
            head,
            methods: Vec::new(),
            span: given.span,
        };

        Ok((resolved, methods))
    }

    fn constraints(
        &self,
        constraints: &[Constraint],
        scope: &mut Scope,
    ) -> Result<Vec<Constraint>, Error> {
        constraints
            .iter()
            .map(|constraint| {
                Ok(Constraint {
                    class: self.class_name(&constraint.class, constraint.span, scope)?,
                    ..constraint.clone()
                })
            })
            .collect()
    }

    fn class_name(&self, path: &str, span: Span, scope: &mut Scope) -> Result<String, Error> {
        let Some((module, last)) = path.rsplit_once("::") else {
            let own = qualify(scope.module, path);

            if self.classes.contains_key(&own) {
                return Ok(own);
            }

            let prelude = qualify(PRELUDE, path);

            return match self.classes.get(&prelude) {
                Some((_, class)) if class.public => Ok(prelude),
                _ => Err(Error::UnknownClass {
                    span,
                    name: path.to_owned(),
                }),
            };
        };

        if !self.modules.contains(module) || module.is_empty() {
            return Err(Error::NoModule {
                span,
                module: module.to_owned(),
            });
        }

        let Some((_, class)) = self.classes.get(path) else {
            return Err(Error::Undefined {
                span,
                module: module.to_owned(),
                name: last.to_owned(),
            });
        };

        if module != scope.module {
            if !class.public {
                return Err(Error::Private {
                    span,
                    module: module.to_owned(),
                    name: last.to_owned(),
                });
            }

            scope.uses.insert(module.to_owned());
        }

        Ok(path.to_owned())
    }

    fn signature(&self, of: &Type, scope: &mut Scope) -> Result<Type, Error> {
        self.typed(of, scope).map_err(|(_, err)| err)
    }

    fn typed(&self, of: &Type, scope: &mut Scope) -> Result<Type, (String, Error)> {
        Ok(match of {
            Type::Var(_) => of.clone(),
            Type::Name(name) => {
                let found = self
                    .alias(name, scope)
                    .map_err(|err| (scope.module.to_owned(), err))?;

                match found {
                    Some(path) => self.expand(&path, &scope.expanding)?.of,
                    None => of.clone(),
                }
            }
            Type::List(of) => Type::List(Box::new(self.typed(of, scope)?)),
            Type::Function(from, to) => Type::Function(
                Box::new(self.typed(from, scope)?),
                Box::new(self.typed(to, scope)?),
            ),
            Type::Record(fields, rest) => {
                let mut out = Vec::with_capacity(fields.len());

                for field in fields {
                    let mut field = field.clone();
                    scope.path.push(field.name.clone());
                    field.of = self.typed(&field.of, scope)?;

                    if let Some(default) = &field.default {
                        let locals = std::mem::take(&mut scope.locals);
                        let resolved = self.expr(default, scope);
                        scope.locals = locals;

                        let resolved = resolved.map_err(|err| (scope.module.to_owned(), err))?;
                        field.default = Some(hoisted(resolved, &field.of, scope));
                    }

                    scope.path.pop();
                    out.push(field);
                }

                Type::Record(out, rest.clone())
            }
        })
    }

    fn alias(&self, name: &str, scope: &mut Scope) -> Result<Option<String>, Error> {
        let span = scope
            .alias
            .as_ref()
            .map_or(scope.within, |alias| alias.span);

        let Some((module, last)) = name.rsplit_once("::") else {
            let own = qualify(scope.module, name);
            let prelude = qualify(PRELUDE, name);

            if self.aliases.contains_key(&own) {
                return Ok(Some(own));
            }

            if let Some((_, alias)) = self.aliases.get(&prelude)
                && alias.public
            {
                return Ok(Some(prelude));
            }

            return match TYPES.contains(&name) {
                true => Ok(None),
                false => Err(Error::UnknownType {
                    span,
                    name: name.to_owned(),
                }),
            };
        };

        if !self.modules.contains(module) || module.is_empty() {
            return Err(Error::NoModule {
                span,
                module: module.to_owned(),
            });
        }

        let Some((_, alias)) = self.aliases.get(name) else {
            return Err(Error::Undefined {
                span,
                module: module.to_owned(),
                name: last.to_owned(),
            });
        };

        if module != scope.module {
            if !alias.public {
                return Err(Error::Private {
                    span,
                    module: module.to_owned(),
                    name: last.to_owned(),
                });
            }

            scope.uses.insert(module.to_owned());
        }

        Ok(Some(name.to_owned()))
    }

    fn expr(&self, expr: &Expr, scope: &mut Scope) -> Result<Expr, Error> {
        let kind = match &expr.kind {
            Kind::Number(_) | Kind::Bool(_) | Kind::Text(_) | Kind::Colour(_) => expr.kind.clone(),
            Kind::Name(name) => {
                let resolved = self.name(name, expr.span, scope)?;
                let target = self.target(&resolved, scope);
                scope.references.push(Reference {
                    span: expr.span,
                    target,
                });

                Kind::Name(resolved)
            }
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
            Kind::Not(inner) => Kind::Not(Box::new(self.expr(inner, scope)?)),
            Kind::If {
                condition,
                then,
                otherwise,
            } => Kind::If {
                condition: Box::new(self.expr(condition, scope)?),
                then: Box::new(self.expr(then, scope)?),
                otherwise: Box::new(self.expr(otherwise, scope)?),
            },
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

        if module == INTRINSIC && scope.module == PRELUDE && INTRINSICS.contains(&last) {
            return Ok(name.to_owned());
        }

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

    fn target(&self, resolved: &str, scope: &Scope) -> Target {
        if let Some((_, span)) = scope
            .locals
            .iter()
            .rev()
            .find(|(local, _)| local == resolved)
        {
            return Target::Local(*span);
        }

        match self.public.contains_key(resolved) {
            true => Target::Definition(resolved.to_owned()),
            false => Target::Element(resolved.to_owned()),
        }
    }

    fn unqualified(&self, name: &str, span: Span, scope: &Scope) -> Result<String, Error> {
        if scope.locals.iter().any(|(local, _)| local == name) {
            return Ok(name.to_owned());
        }

        let qualified = qualify(scope.module, name);

        if self.public.contains_key(&qualified) {
            return Ok(qualified);
        }

        let prelude = qualify(PRELUDE, name);

        if self.public.get(&prelude) == Some(&true) {
            return Ok(prelude);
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

fn hoisted(default: Expr, of: &Type, scope: &mut Scope) -> Expr {
    let Some(alias) = &scope.alias else {
        return default;
    };

    let literal = matches!(
        default.kind,
        Kind::Number(_) | Kind::Bool(_) | Kind::Text(_) | Kind::Colour(_)
    );
    let mut name = qualify(scope.module, &scope.path.join("."));

    while scope.defaults.iter().any(|other| other.name == name) {
        name.push('\'');
    }

    let kind = match literal {
        true => default.kind.clone(),
        false => Kind::Name(name.clone()),
    };

    scope.defaults.push(Definition {
        name,
        site: default.span,
        public: false,
        constraints: Vec::new(),
        signature: Some(of.clone()),
        parameters: Vec::new(),
        body: default,
        span: alias.span,
    });

    Expr {
        kind,
        span: Span::default(),
    }
}

fn open(of: &Type) -> Option<String> {
    match of {
        Type::Name(_) => None,
        Type::Var(name) => Some(name.clone()),
        Type::List(of) => open(of),
        Type::Function(from, to) => open(from).or_else(|| open(to)),
        Type::Record(fields, rest) => rest
            .clone()
            .or_else(|| fields.iter().find_map(|field| open(&field.of))),
    }
}

fn public_in_root(public: bool, name: &str, span: Span, module: &Module) -> Result<(), Error> {
    match public && module.is_root() {
        true => Err(Error::PublicInRoot {
            span,
            name: name.to_owned(),
        }),
        false => Ok(()),
    }
}

fn head_shape(head: &Type) -> bool {
    match head {
        Type::Name(_) => true,
        Type::List(of) => matches!(**of, Type::Var(_)),
        _ => false,
    }
}

fn vars(of: &Type) -> Vec<String> {
    let mut out = Vec::new();
    collect(of, &mut out);

    out
}

fn collect(of: &Type, out: &mut Vec<String>) {
    match of {
        Type::Name(_) => {}
        Type::Var(name) => {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        Type::Function(from, to) => {
            collect(from, out);
            collect(to, out);
        }
        Type::List(of) => collect(of, out),
        Type::Record(fields, _) => {
            for field in fields {
                collect(&field.of, out);
            }
        }
    }
}

fn substitute(of: &Type, var: &str, with: &Type) -> Type {
    let taken = vars(with);
    let mut used = vars(of);
    used.extend(taken.iter().cloned());

    let mut renamed = HashMap::new();

    for name in vars(of) {
        if name != var && taken.contains(&name) {
            let fresh = (1..)
                .map(|at| format!("{name}{at}"))
                .find(|candidate| !used.contains(candidate))
                .unwrap_or_default();
            used.push(fresh.clone());
            renamed.insert(name, fresh);
        }
    }

    replace(of, var, with, &renamed)
}

fn replace(of: &Type, var: &str, with: &Type, renamed: &HashMap<String, String>) -> Type {
    match of {
        Type::Name(_) => of.clone(),
        Type::Var(name) if name == var => with.clone(),
        Type::Var(name) => Type::Var(renamed.get(name).unwrap_or(name).clone()),
        Type::Function(from, to) => Type::Function(
            Box::new(replace(from, var, with, renamed)),
            Box::new(replace(to, var, with, renamed)),
        ),
        Type::List(of) => Type::List(Box::new(replace(of, var, with, renamed))),
        Type::Record(fields, rest) => Type::Record(
            fields
                .iter()
                .map(|field| wig_ast::TypeField {
                    of: replace(&field.of, var, with, renamed),
                    ..field.clone()
                })
                .collect(),
            rest.clone(),
        ),
    }
}
