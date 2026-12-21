use crate::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum ApplicationError {
    Profile(Error),
    Start(Error),
    Serve(Error),
    Stop {
        error: Error,
        serve_error: Option<Error>,
    },
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(error) => write!(f, "Failed to load runtime profile: {error}"),
            Self::Start(error) => write!(f, "Failed to start VM: {error}"),
            Self::Serve(error) => write!(f, "Guest session failed: {error}"),
            Self::Stop { error, serve_error } => {
                write!(f, "Failed to stop VM: {error}")?;
                if let Some(previous) = serve_error {
                    write!(f, " (guest session failed: {previous})")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ApplicationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        let error = match self {
            Self::Profile(error)
            | Self::Start(error)
            | Self::Serve(error)
            | Self::Stop { error, .. } => error,
        };
        Some(error.as_ref())
    }
}
