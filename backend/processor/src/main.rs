use common::{
    REQUEST_STREAM, REQUEST_STREAM_CONSUMER, REQUEST_STREAM_GROUP, RESPONSE_STREAM,
    RESPONSE_STREAM_GROUP, RequestStreamItem, ResponseStreamItem, create_stream,
};
mod orderbook;
use dotenvy::dotenv;
use redis::{
    AsyncCommands,
    aio::ConnectionManager,
    streams::{StreamReadOptions, StreamReadReply},
};
use std::env;

struct Processor {
    con: ConnectionManager,
}

impl Processor {
    pub async fn new() -> Self {
        dotenv().ok();
        let redis_key = "REDIS_URL";
        let redis_url = env::var(redis_key).expect("REDIS_URL MISSING");
        let client = redis::Client::open(redis_url).unwrap();
        let redis_con = ConnectionManager::new(client).await.unwrap();
        Processor { con: redis_con }
    }

    pub async fn initialize(&mut self) {
        println!("processor is running");

        let opts = StreamReadOptions::default()
            .group(REQUEST_STREAM_GROUP, REQUEST_STREAM_CONSUMER)
            .count(1)
            .block(0);

        loop {
            let reply: StreamReadReply = self
                .con
                .xread_options(&[REQUEST_STREAM], &[">"], &opts)
                .await
                .unwrap();

            for stream in reply.keys {
                for stream_id in stream.ids {
                    for (_, value) in stream_id.map {
                        let value_str: String = redis::from_redis_value(&value).unwrap();
                        println!("{value_str}");
                        let request_stream_item: RequestStreamItem =
                            serde_json::from_str(&value_str).unwrap();
                        println!("[processor] received {:?}", request_stream_item);
                        // process the order

                        // enquue the response
                        let response = ResponseStreamItem {
                            request_id: request_stream_item.request_id,
                            success: true,
                        };

                        let response_json = serde_json::json!(response);

                        let _: String = redis::cmd("XADD")
                            .arg(RESPONSE_STREAM)
                            .arg("*")
                            .arg("msg")
                            .arg(format!("{}", response_json))
                            .query_async(&mut self.con)
                            .await
                            .unwrap();

                        println!(
                            "Produced repsonse for id {} , data {}",
                            response.request_id, response_json
                        );
                    }
                    // acknowledge
                    let _: i32 = redis::cmd("XACK")
                        .arg(REQUEST_STREAM)
                        .arg(REQUEST_STREAM_GROUP)
                        .arg(&stream_id.id)
                        .query_async(&mut self.con)
                        .await
                        .unwrap();
                }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let mut processor = Processor::new().await;
    processor.initialize().await;
}
