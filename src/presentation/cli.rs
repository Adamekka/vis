use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::{app_error::AppError, service::Service};

use super::command::Command;

#[derive(Parser)]
#[command(version, about = "Manage a game library")]
pub struct Cli {
    /// Store the library in this JSON file instead of PostgreSQL
    #[arg(long, value_name = "FILE", global = true)]
    pub json: Option<PathBuf>,
    /// Account to sign in with for a command; the window has its own sign-in form
    #[arg(long, global = true)]
    pub user: Option<String>,
    /// Password for --user; passed as an argument because the login is intentionally naive
    #[arg(long, global = true)]
    pub password: Option<String>,
    #[command(subcommand)]
    pub command: Launch,
}

#[derive(Subcommand)]
pub enum Launch {
    /// Open the native game library window
    Gui,
    #[command(flatten)]
    Command(Command),
}

impl Cli {
    pub fn execute(self, mut service: impl Service + 'static) -> Result<(), AppError> {
        match self.command {
            // The window has its own sign-in form, so it ignores --user and --password.
            Launch::Gui => super::gui::run(service),
            Launch::Command(command) => {
                // Commands run once per process, so each one signs in before it reaches the service.
                let (Some(user), Some(password)) = (self.user, self.password) else {
                    return Err("Sign in with --user and --password.".into());
                };
                service.sign_in(&user, &password)?;
                command.execute(&mut service)
            }
        }
    }
}
