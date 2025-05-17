use actix_web::{
    App, HttpServer,
    web::{self, Data},
};
use dotenvy::dotenv;
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use std::env;

mod models;
mod services;
use services::{create_todo, delete_todo, fetch_todo, fetch_todos, update_todo};

pub struct AppState {
    db: Pool<Postgres>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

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

    let server = HttpServer::new(move || {
        App::new()
            .app_data(Data::new(AppState { db: pool.clone() }))
            .service(
                web::scope("/api/v1")
                    .service(create_todo)
                    .service(fetch_todo)
                    .service(fetch_todos)
                    .service(update_todo)
                    .service(delete_todo),
            )
    })
    .bind(&server_addr)?
    .run();

    println!("Server running at http://{server_addr}/");

    server.await
}
