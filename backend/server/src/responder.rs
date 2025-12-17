    use common::ResponseStreamItem;
use std::collections::HashMap;
use tokio::sync::{mpsc::Receiver, oneshot::Sender};

#[derive(Debug)]
pub enum ResponderActorMessage {
    AddItem {
        request_id: String,
        tx: Sender<ResponseStreamItem>,
    },
    SendResponse {
        request_id: String,
        response: ResponseStreamItem,
    },
}

pub struct ResponderActor {
    responder_items: HashMap<String, Sender<ResponseStreamItem>>,
    rx: Receiver<ResponderActorMessage>,
}

impl ResponderActor {
    pub async fn new(rx: Receiver<ResponderActorMessage>) -> Self {
        let responder_items = HashMap::new();
        ResponderActor {
            responder_items,
            rx,
        }
    }

    async fn add_responder_item(&mut self, tx: Sender<ResponseStreamItem>, request_id: String) {
        self.responder_items.insert(request_id, tx);
    }

    async fn send_response(&mut self, request_id: String, response: ResponseStreamItem) {
        if let Some(tx) = self.responder_items.remove(&request_id) {
            let _ = tx.send(response);
        }
    }

    pub fn run(mut self) {
        tokio::spawn(async move {
            while let Some(data) = self.rx.recv().await {
                println!("responder recieved {:?}", data);
                match data {
                    ResponderActorMessage::AddItem { request_id, tx } => {
                        self.add_responder_item(tx, request_id).await;
                    }
                    ResponderActorMessage::SendResponse {
                        request_id,
                        response,
                    } => {
                        self.send_response(request_id, response).await;
                    }
                }
            }
        });
    }
}
