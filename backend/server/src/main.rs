use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use common::BinanceKline;
use dotenvy::dotenv;
use serde::Deserialize;
use sqlx::{PgPool, Pool, Postgres, Row};
use std::env;

struct AppState {
    pool: Pool<Postgres>,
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
    HttpResponse::Ok().body("Hello world!")
}

#[get("/market")]
async fn get_market_ohlc_data(
    query: web::Query<KlineParams>,
    data: web::Data<AppState>,
) -> impl Responder {
    println!("{:?}", query);

    let end_time = query
        .to
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());

    let start_time = match query.from {
        Some(f) => f,
        None => match query.range.as_deref() {
            Some("1d") => end_time - 24 * 60 * 60 * 1000,
            Some("5d") => end_time - 5 * 24 * 60 * 60 * 1000,
            Some("1m") => end_time - 30 * 24 * 60 * 60 * 1000,
            _ => end_time - 24 * 60 * 60 * 1000,
        },
    };

    let pg_interval = match query.interval.as_str() {
        "1m" => "1 minute",
        "5m" => "5 minutes",
        "15m" => "15 minutes",
        "1h" => "1 hour",
        "4h" => "4 hours",
        "1d" => "1 day",
        "1w" => "1 week",
        _ => "1 hour",
    };

    let sql_query = r#"
        SELECT 
            (EXTRACT(EPOCH FROM time_bucket($1::INTERVAL, ts)) * 1000)::BIGINT as bucket,
            symbol as s,
            first(open, ts)::FLOAT8 as o,
            max(high)::FLOAT8 as h,
            min(low)::FLOAT8 as l,
            last(close, ts)::FLOAT8 as c,
            sum(size)::BIGINT as n
        FROM trades 
        WHERE symbol = $2
        AND ts >= to_timestamp($3::double precision / 1000)
        AND ts < to_timestamp($4::double precision / 1000)
        GROUP BY bucket, symbol
        ORDER BY bucket ASC
        "#;

    let rows = sqlx::query(sql_query)
        .bind(pg_interval)
        .bind(&query.symbol)
        .bind(start_time as f64)
        .bind(end_time as f64)
        .fetch_all(&data.pool)
        .await;

    match rows {
        Ok(rows) => {
            let result: Vec<BinanceKline> = rows
                .into_iter()
                .map(|row| BinanceKline {
                    t: row.get::<i64, _>("bucket") as u64,
                    s: row.get("s"),
                    o: row.get("o"),
                    h: row.get("h"),
                    l: row.get("l"),
                    c: row.get("c"),
                    n: row.get::<i64, _>("n") as u32,
                })
                .collect();

            HttpResponse::Ok().json(result)
        }
        Err(e) => {
            eprintln!("Query Error: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let key = "DATABASE_URL";
    let db_url = env::var(key).expect("DATABASE_URL MISSING");
    let pool = PgPool::connect(&db_url).await.unwrap();
    let app_data = web::Data::new(AppState { pool });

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
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
