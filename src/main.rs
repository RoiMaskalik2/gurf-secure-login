use clap::Parser;
use secure_login::{Result, SecureLoginCli};
fn main() -> core::result::Result<(), Box<dyn std::error::Error>> {
    validate_user_password()?;

    Ok(())
}

fn validate_user_password() -> Result<()> {
    let run_cli = SecureLoginCli::parse();
    run_cli.validate_password_strength()?;

    println!("Password Is Secure!");

    Ok(())
}
