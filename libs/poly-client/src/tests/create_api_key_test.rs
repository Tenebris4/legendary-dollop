use std::env;
use log::info;
use crate::client::ClobClient;
use crate::constants::AMOY;

#[tokio::test]
async fn test_create_api_key_mut() {
    dotenvy::dotenv().ok();
    let _ = env_logger::try_init();
    let private_key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");

    let host = env::var("CLOB_API_URL").unwrap_or("https://clob.polymarket.com".to_string());
    let chain_id = Some(AMOY);

    let mut client = ClobClient::new(host, chain_id, Some(private_key), None, None, None);

    let nonce = 0;
    let result = client.create_api_key(nonce).await;
    info!("Created api key {:?}", result);

    if let Err(e) = &result {
        log::error!("Failed to create API key: {}", e);
    }

    assert!(result.is_ok());

    let api_creds = client.get_api_creds();
    assert!(api_creds.is_some());

    let creds = api_creds.unwrap();
    println!("Successfully created API credentials: {:?}", creds);
    assert!(!creds.api_key.is_empty());
    assert!(!creds.api_secret.is_empty());
    assert!(!creds.api_passphrase.is_empty());
}
