use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    ChecksumList, LatestRelease, ReleaseAsset, ReleaseVersion, UpdateError, UpdateOffer,
    UpdateSource,
};

pub struct UpdateChecker {
    source: UpdateSource,
    current: ReleaseVersion,
    asset_suffix: String,
}

impl UpdateChecker {
    const PART_ENDING: &'static str = ".part";

    #[must_use]
    pub fn new(source: UpdateSource, current: &str, asset_suffix: &str) -> Self {
        Self {
            source,
            current: ReleaseVersion::parse(current).unwrap_or(ReleaseVersion::OLDEST),
            asset_suffix: asset_suffix.to_owned(),
        }
    }

    pub fn check(&self) -> Result<Option<UpdateOffer>, UpdateError> {
        let release = self.source.latest()?;
        self.offer_for(release.as_ref())
    }

    pub fn download(&self, offer: &UpdateOffer, folder: &Path) -> Result<PathBuf, UpdateError> {
        Self::empty_folder(folder)?;
        let sums = ChecksumList::parse(&self.source.text(&offer.sums_url)?);
        let expected = sums
            .expected(&offer.asset_name)
            .ok_or_else(|| UpdateError::NotListed(offer.asset_name.clone()))?
            .to_owned();
        let part = folder.join(format!("{}{}", offer.asset_name, Self::PART_ENDING));
        let actual = self.source.save(&offer.asset_url, &part)?;
        Self::keep_when_matching(
            &part,
            &folder.join(&offer.asset_name),
            expected == actual,
            &offer.asset_name,
        )
    }

    fn offer_for(
        &self,
        release: Option<&LatestRelease>,
    ) -> Result<Option<UpdateOffer>, UpdateError> {
        match release.filter(|release| self.is_newer(release)) {
            Some(release) => Self::offer(release, &self.asset_suffix).map(Some),
            None => Ok(None),
        }
    }

    fn is_newer(&self, release: &LatestRelease) -> bool {
        ReleaseVersion::parse(&release.tag_name)
            .is_some_and(|version| version.is_newer_than(&self.current))
    }

    fn offer(release: &LatestRelease, suffix: &str) -> Result<UpdateOffer, UpdateError> {
        let asset = release
            .asset_ending(suffix)
            .filter(|asset| Self::plain_name(asset))
            .ok_or(UpdateError::NoFileForThisSystem)?;
        let sums = release.checksums().ok_or(UpdateError::NoChecksums)?;
        Ok(UpdateOffer {
            version: release.tag_name.clone(),
            page_url: release.html_url.clone(),
            asset_name: asset.name.clone(),
            asset_url: asset.download_url.clone(),
            sums_url: sums.download_url.clone(),
        })
    }

    fn plain_name(asset: &ReleaseAsset) -> bool {
        Path::new(&asset.name).file_name() == Some(OsStr::new(&asset.name))
    }

    fn empty_folder(folder: &Path) -> Result<(), UpdateError> {
        fs::create_dir_all(folder)?;
        fs::remove_dir_all(folder)?;
        fs::create_dir_all(folder)?;
        Ok(())
    }

    fn keep_when_matching(
        part: &Path,
        file: &Path,
        matches: bool,
        name: &str,
    ) -> Result<PathBuf, UpdateError> {
        if !matches {
            fs::remove_file(part)?;
            return Err(UpdateError::ChecksumMismatch(name.to_owned()));
        }
        fs::rename(part, file)?;
        Ok(file.to_path_buf())
    }
}
