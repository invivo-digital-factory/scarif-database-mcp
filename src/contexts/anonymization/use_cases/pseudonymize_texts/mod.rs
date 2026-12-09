use std::sync::Arc;

use crate::contexts::anonymization::domain::services::anonymizer::Anonymizer;
use crate::contexts::anonymization::domain::services::pseudonymizer::Pseudonymizer;
use crate::contexts::anonymization::domain::services::typed_text::typed_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PseudonymizedText {
    pub pseudonymized: String,
    pub typed: String,
}

#[derive(Clone)]
pub struct PseudonymizeTexts {
    pseudonymizer: Arc<Pseudonymizer>,
}

impl PseudonymizeTexts {
    pub fn new(pseudonymizer: Arc<Pseudonymizer>) -> Self {
        Self { pseudonymizer }
    }

    pub fn execute(&self, texts: &[String]) -> Vec<PseudonymizedText> {
        let anonymizer = Anonymizer::new(&self.pseudonymizer, &[]);
        texts
            .iter()
            .map(|text| PseudonymizedText {
                pseudonymized: anonymizer.free_text(text),
                typed: typed_text(text),
            })
            .collect()
    }
}
