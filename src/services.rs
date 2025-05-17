use crate::{AppState, models::Todo};
use actix_web::{
    HttpResponse, Responder, delete, get, patch, post,
    web::{Data, Json, Path},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct CreateTodoBody {
    note: String,
}

#[get("/todos")]
pub async fn fetch_todos(state: Data<AppState>) -> impl Responder {
    match sqlx::query_as!(
        Todo,
        "
        SELECT id, note
        FROM todos
        LIMIT 1000
        "
    )
    .fetch_all(&state.db)
    .await
    {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(_) => HttpResponse::NotFound().json("No todos found"),
    }
}

#[get("/todos/{id}")]
pub async fn fetch_todo(state: Data<AppState>, path: Path<i32>) -> impl Responder {
    let id = path.into_inner();

    match sqlx::query_as!(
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
    {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(_) => HttpResponse::NotFound().json("Todo not found"),
    }
}

#[post("/todos")]
pub async fn create_todo(state: Data<AppState>, body: Json<CreateTodoBody>) -> impl Responder {
    match sqlx::query_as!(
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
    {
        Ok(todo) => HttpResponse::Created().json(todo),
        Err(_) => HttpResponse::InternalServerError().json("Failed to create todo"),
    }
}

#[delete("/todos/{id}")]
pub async fn delete_todo(state: Data<AppState>, path: Path<i32>) -> impl Responder {
    let id = path.into_inner();

    match sqlx::query!(
        "
        DELETE FROM todos
        WHERE id = $1
        ",
        id
    )
    .execute(&state.db)
    .await
    {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(_) => HttpResponse::NotFound().json("Todo not found"),
    }
}

#[patch("/todos/{id}")]
pub async fn update_todo(
    state: Data<AppState>,
    path: Path<i32>,
    body: Json<CreateTodoBody>,
) -> impl Responder {
    let id = path.into_inner();

    match sqlx::query_as!(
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
    {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(_) => HttpResponse::NotFound().json("Todo not found"),
    }
}
