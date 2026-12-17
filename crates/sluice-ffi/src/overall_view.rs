use crate::OverallKind;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverallView {
    pub kind: OverallKind,
    pub headline: String,
}
