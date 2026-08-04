pub mod token;

use crate::{
    Error,
    parser::token::{Token, Tokenizer},
};

fn parse(input: &str) -> Result<Vec<Token>, Error> {
    let tokenizer = Tokenizer::from(input);

    let 

    todo!();
}
