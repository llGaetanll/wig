use std::collections::BTreeMap;

use wig_check::Checker;
use wig_eval::Program;
use wig_lex::Lexer;
use wig_parse::Parser;
use wig_resolve::Module;
use wig_resolve::Resolver;
use wig_resolve::cycle;

use crate::error::Error;
use crate::source::Source;

pub fn compile(sources: &[Source]) -> Result<Program, Error> {
    let mut modules = Vec::with_capacity(sources.len());

    for source in sources {
        let definitions = parse(&source.text).map_err(|err| err.within(&source.path))?;
        modules.push(Module::new(source.module.clone(), definitions));
    }

    let resolver = Resolver::new(&modules);
    let mut uses = BTreeMap::new();
    let mut definitions = Vec::new();
    let mut paths = BTreeMap::new();

    for (module, source) in modules.iter().zip(sources) {
        let resolved = resolver
            .module(module)
            .map_err(|err| Error::from(err).within(&source.path))?;

        for definition in &resolved.definitions {
            paths.insert(definition.name.clone(), source.path.as_str());
        }

        uses.insert(module.name.clone(), resolved.uses);
        definitions.extend(resolved.definitions);
    }

    if let Some(modules) = cycle(&uses) {
        return Err(wig_resolve::Error::Cycle { modules }.into());
    }

    let program = Program::new(definitions)?;
    let checker = Checker::new(program.definitions());

    for (name, path) in paths {
        checker
            .definition(&program.definitions()[&name])
            .map_err(|err| Error::from(err).within(path))?;
    }

    Ok(program)
}

fn parse(text: &str) -> Result<Vec<wig_ast::Definition>, Error> {
    Ok(Parser::new(Lexer::new(text).tokens()?).definitions()?)
}
