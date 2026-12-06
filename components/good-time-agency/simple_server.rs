use std::env;
use std::net::SocketAddr;
use axum::routing::get;
use axum::Router;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let addr = env::var("PORT")
        .unwrap_or_else(|_| "8095".to_string())
        .parse::<SocketAddr>()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 8095)));

    let app = Router::new()
        .route("/", get(|| async { "Woody Weed Bot Server - DEBUG MODE\n\nThis server is running in debug mode without Telegram API integration.\n\nTo get a real bot token:\n1. Contact @BotFather on Telegram\n2. Create a new bot\n3. Get the token\n4. Update the .env file with the real token\n5. Remove DEBUG_MODE from the service file\n\nFor now, the web interface should be working at:\nhttp://localhost:8095\n\n" }))
        .route("/health", get(|| async { "OK" }))
        .layer(CorsLayer::permissive());

    println!("🔧 DEBUG MODE: Server running on {}", addr);
    println!("🔧 DEBUG MODE: No Telegram API integration - bot will not receive updates");
    println!("🔧 DEBUG MODE: Web interface available at http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}