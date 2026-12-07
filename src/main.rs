use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:6380").await?;
    println!("Shardis starting...");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("new connection accepted from: {}", addr);
    }
}
