use std::collections::BTreeMap;

use wig_check::Checker;
use wig_eval::Program;
use wig_lex::Lexer;
use wig_parse::Parser;
use wig_resolve::Module;
use wig_resolve::Resolver;
use wig_resolve::Target;
use wig_resolve::cycle;

use crate::analysis::Analysis;
use crate::error::Error;
use crate::location::Location;
use crate::source::Source;

pub fn compile(sources: &[Source]) -> Result<Program, Error> {
    analyse(sources).map(|(program, _)| program)
}

pub fn analyse(sources: &[Source]) -> Result<(Program, Analysis), Error> {
    let mut modules = Vec::with_capacity(sources.len());

    for source in sources {
        let definitions = parse(&source.text).map_err(|err| err.within(&source.path))?;
        modules.push(Module::new(source.module.clone(), definitions));
    }

    let resolver = Resolver::new(&modules);
    let mut uses = BTreeMap::new();
    let mut definitions = Vec::new();
    let mut paths = BTreeMap::new();
    let mut references = Vec::new();

    for (module, source) in modules.iter().zip(sources) {
        let resolved = resolver
            .module(module)
            .map_err(|err| Error::from(err).within(&source.path))?;

        for definition in &resolved.definitions {
            paths.insert(definition.name.clone(), source.path.as_str());
        }

        for reference in resolved.references {
            references.push((source.path.as_str(), reference));
        }

        uses.insert(module.name.clone(), resolved.uses);
        definitions.extend(resolved.definitions);
    }

    if let Some(modules) = cycle(&uses) {
        return Err(wig_resolve::Error::Cycle { modules }.into());
    }

    let program = Program::new(definitions)?;

    let typed = Checker::new(program.definitions())
        .check()
        .map_err(|(name, err)| Error::from(err).within(paths[name.as_str()]))?;

    let types = typed
        .into_iter()
        .map(|typed| (located(paths[typed.owner.as_str()], typed.span), typed.ty))
        .collect();

    let targets = references
        .into_iter()
        .map(|(path, reference)| {
            let target = match reference.target {
                Target::Definition(name) => program
                    .definitions()
                    .get(&name)
                    .map(|definition| located(paths[name.as_str()], definition.site)),
                Target::Local(span) => Some(located(path, span)),
                Target::Element(_) => None,
            };

            (located(path, reference.span), target)
        })
        .collect();

    Ok((program, Analysis::new(types, targets)))
}

fn located(path: &str, span: wig_lex::Span) -> Location {
    Location {
        path: path.to_owned(),
        span,
    }
}

fn parse(text: &str) -> Result<Vec<wig_ast::Definition>, Error> {
    Ok(Parser::new(Lexer::new(text).tokens()?).definitions()?)
}
