use crate::batcher::Batcher;
use common::BinanceKline;
use tokio::sync::mpsc::{self, Receiver, Sender};

pub mod batcher;

#[tokio::main]
async fn main() {
    let mut batcher = Batcher::new().await;
    batcher.initialize().await;
}
