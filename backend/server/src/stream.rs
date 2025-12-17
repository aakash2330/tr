use common::{REQUEST_STREAM, REQUEST_STREAM_GROUP, RESPONSE_STREAM_CONSUMER, create_stream};
use common::{RESPONSE_STREAM, RESPONSE_STREAM_GROUP, RequestStreamItem, ResponseStreamItem};
use redis::{
    AsyncCommands,
    aio::ConnectionManager,
    streams::{StreamReadOptions, StreamReadReply},
};
use std::env;
use tokio::sync::mpsc::{Receiver, Sender};

use crate::responder::ResponderActorMessage;

#[derive(Debug)]
pub enum EnqueuePlaceOrder {
    Enqueue(RequestStreamItem),
}

pub struct RequestStreamActor {
    redis_con: ConnectionManager,
    rx: Receiver<EnqueuePlaceOrder>,
}

impl RequestStreamActor {
    pub async fn new(tx: Sender<EnqueuePlaceOrder>, rx: Receiver<EnqueuePlaceOrder>) -> Self {
        let redis_key = "REDIS_URL";
        let redis_url = env::var(redis_key).expect("REDIS_URL MISSING");
        let client = redis::Client::open(redis_url).unwrap();
        let mut redis_con = ConnectionManager::new(client).await.unwrap();
        create_stream(&mut redis_con, REQUEST_STREAM, REQUEST_STREAM_GROUP).await;
        RequestStreamActor { redis_con, rx }
    }

    pub fn run(mut self) {
        tokio::spawn(async move {
            while let Some(data) = self.rx.recv().await {
                println!("recieved {:?}", data);
                match data {
                    EnqueuePlaceOrder::Enqueue(request_stream_item) => {
                        let json_data = serde_json::json!(request_stream_item);
                        let id: String = redis::cmd("XADD")
                            .arg(REQUEST_STREAM)
                            .arg("*")
                            .arg("msg")
                            .arg(format!("{json_data}"))
                            .query_async(&mut self.redis_con)
                            .await
                            .unwrap();

                        println!("Produced id {id} , data {json_data}");
                    }
                };
            }
        });
    }
}

pub struct ResposneStreamActor {
    redis_con: ConnectionManager,
    tx: Sender<ResponderActorMessage>,
}

impl ResposneStreamActor {
    pub async fn new(tx: Sender<ResponderActorMessage>) -> Self {
        let redis_key = "REDIS_URL";
        let redis_url = env::var(redis_key).expect("REDIS_URL MISSING");
        let client = redis::Client::open(redis_url).unwrap();
        let mut redis_con = ConnectionManager::new(client).await.unwrap();
        create_stream(&mut redis_con, RESPONSE_STREAM, RESPONSE_STREAM_GROUP).await;
        ResposneStreamActor { redis_con, tx }
    }
    pub fn run(mut self) {
        tokio::spawn(async move {
            println!("responder is running");
            let opts = StreamReadOptions::default()
                .group(RESPONSE_STREAM_GROUP, RESPONSE_STREAM_CONSUMER)
                .count(1)
                .block(0);

            loop {
                let reply: StreamReadReply = self
                    .redis_con
                    .xread_options(&[RESPONSE_STREAM], &[">"], &opts)
                    .await
                    .unwrap();

                for stream in reply.keys {
                    for stream_id in stream.ids {
                        for (_, value) in stream_id.map {
                            let value_str: String = redis::from_redis_value(&value).unwrap();
                            println!("{value_str}");
                            let resposne_stream_item: ResponseStreamItem =
                                serde_json::from_str(&value_str).unwrap();
                            println!("[responder] received {:?}", resposne_stream_item);

                            let responder_actor_message = ResponderActorMessage::SendResponse {
                                request_id: resposne_stream_item.request_id.clone(),
                                response: resposne_stream_item,
                            };

                            // send response to responder actor
                            self.tx.send(responder_actor_message).await.unwrap();
                        }
                        // acknowledge
                        let _: i32 = redis::cmd("XACK")
                            .arg(RESPONSE_STREAM)
                            .arg(RESPONSE_STREAM_GROUP)
                            .arg(&stream_id.id)
                            .query_async(&mut self.redis_con)
                            .await
                            .unwrap();
                    }
                }
            }
        });
    }
}
