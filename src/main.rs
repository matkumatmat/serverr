mod sse_auth;

use tracing_subscriber;
use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use serde_json::{Value, json};


#[warn(dead_code)]
#[derive(Debug)]
enum ApiError {
    NotFound,
    // InvalidInput(String),
    InternalError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "data not found".to_string()),
            // ApiError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error".to_string(),
            ),
        };
        let body = Json(json!({ "error": error_message }));
        (status, body).into_response() // ✅ no semicolon
    }
}

async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "Ok",
        "message": "Server is running"
    }))
}

async fn list_users() -> Result<Json<Value>, ApiError> {
    Err(ApiError::InternalError)
}

async fn get_user(Path(id): Path<u32>) -> Result<Json<Value>, ApiError> {
    if id > 100 {
        return Err(ApiError::NotFound); // ✅ explicit return
    }
    Ok(Json(json!({
        "id": id,
        "name": "user"
    })))
}

fn create_app() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/users", get(list_users))
        .route("/users/{id}", get(get_user))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let _auth_db = sse_auth::config::pg::connect().await.unwrap();
    let _redis_cn = sse_auth::config::redis::connect().await.unwrap();
    let app = create_app();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("tcp error listener");

    println!("server running on http://localhost:8080");
    axum::serve(listener, app)
        .await
        .expect("failed to start server");
}
