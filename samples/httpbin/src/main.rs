use std::sync::Arc;

use kiota_abstractions::AnonymousAuthenticationProvider;
use kiota_http_reqwest::ReqwestRequestAdapter;
use kiota_serialization_json::JsonSerializationWriterFactory;

use httpbin_sample::httpbin_client::HttpbinClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Kiota Rust SDK — httpbin.org Demo ===\n");

    // Create the request adapter and client
    let adapter = ReqwestRequestAdapter::new(
        Box::new(AnonymousAuthenticationProvider),
        Box::new(JsonSerializationWriterFactory),
    );
    let adapter = Arc::new(adapter) as Arc<dyn kiota_abstractions::RequestAdapter + Send + Sync>;
    let client = HttpbinClient::new(adapter);

    // 1. GET /ip — returns your public IP address
    println!("--- GET /ip ---");
    match client.ip().get(None).await {
        Ok(Some(ip)) => println!("  Your IP: {:?}", ip.origin),
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 2. GET /uuid — returns a random UUID
    println!("\n--- GET /uuid ---");
    match client.uuid().get(None).await {
        Ok(Some(resp)) => println!("  UUID: {:?}", resp.uuid),
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 3. GET /user-agent — returns the user-agent header
    println!("\n--- GET /user-agent ---");
    match client.user_agent().get(None).await {
        Ok(Some(resp)) => println!("  User-Agent: {:?}", resp.additional_data),
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 4. GET /headers — returns all request headers
    println!("\n--- GET /headers ---");
    match client.headers().get(None).await {
        Ok(Some(resp)) => println!("  Headers: {:?}", resp.additional_data),
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 5. GET /get — returns full request info (note: method is get_path due to keyword conflict)
    println!("\n--- GET /get ---");
    match client.get_path().get(None).await {
        Ok(Some(resp)) => {
            println!("  Origin: {:?}", resp.origin);
            println!("  URL:    {:?}", resp.url);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 6. DELETE /delete — test DELETE method
    println!("\n--- DELETE /delete ---");
    match client.delete_path().delete(None).await {
        Ok(Some(resp)) => {
            println!("  Origin: {:?}", resp.origin);
            println!("  URL:    {:?}", resp.url);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    println!("\n=== All httpbin tests complete! ===");
    Ok(())
}
