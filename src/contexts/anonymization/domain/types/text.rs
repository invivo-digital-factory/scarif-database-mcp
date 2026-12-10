pub use jaqen::domain::types::Span;

use super::{Kind, Reason};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextVerdict {
    Clear,
    Spans(Vec<Span>),
    WholeValue { kind: Kind, reason: Reason },
    Digest,
}
