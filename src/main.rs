use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

mod resp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:6380").await?;
    println!("Shardis starting...");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("new connection accepted from: {}", addr);

        // Spawn a new concurrent task for each client so the server keeps accepting new ones
        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];

            loop {
                let n: usize = match socket.read(&mut buffer).await {
                    Ok(0) => {
                        println!("Client {} disconnected:", addr);
                        break;
                    }
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("Failed to read from socker: {}", e);
                        break;
                    }
                };
                
                // Print the bytes as str of utf8
                println!(
                    "Read {} bytes from {} and data {:?}",
                    n,
                    addr,
                    std::str::from_utf8(&buffer[..n])
                );

                let parsed_value: Vec<String> = match resp::parse(&buffer[..n]) {
                    Some(value) => value,
                    None => {
                        eprintln!("Invalid RESP from: {}", addr);
                        continue;
                    }
                };

                println!("Parsed value from the resp: {:?}", parsed_value);

                // Write towards the TCP connection
                let reply: &[u8] = if parsed_value[0].eq_ignore_ascii_case("command") {
                    b"*0\r\n"          // empty array: "I have no docs for you", and redis-cli is fine with it
                } else {
                    b"+PONG\r\n"       // valid RESP simple string
                };

                match socket.write_all(reply).await {
                    Ok(()) => {
                        println!("Success write to socket: {}", addr);
                    },
                    Err(e) => {
                        eprintln!("Failed to write to socket: {}", e);
                        break;
                    }
                }
            }
        });
    }
}
