use std::collections::HashMap;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
}

impl Request {
    // A very simple HTTP parser. 
    // Real implementations are much more robust and handle partial reads, chunked encoding, etc.
    pub fn parse(raw: &str) -> Option<Self> {
        let mut lines = raw.lines();
        
        // 1. Parse Request Line: "GET / HTTP/1.1"
        let request_line = lines.next()?;
        let mut parts = request_line.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();
        
        // 2. Parse Headers
        let mut headers = HashMap::new();
        
        for line in lines {
            if line.trim().is_empty() { break; } // End of headers is marked by an empty line
            
            if let Some((key, value)) = line.split_once(':') {
                headers.insert(key.trim().to_string(), value.trim().to_string());
            }
        }
        
        Some(Request { method, path, headers })
    }
}

pub struct Response {
    pub status_code: u16,
    pub status_text: String,
    pub body: String,
}

impl Response {
    pub fn new(status_code: u16, status_text: &str, body: &str) -> Self {
        Response {
            status_code,
            status_text: status_text.to_string(),
            body: body.to_string(),
        }
    }
    
    pub fn to_string(&self) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Length: {}\r\n\r\n{}",
            self.status_code, self.status_text, self.body.len(), self.body
        )
    }
}
