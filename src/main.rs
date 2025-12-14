use std::net::SocketAddr;

use crate::{endpoints::registered_routes, server::Server};

mod endpoints;
mod proxy;
mod server;

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let router = registered_routes();

    println!("🚀 Server running at http://{addr}");

    let server = Server::new(addr);
    server.start(router).await;
}
