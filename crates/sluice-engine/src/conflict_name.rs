use std::collections::BTreeSet;

use sluice_core::RelativePath;

pub struct ConflictName;

impl ConflictName {
    const SEPARATOR: char = '/';
    const DOT: char = '.';

    pub fn free(path: &RelativePath, taken: &BTreeSet<RelativePath>) -> RelativePath {
        (1..)
            .map(|number| Self::numbered(path, number))
            .find(|candidate| Self::is_free(candidate, taken))
            .unwrap_or_else(|| path.clone())
    }

    fn is_free(candidate: &RelativePath, taken: &BTreeSet<RelativePath>) -> bool {
        !taken.contains(candidate)
    }

    fn numbered(path: &RelativePath, number: u32) -> RelativePath {
        let (folder, name) = Self::split_folder(path.as_str());
        let (stem, extension) = Self::split_extension(name);
        let text = format!("{folder}{stem} (conflict {number}){extension}");
        RelativePath::parse(&text).unwrap_or_else(|_| path.clone())
    }

    fn split_folder(text: &str) -> (&str, &str) {
        match text.rfind(Self::SEPARATOR) {
            Some(index) => text.split_at(index + 1),
            None => ("", text),
        }
    }

    fn split_extension(name: &str) -> (&str, &str) {
        match name.rfind(Self::DOT) {
            Some(index) if index > 0 => name.split_at(index),
            _ => (name, ""),
        }
    }
}
