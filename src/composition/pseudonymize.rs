use std::process::ExitCode;

use super::notices::{data_directory_notices, print_notices};
use crate::common::AppConfig;
use crate::contexts::anonymization::injector::pseudonymize_handler;

pub fn pseudonymize() -> ExitCode {
    let config = AppConfig::from_env();
    print_notices(&data_directory_notices(&config));
    match pseudonymize_handler(&config) {
        Ok(handler) => handler.run(std::io::stdin().lock(), std::io::stdout().lock()),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
