use std::{error::Error, fmt};

/// One generic error carrying the message shown to the user.
#[derive(Debug)]
pub struct AppError(pub String);

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for AppError {}

impl From<&str> for AppError {
    fn from(message: &str) -> Self {
        Self(message.to_owned())
    }
}
