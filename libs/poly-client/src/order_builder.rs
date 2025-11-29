use crate::rounding::{decimal_places, round_down, round_normal, round_up, to_token_decimals};
use crate::signer::PolySigner;
use crate::types::{CreateOrderOptions, MarketOrderArgs, OrderArgs, SignedOrder, OrderData};
use alloy_primitives::Address;
use std::collections::HashMap;
use anyhow::Result;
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
            true,
        )
            .expect("Contract config not found for chain ID");

        debug!("Using exchange address: {:?}", contract_config);

        Self {
            signer,
            sig_type: sig_type.unwrap_or(1), // default to email
            funder: funder_address,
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
        ).ok_or_else(|| anyhow::anyhow!("Contract config not found for chain ID"))?;

        let eip712_order = OrderData {
            maker: self.funder,
            signer: self.signer.address(),
            taker: order_args.taker,
            token_id: order_args.token_id,
            maker_amount: maker_amount_u64,
            taker_amount: taker_amount_u64,
            expiration: order_args.expiration,
            nonce: order_args.nonce,
            fee_rate_bps: order_args.fee_rate_bps,
            side: side_u8,
            signature_type: self.sig_type,
        };

        let order_builder_utils = crate::utils::OrderBuiderUtils::new(
            contract_config.exchange,
            self.signer.get_chain_id(),
            self.signer.clone(),
        );

        order_builder_utils.build_signed_order(eip712_order).await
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
            order_args.price.expect("Price must be set at this point"),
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
        ).ok_or_else(|| anyhow::anyhow!("Contract config not found for chain ID"))?;

        let eip712_order = OrderData {
            maker: self.funder,
            signer: self.signer.address(),
            taker: order_args.taker,
            token_id: order_args.token_id,
            maker_amount: maker_amount_u64,
            taker_amount: taker_amount_u64,
            expiration: 0, // Market orders don't expire
            nonce: order_args.nonce,
            fee_rate_bps: order_args.fee_rate_bps,
            side: side_u8,
            signature_type: self.sig_type,
        };

        let order_builder_utils = crate::utils::OrderBuiderUtils::new(
            contract_config.exchange,
            self.signer.get_chain_id(),
            self.signer.clone(),
        );

        order_builder_utils.build_signed_order(eip712_order).await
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


}


