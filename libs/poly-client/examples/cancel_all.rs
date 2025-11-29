use dotenvy::dotenv;
use poly_client::client::ClobClient;
use poly_client::types::ApiCreds;
use std::env;
use tokio;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    env_logger::init();

    let host = env::var("POLY_HOST").expect("POLY_HOST must be set");
    let chain_id = env::var("CHAIN_ID").map(|s| s.parse::<u64>().ok()).ok().flatten();
    let key = env::var("PRIVATE_KEY").ok();

    let mut client = ClobClient::new(
        host,
        chain_id,
        key,
        None,
        None,
        None,
    );

    let creds = client.create_or_derive_api_key(0).await?;
    client.set_api_creds(
        Some(creds)
    );

    println!("Cancelling all orders...");
    let response = client.cancel_all().await?;
    println!("Response: {:?}", response);

    Ok(())
}
