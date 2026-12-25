use std::{
    env, io,
    net::{Ipv4Addr, SocketAddrV4},
    path::Path,
};
use storyloom_sync::{Store, SyncService};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or("usage: storyloom-sync DATABASE [PORT]")?;
    let port = args
        .next()
        .map(|s| s.parse::<u16>())
        .transpose()?
        .unwrap_or(8467);
    if args.next().is_some() {
        return Err("usage: storyloom-sync DATABASE [PORT]".into());
    }
    let token = env::var("STORYLOOM_SYNC_TOKEN")
        .map_err(|_| "set STORYLOOM_SYNC_TOKEN to a generated 64-digit hexadecimal token")?;
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid sync token; use 64 hexadecimal digits".into());
    }
    let app = SyncService::new(
        Store::open(Path::new(&path))
            .map_err(|_| io::Error::other("cannot open checkpoint database"))?,
        token,
    )
    .map_err(|_| io::Error::other("invalid sync token; use 64 hexadecimal digits"))?
    .router();
    let listener =
        tokio::net::TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)).await?;
    println!("Storyloom local sync: {}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
