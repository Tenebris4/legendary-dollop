//! Market Maker Core Library
//!
//!
//!

extern crate core;

pub mod marketcore {
    pub mod domain {
        pub mod band_config;
        pub mod config;
        pub mod constants;
        pub mod order;
        pub mod orderbook;
        pub mod inventory;
        pub mod trade;
        pub mod trading_logic;
    }
    pub mod service {
        pub mod market_maker_service;
    }
}

pub mod ports {
    pub mod client_port;
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
