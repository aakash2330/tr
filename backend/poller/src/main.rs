use common::{BINANCE_WS_URL, BinanceKline, POLLER_STREAM, POLLER_STREAM_GROUP};
use dotenvy::dotenv;
use futures::{SinkExt, StreamExt};
use redis::aio::ConnectionManager;
use std::env;
use tokio_tungstenite::connect_async;
use tungstenite::Message;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let key = "REDIS_URL";
    let redis_url = env::var(key).expect("REDIS_URL MISSING");
    let client = redis::Client::open(redis_url).unwrap();
    let mut con = ConnectionManager::new(client).await.unwrap();
    create_stream(&mut con).await;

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
                    let json_data = serde_json::json!(data);
                    let id: String = redis::cmd("XADD")
                        .arg(POLLER_STREAM)
                        .arg("*")
                        .arg("msg")
                        .arg(format!("{json_data}"))
                        .query_async(&mut con)
                        .await
                        .unwrap();
                    println!("Produced id {id} , data {json_data}");
                }
            }
            _ => continue,
        }
    }
}

async fn create_stream(con: &mut ConnectionManager) {
    let res: redis::RedisResult<String> = redis::cmd("XGROUP")
        .arg("CREATE")
        .arg(POLLER_STREAM)
        .arg(POLLER_STREAM_GROUP)
        .arg("$")
        .arg("MKSTREAM")
        .query_async(con)
        .await;

    if let Err(e) = res {
        if !e.to_string().contains("BUSYGROUP") {
            eprintln!("{e}");
        }
    }
}
