use crate::{domain::error::ApiError, infra::sqlite::DbRegistry, parser::parser};
use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use serde_json::json;
use tokio_util::io::ReaderStream;

pub async fn health_check() -> impl IntoResponse {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}

pub async fn upload_csv(mut multipart: Multipart) -> Result<impl IntoResponse, ApiError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::InternalError)?
    {
        if field.name() == Some("file") {
            let data = field.bytes().await.map_err(|_| ApiError::InternalError)?;

            // Call parser/parser.rs
            let txns = parser::parse_csv_to_domain(&data)
                .map_err(|_| ApiError::InvalidInput("Failed to parse CSV format".to_string()))?;

            // Success response
            return Ok(Json(serde_json::json!({
                "status": "success",
                "processed_items": txns.len()
            })));
        }
    }

    Err(ApiError::InvalidInput("No file field found in request".to_string()))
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
    headers.insert(
        header::CONTENT_TYPE,
        "application/x-sqlite3".parse().unwrap(),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.db\"", db_name)
            .parse()
            .unwrap(),
    );

    (headers, body).into_response()
}
