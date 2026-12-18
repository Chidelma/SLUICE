use sluice_ffi::{SluiceUpdater, UpdateOfferView};

const CLOSED_PORT_URL: &str = "http://127.0.0.1:9/latest";

fn updater(folder: &tempfile::TempDir) -> std::sync::Arc<SluiceUpdater> {
    SluiceUpdater::for_tests(
        CLOSED_PORT_URL.to_owned(),
        "26.50.01".to_owned(),
        "win-x64.zip".to_owned(),
        folder.path().display().to_string(),
    )
    .unwrap()
}

#[test]
fn the_updater_reports_the_version_it_runs() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(updater(&folder).running_version(), "26.50.01");
}

#[test]
fn a_check_that_cannot_reach_the_server_explains_why() {
    let folder = tempfile::tempdir().unwrap();
    let message = updater(&folder).check().unwrap_err().to_string();
    assert!(
        message.starts_with("Sluice could not reach GitHub"),
        "{message}"
    );
}

#[test]
fn a_download_from_another_host_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let offer = UpdateOfferView {
        version: "v26.51.04".to_owned(),
        page_url: String::new(),
        asset_name: "Sluice-v26.51.04-win-x64.zip".to_owned(),
        asset_url: "https://example.com/file.zip".to_owned(),
        sums_url: "https://example.com/SHA256SUMS.txt".to_owned(),
    };
    let message = updater(&folder).download(offer).unwrap_err().to_string();
    assert!(
        message.contains("not a GitHub release address"),
        "{message}"
    );
}

#[test]
fn the_real_updater_starts_without_a_network_call() {
    assert!(
        !SluiceUpdater::new("macos-universal.pkg".to_owned())
            .unwrap()
            .running_version()
            .is_empty()
    );
}
