use crate::{
    consumer::{BinanceListener, BinanceWriter},
    interval::TickInterval,
};
use common::{BINANCE_WS_URL, BinanceKline};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc::{Receiver, Sender};
use tokio_tungstenite::connect_async;

use crate::BTC_USD;

#[derive(Debug)]
pub enum SubscriptionManagerMessages {
    Subscribe {
        id: String,
        tx: Sender<BinanceKline>,
        interval: TickInterval,
    },
    Unsubscribe {
        id: String,
        interval: TickInterval,
    },
    Broadcast {
        data: BinanceKline,
        interval: TickInterval,
    },
}

#[derive(Deserialize, Serialize)]
pub struct WsMessageData {
    pub symbol: String,
    pub interval: TickInterval,
}

#[derive(Deserialize, Serialize)]
pub struct WsMessage {
    pub event: String,
    pub data: WsMessageData,
}

pub struct SubscriptionManager {
    //     {
    //      btc-usd:{
    //              1m:{
    //                  a14e72b2-3001-43cb-84bb-1fe22e6ee0eb: tx
    //                  }
    //              }
    //     }
    subscriptions: HashMap<String, HashMap<TickInterval, HashMap<String, Sender<BinanceKline>>>>,
    binance_writer: BinanceWriter,
    rx: Receiver<SubscriptionManagerMessages>,
}

impl SubscriptionManager {
    pub async fn subscribe(
        &mut self,
        tx: Sender<BinanceKline>,
        id: String,
        interval: TickInterval,
    ) {
        if let Some(intervals) = self.subscriptions.get_mut(BTC_USD) {
            if let Some(subscribers) = intervals.get_mut(&interval) {
                subscribers.insert(id, tx);
            } else {
                self.binance_writer.subscribe(&interval).await;
                let mut subscribers_hashmap: HashMap<String, Sender<BinanceKline>> = HashMap::new();
                subscribers_hashmap.insert(id, tx);
                intervals.insert(interval, subscribers_hashmap);
            }
        }
    }

    pub async fn unsubscribe(&mut self, id: String, interval: TickInterval) {
        if let Some(intervals) = self.subscriptions.get_mut(BTC_USD) {
            if let Some(subscribers) = intervals.get_mut(&interval) {
                subscribers.remove(&id);
                if subscribers.is_empty() {
                    self.binance_writer.unsubscribe(&interval).await;
                }
            }
        }
    }

    pub async fn broadcast(&mut self, data: BinanceKline, interval: TickInterval) {
        if let Some(intervals) = self.subscriptions.get_mut(BTC_USD) {
            if let Some(subscribers) = intervals.get(&interval) {
                println!("broadcasting to {:?}", subscribers);
                for (_, value) in subscribers {
                    value.send(data.clone()).await.unwrap();
                }
            }
        }
    }

    pub async fn run(mut self) {
        while let Some(data) = self.rx.recv().await {
            println!("recieved {:?}", data);
            match data {
                SubscriptionManagerMessages::Subscribe { id, tx, interval } => {
                    self.subscribe(tx, id, interval).await;
                }
                SubscriptionManagerMessages::Unsubscribe { id, interval } => {
                    self.unsubscribe(id, interval).await;
                }
                SubscriptionManagerMessages::Broadcast { data, interval } => {
                    self.broadcast(data, interval).await
                }
            }
        }
    }

    pub async fn new(
        rx: Receiver<SubscriptionManagerMessages>,
        tx: Sender<SubscriptionManagerMessages>,
    ) -> Self {
        let mut subscriptions = HashMap::new();
        subscriptions.insert(String::from(BTC_USD), HashMap::new());
        let (socket, _) = connect_async(BINANCE_WS_URL)
            .await
            .expect("failed to connect");
        println!("Connected to binance");

        let (sink, stream) = socket.split();

        let binance_writer = BinanceWriter { sink };
        let binance_listner = BinanceListener { stream, tx };

        tokio::spawn(async { binance_listner.listen().await });

        SubscriptionManager {
            subscriptions,
            rx,
            binance_writer,
        }
    }
}
