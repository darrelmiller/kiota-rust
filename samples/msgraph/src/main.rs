use std::sync::Arc;

use kiota_abstractions::AnonymousAuthenticationProvider;
use kiota_http_reqwest::ReqwestRequestAdapter;
use kiota_serialization_json::JsonSerializationWriterFactory;

use msgraph_sample::graph_client::GraphClient;

fn get_env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

/// Acquire a token using the OAuth 2.0 Device Code flow against Microsoft Entra.
async fn acquire_token_device_code(
    client_id: &str,
    tenant_id: &str,
    scopes: &[&str],
) -> Result<String, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Step 1: Request a device code
    let device_code_url = format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/devicecode",
        tenant_id
    );
    let scope_string = scopes.join(" ");
    let resp: serde_json::Value = client
        .post(&device_code_url)
        .form(&[("client_id", client_id), ("scope", &scope_string)])
        .send()
        .await?
        .json()
        .await?;

    if resp.get("error").is_some() {
        eprintln!("Device code error: {}", serde_json::to_string_pretty(&resp)?);
        return Err(format!("Device code request failed: {}", resp["error_description"].as_str().unwrap_or("unknown")).into());
    }

    let user_code = resp["user_code"]
        .as_str()
        .ok_or("Missing user_code in device code response")?;
    let verification_uri = resp["verification_uri"]
        .as_str()
        .ok_or("Missing verification_uri")?;
    let device_code = resp["device_code"]
        .as_str()
        .ok_or("Missing device_code")?;
    let interval = resp["interval"].as_u64().unwrap_or(5);

    println!("\n╔══════════════════════════════════════════════════════════╗");
    println!("║  To sign in, open a browser and go to:                  ║");
    println!("║  {:<55}║", verification_uri);
    println!("║                                                          ║");
    println!("║  Enter the code: {:<39}║", user_code);
    println!("╚══════════════════════════════════════════════════════════╝\n");
    println!("Waiting for you to authenticate...");

    // Step 2: Poll for the token
    let device_code_url2 = format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/token",
        tenant_id
    );
    let client_id_owned = client_id.to_string();
    let device_code_owned = device_code.to_string();
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;

        let token_resp: serde_json::Value = client
            .post(&device_code_url2)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", &client_id_owned),
                ("device_code", &device_code_owned),
            ])
            .send()
            .await?
            .json()
            .await?;

        if let Some(access_token) = token_resp["access_token"].as_str() {
            println!("✓ Authentication successful!\n");
            return Ok(access_token.to_string());
        }

        let error = token_resp["error"].as_str().unwrap_or("");
        match error {
            "authorization_pending" => continue,
            "slow_down" => {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                continue;
            }
            _ => {
                let desc = token_resp["error_description"]
                    .as_str()
                    .unwrap_or("Unknown error");
                return Err(format!("Authentication failed: {desc}").into());
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Kiota Rust SDK — Microsoft Graph Demo ===");

    let client_id = get_env_or("GRAPH_CLIENT_ID", "");
    let tenant_id = get_env_or("GRAPH_TENANT_ID", "organizations");

    if client_id.is_empty() {
        eprintln!("Error: Set GRAPH_CLIENT_ID environment variable to your Entra app registration client ID.");
        eprintln!("  The app must be a public client with 'Allow device code flow' enabled.");
        eprintln!("  Required delegated permissions: User.Read, Mail.Read");
        eprintln!("");
        eprintln!("Usage:");
        eprintln!("  $env:GRAPH_CLIENT_ID = \"your-client-id\"");
        eprintln!("  $env:GRAPH_TENANT_ID = \"your-tenant-id\"   # optional, defaults to 'organizations'");
        eprintln!("  cargo run -p msgraph-sample");
        return Err("GRAPH_CLIENT_ID not set".into());
    }

    let scopes = &["User.Read", "Mail.Read"];

    // Authenticate with device code flow
    let access_token = acquire_token_device_code(&client_id, &tenant_id, scopes).await?;

    // Create the adapter with a Bearer token auth provider
    let auth_provider = kiota_abstractions::BearerTokenAuthenticationProvider::new(access_token);
    let adapter = ReqwestRequestAdapter::new(
        Box::new(auth_provider),
        Box::new(JsonSerializationWriterFactory),
    );
    let adapter = Arc::new(adapter) as Arc<dyn kiota_abstractions::RequestAdapter + Send + Sync>;
    let client = GraphClient::new(adapter);

    // 1. GET /me — user profile
    println!("--- GET /me ---");
    match client.me().get(None).await {
        Ok(Some(user)) => {
            println!("  Display Name:  {:?}", user.display_name);
            println!("  Email:         {:?}", user.mail);
            println!("  UPN:           {:?}", user.user_principal_name);
            println!("  Job Title:     {:?}", user.job_title);
            println!("  Office:        {:?}", user.office_location);
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    // 2. GET /me/messages — latest 5 emails
    println!("\n--- GET /me/messages (top 5) ---");
    match client.me().messages().get(None).await {
        Ok(Some(messages)) => {
            if let Some(msgs) = &messages.value {
                for (i, msg) in msgs.iter().enumerate().take(5) {
                    let subject = msg.subject.as_deref().unwrap_or("(no subject)");
                    let from_name = msg
                        .from
                        .as_ref()
                        .and_then(|r| r.email_address.as_ref())
                        .and_then(|e| e.name.as_deref())
                        .unwrap_or("Unknown");
                    let is_read = msg.is_read.unwrap_or(false);
                    let read_marker = if is_read { " " } else { "●" };
                    println!("  {read_marker} {}. {subject}", i + 1);
                    println!("      From: {from_name}");
                }
                if msgs.is_empty() {
                    println!("  (no messages)");
                }
            }
        }
        Ok(None) => println!("  (no response body)"),
        Err(e) => println!("  Error: {e}"),
    }

    println!("\n=== Graph demo complete! ===");
    Ok(())
}
