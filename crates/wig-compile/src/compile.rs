use std::collections::BTreeMap;
use std::collections::HashMap;

use wig_ast::Item;
use wig_check::Checker;
use wig_eval::Program;
use wig_lex::Lexer;
use wig_lex::Span;
use wig_mono::Specialiser;
use wig_parse::Parser;
use wig_prelude::MODULE as PRELUDE;
use wig_prelude::PATH as PRELUDE_PATH;
use wig_prelude::SOURCE as PRELUDE_SOURCE;
use wig_resolve::Module;
use wig_resolve::Resolver;
use wig_resolve::Target;
use wig_resolve::cycle;
use wig_resolve::instance;
use wig_resolve::key;

use crate::analysis::Analysis;
use crate::error::Error;
use crate::location::Location;
use crate::source::Source;

pub fn compile(sources: &[Source]) -> Result<Program, Error> {
    analyse(sources).map(|(program, _)| program)
}

pub fn analyse(sources: &[Source]) -> Result<(Program, Analysis), Error> {
    if let Some(source) = sources.iter().find(|source| source.module == PRELUDE) {
        return Err(Error::Reserved {
            module: PRELUDE.to_owned(),
        }
        .within(&source.path));
    }

    let mut all = vec![Source::new(PRELUDE, PRELUDE_PATH, PRELUDE_SOURCE)];
    all.extend(sources.iter().cloned());

    let mut modules = Vec::with_capacity(all.len());

    for source in &all {
        let items = parse(&source.text).map_err(|err| err.within(&source.path))?;
        modules.push(Module::new(source.module.clone(), items));
    }

    let resolver = Resolver::new(&modules).map_err(|(home, err)| {
        let path = all
            .iter()
            .find(|source| source.module == home)
            .map_or(PRELUDE_PATH, |source| source.path.as_str());

        Error::from(err).within(path)
    })?;
    let mut uses = BTreeMap::new();
    let mut definitions = HashMap::new();
    let mut classes = Vec::new();
    let mut impls = Vec::new();
    let mut paths: HashMap<String, &str> = HashMap::new();
    let mut sites: HashMap<String, Location> = HashMap::new();
    let mut references = Vec::new();

    for (module, source) in modules.iter().zip(&all) {
        let resolved = resolver
            .module(module)
            .map_err(|err| Error::from(err).within(&source.path))?;
        let path = source.path.as_str();

        for definition in resolved.definitions {
            paths.insert(definition.name.clone(), path);
            sites.insert(definition.name.clone(), located(path, definition.site));
            definitions.insert(definition.name.clone(), definition);
        }

        for class in resolved.classes {
            paths.insert(class.name.clone(), path);
            sites.insert(class.name.clone(), located(path, class.site));

            for method in &class.methods {
                paths.insert(method.name.clone(), path);
                sites.insert(method.name.clone(), located(path, method.site));
            }

            classes.push(class);
        }

        for given in resolved.impls {
            let found = key(&given.head).unwrap_or_default();
            paths.insert(instance(&given.class, &found), path);
            impls.push(given);
        }

        for reference in resolved.references {
            references.push((path, reference));
        }

        uses.insert(module.name.clone(), resolved.uses);
    }

    if let Some(modules) = cycle(&uses) {
        return Err(wig_resolve::Error::Cycle { modules }.into());
    }

    let checked = Checker::new(&definitions, &classes, &impls)
        .check()
        .map_err(|(name, err)| Error::from(err).within(path_of(&paths, &name)))?;

    let specialised = Specialiser::new(&definitions, &impls, &checked)
        .specialise()
        .map_err(|(name, err)| Error::from(err).within(path_of(&paths, &name)))?;

    let program = Program::new(specialised)?;

    let types = checked
        .typed
        .iter()
        .map(|typed| {
            (
                located(path_of(&paths, &typed.owner), typed.span),
                typed.ty.clone(),
            )
        })
        .filter(|(at, _)| at.path != PRELUDE_PATH)
        .collect();

    let targets = references
        .into_iter()
        .filter(|(path, _)| *path != PRELUDE_PATH)
        .map(|(path, reference)| {
            let target = match reference.target {
                Target::Definition(name) => sites
                    .get(&name)
                    .filter(|site| site.path != PRELUDE_PATH)
                    .cloned(),
                Target::Local(span) => Some(located(path, span)),
                Target::Element(_) => None,
            };

            (located(path, reference.span), target)
        })
        .collect();

    Ok((program, Analysis::new(types, targets)))
}

fn path_of<'a>(paths: &HashMap<String, &'a str>, name: &str) -> &'a str {
    paths.get(name).copied().unwrap_or(PRELUDE_PATH)
}

fn located(path: &str, span: Span) -> Location {
    Location {
        path: path.to_owned(),
        span,
    }
}

fn parse(text: &str) -> Result<Vec<Item>, Error> {
    Ok(Parser::new(Lexer::new(text).tokens()?).items()?)
}
