use axum::{Router, routing::{get}};
use dotenv::dotenv;
use std::env;
use sqlx::postgres::PgPoolOptions;
mod db;
mod error;
mod handlers;
mod models;


#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(100)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let todo_router = Router::new()
        .route("/todos", get(handlers::todo_handlers::fetch_all).post(handlers::todo_handlers::create_todo))
        // .route("/todos/{id}", get(handlers::todo_handlers::get_todo))
        // .route("/todos/{id}", delete(handlers::todo_handlers::delete_todo))
        .with_state(pool);

    let app = Router::new()
        .nest("/api", todo_router)
        .route("/", get(handlers::todo_handlers::home));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("Failed to bind to address");

    println!("Server started successfully at http://127.0.0.1:8000");
    axum::serve(listener, app).await.expect("Server failed");
}
