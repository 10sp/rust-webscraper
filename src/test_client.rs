use hyper::{Body, Client, Method, Request};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    // Wait a moment for the server to start
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    // Test GET request
    println!("=== Testing GET Request ===");
    test_get_request().await?;
    
    // Test POST request
    println!("\n=== Testing POST Request ===");
    test_post_request().await?;
    
    Ok(())
}

async fn test_get_request() -> Result<(), Box<dyn Error + Send + Sync>> {
    // Create a new HTTP client
    let client = Client::new();

    // Build the request
    let req = Request::builder()
        .method(Method::GET)
        .uri("http://127.0.0.1:3000/")
        .header("User-Agent", "Test-Client/1.0")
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

async fn test_post_request() -> Result<(), Box<dyn Error + Send + Sync>> {
    // Create a new HTTP client
    let client = Client::new();

    // Build the request
    let req = Request::builder()
        .method(Method::POST)
        .uri("http://127.0.0.1:3000/test")
        .header("User-Agent", "Test-Client/1.0")
        .header("Content-Type", "text/plain")
        .body(Body::from("Hello, Custom Protocol!"))?;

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