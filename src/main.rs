use actix_web::{App, HttpServer, middleware::Logger, web::Data};
use dotenvy::dotenv;
use env_logger::Env;
use sqlx::PgPool;
use std::env;
use utoipa::OpenApi;
use utoipa_actix_web::{AppExt, scope};
use utoipa_redoc::{Redoc, Servable};

mod models;
mod services;

pub struct AppState {
    db: PgPool,
}

#[derive(OpenApi)]
#[openapi(tags((name = "todo", description = "Todo management endpoints.")))]
struct ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    env_logger::init_from_env(Env::default().default_filter_or("info"));

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let server_addr = env::var("SERVER_ADDR").expect("SERVER_ADDR must be set");
    let pool = PgPool::connect(&db_url)
        .await
        .expect("Failed to build database connection pool");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    HttpServer::new(move || {
        App::new()
            .into_utoipa_app()
            .openapi(ApiDoc::openapi())
            .map(|app| app.wrap(Logger::default()))
            .service(
                scope("/api/v1/todos").configure(services::configure(Data::new(AppState {
                    db: pool.clone(),
                }))),
            )
            .openapi_service(|api| Redoc::with_url("/api/docs", api))
            .into_app()
    })
    .bind(&server_addr)?
    .run()
    .await
}
