use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::record_text::RecordText;
use crate::{RecordError, SyncRecord};

pub struct RecordFile {
    path: PathBuf,
}

impl RecordFile {
    const TEMPORARY_SUFFIX: &'static str = ".tmp";

    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<SyncRecord, RecordError> {
        let text = self.read_text()?;
        let record = text.as_deref().map(RecordText::parse).transpose()?;
        Ok(record.unwrap_or_default())
    }

    pub fn save(&self, record: &SyncRecord) -> Result<(), RecordError> {
        let text = RecordText::render(record)?;
        let temporary = self.temporary_path();
        self.create_folder()?;
        Self::write_and_flush(&temporary, &text)?;
        fs::rename(&temporary, &self.path).map_err(|error| RecordError::io(&self.path, error))
    }

    fn read_text(&self) -> Result<Option<String>, RecordError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(RecordError::io(&self.path, error)),
        }
    }

    fn create_folder(&self) -> Result<(), RecordError> {
        let folder = self.path.parent().unwrap_or(Path::new(""));
        fs::create_dir_all(folder).map_err(|error| RecordError::io(folder, error))
    }

    fn temporary_path(&self) -> PathBuf {
        let mut name = self.path.as_os_str().to_owned();
        name.push(Self::TEMPORARY_SUFFIX);
        PathBuf::from(name)
    }

    fn write_and_flush(path: &Path, text: &str) -> Result<(), RecordError> {
        let mut file = File::create(path).map_err(|error| RecordError::io(path, error))?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| RecordError::io(path, error))
    }
}
