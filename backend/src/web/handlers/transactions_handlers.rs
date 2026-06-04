use crate::web::routes::AppState;
use crate::{
    domain::error::ApiError,
    infra::sqlite::{
        fetch_transactions_by_date_range, insert_transaction, update_transaction_tags,
    },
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

const DEFAULT_PAGE_SIZE: i64 = 15;

// === Data Structures ===

#[derive(Deserialize)]
pub struct TransactionParams {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub cursor: Option<String>,
}

impl TransactionParams {
    fn decode_cursor(&self) -> Result<Option<i64>, ApiError> {
        let Some(ref cursor_str) = self.cursor else {
            return Ok(None);
        };

        if cursor_str.is_empty() {
            return Ok(None);
        };

        let decoded_bytes = URL_SAFE
            .decode(cursor_str)
            .map_err(|_| ApiError::InvalidInput("Malformed pagination token".to_string()))?;

        let id_str = String::from_utf8(decoded_bytes)
            .map_err(|_| ApiError::InvalidInput("Invalid UTF-8 in cursor".into()))?;

        id_str
            .parse::<i64>()
            .map(Some)
            .map_err(|_| ApiError::InvalidInput("Cursor is not a valid transaction ID".into()))
    }
}

#[derive(Serialize)]
pub struct TransactionsResponse<T> {
    pub data: Vec<T>,
    pub next_cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateTagsRequest {
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
pub struct TagFilterParams {
    pub tags: String, // Comma-separated list of tags in the URL query
    pub cursor: Option<String>,
}

// === Handlers  ===

/// Retrieves a paginated list of transactions.
pub async fn get_transactions(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
    Query(params): Query<TransactionParams>,
) -> Result<impl IntoResponse, ApiError> {
    let cursor_id = params.decode_cursor()?;
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let transactions = fetch_transactions_by_date_range(
        &params.from,
        &params.to,
        cursor_id,
        DEFAULT_PAGE_SIZE,
        &pool,
    )
    .await
    .map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::InternalError
    })?;

    // Generate next cursor if the limit is hit
    let next_cursor = (transactions.len() == DEFAULT_PAGE_SIZE as usize)
        .then(|| transactions.last())
        .flatten()
        .map(|t| URL_SAFE.encode(t.id.to_string()));

    Ok(Json(TransactionsResponse {
        data: transactions,
        next_cursor,
    }))
}

/// Processes a CSV uplaod and persists transactions to the database.
pub async fn upload_csv(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    // get the csv file from the POST request
    while let Some(field) = multipart.next_field().await.map_err(log_mulitpart_err)? {
        if field.name() == Some("file") {
            let data = field.bytes().await.map_err(log_mulitpart_err)?;
            let parse_result = parser::parse_csv_to_domain(&data);

            // Case if entire file was unparseable
            if parse_result.transactions.is_empty() && !parse_result.errors.is_empty() {
                return Err(ApiError::InvalidInput(format!(
                    "All rows failed: {:?}",
                    parse_result.errors
                )));
            }

            // Insert transactions into the database
            let mut inserted_count = 0;
            for txn in &parse_result.transactions {
                if insert_transaction(txn, &pool).await.is_ok() {
                    inserted_count += 1;
                }
            }

            // Start transaction embedding worker
            if inserted_count > 0 {
                // Clone the dependencies to move into the background task
                let worker_pool = pool.clone();
                let worker_lance = state.lance_registry.clone();
                let worker_db_name = db_name.clone();

                // Spawn the task in the background (does not block the HTTP response)
                tokio::spawn(async move {
                    crate::infra::worker::run_embedding_worker(
                        worker_pool,
                        worker_lance,
                        worker_db_name,
                    )
                    .await;
                });
            }

            return Ok(Json(serde_json::json!({
                "status": "success",
                "database": db_name,
                "inserted":inserted_count,
                "failed": parse_result.errors.len(),
                "errors": parse_result.errors
            })));
        }
    }

    Err(ApiError::InvalidInput(
        "No file field found in request".into(),
    ))
}

/// Updates tags for a specific transaction
pub async fn update_transaction_tags_handler(
    Path((db_name, tx_id)): Path<(String, i64)>,
    State(state): State<AppState>,
    Json(payload): Json<UpdateTagsRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    update_transaction_tags(tx_id, payload.tags, &pool)
        .await
        .map_err(|e| {
            tracing::error!("DB Update Error: {}", e);
            ApiError::InternalError
        })?;

    Ok(Json(serde_json::json!({
        "status": "success",
    })))
}

// === Helpers ===

fn log_db_err(e: impl std::fmt::Display) -> ApiError {
    tracing::error!("Database pool error: {e}");
    ApiError::InternalError
}

fn log_mulitpart_err(e: impl std::fmt::Display) -> ApiError {
    tracing::error!("Multipart error: {e}");
    ApiError::InternalError
}
