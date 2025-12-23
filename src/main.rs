use axum::{routing::get, Router};
use tokio::net::TcpListener;

async fn root() -> &'static str {
    "Rust on Render 🚀"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    // Render provides PORT
    let port = std::env::var("PORT").unwrap_or("10000".into());
    let addr = format!("0.0.0.0:{port}");

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}
