use crate::models::{CreateTodo, Todo};
use sqlx::PgPool;

pub type Db = PgPool;

pub async fn fetch_all_todos(db: &PgPool) -> Result<Vec<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>("SELECT id, title, description, completed FROM todos")
        .fetch_all(db)
        .await
}

pub async fn create_todo(db: &PgPool, data: CreateTodo) -> Result<Todo, sqlx::Error> {
    sqlx::query_as!(
        Todo,
        "INSERT INTO todos (title, description) VALUES ($1, $2) RETURNING id, title, description, completed AS \"completed!\"",
        data.title,
        data.description
    )
    .fetch_one(db)
    .await
}

// pub async fn get_todo(db: &PgPool, id: i32) -> Result<Todo, sqlx::Error> {
//     sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = $1") // Add the type here
//         .bind(id)
//         .fetch_one(db)
//         .await
// }