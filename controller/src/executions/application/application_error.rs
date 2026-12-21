use crate::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum ApplicationError {
    Journal(Error),
    Execution(Error),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Journal(error) => write!(f, "Attempt journal error: {error}"),
            Self::Execution(error) => write!(f, "Execution error: {error}"),
        }
    }
}

impl std::error::Error for ApplicationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Journal(error) | Self::Execution(error) => Some(error.as_ref()),
        }
    }
}
