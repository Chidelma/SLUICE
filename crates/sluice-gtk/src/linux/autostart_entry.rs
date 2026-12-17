use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AutostartEntry {
    file: PathBuf,
    command: String,
}

impl AutostartEntry {
    const FOLDER: &'static str = "autostart";
    const FILE_NAME: &'static str = "sluice.desktop";
    const FALLBACK_COMMAND: &'static str = "sluice";

    #[must_use]
    pub fn for_user() -> Self {
        Self::new(&gtk::glib::user_config_dir(), &Self::current_command())
    }

    #[must_use]
    pub fn new(config_folder: &Path, command: &str) -> Self {
        Self {
            file: config_folder.join(Self::FOLDER).join(Self::FILE_NAME),
            command: command.to_owned(),
        }
    }

    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.file.is_file()
    }

    pub fn set_enabled(&self, enabled: bool) -> io::Result<()> {
        self.apply(enabled)
    }

    fn apply(&self, enabled: bool) -> io::Result<()> {
        if enabled {
            return self.write();
        }
        self.remove()
    }

    fn write(&self) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.file, self.desktop_text())
    }

    fn remove(&self) -> io::Result<()> {
        match fs::remove_file(&self.file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    fn desktop_text(&self) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=Sluice\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
            self.command
        )
    }

    fn current_command() -> String {
        std::env::current_exe().map_or_else(
            |_| Self::FALLBACK_COMMAND.to_owned(),
            |path| path.to_string_lossy().into_owned(),
        )
    }
}
