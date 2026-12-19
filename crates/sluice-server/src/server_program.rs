use std::process::ExitCode;

use clap::Parser;
use tokio::net::TcpListener;
use tokio::runtime::Builder;

use crate::{AddressRule, ServerError, ServerOptions, WebApp};

pub struct ServerProgram;

impl ServerProgram {
    pub fn run() -> ExitCode {
        let options = ServerOptions::parse();
        Self::exit_code(Self::serve(options))
    }

    fn serve(options: ServerOptions) -> Result<(), ServerError> {
        AddressRule::check(options.listen.ip())?;
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        runtime.block_on(Self::serve_web(options))
    }

    async fn serve_web(options: ServerOptions) -> Result<(), ServerError> {
        let listener = TcpListener::bind(options.listen).await?;
        eprintln!("sluice-server: open http://{}", listener.local_addr()?);
        axum::serve(listener, WebApp::router(&options)).await?;
        Ok(())
    }

    fn exit_code(result: Result<(), ServerError>) -> ExitCode {
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => Self::failure(&error),
        }
    }

    fn failure(error: &ServerError) -> ExitCode {
        eprintln!("sluice-server: {error}");
        ExitCode::FAILURE
    }
}
