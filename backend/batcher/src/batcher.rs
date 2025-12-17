use chrono::{TimeZone, Utc};
use common::{BATCH_DURATION, BinanceKline, POLLER_STREAM, POLLER_STREAM_GROUP};
use dotenvy::dotenv;
use redis::{
    AsyncCommands,
    aio::ConnectionManager,
    streams::{StreamReadOptions, StreamReadReply},
};
use sqlx::{PgPool, Pool, Postgres, QueryBuilder};
use std::env;
use tokio::time::{Duration, sleep};

pub struct Batcher {
    pool: Pool<Postgres>,
    con: ConnectionManager,
    buffer: Vec<BinanceKline>,
}

impl Batcher {
    pub async fn new() -> Self {
        dotenv().ok();
        let db_key = "DATABASE_URL";
        let db_url = env::var(db_key).expect("DATABASE_URL MISSING");
        let pool = PgPool::connect(&db_url).await.unwrap();

        let redis_key = "REDIS_URL";
        let redis_url = env::var(redis_key).expect("REDIS_URL MISSING");

        let client = redis::Client::open(redis_url).unwrap();
        let con = ConnectionManager::new(client).await.unwrap();
        let buffer = vec![];
        Batcher { buffer, pool, con }
    }

    pub async fn initialize(&mut self) {
        println!("batcher is listnening");

        let opts = StreamReadOptions::default()
            .group(POLLER_STREAM_GROUP, "batcher")
            .count(100)
            .block(0);

        loop {
            let reply: StreamReadReply = self
                .con
                .xread_options(&[POLLER_STREAM], &[">"], &opts)
                .await
                .unwrap();

            //collect all data in a cleaner format in the buffer

            let mut query_builder: QueryBuilder<Postgres> =
                QueryBuilder::new("INSERT INTO trades (ts, symbol, size, close, open, high, low) ");

            for stream in reply.keys {
                for stream_id in stream.ids {
                    for (_, value) in stream_id.map {
                        let value_str: String = redis::from_redis_value(&value).unwrap();
                        let kline_data: BinanceKline = serde_json::from_str(&value_str).unwrap();
                        println!("[batcher] received {:?}", kline_data);
                        self.buffer.push(kline_data);
                    }
                    let _: i32 = redis::cmd("XACK")
                        .arg(POLLER_STREAM)
                        .arg(POLLER_STREAM_GROUP)
                        .arg(&stream_id.id)
                        .query_async(&mut self.con)
                        .await
                        .unwrap();
                }
            }

            query_builder.push_values(&self.buffer, |mut b, data| {
                let ts = Utc
                    .timestamp_millis_opt(data.t as i64)
                    .single()
                    .expect("invalid timestamp millis");

                b.push_bind(ts)
                    .push_bind(data.s.clone())
                    .push_bind(data.n as i64)
                    .push_bind(data.c)
                    .push_bind(data.o)
                    .push_bind(data.h)
                    .push_bind(data.l);
            });

            let result = query_builder.build().execute(&self.pool).await.unwrap();
            println!(
                "Inserted {} trades with result {:?}",
                self.buffer.len(),
                result
            );
            self.buffer.clear();
            // batch every 5 seconds
            sleep(Duration::from_secs(BATCH_DURATION)).await;
        }
    }
}
