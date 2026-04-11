use crate::{
    domain::error::ApiError,
    infra::sqlite::{DbRegistry, insert_transaction},
    parser::parser,
};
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

pub async fn upload_csv(
    Path(db_name): Path<String>,
    State(registry): State<DbRegistry>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    tracing::debug!("Starting CSV upload processing");

    // get the requested db pool
    let pool = registry.get_or_create(&db_name).await.map_err(|e| {
        tracing::error!("Database pool error: {}", e);
        ApiError::InternalError
    })?;

    // get the csv file from the POST request
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        tracing::error!("Multipart extraction failed: {}", e);
        ApiError::InternalError
    })? {
        if field.name() == Some("file") {
            let data = field.bytes().await.map_err(|e| {
                tracing::error!("Failed to read bytes from field: {}", e);
                ApiError::InternalError
            })?;

            // Call parser/parser.rs
            let parse_result = parser::parse_csv_to_domain(&data);

            if parse_result.transactions.is_empty() && !parse_result.errors.is_empty() {
                return Err(ApiError::InvalidInput(format!(
                    "All rows failed: {:?}",
                    parse_result.errors
                )));
            }

            // Insert transactions into the specific DB
            let mut inserted_count = 0;
            for txn in &parse_result.transactions {
                if insert_transaction(txn, &pool).await.is_ok() {
                    inserted_count += 1;
                }
            }

            // Success response
            return Ok(Json(serde_json::json!({
                "status": "success",
                "database": db_name,
                "inserted":inserted_count,
                "failed": parse_result.errors.len(),
                "errors": parse_result.errors
            })));
        }
    }

    tracing::warn!("Request received without 'file' field");
    Err(ApiError::InvalidInput(
        "No file field found in request".to_string(),
    ))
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
