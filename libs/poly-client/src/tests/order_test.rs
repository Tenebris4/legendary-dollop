use crate::{
    client::ClobClient
    ,
    types::{OrderArgs, PartialCreateOrderOptions},
};
use alloy_primitives::Address;
use std::env;

#[tokio::test]
async fn test_create_order() {
    dotenvy::dotenv().ok();
    // THIS IS A DUMMY PRIVATE KEY
    // REPLACE WITH YOUR OWN FOR TESTING
    let key = env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set");
    let token_id = "63099584499166723696938912801834245359789884653808158281242893092101276172908".to_string();

    let host = "https://clob.polymarket.com".to_string();
    let chain_id = Some(137);
    let funder = "0x42b93051a475D399665D063F94713CAA3B231187";
    let mut client = ClobClient::new(host, chain_id, Some(key), None, None, Some(funder));

    let creds = client.create_or_derive_api_key(0).await.expect("Expect getting creds");
    client.set_api_creds(Some(creds));

    let order_args = OrderArgs {
        token_id,
        price: 0.1,
        size: 1.0,
        side: "BUY".to_string(),
        taker: Address::ZERO,
        expiration: 0,
        nonce: 0,
        fee_rate_bps: 0,
    };

    let options = PartialCreateOrderOptions {
        tick_size: Some("0.01".to_string()),
        neg_risk: Some(false),
    };

    let result = client.create_order(order_args, Some(options)).await;

    assert!(result.is_ok());

    let signed_order = result.unwrap();
    println!("Signed order created successfully: {:?}", signed_order);
}
