use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChecksumList {
    sums: HashMap<String, String>,
}

impl ChecksumList {
    const BINARY_MARK: char = '*';

    #[must_use]
    pub fn parse(text: &str) -> Self {
        Self {
            sums: text.lines().filter_map(Self::entry).collect(),
        }
    }

    #[must_use]
    pub fn expected(&self, name: &str) -> Option<&str> {
        self.sums.get(name).map(String::as_str)
    }

    fn entry(line: &str) -> Option<(String, String)> {
        let (hash, name) = line.trim().split_once(char::is_whitespace)?;
        let name = name.trim().trim_start_matches(Self::BINARY_MARK);
        Some((name.to_owned(), hash.to_ascii_lowercase()))
    }
}
