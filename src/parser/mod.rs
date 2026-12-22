pub mod parser;
pub mod token;

use crate::{
    Error,
    parser::parser::Parser,
    parser::token::{Token, Tokenizer},
};

fn parse(input: &str) -> Result<Vec<Token>, Error> {
    let tokenizer = Tokenizer::from(input);

    let parser = Parser::new(tokenizer);

    todo!();
}
