use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn run(data_dir: &std::path::Path, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scarif-database-mcp"))
        .arg("pseudonymize")
        .env("SCARIF_DATA_DIR", data_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary runs");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("input written");
    child.wait_with_output().expect("binary exits")
}

mod e2e {
    use super::*;

    #[test]
    fn une_entree_valide_donne_le_json_attendu_et_le_code_zero() {
        let dir = tempfile::tempdir().unwrap();
        let output = run(
            dir.path(),
            r#"{"texts": ["écrire à ylwenna.kervadec@canary-mail.fr", "bonjour"]}"#,
        );
        assert_eq!(output.status.code(), Some(0));
        let body: Value = serde_json::from_slice(&output.stdout).unwrap();
        let texts = body["texts"].as_array().unwrap();
        assert_eq!(texts.len(), 2);
        assert_eq!(texts[0]["typed"], "écrire à EMAIL");
        assert!(
            !texts[0]["pseudonymized"]
                .as_str()
                .unwrap()
                .contains("kervadec")
        );
        assert_eq!(texts[1]["pseudonymized"], "bonjour");
        assert_eq!(texts[1]["typed"], "bonjour");
    }

    #[test]
    fn une_entree_invalide_echoue_avec_un_message_sur_stderr_et_rien_sur_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let output = run(dir.path(), r#"{"texts": 1}"#);
        assert_ne!(output.status.code(), Some(0));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
