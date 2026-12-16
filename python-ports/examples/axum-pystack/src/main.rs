#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Demo server binary that runs the axum-pystack example router on `127.0.0.1:3000`.

use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let address = "127.0.0.1:3000";
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("could not bind {address}: {error}");
            return ExitCode::FAILURE;
        }
    };

    println!("axum-pystack listening on http://{address}");
    match axum::serve(listener, axum_pystack::app()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("server error: {error}");
            ExitCode::FAILURE
        }
    }
}
