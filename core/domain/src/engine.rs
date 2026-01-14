use ftlog::{info, log, logger};
use crate::clients::ClobClient;
use crate::errors::EngineError;
use crate::strategy::Strategy;

pub trait Engine {
    fn execute(&self, strategy: &impl Strategy) -> Result<(), EngineError>;
}

pub struct MarketMakerEngine<C: ClobClient> {
    // Add any necessary fields for the MarketMakerEngine
    pub clob_client: C,
}

impl<C: ClobClient> MarketMakerEngine<C> {
    pub fn new(clob_client: C) -> Self {
        Self { clob_client }
    }
}

impl<C: ClobClient> Engine for MarketMakerEngine<C> {
    fn execute(&self, strategy: &impl Strategy) -> Result<(), EngineError> {
        // Implementation of the market-making engine execution logic
        // This is a placeholder for the actual logic
        loop {
            strategy.execute_strategy().expect("TODO: panic message");
        }
    }
}
