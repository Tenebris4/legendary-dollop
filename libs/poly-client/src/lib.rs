#![feature(core_float_math)]
extern crate core;

pub mod client;
pub mod config;
pub mod constants;
pub mod endpoints;
pub mod order_builder;
pub mod signer;
pub mod types;
pub mod headers;
pub mod http_helpers;
pub mod rounding;
pub mod utils;
pub use client::ClobClient;
pub use types::{
    ApiCreds, BalanceAllowanceParams, BookParams, CreateOrderOptions, DropNotificationParams,
    MarketOrderArgs, OpenOrderParams, OrderArgs, OrderBookSummary, OrderScoringParams,
    OrdersScoringParams, PartialCreateOrderOptions, PostOrdersArgs, SignedOrder, TradeParams,
};

#[cfg(test)]
mod tests;
