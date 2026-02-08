use crate::{lexer::Token, token_iterator::TokenIterator};

pub struct ContextError {}
impl ContextError {
    const FAIL: Self = ContextError {};
}
pub type Result<O, E = ContextError> = std::result::Result<O, E>;

pub trait Parser<O> {
    fn parse_next(&self, input: &mut TokenIterator) -> Result<O>;

    fn map<T>(&self, f: impl Fn(O) -> T) -> impl Parser<T> {
        move |input: &mut TokenIterator| self.parse_next(input).map(|o| f(o))
    }
}

impl<O, T> Parser<O> for T
where
    T: Fn(&mut TokenIterator) -> Result<O>,
{
    fn parse_next(&self, input: &mut TokenIterator) -> Result<O> {
        self(input)
    }
}
impl Parser<Token> for Token {
    fn parse_next(&self, input: &mut TokenIterator) -> Result<Token> {
        if let Some(token) = input.next()
            && &token == self
        {
            Ok(token)
        } else {
            Err(ContextError::FAIL)
        }
    }
}

// pub fn value<A, B>(parser: impl Parser<A>, b: B) -> impl Parser<B> {
//     move |input: &mut TokenIterator| parser.parse_next(input).map(|a| b)
// }
pub fn alt<O>(parsers: &[impl Parser<O>]) -> impl Parser<O> {
    move |input: &mut TokenIterator| {
        for parser in parsers {
            match parser.parse_next(input) {
                Ok(o) => return Ok(o),
                Err(_) => {}
            }
        }
        Err(ContextError::FAIL)
    }
}

pub fn any(input: &mut TokenIterator) -> Result<Token> {
    input.next()
}
