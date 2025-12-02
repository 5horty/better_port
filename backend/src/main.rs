use axum::{Router, routing::get};
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use axum_server::Server;

#[tokio::main]
async fn main() {
    let serve_front = ServeDir::new("../frontend/dist");
    let app = Router::new().fallback_service(serve_front);
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    Server::bind(addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn test() -> String {
    "hello world".into()
}
