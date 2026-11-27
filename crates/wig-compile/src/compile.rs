use wig_check::Checker;
use wig_eval::Program;
use wig_lex::Lexer;
use wig_parse::Parser;

use crate::error::Error;

pub fn compile(source: &str) -> Result<Program, Error> {
    let definitions = Parser::new(Lexer::new(source).tokens()?).definitions()?;
    let program = Program::new(definitions)?;
    Checker::new(program.definitions()).check()?;

    Ok(program)
}
