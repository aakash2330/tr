use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, web};
use dotenvy::dotenv;
use sqlx::{PgPool, Pool, Postgres};
use std::env;

struct AppState {
    pool: Pool<Postgres>,
}

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let key = "DATABASE_URL";
    let db_url = env::var(key).expect("SECRET_KEY MISSING");
    let pool = PgPool::connect(&db_url).await.unwrap();
    let app_data = web::Data::new(AppState { pool });

    HttpServer::new(move || {
        App::new()
            .app_data(app_data.clone())
            .service(hello)
            .service(echo)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
