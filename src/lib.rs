use std::{collections::HashMap, sync::{LazyLock, Mutex}};

use axum::{Router, extract::Request, http::StatusCode, response::IntoResponse, routing::get};
use url::form_urlencoded;

#[derive(Debug)]
struct AppState {
    base_dir: String,
}

static APP_STATE: LazyLock<Mutex<AppState>> = LazyLock::new(|| {
    Mutex::new(AppState {
        base_dir: ".".to_string(),
    })
});


async fn hello_handler (req: Request) -> impl IntoResponse {
    return (StatusCode::OK, format!("Hello"));
}

async fn list_handler(req: Request) -> impl IntoResponse {
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();
    // req.uri().query()
    
    let mut params = HashMap::new();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        params.insert(key.into_owned(), value.into_owned());
    }
    //params.get("k")
    (StatusCode::OK, format!("path={}, query={}", path, query))
}

pub fn app() -> Router {
    Router::new().route("/api/list", get(list_handler))
    //
    .route("/hello", get(hello_handler))
}