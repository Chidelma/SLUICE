use std::process::ExitCode;

use sluice_server::ServerProgram;

fn main() -> ExitCode {
    ServerProgram::run()
}
