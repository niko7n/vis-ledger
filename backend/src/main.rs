use std::net::SocketAddr;
use vis_ledger_backend::web;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = web::routes::create_app();

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
