use crate::parser::token::{Token, Tokenizer};

#[allow(unused)]
pub struct Parser {
    tokenizer: Tokenizer,
}

#[allow(unused)]
#[derive(Debug)]
pub struct ParseTree {
    pub root: Option<ParseNode>,
}

impl PartialEq for ParseTree {
    fn eq(&self, other: &Self) -> bool {
        self.root == other.root
    }
}

#[derive(Debug, PartialEq)]
pub enum ParseNode {
    Epsilon,
    Symbol(char),
    Concatenation(Vec<ParseNode>),
    Alternation(Vec<ParseNode>),
    KleeneStar(Box<ParseNode>),
}

impl Parser {
    pub fn new(tokenizer: Tokenizer) -> Self {
        Self { tokenizer }
    }

    pub fn parse(mut self) -> ParseTree {
        let mut pattern = Vec::new();

        while let Some(cur_sym) = self.tokenizer.next() {
            pattern.push(match cur_sym {
                Token::Symbol(c) => ParseNode::Symbol(c),
                _ => todo!(),
            });
        }

        let root = if pattern.is_empty() {
            None
        } else {
            Some(ParseNode::Concatenation(pattern))
        };

        ParseTree { root }
    }
}

impl From<&str> for Parser {
    fn from(value: &str) -> Self {
        let tokenizer = Tokenizer::from(value);
        Self::new(tokenizer)
    }
}
