use axum::routing::get;
use axum::Json;
use std::net::SocketAddr;
use tokio::signal; // Add this
use ridgewood_marketing_api::Municipality; 

#[tokio::main]
async fn main() {
    let app = axum::Router::new().route("/towns/ridgewood", get(get_ridgewood));

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Listening on http://localhost:3000");
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    
    // Use the .with_graceful_shutdown() method
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn get_ridgewood() -> Json<Municipality> {
    let data = Municipality::get_ridgewood_data();
    Json(data)
}

// This function listens for the "stop" signals from Docker/System
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to listen for event");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => println!("\nShutdown signal received (Ctrl+C)"),
        _ = terminate => println!("\nShutdown signal received (SIGTERM)"),
    }
}
