use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, OnceLock};

use clap::Parser;
use tokio::net::TcpListener;
use tokio::runtime::Builder;

use sluice_service::{SecretFile, SecretStore};

use crate::{
    AddressRule, BucketBoard, CommandLine, ConfigFile, DriveCatalog, MirrorHost, PrefixedSecrets,
    S3App, ServerError, ServerOptions, ServerState, ServiceHost, StopSignal, StoreSecrets,
    VolumeSource, WebApp,
};

pub struct ServerProgram;

impl ServerProgram {
    pub fn run() -> ExitCode {
        let line = CommandLine::parse();
        Self::exit_code(Self::start(line))
    }

    pub fn serve(line: CommandLine, stop: StopSignal) -> Result<(), ServerError> {
        let config_path = line.config.clone().unwrap_or_else(ConfigFile::usual_path);
        let config = ConfigFile::load(&config_path)?;
        let options = ServerOptions::chosen(line, &config, config_path.clone());
        AddressRule::check(options.listen.ip())?;
        AddressRule::check(options.s3_listen.ip())?;
        let secrets = Self::secrets_for(&config_path);
        let buckets = BucketBoard::new(
            Some(config_path.clone()),
            config.connected_buckets.clone(),
            Arc::new(StoreSecrets::new(Arc::clone(&secrets))),
        );
        let state = ServerState::new(DriveCatalog::new(config), VolumeSource::system())
            .with_buckets(buckets);
        let slot = state.mirror_slot();
        std::thread::spawn(move || Self::open_mirrors(&config_path, secrets, &slot));
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        runtime.block_on(Self::serve_web(options, state, stop))
    }

    fn start(line: CommandLine) -> Result<(), ServerError> {
        match line.service {
            true => ServiceHost::start(),
            false => Self::serve(line, StopSignal::new()),
        }
    }

    async fn serve_web(
        options: ServerOptions,
        state: ServerState,
        stop: StopSignal,
    ) -> Result<(), ServerError> {
        let shared = Arc::new(state);
        let web = TcpListener::bind(options.listen).await?;
        let s3 = TcpListener::bind(options.s3_listen).await?;
        eprintln!("sluice-server: open http://{}", web.local_addr()?);
        eprintln!("sluice-server: S3 at http://{}", s3.local_addr()?);
        let web_app = WebApp::shared_router(&options, Arc::clone(&shared));
        let s3_app = S3App::router(options.s3_listen, &options.hosts, shared);
        let web_service = web_app.into_make_service_with_connect_info::<SocketAddr>();
        tokio::try_join!(
            axum::serve(web, web_service).with_graceful_shutdown(stop.clone().wait()),
            axum::serve(s3, s3_app).with_graceful_shutdown(stop.wait())
        )?;
        Ok(())
    }

    fn secrets_for(config_path: &Path) -> Arc<dyn SecretStore> {
        let folder = config_path.parent().unwrap_or(Path::new("."));
        Arc::new(SecretFile::in_folder(folder))
    }

    fn open_mirrors(
        config_path: &Path,
        secrets: Arc<dyn SecretStore>,
        slot: &OnceLock<Arc<MirrorHost>>,
    ) {
        let folder = MirrorHost::folder_for(config_path);
        let secrets = Arc::new(PrefixedSecrets::new(secrets, &folder));
        match MirrorHost::open(config_path, secrets) {
            Ok(host) => drop(slot.set(Arc::new(host))),
            Err(error) => eprintln!("sluice-server: mirrors are off: {error}"),
        }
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
