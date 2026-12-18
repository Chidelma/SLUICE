use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReleaseVersion {
    parts: [u32; 4],
}

impl ReleaseVersion {
    pub const OLDEST: Self = Self { parts: [0; 4] };
    const TAG_PREFIX: char = 'v';
    const SUFFIX_MARK: char = '-';
    const PART_MARK: char = '.';
    const MAIN_PARTS: usize = 3;

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim().trim_start_matches(Self::TAG_PREFIX);
        let (main, suffix) = trimmed
            .split_once(Self::SUFFIX_MARK)
            .unwrap_or((trimmed, "0"));
        Self::from_parts(main, suffix)
    }

    #[must_use]
    pub fn is_newer_than(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Greater
    }

    fn from_parts(main: &str, suffix: &str) -> Option<Self> {
        let numbers: Vec<u32> = main
            .split(Self::PART_MARK)
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let [first, second, third] = <[u32; Self::MAIN_PARTS]>::try_from(numbers).ok()?;
        let fourth = suffix.parse().unwrap_or(0);
        Some(Self {
            parts: [first, second, third, fourth],
        })
    }
}
