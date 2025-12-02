use std::env;

use common::BinanceKline;
use dotenvy::dotenv;
use futures::{SinkExt, StreamExt};
use redis::AsyncCommands;
use redis::aio::ConnectionManager;
use tokio_tungstenite::connect_async;
use tungstenite::Message;

const BINANCE_WS_URL: &str = "wss://stream.binance.com:9443/ws";
const STREAM: &str = "mystream";
const GROUP: &str = "mygroup";

#[tokio::main]
async fn main() {
    dotenv().ok();
    let key = "REDIS_URL";
    let redis_url = env::var(key).expect("REDIS_URL MISSING");
    let client = redis::Client::open(redis_url).unwrap();
    let manager = ConnectionManager::new(client).await.unwrap();

    {
        let mut con = manager.clone();
        let res: redis::RedisResult<String> = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(STREAM)
            .arg(GROUP)
            .arg("$")
            .arg("MKSTREAM")
            .query_async(&mut con)
            .await;

        if let Err(e) = res {
            if !e.to_string().contains("BUSYGROUP") {
                eprintln!("{e}");
            }
        }
    };
    // let _: () = con.rpush("my_queue", "task1").unwrap();
    // let task: Option<String> = con.brpop("my_queue", 0 as f64).unwrap();

    let (mut socket, _) = connect_async(BINANCE_WS_URL)
        .await
        .expect("failed to connect");
    println!("Connected.Now Subscribing to btcusdt");

    let subscribe_msg = serde_json::json!({
        "method": "SUBSCRIBE",
        "params": ["btcusdt@kline_1s"],
        "id": 1
    })
    .to_string();

    socket.send(Message::Text(subscribe_msg)).await.unwrap();

    println!("Subscription sent.");

    while let Some(msg) = socket.next().await {
        let msg = msg.unwrap();
        match msg {
            Message::Text(text) => {
                let msg: serde_json::Value = serde_json::from_str(&text).unwrap();
                if msg.get("result").is_some() {
                } else {
                    let info = msg.get("k").unwrap().clone();
                    let data: BinanceKline = serde_json::from_value(info).unwrap();
                    // tx.send(data).await.unwrap();
                }
            }
            _ => continue,
        }
    }
}

// async fn producer(mut con: ConnectionManager) -> redis::RedisResult<()> {
//     for i in 1..=5 {
//         let id: String = redis::cmd("XADD")
//             .arg(STREAM)
//             .arg("*")
//             .arg("msg")
//             .arg(format!("hello-{i}"))
//             .query_async(&mut con)
//             .await?;
//         println!("Produced {id}");
//     }
//     Ok(())
// }
