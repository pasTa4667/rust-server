use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

pub struct Server {
    address: SocketAddr,
}

impl Server {
    pub fn new(address: SocketAddr) -> Self {
        Self { address }
    }
}

impl Server {
    pub async fn start(&self, router: Router) {
        let tcp = TcpListener::bind(&self.address).await.unwrap();

        axum::serve(tcp, router).await.unwrap();
    }
}
