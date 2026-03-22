pub mod app_utils;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, RwLock},
};

use axum::{Router, extract::Request, http::StatusCode, response::IntoResponse, routing::get};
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
async fn hello_handler(req: Request) -> impl IntoResponse {
    return (StatusCode::OK, format!("Hello"));
}

async fn list_handler(req: Request) -> impl IntoResponse {
    println!("> list_handler");

    let query = req.uri().query().unwrap_or("").to_string();

    let mut params = HashMap::new();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        params.insert(key.into_owned(), value.into_owned());
    }

    println!(">> params {:?}", params);
    let path = params.get("path");
    if path.is_none() {
        let body = serde_json::json!({"error": "missing path"});
        return (
            StatusCode::BAD_REQUEST,
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            serde_json::to_string(&body).unwrap(),
        );
    }
    let path = path.unwrap();
    let mut res_files: Vec<serde_json::Value> = Vec::new();
    let files = crate::app_utils::files::list(&get_base_dir(), &path).await; //.unwrap();
    if files.is_err() {
        let body = serde_json::json!({"error": "list failed"});
        return (
            StatusCode::BAD_REQUEST,
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            serde_json::to_string(&body).unwrap(),
        );
    }
    // is_err で確認済み
    let files = files.unwrap();

    for f in &files {
        res_files.push(serde_json::json!({
            "name": f.name,
            "isDir": f.is_dir,
            "isFile": f.is_file,
        }));
    }

    let body = serde_json::json!({
        "files": res_files
    });

    println!("body:{:?}", body);

    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        serde_json::to_string(&body).unwrap(),
    )
}

pub fn app() -> Router {
    Router::new()
        .route("/api/list", get(list_handler))
        //
        .route("/hello", get(hello_handler))
}
