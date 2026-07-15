#[derive(Debug)]
pub enum ApiError {
    NotFound,
    InvalidInput(String),
    Conflict(String),
    InternalError,
}
