use std::io;
use std::net::IpAddr;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("refusing to listen on {0}: use a loopback, private network or VPN address")]
    PublicAddress(IpAddr),
    #[error("cannot read the settings file {path}: {source}")]
    ConfigRead { path: PathBuf, source: io::Error },
    #[error("the settings file {path} is not valid: {message}")]
    ConfigFormat { path: PathBuf, message: String },
    #[error(
        "\"{0}\" cannot be a bucket name: use 3 to 63 lower-case letters, digits, dots or hyphens, starting and ending with a letter or digit"
    )]
    BucketName(String),
    #[error("--service works only on Windows; use systemd or launchd here")]
    ServiceOnlyOnWindows,
    #[error("the Windows service manager refused: {0}")]
    Service(String),
    #[error("{0}")]
    Io(#[from] io::Error),
}
