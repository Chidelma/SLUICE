#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("Sluice could not reach GitHub to look for updates: {0}")]
    Network(String),
    #[error("Sluice refused to contact {0}, which is not a GitHub release address")]
    HostNotAllowed(String),
    #[error("the newest release has no file for this system")]
    NoFileForThisSystem,
    #[error("the newest release has no SHA256SUMS.txt, so Sluice cannot check the download")]
    NoChecksums,
    #[error("SHA256SUMS.txt does not list {0}")]
    NotListed(String),
    #[error("the download of {0} does not match SHA256SUMS.txt, so Sluice deleted it")]
    ChecksumMismatch(String),
    #[error("the download is larger than Sluice allows")]
    TooLarge,
    #[error("Sluice could not save the update: {0}")]
    Disk(#[from] std::io::Error),
}
