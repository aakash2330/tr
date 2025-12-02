use crate::batcher::Batcher;
use common::BinanceKline;
use tokio::sync::mpsc::{self, Receiver, Sender};

pub mod batcher;

#[tokio::main]
async fn main() {
    let (tx, rx): (Sender<BinanceKline>, Receiver<BinanceKline>) = mpsc::channel(100);
    let mut batcher = Batcher::new(rx).await;
    batcher.initialize().await;
}
