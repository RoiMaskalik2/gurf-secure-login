//! Secure Login
//!
//! Exports the building blocks for inserting a password and validating how secure it is

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod err;
mod secure_login_cli;

pub use err::{Error, Result};
pub use secure_login_cli::SecureLoginCli;
