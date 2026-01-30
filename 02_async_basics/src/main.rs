use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Verify that we are using the Tokio TcpListener, not std::net::TcpListener!
    let listener = TcpListener::bind("127.0.0.1:8080").await?;

    println!("Async Server listening on 127.0.0.1:8080");

    loop {
        // .accept().await will suspend this function until a client connects.
        // While suspended, the Tokio runtime can do other work.
        let (mut socket, _) = listener.accept().await?;

        // Spawn a lightweight Tokio task for each client.
        // Unlike std::thread::spawn, this doesn't create a new OS thread.
        tokio::spawn(async move {
            let mut buf = [0; 1024];

            // In a loop, read data from the socket and write the data back.
            loop {
                // Read data into the buffer.
                // .await means "suspend this task" if there is no data yet.
                let n = match socket.read(&mut buf).await {
                    // socket closed
                    Ok(n) if n == 0 => return,
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("failed to read from socket; err = {:?}", e);
                        return;
                    }
                };

                // Write the data back
                if let Err(e) = socket.write_all(&buf[0..n]).await {
                    eprintln!("failed to write to socket; err = {:?}", e);
                    return;
                }
            }
        });
    }
}
