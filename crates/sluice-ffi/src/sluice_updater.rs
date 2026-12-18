use std::path::PathBuf;
use std::sync::Arc;

use sluice_update::{UpdateChecker, UpdateSource};

use crate::{BridgeError, UpdateOfferView};

#[derive(uniffi::Object)]
pub struct SluiceUpdater {
    checker: UpdateChecker,
    current: String,
    folder: PathBuf,
}

#[uniffi::export]
impl SluiceUpdater {
    #[uniffi::constructor]
    pub fn new(asset_suffix: String) -> Result<Arc<Self>, BridgeError> {
        Ok(Self::with(
            UpdateSource::github()?,
            Self::built_version(),
            &asset_suffix,
            Self::download_folder()?,
        ))
    }

    #[uniffi::constructor]
    pub fn for_tests(
        latest_url: String,
        running_version: String,
        asset_suffix: String,
        folder: String,
    ) -> Result<Arc<Self>, BridgeError> {
        let source = UpdateSource::new(&latest_url, &[Self::TEST_HOST], false)?;
        Ok(Self::with(
            source,
            &running_version,
            &asset_suffix,
            PathBuf::from(folder),
        ))
    }

    pub fn running_version(&self) -> String {
        self.current.clone()
    }

    pub fn check(&self) -> Result<Option<UpdateOfferView>, BridgeError> {
        Ok(self.checker.check()?.map(UpdateOfferView::of))
    }

    pub fn download(&self, offer: UpdateOfferView) -> Result<String, BridgeError> {
        let file = self.checker.download(&offer.offer(), &self.folder)?;
        Ok(file.display().to_string())
    }
}

impl SluiceUpdater {
    const TEST_HOST: &'static str = "127.0.0.1";
    const APP_FOLDER: &'static str = "Sluice";
    const UPDATES_FOLDER: &'static str = "updates";
    const NO_CACHE_FOLDER: &'static str = "this system has no folder for app caches";

    fn with(source: UpdateSource, current: &str, asset_suffix: &str, folder: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            checker: UpdateChecker::new(source, current, asset_suffix),
            current: current.to_owned(),
            folder,
        })
    }

    fn built_version() -> &'static str {
        option_env!("SLUICE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
    }

    fn download_folder() -> Result<PathBuf, BridgeError> {
        let base = dirs::cache_dir().ok_or_else(|| BridgeError::new(Self::NO_CACHE_FOLDER))?;
        Ok(base.join(Self::APP_FOLDER).join(Self::UPDATES_FOLDER))
    }
}
