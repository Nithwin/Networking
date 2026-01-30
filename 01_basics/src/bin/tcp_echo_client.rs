use std::io::{Read, Write};
use std::net::TcpStream;
use std::str;

fn main() -> std::io::Result<()> {
    match TcpStream::connect("127.0.0.1:7878") {
        Ok(mut stream) => {
            println!("Connected to server!");

            let msg = "Hello from Client!";
            stream.write(msg.as_bytes())?;
            println!("Sent: {}", msg);

            let mut buffer = [0; 512];
            // Read the response from the server.
            // This waits until the server sends something back.
            let bytes_read = stream.read(&mut buffer)?;
            
            // Convert the raw bytes back into a String so we can read it.
            let response = str::from_utf8(&buffer[..bytes_read]).unwrap();
            println!("Received: {}", response);
        }
        Err(e) => {
            println!("Failed to connect: {}", e);
        }
    }
    Ok(())
}
