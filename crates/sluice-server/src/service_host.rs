#[cfg(windows)]
use std::ffi::OsString;
#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(windows)]
use std::io::Write;
#[cfg(windows)]
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use clap::Parser;
#[cfg(windows)]
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
#[cfg(windows)]
use windows_service::service_control_handler::{
    self, ServiceControlHandlerResult, ServiceStatusHandle,
};
#[cfg(windows)]
use windows_service::service_dispatcher;

use crate::ServerError;
#[cfg(windows)]
use crate::{CommandLine, ConfigFile, ServerProgram, StopSignal};

pub struct ServiceHost;

#[cfg(windows)]
windows_service::define_windows_service!(ffi_service_main, service_main);

#[cfg(windows)]
fn service_main(_arguments: Vec<OsString>) {
    ServiceHost::run();
}

#[cfg(windows)]
impl ServiceHost {
    const NAME: &'static str = "Sluice";
    const LOG_NAME: &'static str = "server.log";
    const WAIT_HINT: Duration = Duration::from_secs(10);
    const FAILED: u32 = 1;

    pub fn start() -> Result<(), ServerError> {
        service_dispatcher::start(Self::NAME, ffi_service_main)
            .map_err(|error| ServerError::Service(error.to_string()))
    }

    fn run() {
        let stop = StopSignal::new();
        let handler_stop = stop.clone();
        let handle = service_control_handler::register(Self::NAME, move |control| {
            Self::on_control(&handler_stop, control)
        });
        Self::serve_or_log(handle, stop);
    }

    fn serve_or_log(handle: Result<ServiceStatusHandle, windows_service::Error>, stop: StopSignal) {
        match handle {
            Ok(handle) => Self::serve(handle, stop),
            Err(error) => Self::log(&Self::log_path(), &error.to_string()),
        }
    }

    fn serve(handle: ServiceStatusHandle, stop: StopSignal) {
        let running = ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN;
        Self::report(
            handle,
            ServiceState::Running,
            running,
            ServiceExitCode::Win32(0),
        );
        let result = ServerProgram::serve(CommandLine::parse(), stop);
        let exit_code = Self::exit_code(&result);
        Self::report(
            handle,
            ServiceState::Stopped,
            ServiceControlAccept::empty(),
            exit_code,
        );
    }

    fn on_control(stop: &StopSignal, control: ServiceControl) -> ServiceControlHandlerResult {
        match control {
            ServiceControl::Stop | ServiceControl::Shutdown => Self::stopped(stop),
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    }

    fn stopped(stop: &StopSignal) -> ServiceControlHandlerResult {
        stop.stop();
        ServiceControlHandlerResult::NoError
    }

    fn report(
        handle: ServiceStatusHandle,
        state: ServiceState,
        controls: ServiceControlAccept,
        exit_code: ServiceExitCode,
    ) {
        let status = ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: controls,
            exit_code,
            checkpoint: 0,
            wait_hint: Self::WAIT_HINT,
            process_id: None,
        };
        Self::log_failure(handle.set_service_status(status));
    }

    fn log_failure(result: Result<(), windows_service::Error>) {
        match result {
            Ok(()) => (),
            Err(error) => Self::log(&Self::log_path(), &error.to_string()),
        }
    }

    fn exit_code(result: &Result<(), ServerError>) -> ServiceExitCode {
        match result {
            Ok(()) => ServiceExitCode::Win32(0),
            Err(error) => Self::failed(error),
        }
    }

    fn failed(error: &ServerError) -> ServiceExitCode {
        Self::log(&Self::log_path(), &error.to_string());
        ServiceExitCode::ServiceSpecific(Self::FAILED)
    }

    fn log_path() -> PathBuf {
        let config = CommandLine::parse()
            .config
            .unwrap_or_else(ConfigFile::usual_path);
        config
            .parent()
            .unwrap_or(Path::new("."))
            .join(Self::LOG_NAME)
    }

    fn log(path: &Path, message: &str) {
        let file = OpenOptions::new().create(true).append(true).open(path);
        let _written = file.map(|mut file| writeln!(file, "sluice-server: {message}"));
    }
}

#[cfg(not(windows))]
impl ServiceHost {
    pub fn start() -> Result<(), ServerError> {
        Err(ServerError::ServiceOnlyOnWindows)
    }
}
