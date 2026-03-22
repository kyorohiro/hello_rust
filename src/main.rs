#[tokio::main]
async fn main() {
    println!("> main.main");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, file_server::app())
        .await
        .unwrap();
}