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
    let todos = sqlx::query_as!(
        Todo,
        "
        SELECT id, note
        FROM todos
        LIMIT 1000
        "
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todos))
}

#[get("/todos/{id}")]
pub async fn fetch_todo(state: Data<AppState>, path: Path<i32>) -> Result<Json<Todo>, Error> {
    let id = path.into_inner();

    let todo = sqlx::query_as!(
        Todo,
        "
        SELECT id, note
        FROM todos
        WHERE id = $1
        ",
        id
    )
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
    let todo = sqlx::query_as!(
        Todo,
        "
        INSERT INTO todos (note)
        VALUES ($1)
        RETURNING id, note
        ",
        body.note.to_string()
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todo))
}

#[delete("/todos/{id}")]
pub async fn delete_todo(state: Data<AppState>, path: Path<i32>) -> Result<HttpResponse, Error> {
    let id = path.into_inner();

    sqlx::query!(
        "
        DELETE FROM todos
        WHERE id = $1
        ",
        id
    )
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

    let todo = sqlx::query_as!(
        Todo,
        "
        UPDATE todos
        SET note = $2
        WHERE id = $1
        RETURNING id, note
        ",
        id,
        body.note
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| error::ErrorBadRequest(e.to_string()))?;

    Ok(Json(todo))
}
