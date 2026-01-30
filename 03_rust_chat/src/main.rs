use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::broadcast;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    
    // Create a broadcast channel.
    // tx: transmitter, rx: receiver
    let (tx, _rx) = broadcast::channel(10);
    
    println!("Chat Server listening on 127.0.0.1:8080");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        
        // Clone the transmitter for this new task.
        // `tx` is cheap to clone (it's just a handle).
        let tx = tx.clone();
        
        // Create a new receiver for this specific client.
        // This subscribes them to the broadcast channel.
        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            let (reader, mut writer) = socket.split();
            let mut reader = BufReader::new(reader);
            let mut line = String::new();

            loop {
                // tokio::select! allows us to wait on multiple async things at once.
                // Whichever one finishes FIRST will be executed.
                tokio::select! {
                    // 1. Result of reading from the socket (user input)
                    result = reader.read_line(&mut line) => {
                        if result.unwrap() == 0 {
                            break;
                        }
                        
                        // Send message to all subscribers (Broadcast)
                        let msg = format!("{}: {}", addr, line);
                        tx.send((msg, addr)).unwrap();
                        line.clear();
                    }
                    
                    // 2. Result of receiving from the broadcast channel (other messages)
                    result = rx.recv() => {
                        let (msg, other_addr) = result.unwrap();
                        
                        // Don't echo back to sender
                        if addr != other_addr {
                            writer.write_all(msg.as_bytes()).await.unwrap();
                        }
                    }
                }
            }
        });
    }
}
