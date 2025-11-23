use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server};
use std::convert::Infallible;
use std::net::SocketAddr;

use crate::protocol::ProtocolHandler;

/// Start the custom protocol server
pub async fn start_server(addr: SocketAddr) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Create a service that handles incoming requests
    let make_svc = make_service_fn(|_conn| async {
        Ok::<_, Infallible>(service_fn(handle_request))
    });

    // Create the server
    let server = Server::bind(&addr).serve(make_svc);

    println!("Custom protocol server running on http://{}", addr);

    // Run the server
    if let Err(e) = server.await {
        eprintln!("Server error: {}", e);
    }

    Ok(())
}

/// Handle incoming requests using our custom protocol
async fn handle_request(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    // Convert Body to Bytes for our protocol
    let (parts, body) = req.into_parts();
    let bytes = hyper::body::to_bytes(body).await.unwrap_or_default();
    let req_with_bytes = Request::from_parts(parts, bytes);

    // Process with our custom protocol handler
    match ProtocolHandler::handle_request(req_with_bytes).await {
        Ok(response) => {
            // Convert back to hyper Response with Body
            let (parts, body) = response.into_parts();
            let hyper_response = Response::from_parts(parts, Body::from(body));
            Ok(hyper_response)
        }
        Err(e) => {
            eprintln!("Error handling request: {}", e);
            Ok(Response::builder()
                .status(500)
                .body(Body::from("Internal Server Error"))
                .unwrap())
        }
    }
}