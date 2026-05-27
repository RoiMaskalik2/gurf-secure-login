//! Errors that can occur in this crate.

/// Represents an error that can occur while using the secure login crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The password doesn't have a valid length of between 8-16 characters
    #[error("{self:?}")]
    InvalidPasswordLength(usize),

    /// The password does not have a lowercase letter in it
    #[error("{self:?}")]
    MissingLowerCase,

    /// The password does not have an uppercase letter in it
    #[error("{self:?}")]
    MissingUpperCase,

    /// The password does not have a digit in it
    #[error("{self:?}")]
    MissingDigit,

    /// Error while parsing the password from the command line arguments
    #[error("{self:?}")]
    ParseError(#[from] clap::Error),
}

/// Type alias for the Result enum so that callers will not need to include the error enum in it.
pub type Result<T> = core::result::Result<T, Error>;
