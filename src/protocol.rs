use bytes::Bytes;
use http::{Request, Response, StatusCode};
use std::collections::HashMap;

/// Custom protocol message structure
#[derive(Debug, Clone)]
pub struct ProtocolMessage {
    pub header: HashMap<String, String>,
    pub body: Bytes,
}

impl ProtocolMessage {
    /// Create a new protocol message
    pub fn new() -> Self {
        ProtocolMessage {
            header: HashMap::new(),
            body: Bytes::new(),
        }
    }

    /// Add a header to the message
    pub fn add_header(&mut self, key: String, value: String) {
        self.header.insert(key, value);
    }

    /// Set the body of the message
    pub fn set_body(&mut self, body: Bytes) {
        self.body = body;
    }

    /// Get a header value
    pub fn get_header(&self, key: &str) -> Option<&String> {
        self.header.get(key)
    }
}

/// Custom protocol handler
pub struct ProtocolHandler;

impl ProtocolHandler {
    /// Process an incoming request and generate a response
    pub async fn handle_request(req: Request<Bytes>) -> Result<Response<Bytes>, Box<dyn std::error::Error + Send + Sync>> {
        // Extract information from the request
        let method = req.method().clone();
        let uri = req.uri().clone();
        let headers = req.headers().clone();
        let body = req.into_body();

        println!("Received {} request for {}", method, uri);

        // Create our custom protocol message
        let mut protocol_msg = ProtocolMessage::new();
        protocol_msg.add_header("method".to_string(), method.to_string());
        protocol_msg.add_header("uri".to_string(), uri.to_string());
        protocol_msg.add_header("protocol-version".to_string(), "custom-1.0".to_string());
        
        // Copy HTTP headers to our protocol
        for (name, value) in headers.iter() {
            protocol_msg.add_header(name.to_string(), value.to_str().unwrap_or("").to_string());
        }
        
        protocol_msg.set_body(body);

        // Process based on the method
        let response = match method {
            http::Method::GET => Self::handle_get(protocol_msg).await?,
            http::Method::POST => Self::handle_post(protocol_msg).await?,
            _ => {
                let mut resp = Response::builder()
                    .status(StatusCode::METHOD_NOT_ALLOWED)
                    .body(Bytes::from("Method not allowed"))?;
                resp.headers_mut().insert("Content-Type", "text/plain".parse()?);
                resp.headers_mut().insert("X-Protocol", "custom-1.0".parse()?);
                resp
            }
        };

        Ok(response)
    }

    /// Handle GET requests
    async fn handle_get(msg: ProtocolMessage) -> Result<Response<Bytes>, Box<dyn std::error::Error + Send + Sync>> {
        let uri = msg.get_header("uri").unwrap_or(&"unknown".to_string()).clone();
        
        let response_body = format!(
            "Custom Protocol Response\nURI: {}\nProtocol Version: {}\n\nWelcome to our custom web protocol implementation!",
            uri,
            msg.get_header("protocol-version").unwrap_or(&"unknown".to_string())
        );

        let mut resp = Response::builder()
            .status(StatusCode::OK)
            .body(Bytes::from(response_body))?;
            
        resp.headers_mut().insert("Content-Type", "text/plain".parse()?);
        resp.headers_mut().insert("X-Protocol", "custom-1.0".parse()?);
        resp.headers_mut().insert("Server", "Rust-Custom-Protocol/1.0".parse()?);
        
        Ok(resp)
    }

    /// Handle POST requests
    async fn handle_post(msg: ProtocolMessage) -> Result<Response<Bytes>, Box<dyn std::error::Error + Send + Sync>> {
        let body_content = String::from_utf8_lossy(&msg.body);
        
        let response_body = format!(
            "Custom Protocol POST Response\nReceived data: {}\nProtocol Version: {}",
            body_content,
            msg.get_header("protocol-version").unwrap_or(&"unknown".to_string())
        );

        let mut resp = Response::builder()
            .status(StatusCode::OK)
            .body(Bytes::from(response_body))?;
            
        resp.headers_mut().insert("Content-Type", "text/plain".parse()?);
        resp.headers_mut().insert("X-Protocol", "custom-1.0".parse()?);
        resp.headers_mut().insert("Server", "Rust-Custom-Protocol/1.0".parse()?);
        
        Ok(resp)
    }
}