use std::net::SocketAddr;
use vis_ledger_backend::{infra, web};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ensure data dir exists
    tokio::fs::create_dir_all("data").await?;

    let registry = infra::sqlite::DbRegistry::default();
    let app = web::routes::create_app(registry);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
