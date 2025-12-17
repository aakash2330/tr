mod consumer;
mod interval;
mod subscription_manager;
use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, rt, web};
use actix_ws::AggregatedMessage;
use common::BinanceKline;
use futures_util::StreamExt as _;
use snowflake::ProcessUniqueId;
use strum::IntoEnumIterator;
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::{
    interval::TickInterval,
    subscription_manager::{SubscriptionManager, SubscriptionManagerMessages, WsMessage},
};

const BTC_USD: &str = "btc_usd";

struct AppState {
    subscription_manager_tx: Sender<SubscriptionManagerMessages>,
}

async fn ws(
    req: HttpRequest,
    stream: web::Payload,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let (res, mut session, stream) = actix_ws::handle(&req, stream)?;
    let (tx, mut rx): (Sender<BinanceKline>, Receiver<BinanceKline>) = mpsc::channel(100);
    let id = ProcessUniqueId::new();

    let mut stream = stream
        .aggregate_continuations()
        .max_continuation_size(2_usize.pow(20));

    rt::spawn(async move {
        while let Some(msg) = stream.next().await {
            match msg {
                Ok(AggregatedMessage::Text(text)) => {
                    let ws_message: WsMessage = serde_json::from_str(text.as_ref()).unwrap();
                    match ws_message.event.as_ref() {
                        "subscribe" => {
                            data.subscription_manager_tx
                                .send(SubscriptionManagerMessages::Subscribe {
                                    id: id.to_string(),
                                    tx: tx.clone(),
                                    interval: ws_message.data.interval,
                                })
                                .await
                                .unwrap();
                        }
                        "unsubscribe" => {
                            data.subscription_manager_tx
                                .send(SubscriptionManagerMessages::Unsubscribe {
                                    id: id.to_string(),
                                    interval: ws_message.data.interval,
                                })
                                .await
                                .unwrap();
                        }
                        _ => {}
                    };
                }

                Ok(AggregatedMessage::Close(info)) => {
                    if let Some(i) = info {
                        if let Some(desc) = i.description {
                            println!("ws closed due to reason {}", desc);
                        }
                    }

                    for item in TickInterval::iter() {
                        data.subscription_manager_tx
                            .send(SubscriptionManagerMessages::Unsubscribe {
                                id: id.to_string(),
                                interval: item,
                            })
                            .await
                            .unwrap();
                    }
                }
                _ => {}
            }
        }
    });

    rt::spawn(async move {
        while let Some(data) = rx.recv().await {
            let data = serde_json::json! {data};
            let _ = session.text(data.to_string()).await;
        }
    });
    Ok(res)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let (subscription_manager_tx, subscription_manager_rx): (
        Sender<SubscriptionManagerMessages>,
        Receiver<SubscriptionManagerMessages>,
    ) = mpsc::channel(100);

    let (subscription_manager_tx, subscription_manager_rx): (
        Sender<SubscriptionManagerMessages>,
        Receiver<SubscriptionManagerMessages>,
    ) = mpsc::channel(100);

    // fetch data directly from binance

    let subscription_manager =
        SubscriptionManager::new(subscription_manager_rx, subscription_manager_tx.clone()).await;
    tokio::spawn(async {
        subscription_manager.run().await;
    });
    let app_state = web::Data::new(AppState {
        subscription_manager_tx: subscription_manager_tx.clone(),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/ws", web::get().to(ws))
    })
    .bind(("127.0.0.1", 8081))?
    .run()
    .await
}
