use std::sync::mpsc;
use std::time::Duration;

use clap::Parser;
use sluice_server::{CommandLine, ServerProgram, StopSignal};
use tempfile::TempDir;

#[tokio::test]
async fn waiting_ends_after_a_stop() {
    let stop = StopSignal::new();
    let waiting = tokio::spawn(stop.clone().wait());
    stop.stop();
    assert!(
        tokio::time::timeout(Duration::from_secs(5), waiting)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn a_stop_before_waiting_is_kept() {
    let stop = StopSignal::new();
    stop.stop();
    assert!(
        tokio::time::timeout(Duration::from_secs(5), stop.wait())
            .await
            .is_ok()
    );
}

#[test]
fn the_service_option_is_read() {
    let line = CommandLine::parse_from(["sluice-server", "--web", "page", "--service"]);
    assert!(line.service);
}

#[test]
fn without_the_service_option_the_server_runs_in_the_foreground() {
    let line = CommandLine::parse_from(["sluice-server", "--web", "page"]);
    assert!(!line.service);
}

#[test]
fn a_running_server_stops_when_asked() {
    let folder = TempDir::new().unwrap();
    let config = folder.path().join("server.json");
    let line = CommandLine::parse_from([
        "sluice-server",
        "--web",
        folder.path().to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--listen",
        "127.0.0.1:0",
        "--s3-listen",
        "127.0.0.1:0",
    ]);
    let stop = StopSignal::new();
    let server_stop = stop.clone();
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || done.send(ServerProgram::serve(line, server_stop).is_ok()));
    std::thread::sleep(Duration::from_millis(500));
    stop.stop();
    assert_eq!(finished.recv_timeout(Duration::from_secs(10)), Ok(true));
}

#[cfg(not(windows))]
#[test]
fn service_mode_is_refused_off_windows() {
    assert!(matches!(
        sluice_server::ServiceHost::start(),
        Err(sluice_server::ServerError::ServiceOnlyOnWindows)
    ));
}
