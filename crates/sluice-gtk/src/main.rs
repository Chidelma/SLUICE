#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    sluice_gtk::SluiceApplication::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("The GTK version of Sluice runs only on Linux.");
    std::process::ExitCode::FAILURE
}
