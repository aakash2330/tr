use actix_cors::Cors;
mod market;
mod order;
mod responder;
mod stream;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use dotenvy::dotenv;
use serde::Deserialize;
use sqlx::{PgPool, Pool, Postgres};
use std::env;
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::{
    market::get_market_ohlc_data,
    order::place_order,
    responder::{ResponderActor, ResponderActorMessage},
    stream::{EnqueuePlaceOrder, RequestStreamActor, ResposneStreamActor},
};

struct AppState {
    pool: Pool<Postgres>,
    enqueue_request_tx: Sender<EnqueuePlaceOrder>,
    responder_actor_tx: Sender<ResponderActorMessage>,
}

#[derive(Deserialize, Debug)]
struct KlineParams {
    symbol: String,
    interval: String,
    from: Option<i64>,
    to: Option<i64>,
    range: Option<String>,
}

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Health OK!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let db_key = "DATABASE_URL";
    let db_url = env::var(db_key).expect("DATABASE_URL MISSING");
    let pool = PgPool::connect(&db_url).await.unwrap();

    let (tx, rx): (Sender<EnqueuePlaceOrder>, Receiver<EnqueuePlaceOrder>) = mpsc::channel(100);
    let enqueue_request_tx = tx.clone();
    let request_stream_actor = RequestStreamActor::new(tx, rx).await;
    request_stream_actor.run();

    let (tx, rx): (
        Sender<ResponderActorMessage>,
        Receiver<ResponderActorMessage>,
    ) = mpsc::channel(100);
    let responder_actor_tx = tx.clone();
    let responder_actor = ResponderActor::new(rx).await;
    responder_actor.run();

    let resposne_stream_actor = ResposneStreamActor::new(responder_actor_tx.clone()).await;
    resposne_stream_actor.run();

    let app_data = web::Data::new(AppState {
        pool,
        enqueue_request_tx,
        responder_actor_tx,
    });

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(app_data.clone())
            .service(hello)
            .service(get_market_ohlc_data)
            .service(place_order)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
