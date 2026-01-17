use crate::clients::ClobClient;
use crate::errors::EngineError;
use crate::strategy::Strategy;

const TOKEN_ID: &str = "123";

pub trait Engine {
    fn on_tick(&self, strategy: &mut impl Strategy) -> Result<(), EngineError>;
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
    fn on_tick(&self, strategy: &mut impl Strategy) -> Result<(), EngineError> {
        // Implementation of the market-making engine execution logic
        // This is a placeholder for the actual logic
        loop {
            let live_order_book = self.clob_client.get_live_orderbook(TOKEN_ID)?;
            strategy.execute_strategy(live_order_book).expect("TODO: panic message");
        }
    }
}
