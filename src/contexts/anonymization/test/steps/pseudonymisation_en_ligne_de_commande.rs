use std::path::Path;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use scarif_database_mcp::common::AppConfig;
use scarif_database_mcp::contexts::anonymization::domain::types::Kind;
use scarif_database_mcp::contexts::anonymization::injector::pseudonymize_handler;
use serde_json::Value;

use crate::anonymization_world::AnonymizationWorld;

fn run(data_dir: &Path, input: &str) -> Result<String, String> {
    let config = AppConfig {
        data_dir: Some(data_dir.to_path_buf()),
        ..AppConfig::default()
    };
    pseudonymize_handler(&config)?.respond(input)
}

fn texts(outcome: &Option<Result<String, String>>) -> Vec<Value> {
    let output = outcome
        .as_ref()
        .expect("the tool was run")
        .as_ref()
        .expect("the run succeeded");
    let parsed: Value = serde_json::from_str(output).expect("a JSON output");
    parsed["texts"].as_array().expect("a texts array").clone()
}

fn field(outcome: &Option<Result<String, String>>, position: usize, name: &str) -> String {
    texts(outcome)[position - 1][name]
        .as_str()
        .unwrap_or_else(|| panic!("text {position} has no {name}"))
        .to_string()
}

fn input_text(world: &AnonymizationWorld, position: usize) -> String {
    let parsed: Value =
        serde_json::from_str(world.cli_input.as_deref().expect("an input")).expect("JSON input");
    parsed["texts"][position - 1]
        .as_str()
        .expect("an input text")
        .to_string()
}

#[given(regex = r"^un magasin dont le secret a disparu$")]
async fn store_without_secret(world: &mut AnonymizationWorld) {
    world
        .pseudonymizer()
        .pseudonymize(Kind::Email, "ylwenna.kervadec@canary-mail.fr");
    std::fs::remove_file(world.data_dir.path().join("secret")).expect("secret removed");
}

#[when(regex = r"^l'outil local envoie sur l'entrée standard :$")]
async fn tool_sends_docstring(world: &mut AnonymizationWorld, step: &Step) {
    let input = step.docstring.as_deref().expect("a docstring").to_string();
    world.cli_outcome = Some(run(world.data_dir.path(), &input));
    world.cli_input = Some(input);
}

#[when(regex = r"^l'outil local envoie sur l'entrée standard l'entrée brute (.+)$")]
async fn tool_sends_raw(world: &mut AnonymizationWorld, input: String) {
    world.cli_outcome = Some(run(world.data_dir.path(), &input));
    world.cli_input = Some(input);
}

#[when(regex = r"^l'outil local envoie la même entrée au second poste$")]
async fn tool_sends_same_input_to_second(world: &mut AnonymizationWorld) {
    let other = world.other_data_dir.as_ref().expect("a second workstation");
    let input = world.cli_input.as_deref().expect("an input");
    world.second_cli_outcome = Some(run(other.path(), input));
}

#[then(regex = r"^la sortie contient (\d+) textes?$")]
async fn output_length(world: &mut AnonymizationWorld, count: usize) {
    assert_eq!(texts(&world.cli_outcome).len(), count);
}

#[then(regex = r#"^le texte (\d+) pseudonymisé ne contient ni "([^"]+)" ni "([^"]+)"$"#)]
async fn pseudonymized_lacks(
    world: &mut AnonymizationWorld,
    position: usize,
    first: String,
    second: String,
) {
    let pseudonymized = field(&world.cli_outcome, position, "pseudonymized");
    assert!(!pseudonymized.contains(&first), "{pseudonymized}");
    assert!(!pseudonymized.contains(&second), "{pseudonymized}");
    assert_ne!(pseudonymized, input_text(world, position));
}

#[then(regex = r"^le texte (\d+) pseudonymisé est celui que le serveur donne pour le texte libre$")]
async fn pseudonymized_is_server_free_text(world: &mut AnonymizationWorld, position: usize) {
    let expected = world
        .use_cases()
        .anonymize_free_text
        .execute(&input_text(world, position), &[]);
    assert_eq!(
        field(&world.cli_outcome, position, "pseudonymized"),
        expected
    );
}

#[then(regex = r#"^le texte (\d+) pseudonymisé vaut "([^"]*)"$"#)]
async fn pseudonymized_equals(world: &mut AnonymizationWorld, position: usize, expected: String) {
    assert_eq!(
        field(&world.cli_outcome, position, "pseudonymized"),
        expected
    );
}

#[then(regex = r#"^le texte (\d+) typé vaut "([^"]*)"$"#)]
async fn typed_equals(world: &mut AnonymizationWorld, position: usize, expected: String) {
    assert_eq!(field(&world.cli_outcome, position, "typed"), expected);
}

#[then(regex = r"^le texte (\d+) pseudonymisé se termine par le texte (\d+) pseudonymisé$")]
async fn pseudonymized_ends_with(world: &mut AnonymizationWorld, longer: usize, shorter: usize) {
    let longer = field(&world.cli_outcome, longer, "pseudonymized");
    let shorter = field(&world.cli_outcome, shorter, "pseudonymized");
    assert!(longer.ends_with(&shorter), "{longer} / {shorter}");
}

#[then(regex = r"^le texte (\d+) pseudonymisé du second poste diffère de celui du premier$")]
async fn second_pseudonymized_differs(world: &mut AnonymizationWorld, position: usize) {
    assert_ne!(
        field(&world.cli_outcome, position, "pseudonymized"),
        field(&world.second_cli_outcome, position, "pseudonymized")
    );
}

#[then(regex = r"^le texte (\d+) typé du second poste est celui du premier$")]
async fn second_typed_matches(world: &mut AnonymizationWorld, position: usize) {
    assert_eq!(
        field(&world.cli_outcome, position, "typed"),
        field(&world.second_cli_outcome, position, "typed")
    );
}

#[then(regex = r"^l'exécution échoue avec un message et sans sortie$")]
async fn run_fails_with_message(world: &mut AnonymizationWorld) {
    let outcome = world.cli_outcome.as_ref().expect("the tool was run");
    let message = outcome.as_ref().expect_err("the run failed");
    assert!(!message.trim().is_empty());
}

#[then(regex = r#"^le message conseille "([^"]+)"$"#)]
async fn message_advises(world: &mut AnonymizationWorld, advice: String) {
    let message = world
        .cli_outcome
        .as_ref()
        .and_then(|outcome| outcome.as_ref().err())
        .expect("the run failed");
    assert!(message.contains(&advice), "{message}");
}

#[then(regex = r#"^le message ne contient pas "([^"]+)"$"#)]
async fn message_omits(world: &mut AnonymizationWorld, value: String) {
    let message = world
        .cli_outcome
        .as_ref()
        .and_then(|outcome| outcome.as_ref().err())
        .expect("the run failed");
    assert!(!message.contains(&value), "{message}");
}
