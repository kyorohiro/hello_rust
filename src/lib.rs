use axum::{Router, extract::Request, http::StatusCode, response::IntoResponse, routing::get};


async fn list_handler(req: Request) -> impl IntoResponse {
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();

    (StatusCode::OK, format!("path={}, query={}", path, query))
}

pub fn app() -> Router {
    Router::new().route("/api/list", get(list_handler))
    //
    .route("/", get(|| async { "Hello, World!" }))
}