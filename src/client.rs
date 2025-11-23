use hyper::{Body, Client, Method, Request};
use std::error::Error;

/// Send a GET request to our custom protocol server
pub async fn send_get_request(url: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Create a new HTTP client
    let client = Client::new();

    // Build the request
    let req = Request::builder()
        .method(Method::GET)
        .uri(url)
        .header("User-Agent", "Custom-Protocol-Client/1.0")
        .body(Body::empty())?;

    // Send the request
    let res = client.request(req).await?;

    println!("Response Status: {}", res.status());
    println!("Response Headers:");
    for (name, value) in res.headers() {
        println!("  {}: {}", name, value.to_str().unwrap_or("<invalid UTF-8>"));
    }

    // Get the response body
    let body_bytes = hyper::body::to_bytes(res.into_body()).await?;
    let body_str = String::from_utf8_lossy(&body_bytes);
    println!("Response Body:\n{}", body_str);

    Ok(())
}

/// Send a POST request to our custom protocol server
pub async fn send_post_request(url: &str, data: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Create a new HTTP client
    let client = Client::new();

    // Build the request
    let req = Request::builder()
        .method(Method::POST)
        .uri(url)
        .header("User-Agent", "Custom-Protocol-Client/1.0")
        .header("Content-Type", "text/plain")
        .body(Body::from(data.to_string()))?;

    // Send the request
    let res = client.request(req).await?;

    println!("Response Status: {}", res.status());
    println!("Response Headers:");
    for (name, value) in res.headers() {
        println!("  {}: {}", name, value.to_str().unwrap_or("<invalid UTF-8>"));
    }

    // Get the response body
    let body_bytes = hyper::body::to_bytes(res.into_body()).await?;
    let body_str = String::from_utf8_lossy(&body_bytes);
    println!("Response Body:\n{}", body_str);

    Ok(())
}