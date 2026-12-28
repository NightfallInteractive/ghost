#[cfg(any(windows, target_os = "linux"))]
mod cli;

use std::process::ExitCode;

#[cfg(any(windows, target_os = "linux"))]
#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if let Err(error) = cli::run().await {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() -> ExitCode {
    eprintln!("The Ghost CLI requires Windows or Linux protected storage.");
    ExitCode::FAILURE
}
