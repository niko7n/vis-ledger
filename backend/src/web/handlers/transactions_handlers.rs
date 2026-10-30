use crate::domain::transaction::TxnCategory;
use crate::web::routes::AppState;
use crate::{
    domain::{error::ApiError, transaction},
    infra::sqlite::{
        fetch_tags, fetch_transaction_by_id, fetch_transactions_by_date_range,
        fetch_untagged_transactions, insert_transaction, update_transaction_tags,
    },
    parser::parser::{self, deserialize_url_date},
};

use axum::{
    Json,
    extract::{Multipart, Path, Query, State},
    response::IntoResponse,
};
use std::cmp::Ordering;
use std::collections::HashSet;

use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

const DEFAULT_PAGE_SIZE: i64 = 30;
const MAX_PAGE_SIZE: i64 = 1000;

// === Data Structures ===

#[derive(Deserialize)]
pub struct TransactionParams {
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_url_date")]
    pub to: Option<NaiveDate>,
    pub cursor: Option<String>,
    pub limit: Option<i64>,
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

#[derive(Deserialize, Serialize)]
pub struct TagDistance {
    pub tag: String,
    pub distance: f32,
}

#[derive(Deserialize, Serialize)]
pub struct CategoryDistance {
    pub category: TxnCategory,
    pub distance: f32,
}

#[derive(Deserialize, Serialize)]
pub struct SimilarTransactionsResponse {
    pub category: Option<CategoryDistance>,
    pub tags: Vec<TagDistance>,
}

#[derive(Deserialize, Serialize)]
pub struct UpdateCategoryRequest {
    pub category: Option<transaction::TxnCategory>,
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

    let limit = params
        .limit
        .filter(|&l| l > 0)
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .min(MAX_PAGE_SIZE);

    let transactions =
        fetch_transactions_by_date_range(&params.from, &params.to, cursor_id, limit, &pool)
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

/// Retrieves all embedded trasactions that do not have a tag
pub async fn get_untagged_transactions(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let transactions = fetch_untagged_transactions(&pool).await.map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::InternalError
    })?;

    Ok(Json(TransactionsResponse {
        data: transactions,
        next_cursor: None,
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

pub async fn update_transaction_category_handler(
    Path((db_name, tx_id)): Path<(String, i64)>,
    State(state): State<AppState>,
    Json(payload): Json<UpdateCategoryRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let tx = fetch_transaction_by_id(tx_id, &pool).await.map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::NotFound
    })?;

    if let Some(category) = &payload.category {
        let is_valid_match = match tx.transaction_type {
            transaction::TxnType::Credit => category.is_income(),
            transaction::TxnType::Debit => category.is_expense(),
        };
        if !is_valid_match {
            return Err(ApiError::Conflict(
                "Category type (income/expense) does not match the transaction type".into(),
            ));
        }
    }

    crate::infra::sqlite::update_transaction_category(tx_id, payload.category, &pool)
        .await
        .map_err(|e| {
            tracing::error!("DB Update Error: {}", e);
            ApiError::InternalError
        })?;

    Ok(Json(serde_json::json!({
        "status": "success",
    })))
}

/// Returns all used tags with their usage count for autocomplete
pub async fn get_tags(
    Path(db_name): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    let tags = fetch_tags(&pool).await.map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::InternalError
    })?;

    Ok(Json(tags))
}

pub async fn find_similar_category_and_tags_handler(
    Path((db_name, tx_id)): Path<(String, i64)>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let pool = state
        .db_registry
        .get_or_create(&db_name)
        .await
        .map_err(log_db_err)?;

    // Check if transaction is embedded
    let tx = fetch_transaction_by_id(tx_id, &pool).await.map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::InternalError
    })?;

    if tx.embedding_status.as_deref() != Some("COMPLETED") {
        return Err(ApiError::Conflict(
            "Transaction is still pending embeding".to_string(),
        ));
    }

    // Only transactions with a category or tag can contribute suggestions
    let candidate_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM transactions WHERE category IS NOT NULL AND id != ?1
         UNION
         SELECT transaction_id FROM transaction_tags WHERE transaction_id != ?1",
    )
    .bind(tx_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("DB Fetch Error: {}", e);
        ApiError::InternalError
    })?;

    if candidate_ids.is_empty() {
        return Ok(Json(SimilarTransactionsResponse {
            category: None,
            tags: Vec::new(),
        }));
    }

    // Get the vector we search similar vectors for by id
    let query_vector_opt = state
        .lance_registry
        .get_vector_by_id(&db_name, tx_id)
        .await
        .map_err(|e| {
            tracing::error!("LanceDB Fetch Error: {}", e);
            ApiError::InternalError
        })?;

    let Some(query_vector) = query_vector_opt else {
        tracing::debug!("LanceDB Vector not found for ID: {tx_id}");
        return Err(ApiError::NotFound);
    };

    // Search
    let mut similar_vectors = state
        .lance_registry
        .search(&db_name, query_vector, &candidate_ids, 20)
        .await
        .map_err(|e| {
            tracing::error!("LanceDB Search Error: {}", e);
            ApiError::InternalError
        })?;

    // Sort similar vectors from closest to furthest
    similar_vectors.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));

    let mut closest_category: Option<CategoryDistance> = None;
    let mut seen_tags = HashSet::new();
    let mut result_tags = Vec::new();

    for (sim_tx_id, distance) in similar_vectors {
        let sim_tx = fetch_transaction_by_id(sim_tx_id, &pool)
            .await
            .map_err(|e| {
                tracing::error!("DB Fetch Error: {}", e);
                ApiError::InternalError
            })?;

        // get the closest category (since its sorted the first one)
        if let Some(cat) = sim_tx.category
            && closest_category.is_none()
            && sim_tx_id != tx_id
        {
            closest_category = Some(CategoryDistance {
                category: cat,
                distance,
            });
        }

        // keep only the closest distance for each tag
        if let Some(tags_json) = sim_tx.tags {
            for tag in tags_json.0 {
                if seen_tags.insert(tag.clone()) {
                    result_tags.push(TagDistance { tag, distance });
                }
            }
        }
    }

    Ok(Json(SimilarTransactionsResponse {
        category: closest_category,
        tags: result_tags,
    }))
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
