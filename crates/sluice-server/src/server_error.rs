use std::io;
use std::net::IpAddr;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("refusing to listen on {0}: use a loopback, private network or VPN address")]
    PublicAddress(IpAddr),
    #[error("{0}")]
    Io(#[from] io::Error),
}
