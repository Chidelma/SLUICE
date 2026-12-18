use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use reqwest::redirect::{Action, Attempt, Policy};

use crate::{HashingWriter, LatestRelease, UpdateError};

pub struct UpdateSource {
    client: Client,
    latest_url: String,
    allowed_hosts: Arc<Vec<String>>,
}

impl UpdateSource {
    const LATEST_URL: &'static str = "https://api.github.com/repos/Chidelma/SLUICE/releases/latest";
    const GITHUB_HOSTS: [&'static str; 4] = [
        "api.github.com",
        "github.com",
        "objects.githubusercontent.com",
        "release-assets.githubusercontent.com",
    ];
    const USER_AGENT: &'static str = "Sluice-updater";
    const ACCEPT: &'static str = "application/vnd.github+json";
    const CONNECT_WAIT: Duration = Duration::from_secs(15);
    const WHOLE_WAIT: Duration = Duration::from_secs(30 * 60);
    const MAX_REDIRECTS: usize = 5;
    const MAX_BYTES: u64 = 1024 * 1024 * 1024;
    const UNEXPECTED: &'static str = "GitHub gave an unexpected answer:";

    pub fn github() -> Result<Self, UpdateError> {
        Self::new(Self::LATEST_URL, &Self::GITHUB_HOSTS, true)
    }

    pub fn new(latest_url: &str, hosts: &[&str], https_only: bool) -> Result<Self, UpdateError> {
        let allowed_hosts = Arc::new(hosts.iter().map(|host| (*host).to_owned()).collect());
        let client = Self::client(Arc::clone(&allowed_hosts), https_only)?;
        Ok(Self {
            client,
            latest_url: latest_url.to_owned(),
            allowed_hosts,
        })
    }

    pub fn latest(&self) -> Result<Option<LatestRelease>, UpdateError> {
        let response = self.send(&self.latest_url)?;
        Self::release_from(response)
    }

    pub fn text(&self, url: &str) -> Result<String, UpdateError> {
        let response = Self::successful(self.send(url)?)?;
        response.text().map_err(Self::network)
    }

    pub fn save(&self, url: &str, file: &Path) -> Result<String, UpdateError> {
        let response = Self::successful(self.send(url)?)?;
        let mut writer = HashingWriter::new(File::create(file)?);
        let copied = io::copy(&mut response.take(Self::MAX_BYTES + 1), &mut writer)?;
        Self::within_limit(copied)?;
        Ok(writer.finish())
    }

    fn client(hosts: Arc<Vec<String>>, https_only: bool) -> Result<Client, UpdateError> {
        Client::builder()
            .user_agent(Self::USER_AGENT)
            .https_only(https_only)
            .connect_timeout(Self::CONNECT_WAIT)
            .timeout(Self::WHOLE_WAIT)
            .redirect(Policy::custom(move |attempt| Self::follow(&hosts, attempt)))
            .build()
            .map_err(Self::network)
    }

    fn follow(hosts: &[String], attempt: Attempt) -> Action {
        let allowed = Self::host_allowed(hosts, attempt.url().host_str());
        if attempt.previous().len() > Self::MAX_REDIRECTS || !allowed {
            return attempt.stop();
        }
        attempt.follow()
    }

    fn host_allowed(hosts: &[String], host: Option<&str>) -> bool {
        host.is_some_and(|host| hosts.iter().any(|allowed| allowed == host))
    }

    fn send(&self, url: &str) -> Result<Response, UpdateError> {
        self.check_host(url)?;
        self.client
            .get(url)
            .header(reqwest::header::ACCEPT, Self::ACCEPT)
            .send()
            .map_err(Self::network)
    }

    fn check_host(&self, url: &str) -> Result<(), UpdateError> {
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_owned));
        Self::host_allowed(&self.allowed_hosts, host.as_deref())
            .then_some(())
            .ok_or_else(|| UpdateError::HostNotAllowed(url.to_owned()))
    }

    fn release_from(response: Response) -> Result<Option<LatestRelease>, UpdateError> {
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Self::successful(response)?
            .json()
            .map(Some)
            .map_err(Self::network)
    }

    fn successful(response: Response) -> Result<Response, UpdateError> {
        let status = response.status();
        status
            .is_success()
            .then_some(response)
            .ok_or_else(|| UpdateError::Network(format!("{} {status}", Self::UNEXPECTED)))
    }

    fn within_limit(copied: u64) -> Result<(), UpdateError> {
        (copied <= Self::MAX_BYTES)
            .then_some(())
            .ok_or(UpdateError::TooLarge)
    }

    #[allow(clippy::needless_pass_by_value)]
    fn network(error: reqwest::Error) -> UpdateError {
        UpdateError::Network(error.without_url().to_string())
    }
}
