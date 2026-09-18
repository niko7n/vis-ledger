use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use vis_ledger_backend::{
    infra,
    web::{self, routes::AppState},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Tracing/Logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                "vis_ledger_backend=debug,tower_http=debug,axum::rejection=trace".into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Ensure data dir exists
    tokio::fs::create_dir_all("data").await?;

    let db_registry = infra::sqlite::DbRegistry::default();
    let lance_registry = infra::lancedb::LanceRegistry::default();

    let state = AppState {
        db_registry,
        lance_registry,
    };

    let app = web::routes::create_app(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("listening on {}", addr);
    axum::serve(listener, app).await?;


    Ok(())
}
