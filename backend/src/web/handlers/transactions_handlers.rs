use crate::{
    domain::error::ApiError,
    infra::sqlite::{DbRegistry, fetch_transactions_by_date_range, insert_transaction},
    parser::parser::{self, deserialize_url_date},
};
use axum::{
    Json,
    extract::{Multipart, Path, Query, State},
    response::IntoResponse,
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

// === Helper Structs ===
#[derive(Deserialize)]
pub struct TransactionParams {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub cursor: Option<String>,
}

#[derive(Serialize)]
pub struct TransactionsResponse<T> {
    pub data: Vec<T>,
    pub next_cursor: Option<String>,
}

// === Handler Functions ===

/// Fetch transactions from the database
pub async fn get_transactions(
    Path(db_name): Path<String>,
    State(registry): State<DbRegistry>,
    Query(params): Query<TransactionParams>,
) -> Result<impl IntoResponse, ApiError> {
    // Decode cursor
    let decoded_cursor =
        if let Some(cursor_str) = params.cursor {
            let decoded_bytes = URL_SAFE
                .decode(cursor_str)
                .map_err(|_| ApiError::InvalidInput("Malformed pagination token".to_string()))?;

            let id_str = String::from_utf8(decoded_bytes)
                .map_err(|_| ApiError::InvalidInput("Invalid UTF-8 in cursor".into()))?;

            Some(id_str.parse::<i64>().map_err(|_| {
                ApiError::InvalidInput("Cursor is not a valid transaction ID".into())
            })?)
        } else {
            None
        };

    // Get the Pool and fetch data
    let pool = registry.get_or_create(&db_name).await.map_err(|e| {
        tracing::error!("Database pool error: {}", e);
        ApiError::InternalError
    })?;

    let limit = 20;
    let transactions =
        fetch_transactions_by_date_range(&params.from, &params.to, decoded_cursor, limit, &pool)
            .await
            .map_err(|e| {
                tracing::error!("DB Fetch Error: {}", e);
                ApiError::InternalError
            })?;

    let next_cursor = if transactions.len() == limit as usize {
        transactions
            .last()
            .map(|t| URL_SAFE.encode(t.id.to_string()))
    } else {
        None
    };

    Ok(Json(TransactionsResponse {
        data: transactions,
        next_cursor,
    }))
}

pub async fn upload_csv(
    Path(db_name): Path<String>,
    State(registry): State<DbRegistry>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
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
