use std::io::{Read, Write};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

use crate::contexts::anonymization::use_cases::pseudonymize_texts::PseudonymizeTexts;

#[derive(Deserialize)]
struct Request {
    texts: Vec<String>,
}

#[derive(Serialize)]
struct Response {
    texts: Vec<ResponseText>,
}

#[derive(Serialize)]
struct ResponseText {
    pseudonymized: String,
    typed: String,
}

pub struct PseudonymizeHandler {
    pseudonymize_texts: PseudonymizeTexts,
}

impl PseudonymizeHandler {
    pub fn new(pseudonymize_texts: PseudonymizeTexts) -> Self {
        Self { pseudonymize_texts }
    }

    pub fn respond(&self, input: &str) -> Result<String, String> {
        let request: Request = serde_json::from_str(input).map_err(|error| {
            format!(
                "invalid input: expected {{\"texts\": [string, ...]}} ({:?} error at line {} column {})",
                error.classify(),
                error.line(),
                error.column()
            )
        })?;
        let texts = self
            .pseudonymize_texts
            .execute(&request.texts)
            .into_iter()
            .map(|text| ResponseText {
                pseudonymized: text.pseudonymized,
                typed: text.typed,
            })
            .collect();
        serde_json::to_string(&Response { texts })
            .map_err(|error| format!("cannot encode output: {error}"))
    }

    pub fn run(&self, mut stdin: impl Read, mut stdout: impl Write) -> ExitCode {
        let mut input = String::new();
        if let Err(error) = stdin.read_to_string(&mut input) {
            eprintln!("cannot read standard input: {error}");
            return ExitCode::FAILURE;
        }
        match self.respond(&input) {
            Ok(output) => match writeln!(stdout, "{output}").and_then(|()| stdout.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("cannot write standard output: {error}");
                    ExitCode::FAILURE
                }
            },
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        }
    }
}
