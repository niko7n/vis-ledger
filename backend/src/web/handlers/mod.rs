use crate::infra::sqlite::DbRegistry;
use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde_json::json;
use tokio_util::io::ReaderStream;

pub async fn health_check() -> impl IntoResponse {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}

pub async fn download_db(
    Path(db_name): Path<String>,
    // Adding this helps the compiler infer the state type, even if unused
    State(_): State<DbRegistry>, 
) -> impl IntoResponse {
    let path = format!("data/{}.db", db_name);

    let file = match tokio::fs::File::open(&path).await {
        Ok(file) => file,
        Err(_) => return (StatusCode::NOT_FOUND, "Database file not found").into_response(),
    };

    // Convert file to stream of Bytes
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/x-sqlite3".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.db\"", db_name).parse().unwrap(),
    );

    (headers, body).into_response()
}
