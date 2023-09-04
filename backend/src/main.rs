use actix_web::{get, web, App, HttpServer, Responder};
use std::fs::read_to_string;

#[get("/api")]
async fn greet() -> impl Responder {
    read_to_string("db.json").unwrap()
}

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(greet))
        .bind(("127.0.0.1", 8000))?
        .run()
        .await
}
