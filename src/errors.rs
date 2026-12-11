use std::fmt;

use crate::lexer::{Location, Token};
use thiserror::Error;

pub type LexerResult<T> = Result<T, LexerError>;
pub type ParserResult<T> = Result<T, ParserError>;
pub type EvalResult<T> = Result<T, RuntimeError>;

// TODO: Convert LexerError to thiserror
#[derive(Debug)]
pub struct LexerError {
    message: String,
    location: Option<Location>,
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(loc) = self.location {
            write!(f, "{}:{} ", loc.line + 1, loc.column + 1)?
        }
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for LexerError {}

impl LexerError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            location: None,
        }
    }

    pub fn with_location(self, location: Location) -> LexerError {
        LexerError {
            location: Some(location),
            ..self
        }
    }
}

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("Error: missing token.")]
    MissingToken,

    #[error("Error at '{0}': Expect expression.")]
    ExpectExpressionFound(String),

    #[error("Error at '{0}': {1}.")]
    UnexpectedToken(Token, String),

    #[error("Error {0}.")]
    MissingTokenMsg(String),

    #[error("Error {0}.")]
    UnexpectedTokenAfterEof(Token),
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("Error {0}.")]
    Error(String),
}
