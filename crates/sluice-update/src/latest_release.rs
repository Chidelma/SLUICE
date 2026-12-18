use serde::Deserialize;

use crate::ReleaseAsset;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LatestRelease {
    pub tag_name: String,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

impl LatestRelease {
    const SUMS_NAME: &'static str = "SHA256SUMS.txt";
    const NAME_MARK: char = '-';

    #[must_use]
    pub fn asset_ending(&self, suffix: &str) -> Option<&ReleaseAsset> {
        let ending = format!("{}{suffix}", Self::NAME_MARK);
        self.assets
            .iter()
            .find(|asset| asset.name.ends_with(&ending))
    }

    #[must_use]
    pub fn checksums(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|asset| asset.name == Self::SUMS_NAME)
    }
}
