use std::net::UdpSocket;
use std::str;

fn main() -> std::io::Result<()> {
    // Bind to the port we expect to receive data on
    let socket = UdpSocket::bind("127.0.0.1:8080")?;
    println!("Listening on UDP 127.0.0.1:8080");

    let mut buffer = [0; 512];

    loop {
        // recv_from returns the number of bytes and the source address
        let (amt, src) = socket.recv_from(&mut buffer)?;
        
        let received = str::from_utf8(&buffer[..amt]).unwrap_or("<Invalid UTF-8>");
        println!("Received '{}' from {}", received, src);
    }
}
