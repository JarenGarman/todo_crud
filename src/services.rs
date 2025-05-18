use crate::{AppState, models::Todo};
use actix_web::{
    Error, HttpResponse, delete, error, get, patch, post,
    web::{Data, Json, Path},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct CreateTodoBody {
    note: String,
}

#[get("/todos")]
pub async fn fetch_todos(state: Data<AppState>) -> Result<Json<Vec<Todo>>, Error> {
    let todos = sqlx::query_file_as!(Todo, "sql/todos/index.sql")
        .fetch_all(&state.db)
        .await
        .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todos))
}

#[get("/todos/{id}")]
pub async fn fetch_todo(state: Data<AppState>, path: Path<i32>) -> Result<Json<Todo>, Error> {
    let id = path.into_inner();

    let todo = sqlx::query_file_as!(Todo, "sql/todos/show.sql", id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todo))
}

#[post("/todos")]
pub async fn create_todo(
    state: Data<AppState>,
    body: Json<CreateTodoBody>,
) -> Result<Json<Todo>, Error> {
    let todo = sqlx::query_file_as!(Todo, "sql/todos/create.sql", body.note.to_string())
        .fetch_one(&state.db)
        .await
        .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todo))
}

#[delete("/todos/{id}")]
pub async fn delete_todo(state: Data<AppState>, path: Path<i32>) -> Result<HttpResponse, Error> {
    let id = path.into_inner();

    sqlx::query_file!("sql/todos/delete.sql", id)
        .execute(&state.db)
        .await
        .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(HttpResponse::NoContent().finish())
}

#[patch("/todos/{id}")]
pub async fn update_todo(
    state: Data<AppState>,
    path: Path<i32>,
    body: Json<CreateTodoBody>,
) -> Result<Json<Todo>, Error> {
    let id = path.into_inner();

    let todo = sqlx::query_file_as!(Todo, "sql/todos/update.sql", id, body.note)
        .fetch_one(&state.db)
        .await
        .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todo))
}
