use core::f64::math::round;
use alloy_primitives::{Address, U256};
use std::str::FromStr;
use alloy_sol_types::{eip712_domain, Eip712Domain};
use alloy_sol_types::SolStruct;
use crate::types::{Order, OrderData, SignedOrder};
use log::debug;
use crate::config::get_contract_config;
use crate::signer::PolySigner;

pub struct OrderBuiderUtils {
    exchange_address: Address,
    chain_id: u64,
    signer: PolySigner,
}

impl OrderBuiderUtils {
    pub fn new(
        exchange_address: String,
        chain_id: u64,
        signer: PolySigner,
    ) -> Self {
        let address = Address::from_str(&exchange_address).expect("Invalid exchange address");
        Self {
            exchange_address: address,
            chain_id,
            signer
        }
    }

    fn get_domain_seperator(&self) -> Eip712Domain {
        debug!("Getting domain separator with chain ID: {}", self.signer.get_chain_id());
        debug!("Verifying contract address: {:?}", self.exchange_address);

        eip712_domain! {
            name: "Polymarket CTF Exchange".to_string(),
            version: "1".to_string(),
            chain_id: self.signer.get_chain_id(),
            verifying_contract: self.exchange_address,
        }
    }

    pub async fn build_signed_order(&self, data: OrderData) -> Result<SignedOrder, anyhow::Error> {
        let domain = self.get_domain_seperator();
        let salt = U256::from(generate_seed());

        println!("Domain: {:?}", domain.hash_struct());

        let eip712_order = Order {
            salt,
            maker: data.maker,
            signer: data.signer,
            taker: data.taker,
            tokenId: U256::from_str(&data.token_id)?,
            makerAmount: U256::from(data.maker_amount),
            takerAmount: U256::from(data.taker_amount),
            expiration: U256::from(data.expiration),
            nonce: U256::from(data.nonce),
            feeRateBps: U256::from(data.fee_rate_bps),
            side: data.side,
            signatureType: data.signature_type,
        };

        let signature = self.signer.sign_typed_data::<Order>(&eip712_order.eip712_signing_hash(&domain)).await?;

        debug!("Market Order Signature: {:?}", hex::encode(signature.as_bytes()));

        Ok(SignedOrder {
            order: eip712_order,
            signature: prepend_zx(hex::encode(signature.as_bytes())),
        })
    }

}

pub fn prepend_zx(s: String) -> String {
    // append in rust?
    let res = "0x".to_string() + s.as_str();
    res
}

pub fn generate_seed() -> U256 {
    //     now = datetime.now().replace(tzinfo=timezone.utc).timestamp()
    // return round(now * random())
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    let random_value: f64 = rand::random();

    U256::from(round(now * random_value))
}