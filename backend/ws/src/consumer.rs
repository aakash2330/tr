use crate::{interval::TickInterval, subscription_manager::SubscriptionManagerMessages};
use common::BinanceKline;
use futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};
use tokio::{net::TcpStream, sync::mpsc::Sender};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

pub struct BinanceWriter {
    pub sink: SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>,
}
impl BinanceWriter {
    pub async fn subscribe(&mut self, interval: &TickInterval) {
        match interval {
            TickInterval::OneM => {
                let subscribe_msg = serde_json::json!({
                    "method": "SUBSCRIBE",
                    "params": ["btcusdt@kline_1m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("1m Subscription sent.");
            }
            TickInterval::FiveM => {
                let subscribe_msg = serde_json::json!({
                    "method": "SUBSCRIBE",
                    "params": ["btcusdt@kline_5m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("5m Subscription sent.");
            }
            TickInterval::FifteenM => {
                let subscribe_msg = serde_json::json!({
                    "method": "SUBSCRIBE",
                    "params": ["btcusdt@kline_15m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("15m Subscription sent.");
            }
        };
    }

    pub async fn unsubscribe(&mut self, interval: &TickInterval) {
        match interval {
            TickInterval::OneM => {
                let subscribe_msg = serde_json::json!({
                    "method": "UNSUBSCRIBE",
                    "params": ["btcusdt@kline_1m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("1m Subscription sent.");
            }
            TickInterval::FiveM => {
                let subscribe_msg = serde_json::json!({
                    "method": "UNSUBSCRIBE",
                    "params": ["btcusdt@kline_5m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("Unsubscribed from 15m");
            }
            TickInterval::FifteenM => {
                let subscribe_msg = serde_json::json!({
                    "method": "UNSUBSCRIBE",
                    "params": ["btcusdt@kline_15m"],
                    "id": 1
                })
                .to_string();
                self.sink.send(Message::Text(subscribe_msg)).await.unwrap();
                println!("Unsubscribed from 15m");
            }
        };
    }
}

pub struct BinanceListener {
    pub stream: SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>,
    pub tx: Sender<SubscriptionManagerMessages>,
}

impl BinanceListener {
    pub async fn listen(mut self) {
        println!("listening to binance");
        while let Some(msg) = self.stream.next().await {
            println!("{:?}", msg);
            let msg = msg.unwrap();
            match msg {
                Message::Text(text) => {
                    let msg: serde_json::Value = serde_json::from_str(&text).unwrap();
                    if msg.get("result").is_some() {
                    } else {
                        let k = msg.get("k").unwrap().to_string();
                        let k: serde_json::Value = serde_json::from_str(&k).unwrap();
                        let x: bool = k.get("x").unwrap().as_bool().unwrap();

                        if x {
                            let interval = k.get("i").unwrap().as_str().unwrap();
                            let interval = match TickInterval::from_str(interval) {
                                Some(i) => i,
                                None => {
                                    eprintln!("Invalid interval: {}", interval);
                                    return;
                                }
                            };
                            let info = msg.get("k").unwrap().clone();
                            let data: BinanceKline = serde_json::from_value(info).unwrap();
                            match interval {
                                TickInterval::OneM => {
                                    self.tx
                                        .send(SubscriptionManagerMessages::Broadcast {
                                            data,
                                            interval: TickInterval::OneM,
                                        })
                                        .await
                                        .unwrap();
                                }
                                TickInterval::FiveM => {
                                    self.tx
                                        .send(SubscriptionManagerMessages::Broadcast {
                                            data,
                                            interval: TickInterval::FiveM,
                                        })
                                        .await
                                        .unwrap();
                                }
                                TickInterval::FifteenM => {
                                    self.tx
                                        .send(SubscriptionManagerMessages::Broadcast {
                                            data,
                                            interval: TickInterval::FifteenM,
                                        })
                                        .await
                                        .unwrap();
                                }
                            }
                        } else {
                            println!("x-{}", x);
                        }
                    }
                }
                _ => continue,
            }
        }
    }
}
