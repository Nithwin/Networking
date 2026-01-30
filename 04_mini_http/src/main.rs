mod http;

use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use crate::http::{Request, Response};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Mini-HTTP Server listening on 127.0.0.1:8080");

    loop {
        let (mut socket, _) = listener.accept().await?;

        tokio::spawn(async move {
            let mut buffer = [0; 1024];

            // Read the request
            let n = match socket.read(&mut buffer).await {
                Ok(n) if n == 0 => return,
                Ok(n) => n,
                Err(_) => return,
            };

            let raw_request = String::from_utf8_lossy(&buffer[..n]);
            
            // Parse the request
            let response = if let Some(req) = Request::parse(&raw_request) {
                println!("Request: {} {}", req.method, req.path);
                
                match req.path.as_str() {
                    "/" => Response::new(200, "OK", "<h1>Welcome to Mini-HTTP!</h1>"),
                    "/hello" => Response::new(200, "OK", "<h1>Hello World!</h1>"),
                    _ => Response::new(404, "Not Found", "<h1>404 Not Found</h1>"),
                }
            } else {
                Response::new(400, "Bad Request", "Invalid HTTP Request")
            };

            // Write the response
            let response_string = response.to_string();
            if let Err(e) = socket.write_all(response_string.as_bytes()).await {
                eprintln!("Failed to send response: {}", e);
            }
        });
    }
}
