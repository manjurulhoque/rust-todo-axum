use axum::{extract::State, Json};
use crate::{
    db::{self, Db},
    error::AppError,
    models::{CreateTodo, Todo},
};
use serde_json::{json, Value};

pub async fn home() -> Json<Value> {
    Json(json!({
        "message": "Welcome to the Todo API"
    }))
}

pub async fn create_todo(
    State(db): State<Db>,
    Json(payload): Json<CreateTodo>,
) -> Result<Json<Todo>, AppError> {
    let todo = db::create_todo(&db, payload).await?;
    Ok(Json(todo))
}

pub async fn fetch_all(State(db): State<Db>) -> Result<Json<Vec<Todo>>, AppError> {
    let todos = db::fetch_all_todos(&db).await?;
    Ok(Json(todos))
}
