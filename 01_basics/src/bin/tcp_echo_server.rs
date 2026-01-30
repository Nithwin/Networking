use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 512]; // Create a buffer to hold the data
    
    // Read from the stream
    while let Ok(bytes_read) = stream.read(&mut buffer) {
        if bytes_read == 0 {
            // Connection closed
            return;
        }

        // Write back to the stream (Echo)
        stream.write_all(&buffer[..bytes_read]).unwrap();
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");

    // The `incoming()` method gives us an iterator over new connections.
    // This is a blocking iterator. It waits here until a client connects.
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New connection: {}", stream.peer_addr().unwrap());
                
                // CRITICAL: We spawn a new thread for each client.
                // If we didn't do this, we could only talk to one client at a time!
                // This is called "Thread-per-connection" model.
                thread::spawn(move || {
                    handle_client(stream);
                });
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }
    Ok(())
}
