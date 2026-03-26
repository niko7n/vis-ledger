use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};

#[derive(Debug)]
enum ApiError {
    NotFound,             // resource does not exist -> 404
    InvalidInput(String), // bad request -> 400
    InternalError,        // server problem -> 500
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Data not found".to_string()),
            ApiError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),
        };

        let body = Json(json!({
            "error":error_message
        }));

        (status, body).into_response()
    }
}

async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "message": "Server is running",
    }))
}

async fn example_route() -> Result<Json<Value>, ApiError> {
    Err(ApiError::InternalError)
}

fn create_app() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/example", get(example_route))
}

#[tokio::main]
async fn main() {
    let app = create_app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind tcp listener");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
