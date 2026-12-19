use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "sluice-server",
    version,
    about = "Shows the drives of this machine in a web browser"
)]
pub struct ServerOptions {
    #[arg(long, default_value = "127.0.0.1:8080")]
    pub listen: SocketAddr,
    #[arg(long = "s3-listen", default_value = "127.0.0.1:9000")]
    pub s3_listen: SocketAddr,
    #[arg(long)]
    pub web: PathBuf,
    #[arg(long = "host")]
    pub hosts: Vec<String>,
    #[arg(long)]
    pub config: Option<PathBuf>,
}
