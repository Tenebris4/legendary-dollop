use crate::order_builder::OrderBuilder;
use crate::signer::Signer;
use crate::types::{OrderArgs, CreateOrderOptions};
use ethers::types::{Address, U256};
use std::str::FromStr;

// Constants from Python test
const PRIVATE_KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const MAKER_ADDRESS: &str = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";
const SALT: u64 = 479249096354;
const CHAIN_ID: u64 = 80002;
// const AMOY_EXCHANGE_ADDRESS: &str = "0xdFE02Eb6733538f8Ea35D585af8DE5958AD99E40"; // Not directly used in this test
// const AMOY_NEG_RISK_EXCHANGE_ADDRESS: &str = "0xC5d563A36AE78145C45a50134d48A1215220f80a"; // Not directly used in this test

// Mock salt generator for deterministic tests
fn mock_salt_generator() -> U256 {
    SALT.into()
}

#[tokio::test]
async fn test_build_signed_order() {
    let signer = Signer::new(PRIVATE_KEY, CHAIN_ID).unwrap();
    let order_builder = OrderBuilder::new(
        signer.clone(),
        None,
        None,
        Some(Box::new(mock_salt_generator)),
    );

    let order_args = OrderArgs {
        token_id: "1234".to_string(),
        price: 0.5,
        size: 100.0,
        side: "BUY".to_string(),
        fee_rate_bps: 100,
        nonce: 0,
        expiration: 0,
        taker: Address::from_str("0x0000000000000000000000000000000000000000").unwrap(),
    };
    let options = CreateOrderOptions {
        tick_size: "0.01".to_string(), // Python test uses default tick size, which is 0.01
        neg_risk: false,
    };

    let signed_order = order_builder.create_order(order_args, options).await.unwrap();

    // Assertions from Python test_build_signed_order
    assert_eq!(signed_order.order.salt, U256::from(SALT));
    assert_eq!(signed_order.order.maker, Address::from_str(MAKER_ADDRESS).unwrap());
    assert_eq!(signed_order.order.signer, Address::from_str(MAKER_ADDRESS).unwrap());
    assert_eq!(signed_order.order.taker, Address::from_str("0x0000000000000000000000000000000000000000").unwrap());
    assert_eq!(signed_order.order.token_id, U256::from(1234));
    assert_eq!(signed_order.order.maker_amount, U256::from(50000000)); // 100 * 0.5 * 10^6
    assert_eq!(signed_order.order.taker_amount, U256::from(100000000)); // 100 * 10^6
    assert_eq!(signed_order.order.expiration, U256::from(0));
    assert_eq!(signed_order.order.nonce, U256::from(0));
    assert_eq!(signed_order.order.fee_rate_bps, U256::from(100));
    assert_eq!(signed_order.order.side, 0); // BUY
    assert_eq!(signed_order.order.signature_type, 0); // EOA

    // The Python test has a hardcoded signature:
    // expected_signature = "0x302cd9abd0b5fcaa202a344437ec0b6660da984e24ae9ad915a592a90facf5a51bb8a873cd8d270f070217fea1986531d5eec66f1162a81f66e026db653bf7ce1c"
    // I need to verify if my Rust generated signature matches this.
    let expected_signature = "0x302cd9abd0b5fcaa202a344437ec0b6660da984e24ae9ad915a592a90facf5a51bb8a873cd8d270f070217fea1986531d5eec66f1162a81f66e026db653bf7ce1c";
    assert_eq!(format!("0x{}", signed_order.signature), expected_signature);
}
