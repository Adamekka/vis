mod app_error;
mod data;
mod domain;
mod presentation;
mod service;

use std::{env, process::ExitCode};

use clap::Parser;

use crate::{
    app_error::AppError,
    data::{JsonStorage, PostgresStorage},
    domain::CurrentUser,
    presentation::Cli,
    service::LibraryService,
};

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), AppError> {
    // One signed-in user for the whole app, injected into every service that needs it.
    let current_user = CurrentUser::default();
    match cli.json.clone() {
        Some(path) => {
            let storage = JsonStorage::open(&path)?;
            cli.execute(LibraryService::new(storage, current_user))
        }
        None => {
            let database_url = env::var("DATABASE_URL")
                .map_err(|_| "Set DATABASE_URL to your PostgreSQL connection string.")?;
            let storage = PostgresStorage::connect(&database_url)?;
            cli.execute(LibraryService::new(storage, current_user))
        }
    }
}
