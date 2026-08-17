use std::eprintln;

use axum::{extract::State, http::StatusCode, Json};
use crate::{
    db::{self, Db},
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
) -> Result<Json<Todo>, StatusCode> {
    let todo = db::create_todo(&db, payload)
        .await
        .map_err(|err| {
            eprintln!("Error creating todo: {:?}", err);

            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(todo))
}

pub async fn fetch_all(
    State(db): State<Db>,
) -> Result<Json<Vec<Todo>>, StatusCode> {
    let todos = db::fetch_all_todos(&db.clone())
        .await
        .map_err(|err| {
            eprintln!("Error fetching todos: {:?}", err);
            
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(todos))
}