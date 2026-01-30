use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    // We don't "connect" in UDP, we just bind to a port to send from.
    // If we only want to send, we can bind to port 0 (OS chooses random port).
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    
    // The receiver must be listening on this address
    let destination = "127.0.0.1:8080";
    
    let msg = "Hello UDP World!";
    socket.send_to(msg.as_bytes(), destination)?;
    
    println!("Sent '{}' to {}", msg, destination);
    
    Ok(())
}
