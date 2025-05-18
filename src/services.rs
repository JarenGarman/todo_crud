use crate::{AppState, models::Todo};
use actix_web::{
    HttpResponse, Responder, delete, get, patch, post,
    web::{Data, Json, Path},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_actix_web::{scope, service_config::ServiceConfig};

const TODO: &str = "todo";

/// Request to create new or update existing `Todo` item.
#[derive(Deserialize, ToSchema, Clone, Debug)]
struct TodoBody {
    /// New value for the `Todo` task.
    #[schema(example = "Dentist at 14.00")]
    note: String,
}

/// Todo endpoint error responses
#[derive(Serialize, Deserialize, Clone, ToSchema)]
pub enum ErrorResponse {
    /// When Todo is not found by search term.
    NotFound(String),
    /// When the request body or parameters are malformed
    UnprocessableEntity(String),
}

pub fn configure(pool: Data<AppState>) -> impl FnOnce(&mut ServiceConfig) {
    |config: &mut ServiceConfig| {
        config
            .app_data(pool)
            .service(
                scope::scope("/{id}")
                    .service(fetch_todo)
                    .service(update_todo)
                    .service(delete_todo),
            )
            .service(create_todo)
            .service(fetch_todos);
    }
}

/// Get list of todos.
///
/// List todos from the database
#[utoipa::path(
    tag = TODO,
    responses(
        (status = 200, description = "List current todo items", body = [Todo])
    )
)]
#[get("")]
pub async fn fetch_todos(state: Data<AppState>) -> impl Responder {
    match sqlx::query_file_as!(Todo, "sql/todos/index.sql")
        .fetch_all(&state.db)
        .await
    {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(e) => HttpResponse::InternalServerError().json(e.to_string()),
    }
}

/// Get Todo by given todo id.
///
/// Return found `Todo` with status 200 or 404 not found if `Todo` is not found in database.
#[utoipa::path(
    tag = TODO,
    responses(
        (status = 200, description = "Todo found from storage", body = Todo),
        (status = 404, description = "Todo not found by id", body = ErrorResponse, example = json!(ErrorResponse::NotFound(String::from("id = 1"))))
    ),
    params(
        ("id", description = "Unique storage id of Todo")
    )
)]
#[get("")]
pub async fn fetch_todo(state: Data<AppState>, path: Path<i64>) -> impl Responder {
    let id = path.into_inner();

    match sqlx::query_file_as!(Todo, "sql/todos/show.sql", &id)
        .fetch_one(&state.db)
        .await
    {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(_) => HttpResponse::NotFound().json(ErrorResponse::NotFound(format!("id = {id}"))),
    }
}

/// Create new Todo to database.
///
/// Post a new `Todo` in request body as json to store it. Api will return
/// created `Todo` on success.
#[utoipa::path(
    tag = TODO,
    responses(
        (status = 201, description = "Todo created successfully", body = Todo),
        (status = 422, description = "Malformed request", body = ErrorResponse, example = json!(ErrorResponse::UnprocessableEntity(String::from("\"note\" field is required"))))
    )
)]
#[post("")]
pub async fn create_todo(state: Data<AppState>, body: Json<TodoBody>) -> impl Responder {
    let note = body.note.to_string();

    if note.is_empty() {
        return HttpResponse::UnprocessableEntity().json(ErrorResponse::UnprocessableEntity(
            String::from("\"note\" field is required"),
        ));
    }

    match sqlx::query_file_as!(Todo, "sql/todos/create.sql", note)
        .fetch_one(&state.db)
        .await
    {
        Ok(todo) => HttpResponse::Created().json(todo),
        Err(e) => HttpResponse::InternalServerError().json(e.to_string()),
    }
}

/// Delete Todo by given path variable id.
///
/// Api will delete todo from database by the provided id and return success 204.
/// If database does not contain `Todo` with given id 404 not found will be returned.
#[utoipa::path(
    tag = TODO,
    responses(
        (status = 204, description = "Todo deleted successfully"),
        (status = 404, description = "Todo not found by id", body = ErrorResponse, example = json!(ErrorResponse::NotFound(String::from("id = 1"))))
    ),
    params(
        ("id", description = "Unique storage id of Todo")
    )
)]
#[delete("")]
pub async fn delete_todo(state: Data<AppState>, path: Path<i64>) -> impl Responder {
    let id = path.into_inner();

    match sqlx::query_file!("sql/todos/delete.sql", &id)
        .execute(&state.db)
        .await
    {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(_) => HttpResponse::NotFound().json(ErrorResponse::NotFound(format!("id = {id}"))),
    }
}

/// Update Todo with given id.
///
/// Tries to update `Todo` by given id as path variable. If todo is found by id values are
/// updated according to `TodoBody` and updated `Todo` is returned with status 200.
/// If todo is not found then 404 not found is returned.
#[utoipa::path(
    tag = TODO,
    responses(
        (status = 200, description = "Todo updated successfully", body = Todo),
        (status = 404, description = "Todo not found by id", body = ErrorResponse, example = json!(ErrorResponse::NotFound(String::from("id = 1")))),
        (status = 422, description = "Malformed request", body = ErrorResponse, example = json!(ErrorResponse::UnprocessableEntity(String::from("\"note\" field is required"))))
    ),
    params(
        ("id", description = "Unique storage id of Todo")
    )
)]
#[patch("")]
pub async fn update_todo(
    state: Data<AppState>,
    path: Path<i64>,
    body: Json<TodoBody>,
) -> impl Responder {
    let id = path.into_inner();

    let note = body.note.to_string();

    if note.is_empty() {
        return HttpResponse::UnprocessableEntity().json(ErrorResponse::UnprocessableEntity(
            String::from("\"note\" field is required"),
        ));
    }

    match sqlx::query_file_as!(Todo, "sql/todos/update.sql", &id, note)
        .fetch_one(&state.db)
        .await
    {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(_) => HttpResponse::NotFound().json(ErrorResponse::NotFound(format!("id = {id}"))),
    }
}
