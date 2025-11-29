use crate::types::Order;
use alloy_primitives::{Address, U256, hex};
use alloy_sol_types::{eip712_domain, SolStruct};
use std::str::FromStr;

#[tokio::test]
async fn test_debug_hashes() {
    let salt = U256::from(123456789);
    let maker = Address::from_str("0x7E5F4552091A69125d5DfCb7b8C2659029395Bdf").unwrap();
    let signer = Address::from_str("0x7E5F4552091A69125d5DfCb7b8C2659029395Bdf").unwrap();
    let taker = Address::from_str("0x0000000000000000000000000000000000000000").unwrap();
    let token_id = U256::from(999999);
    let maker_amount = U256::from(1000000);
    let taker_amount = U256::from(500000);
    let expiration = U256::from(1700000000);
    let nonce = U256::from(1);
    let fee_rate_bps = U256::from(0);
    let side = 0;
    let signature_type = 1;

    let order = Order {
        salt,
        maker,
        signer,
        taker,
        tokenId: token_id,
        makerAmount: maker_amount,
        takerAmount: taker_amount,
        expiration,
        nonce,
        feeRateBps: fee_rate_bps,
        side,
        signatureType: signature_type,
    };

    let domain = eip712_domain! {
        name: "Polymarket CTF Exchange".to_string(),
        version: "1".to_string(),
        chain_id: 80002,
        verifying_contract: Address::from_str("0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E").unwrap(),
    };

    println!("Order Type String: {}", Order::eip712_encode_type());
    println!("Domain Separator Hash: {}", hex::encode(domain.hash_struct()));
    println!("Order Struct Hash: {}", hex::encode(order.eip712_hash_struct()));
    println!("Signable Bytes Hash (Digest): {}", hex::encode(order.eip712_signing_hash(&domain)));
}
