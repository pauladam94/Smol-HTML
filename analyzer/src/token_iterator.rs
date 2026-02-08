use crate::lexer::Token;
use logos::{Lexer, Logos};

pub struct TokenIterator<'source> {
    lexer: Lexer<'source, Token>,
}

impl<'a> TokenIterator<'a> {
    pub fn new(s: &'a str) -> Self {
        Self {
            lexer: Token::lexer(&s),
        }
    }
}

impl<'source> std::iter::Iterator for TokenIterator<'source> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.lexer.next() {
                Some(Ok(token)) => return Some(token),
                Some(Err(_)) => {} // eprintln!(">> ERROR: {:#?}", e),
                None => return None,
            }
        }
    }
}
