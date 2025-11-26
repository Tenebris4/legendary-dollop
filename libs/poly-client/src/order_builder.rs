use core::f64::math::round;
use crate::rounding::{decimal_places, round_down, round_normal, round_up, to_token_decimals};
use crate::signer::PolySigner;
use crate::types::{CreateOrderOptions, MarketOrderArgs, OrderArgs, Eip712Order, SignedOrder};
use alloy_primitives::{Address, U256};
use std::collections::HashMap;
use anyhow::Result;
use alloy_sol_types::{eip712_domain, Eip712Domain, SolStruct};
use std::str::FromStr;
use log::debug;

const BUY: &str = "BUY";
const SELL: &str = "SELL";

#[derive(Clone, Copy)]
pub struct RoundConfig {
    price: i32,
    size: i32,
    amount: i32,
}

fn get_rounding_config() -> HashMap<String, RoundConfig> {
    let mut m = HashMap::new();
    m.insert(
        "0.1".to_string(),
        RoundConfig {
            price: 1,
            size: 2,
            amount: 3,
        },
    );
    m.insert(
        "0.01".to_string(),
        RoundConfig {
            price: 2,
            size: 2,
            amount: 4,
        },
    );
    m.insert(
        "0.001".to_string(),
        RoundConfig {
            price: 3,
            size: 2,
            amount: 5,
        },
    );
    m.insert(
        "0.0001".to_string(),
        RoundConfig {
            price: 4,
            size: 2,
            amount: 6,
        },
    );
    m
}

pub struct OrderBuilder {
    signer: PolySigner,
    sig_type: u8,
    funder: Address,
    exchange_address: Address,
}

impl OrderBuilder {
    pub fn new(signer: PolySigner, sig_type: Option<u8>, funder: Option<String>) -> Self {
        let funder_address = if let Some(f) = funder {
            f.parse().unwrap()
        } else {
            signer.address()
        };

        let contract_config = crate::config::get_contract_config(
            signer.get_chain_id(),
            false,
        )
        .expect("Contract config not found for chain ID");

        let exchange_address = contract_config.exchange.parse().unwrap();

        Self {
            signer,
            sig_type: sig_type.unwrap_or(1), // default to email
            funder: funder_address,
            exchange_address,
        }
    }

    pub async fn create_order(
        &self,
        order_args: OrderArgs,
        options: CreateOrderOptions,
    ) -> Result<SignedOrder> {
        let rounding_config = get_rounding_config();
        let round_config = rounding_config
            .get(&options.tick_size)
            .ok_or_else(|| anyhow::anyhow!("Invalid tick size"))?;

        let (side_str, maker_amount_u64, taker_amount_u64) = self.get_order_amounts(
            order_args.side.clone(),
            order_args.size,
            order_args.price,
            round_config,
        );

        let side_u8 = if side_str == crate::constants::BUY {
            0
        } else if side_str == crate::constants::SELL {
            1
        } else {
            return Err(anyhow::anyhow!("Invalid side string: {}", side_str));
        };

        let contract_config = crate::config::get_contract_config(
            self.signer.get_chain_id(),
            options.neg_risk,
        )
            .ok_or_else(|| anyhow::anyhow!("Contract config not found for chain ID"))?;

        let salt = U256::from(rand::random::<u64>());

        let eip712_order = Eip712Order {
            salt,
            maker: self.funder,
            taker: order_args.taker,
            token_id: U256::from_str(&order_args.token_id)?,
            maker_amount: U256::from(maker_amount_u64),
            taker_amount: U256::from(taker_amount_u64),
            side: side_u8,
            fee_rate_bps: U256::from(order_args.fee_rate_bps),
            nonce: U256::from(order_args.nonce),
            signer: self.signer.address(),
            expiration: U256::from(order_args.expiration),
            signature_type: self.sig_type,
        };

        let domain = self.get_domain_seperator();

        let signature = self.signer.sign_typed_data::<Eip712Order>(&eip712_order.eip712_signing_hash(&domain)).await?;
        debug!("Market Order Signature: {:?}", hex::encode(signature.as_bytes()));

        Ok(SignedOrder {
            order: eip712_order,
            signature: hex::encode(signature.as_bytes()),
        })
    }

    pub async fn create_market_order(
        &self,
        order_args: MarketOrderArgs,
        options: CreateOrderOptions,
    ) -> Result<SignedOrder> {
        let rounding_config = get_rounding_config();
        let round_config = rounding_config
            .get(&options.tick_size)
            .ok_or_else(|| anyhow::anyhow!("Invalid tick size"))?;

        let (side_str, maker_amount_u64, taker_amount_u64) = self.get_market_order_amounts(
            order_args.side.clone(),
            order_args.amount,
            order_args.price,
            round_config,
        );

        let side_u8 = if side_str == crate::constants::BUY {
            0
        } else if side_str == crate::constants::SELL {
            1
        } else {
            return Err(anyhow::anyhow!("Invalid side string: {}", side_str));
        };

        let contract_config = crate::config::get_contract_config(
            self.signer.get_chain_id(),
            options.neg_risk,
        )
            .ok_or_else(|| anyhow::anyhow!("Contract config not found for chain ID"))?;

        let salt = U256::from(rand::random::<u64>());

        let eip712_order = Eip712Order {
            salt,
            maker: self.funder,
            taker: order_args.taker,
            token_id: U256::from_str(&order_args.token_id)?,
            maker_amount: U256::from(maker_amount_u64),
            taker_amount: U256::from(taker_amount_u64),
            side: side_u8,
            fee_rate_bps: U256::from(order_args.fee_rate_bps),
            nonce: U256::from(order_args.nonce),
            signer: self.signer.address(),
            expiration: Default::default(), // Market orders typically don't have an expiration
            signature_type: self.sig_type,
        };

        let exchange_address: Address = contract_config.exchange.parse()?;
        let domain = Eip712Domain::new(
            Some("Order".into()),
            Some("1".into()),
            Some(U256::from(self.signer.get_chain_id())),
            Some(exchange_address),
            None,
        );
        let signature = self.signer.sign_typed_data::<Eip712Order>(&eip712_order.eip712_signing_hash(&domain)).await?;

        debug!("Market Order Signature: {:?}", signature);

        Ok(SignedOrder {
            order: eip712_order,
            signature: hex::encode(signature.as_bytes()),
        })
    }

    fn get_order_amounts(
        &self,
        side: String,
        size: f64,
        price: f64,
        round_config: &RoundConfig,
    ) -> (String, u64, u64) {
        let raw_price = round_normal(price, round_config.price);

        if side == BUY {
            let raw_taker_amt = round_down(size, round_config.size);
            let mut raw_maker_amt = raw_taker_amt * raw_price;

            if decimal_places(raw_maker_amt) > round_config.amount {
                raw_maker_amt = round_up(raw_maker_amt, round_config.amount + 4);
                if decimal_places(raw_maker_amt) > round_config.amount {
                    raw_maker_amt = round_down(raw_maker_amt, round_config.amount);
                }
            }

            let maker_amount = to_token_decimals(raw_maker_amt);
            let taker_amount = to_token_decimals(raw_taker_amt);

            (BUY.to_string(), maker_amount, taker_amount)
        } else if side == SELL {
            let raw_maker_amt = round_down(size, round_config.size);
            let mut raw_taker_amt = raw_maker_amt * raw_price;

            if decimal_places(raw_taker_amt) > round_config.amount {
                raw_taker_amt = round_up(raw_taker_amt, round_config.amount + 4);
                if decimal_places(raw_taker_amt) > round_config.amount {
                    raw_taker_amt = round_down(raw_taker_amt, round_config.amount);
                }
            }

            let maker_amount = to_token_decimals(raw_maker_amt);
            let taker_amount = to_token_decimals(raw_taker_amt);

            (SELL.to_string(), maker_amount, taker_amount)
        } else {
            panic!("order_args.side must be 'BUY' or 'SELL'");
        }
    }

    fn get_market_order_amounts(
        &self,
        side: String,
        amount: f64,
        price: f64,
        round_config: &RoundConfig,
    ) -> (String, u64, u64) {
        let raw_price = round_normal(price, round_config.price);

        if side == BUY {
            let raw_maker_amt = round_down(amount, round_config.size);
            let mut raw_taker_amt = raw_maker_amt / raw_price;

            if decimal_places(raw_taker_amt) > round_config.amount {
                raw_taker_amt = round_up(raw_taker_amt, round_config.amount + 4);
                if decimal_places(raw_taker_amt) > round_config.amount {
                    raw_taker_amt = round_down(raw_taker_amt, round_config.amount);
                }
            }

            let maker_amount = to_token_decimals(raw_maker_amt);
            let taker_amount = to_token_decimals(raw_taker_amt);

            (BUY.to_string(), maker_amount, taker_amount)
        } else if side == SELL {
            Self::order_sell(amount, raw_price, round_config)
        } else {
            panic!("order_args.side must be 'BUY' or 'SELL'");
        }
    }

    fn order_sell(amount: f64, raw_price: f64, round_config: &RoundConfig) -> (String, u64, u64) {
        let raw_maker_amt = round_down(amount, round_config.size);
        let mut raw_taker_amt = raw_maker_amt * raw_price;

        if decimal_places(raw_taker_amt) > round_config.amount {
            raw_taker_amt = round_up(raw_taker_amt, round_config.amount + 4);
            if decimal_places(raw_taker_amt) > round_config.amount {
                raw_taker_amt = round_down(raw_taker_amt, round_config.amount);
            }
        }

        let maker_amount = to_token_decimals(raw_maker_amt);
        let taker_amount = to_token_decimals(raw_taker_amt);

        (SELL.to_string(), maker_amount, taker_amount)
    }

    //    def _get_domain_separator(
    //     self, chain_id: int, verifying_contract: str
    // ) -> EIP712Struct:
    //     return make_domain(
    //         name="Polymarket CTF Exchange",
    //         version="1",
    //         chainId=str(chain_id),
    //         verifyingContract=verifying_contract,
    //     )
    fn get_domain_seperator(&self) -> Eip712Domain {
        eip712_domain! {
            name: "Polymarket CTF Exchange".to_string(),
            version: "1".to_string(),
            chain_id: self.signer.get_chain_id(),
            verifying_contract: self.exchange_address,
        }
    }

    fn get_contact_address(&self) -> String {
        self.exchange_address.to_checksum(None)
    }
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
