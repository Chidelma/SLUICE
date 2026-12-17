use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    Link,
    Special,
    NotUnicode,
    UnsafeName,
    Unreadable(String),
}

impl SkipReason {
    pub fn unreadable(error: &io::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}
