#!/usr/bin/env bash
cargo run --bin server &
cargo run --bin batcher &
cargo run --bin poller &
cargo run --bin ws &
wait
