//! This module represents a secure login CLI interface, it allows the user to insert a password and check it's security.
//! A secure password is a password that fills the following requirements:
//! 1. The password has a valid length of between 8-16 characters.
//! 2. The password has a lowercase letter in it
//! 3. The password has a upper case letter in it
//! 4. The password has a digit in it

use crate::{Error, Result};
use clap::Parser;
use std::ops::RangeInclusive;

/// Valid range of password lengths
const VALID_PASSWORD_LENGTH: RangeInclusive<usize> = 8..=16;

/// This const indicates that a letter requirement was not met
const NOT_CONTAINS: bool = false;

/// Use this command to insert a password and check if it is secure
#[derive(Debug, Parser)]
pub struct SecureLoginCli {
    /// the password to insert
    password: String,
}

impl SecureLoginCli {
    /// Checks whether the password meets all of the secure requirements that are specified in the module documentation
    /// Returns an error that will describe the requirement it does not meet in case of not meeting one of the requirements
    pub fn validate_password_strength(&self) -> Result<()> {
        self.validate_password_length()?;
        self.validate_password_character_requirements()?;

        Ok(())
    }

    // Checks whether the password meets the legnth requirements
    // Returns an error in case it does not meet the requirements
    fn validate_password_length(&self) -> Result<()> {
        let password_length = self.password.len();

        if !VALID_PASSWORD_LENGTH.contains(&password_length) {
            return Err(Error::InvalidPasswordLength(password_length));
        }

        Ok(())
    }

    // Checks whether the password meets all of the letter requirements that are specified in the module documentation
    // Returns an error in case it does not meet the requirements
    fn validate_password_character_requirements(&self) -> Result<()> {
        // Iterate through the password and check if each of the requirements is met
        let (contains_lowercase, contains_uppercase, contains_digit) = self.password.chars().fold(
            (NOT_CONTAINS, NOT_CONTAINS, NOT_CONTAINS),
            |(contains_lowercase, contains_uppercase, contains_digit), character| {
                (
                    contains_lowercase || character.is_lowercase(),
                    contains_uppercase || character.is_uppercase(),
                    contains_digit || character.is_ascii_digit(),
                )
            },
        );

        if !contains_lowercase {
            return Err(Error::MissingLowerCase);
        }

        if !contains_uppercase {
            return Err(Error::MissingUpperCase);
        }

        if !contains_digit {
            return Err(Error::MissingDigit);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, Result};

    const MIN_LENGTH_PASSWORD: &str = "Gurfson1";
    const MAX_LENGTH_PASSWORD: &str = "Gurfson123456789";
    const TOO_SHORT_PASSWORD: &str = "Gurfsi1";
    const TOO_LONG_PASSWORD: &str = "Gurfson1234567890";
    const NO_DIGIT_PASSWORD: &str = "Gurfinstein";

    fn cli_mock(password: &str) -> SecureLoginCli {
        SecureLoginCli {
            password: password.to_string(),
        }
    }

    #[test]
    fn successful_valid_password_edge_lengths() -> Result<()> {
        cli_mock(MIN_LENGTH_PASSWORD).validate_password_strength()?;
        cli_mock(MAX_LENGTH_PASSWORD).validate_password_strength()?;

        Ok(())
    }

    #[test]
    fn password_length_not_valid_fails() -> Result<()> {
        let short_password_result = cli_mock(TOO_SHORT_PASSWORD).validate_password_strength();
        assert!(matches!(
            short_password_result,
            Err(Error::InvalidPasswordLength(_))
        ));

        let long_password_result = cli_mock(TOO_LONG_PASSWORD).validate_password_strength();
        assert!(matches!(
            long_password_result,
            Err(Error::InvalidPasswordLength(_))
        ));

        Ok(())
    }

    #[test]
    fn missing_lowercase_fails() -> Result<()> {
        let result = cli_mock(&MIN_LENGTH_PASSWORD.to_uppercase()).validate_password_strength();
        assert!(matches!(result, Err(Error::MissingLowerCase)));

        Ok(())
    }

    #[test]
    fn missing_uppercase_fails() -> Result<()> {
        let result = cli_mock(&MIN_LENGTH_PASSWORD.to_lowercase()).validate_password_strength();
        assert!(matches!(result, Err(Error::MissingUpperCase)));

        Ok(())
    }

    #[test]
    fn missing_digit_fails() -> Result<()> {
        let result = cli_mock(NO_DIGIT_PASSWORD).validate_password_strength();
        assert!(matches!(result, Err(Error::MissingDigit)));

        Ok(())
    }
}
