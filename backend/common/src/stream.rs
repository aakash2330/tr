use redis::aio::ConnectionManager;

pub async fn create_stream(con: &mut ConnectionManager, stream: &str, group: &str) {
    let res: redis::RedisResult<String> = redis::cmd("XGROUP")
        .arg("CREATE")
        .arg(stream)
        .arg(group)
        .arg("$")
        .arg("MKSTREAM")
        .query_async(con)
        .await;

    if let Err(e) = res {
        if !e.to_string().contains("BUSYGROUP") {
            eprintln!("{e}");
        }
    }
}
