use crate::{AppState, responder::ResponderActorMessage, stream::EnqueuePlaceOrder};
use actix_web::{HttpRequest, HttpResponse, Responder, get, web};
use common::{PlaceOrderParams, RequestStreamItem};
use snowflake::ProcessUniqueId;
use tokio::sync::oneshot;

#[get("/order/place")]
pub async fn place_order(
    query: web::Query<PlaceOrderParams>,
    data: web::Data<AppState>,
) -> impl Responder {
    let request_id = ProcessUniqueId::new().to_string();
    let request_stream_item = RequestStreamItem {
        request_id: request_id.clone(),
        data: query.into_inner(),
    };
    data.enqueue_request_tx
        .send(EnqueuePlaceOrder::Enqueue(request_stream_item))
        .await
        .unwrap();

    let (tx, rx) = oneshot::channel();
    data.responder_actor_tx
        .send(ResponderActorMessage::AddItem {
            request_id: request_id.clone(),
            tx,
        })
        .await
        .unwrap();

    match rx.await {
        Ok(value) => {
            let json_response = serde_json::json!(value);
            HttpResponse::Ok().body(json_response.to_string())
        }
        Err(err) => HttpResponse::InternalServerError().body(format!("{err}")),
    }

    // put the request in the queue
    // create a one shot channel
    // send it's transmittor to responder_actor
    // queue item is processed
    // wait for singal from responder_actor
}
