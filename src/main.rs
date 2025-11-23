mod protocol;
mod server;
mod client;

use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("Custom Web Protocol Implementation in Rust");
    println!("Choose an option:");
    println!("1. Start server");
    println!("2. Send GET request");
    println!("3. Send POST request");

    // For demonstration purposes, we'll just start the server
    // In a real application, you would implement user input handling
    
    // Define the address to bind the server to
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("\nStarting custom protocol server on http://{}...", addr);

    // Start the server (this will run indefinitely)
    server::start_server(addr).await?;

    Ok(())
}