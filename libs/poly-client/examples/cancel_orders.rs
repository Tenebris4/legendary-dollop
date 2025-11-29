use clap::Parser;
use dotenvy::dotenv;
use poly_client::client::ClobClient;
use poly_client::types::ApiCreds;
use std::env;
use tokio;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// List of order IDs to cancel
    #[arg(short, long, value_delimiter = ',', num_args = 1..)]
    ids: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    env_logger::init();
    let args = Args::parse();

    if args.ids.is_empty() {
        println!("No order IDs provided. Usage: cargo run --example cancel_orders -- --ids <id1>,<id2>");
        return Ok(());
    }

    let host = env::var("POLY_HOST").expect("POLY_HOST must be set");
    let chain_id = env::var("POLY_CHAIN_ID").map(|s| s.parse::<u64>().ok()).ok().flatten();
    let key = env::var("POLY_KEY").ok();
    
    let api_key = env::var("POLY_API_KEY").ok();
    let secret = env::var("POLY_API_SECRET").ok();
    let passphrase = env::var("POLY_PASSPHRASE").ok();

    let creds = if let (Some(api_key), Some(secret), Some(passphrase)) = (api_key, secret, passphrase) {
        Some(ApiCreds {
            api_key,
            secret,
            passphrase,
        })
    } else {
        None
    };

    let client = ClobClient::new(
        host,
        chain_id,
        key,
        creds,
        None,
        None,
    );

    println!("Cancelling orders: {:?}", args.ids);
    let response = client.cancel_orders(args.ids).await?;
    println!("Response: {:?}", response);

    Ok(())
}
