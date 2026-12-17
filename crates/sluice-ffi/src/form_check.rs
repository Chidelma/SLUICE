use crate::PairForm;

pub struct FormCheck;

impl FormCheck {
    pub const MISSING_NAME: &'static str = "Give this drive a name.";
    pub const MISSING_DRIVE: &'static str = "Choose an external drive or a network share.";
    pub const BAD_ENDPOINT: &'static str = "The endpoint must start with https:// or http://.";
    pub const MISSING_BUCKET: &'static str = "Enter the bucket name.";
    pub const MISSING_KEY: &'static str = "Enter the key ID and the secret key.";
    const WEB_SCHEMES: [&'static str; 2] = ["https://", "http://"];

    pub fn problem(form: &PairForm) -> Option<String> {
        [
            Self::when(Self::blank(&form.name), Self::MISSING_NAME),
            Self::when(Self::blank(&form.drive), Self::MISSING_DRIVE),
            Self::when(!Self::is_web_address(&form.endpoint), Self::BAD_ENDPOINT),
            Self::when(Self::blank(&form.bucket), Self::MISSING_BUCKET),
            Self::when(Self::missing_key(form), Self::MISSING_KEY),
        ]
        .into_iter()
        .flatten()
        .next()
        .map(str::to_string)
    }

    fn when(condition: bool, message: &'static str) -> Option<&'static str> {
        condition.then_some(message)
    }

    fn blank(text: &str) -> bool {
        text.trim().is_empty()
    }

    fn missing_key(form: &PairForm) -> bool {
        Self::blank(&form.key_id) || form.secret.is_empty()
    }

    fn is_web_address(text: &str) -> bool {
        let address = text.trim().to_lowercase();
        Self::WEB_SCHEMES
            .iter()
            .any(|scheme| address.len() > scheme.len() && address.starts_with(scheme))
    }
}
