use std::sync::Arc;

use kiota_abstractions::AnonymousAuthenticationProvider;
use kiota_http_reqwest::ReqwestRequestAdapter;
use kiota_serialization_json::JsonSerializationWriterFactory;

use petstore_sample::pet_store_client::PetStoreClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Kiota Rust SDK — Petstore Demo ===\n");

    // Create the request adapter and client
    let adapter = ReqwestRequestAdapter::new(
        Box::new(AnonymousAuthenticationProvider),
        Box::new(JsonSerializationWriterFactory),
    );
    let adapter = Arc::new(adapter) as Arc<dyn kiota_abstractions::RequestAdapter + Send + Sync>;
    let client = PetStoreClient::new(adapter);

    // 1. GET /pet/{petId} — fetch a specific pet
    println!("--- GET /pet/1 ---");
    match client.pet().by_pet_id(1).get(None).await {
        Ok(Some(pet)) => {
            println!("  Pet ID:   {:?}", pet.id);
            println!("  Name:     {:?}", pet.name);
            println!("  Status:   {:?}", pet.status);
            if let Some(ref cat) = pet.category {
                println!("  Category: {:?}", cat.name);
            }
            if let Some(ref tags) = pet.tags {
                let tag_names: Vec<_> = tags.iter().filter_map(|t| t.name.as_ref()).collect();
                println!("  Tags:     {:?}", tag_names);
            }
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 2. GET /pet/{petId} — another pet
    println!("\n--- GET /pet/2 ---");
    match client.pet().by_pet_id(2).get(None).await {
        Ok(Some(pet)) => {
            println!("  Pet ID:   {:?}", pet.id);
            println!("  Name:     {:?}", pet.name);
            println!("  Status:   {:?}", pet.status);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 3. GET /store/order/{orderId} — fetch an order
    println!("\n--- GET /store/order/1 ---");
    match client.store().order().by_order_id(1).get(None).await {
        Ok(Some(order)) => {
            println!("  Order ID:  {:?}", order.id);
            println!("  Pet ID:    {:?}", order.pet_id);
            println!("  Quantity:  {:?}", order.quantity);
            println!("  Status:    {:?}", order.status);
            println!("  Complete:  {:?}", order.complete);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 4. GET /user/{username} — fetch a user
    println!("\n--- GET /user/user1 ---");
    match client.user().by_username("user1".to_string()).get(None).await {
        Ok(Some(user)) => {
            println!("  User ID:    {:?}", user.id);
            println!("  Username:   {:?}", user.username);
            println!("  Email:      {:?}", user.email);
            println!("  First Name: {:?}", user.first_name);
            println!("  Last Name:  {:?}", user.last_name);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    println!("\n=== All petstore tests complete! ===");
    Ok(())
}
