#![warn(missing_docs)]
//! Run the example app: `cargo run -p axum-gemstack`.

use std::net::SocketAddr;

use axum_gemstack::app;

#[tokio::main]
async fn main() {
    let addr: SocketAddr = std::env::var("GEMSTACK_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()
        .expect("GEMSTACK_ADDR must be a socket address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind listener");
    println!("axum-gemstack listening on http://{addr}");
    axum::serve(listener, app()).await.expect("serve app");
}
