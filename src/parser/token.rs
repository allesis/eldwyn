use std::any::Any;

use crate::parser::token::Token::{KleeneStar, LeftBracket, RightBracket, Symbol};

pub struct Tokenizer {
    input: Vec<u8>,
}

#[derive(Debug)]
pub enum Token {
    Symbol(char),
    RightBracket,
    LeftBracket,
    KleeneStar,
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Symbol(self_char), Symbol(other_char)) => self_char == other_char,
            _ => self.type_id() == other.type_id(),
        }
    }
}

impl From<&str> for Tokenizer {
    fn from(input: &str) -> Self {
        let mut input_vec = Vec::from(input);
        input_vec.reverse();
        Self { input: input_vec }
    }
}

impl Iterator for Tokenizer {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let next_char = self.input.pop();

        if let Some(next_char) = next_char {
            let next_token = match next_char {
                b'[' => RightBracket,
                b']' => LeftBracket,
                b'*' => KleeneStar,
                c => Symbol(char::from(c)),
            };
            Some(next_token)
        } else {
            None
        }
    }
}
