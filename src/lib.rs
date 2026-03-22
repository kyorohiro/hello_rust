pub mod app_utils;
use std::{collections::HashMap, sync::{LazyLock, Mutex, RwLock}};

use axum::{Router, extract::{Request}, http::StatusCode, response::IntoResponse, routing::get};
use url::form_urlencoded;


//
// app state
//
#[derive(Debug)]
struct AppState {
    base_dir: String,
}

static APP_STATE: LazyLock<RwLock<AppState>> = LazyLock::new(|| {
    RwLock::new(AppState {
        base_dir: ".".to_string(),
    })
});

fn get_base_dir() -> String {
    APP_STATE.read().unwrap().base_dir.clone()
}

fn set_base_dir(new_dir: &str) {
    APP_STATE.write().unwrap().base_dir = new_dir.to_string();
}

//
// fn
//


//
// router
//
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
    //crate::

    (StatusCode::OK, format!("path={}, query={}", path, query))
}

pub fn app() -> Router {
    Router::new().route("/api/list", get(list_handler))
    //
    .route("/hello", get(hello_handler))
}