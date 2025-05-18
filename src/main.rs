use actix_web::{
    App, HttpServer,
    middleware::Logger,
    web::{self, Data},
};
use dotenvy::dotenv;
use env_logger::Env;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;

mod models;
mod services;
use services::{create_todo, delete_todo, fetch_todo, fetch_todos, update_todo};

pub struct AppState {
    db: PgPool,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    env_logger::init_from_env(Env::default().default_filter_or("info"));

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let server_addr = env::var("SERVER_ADDR").expect("SERVER_ADDR must be set");
    let pool = PgPoolOptions::new()
        .max_connections(
            env::var("PG__POOL_MAX_SIZE")
                .unwrap_or(String::from("5"))
                .parse()
                .expect("PG__POOL_MAX_SIZE must be valid integer"),
        )
        .connect(&db_url)
        .await
        .expect("Error building database connection pool");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Error running migrations");

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .wrap(Logger::new("%a %{User-Agent}i"))
            .app_data(Data::new(AppState { db: pool.clone() }))
            .service(
                web::scope("/api").service(
                    web::scope("/v1").service(
                        web::scope("/todos")
                            .service(
                                web::scope("/{id}")
                                    .service(fetch_todo)
                                    .service(update_todo)
                                    .service(delete_todo),
                            )
                            .service(create_todo)
                            .service(fetch_todos),
                    ),
                ),
            )
    })
    .bind(&server_addr)?
    .run()
    .await
}
