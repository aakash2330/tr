use chrono::{TimeZone, Utc};
use common::BinanceKline;
use dotenvy::dotenv;
use sqlx::{PgPool, Pool, Postgres, QueryBuilder};
use std::env;
use tokio::sync::mpsc::Receiver;

pub struct Batcher {
    buffer: Vec<BinanceKline>,
    rx: Receiver<BinanceKline>,
    pool: Pool<Postgres>,
}

impl Batcher {
    pub async fn new(rx: Receiver<BinanceKline>) -> Self {
        dotenv().ok();
        let key = "DATABASE_URL";
        let db_url = env::var(key).expect("DATABASE_URL MISSING");
        let pool = PgPool::connect(&db_url).await.unwrap();

        let buffer: Vec<BinanceKline> = vec![];
        Batcher { buffer, rx, pool }
    }

    pub async fn initialize(&mut self) {
        println!("batcher is listnening");
        loop {
            if let Some(data) = self.rx.recv().await {
                println!(">>>>{:?}", &data);
                self.buffer.push(data);
                if self.buffer.len() >= 10 {
                    let mut query_builder: QueryBuilder<Postgres> =
                        QueryBuilder::new("INSERT INTO trades (ts, symbol, price, size) ");

                    query_builder.push_values(&self.buffer, |mut b, data| {
                        let ts = Utc
                            .timestamp_millis_opt(data.t as i64)
                            .single()
                            .expect("invalid timestamp millis");

                        b.push_bind(ts)
                            .push_bind(data.s.clone())
                            .push_bind(data.c as i64)
                            .push_bind(data.n as i64);
                    });

                    query_builder.build().execute(&self.pool).await.unwrap();
                    println!("Inserted {} trades", self.buffer.len());
                    self.buffer.clear();
                }
            }
        }
    }
}
