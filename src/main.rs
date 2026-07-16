
use inventory_manager::{routes};
use std::env;
 
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Initializing Production Inventory Service...");

    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL environment variable must be set in your .env file");

    println!("Connecting to database pool...");
    let pool = sqlx::PgPool::connect(&database_url).await?;

    let app = axum::Router::new()
        .route("/health", axum::routing::get(routes::health::health_check))
        .nest("/", routes::items::router())
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("🚀 Production server listening on http://localhost:3000");
    
    axum::serve(listener, app).await?;

    Ok(())

}