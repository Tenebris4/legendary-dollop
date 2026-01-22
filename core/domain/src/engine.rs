use crate::errors::EngineError;
use crate::strategy::Strategy;
use crate::traits::clients::ClobClient;

const TOKEN_ID: &str =
    "16419649354067298412736919830777830730026677464626899811394461690794060330642";

pub trait Engine {
    async fn on_tick(&self, strategy: &mut impl Strategy) -> Result<(), EngineError>;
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
    async fn on_tick(&self, strategy: &mut impl Strategy) -> Result<(), EngineError> {
        // Implementation of the market-making engine execution logic
        // This is a placeholder for the actual logic
        loop {
            let live_order_book = &self.clob_client.get_live_orderbook(TOKEN_ID)?;
            let (cancellable_orders, new_orders) = strategy
                .execute_strategy(live_order_book)
                .expect("Strategy execution failed");

            strategy.log_entry(live_order_book);
        }
    }
}
