use fastnum::UD256;
use crate::config::{BandConfig, MarketMakerConfig};
use crate::errors::StrategyError;
use crate::orderbook::{CoreOrderBook, Inventory, Order};

// strategies only handle the logic, execution, as in interacting with clients to place, execute orders is handled by engines
// anything internally, like maintaining state, calculating new orders to place, orders to cancel, is handled by strategies
// tracking positions, inventory, etc is also handled by strategies
pub trait Strategy {
    fn execute_strategy(&self) -> Result<StateUpdate, StrategyError>;
    fn process_fills(&mut self, filled_orders: &Vec<Order>);
}

pub struct StateUpdate {
    pub cancellable_orders: Vec<Order>,
    pub new_orders: Vec<Order>,
}

pub struct MarketMakerStrategy {
    // Add any necessary fields for the SimpleStrategy
    pub inventory: Inventory,
    pub orderbook: CoreOrderBook,
    pub band_config: BandConfig,
    pub market_maker_config: MarketMakerConfig
}

impl MarketMakerStrategy {
    pub fn new(
        inventory: Inventory,
        orderbook: CoreOrderBook,
        band_config: BandConfig,
        market_maker_config: MarketMakerConfig
    ) -> Self {
        Self {
            inventory,
            orderbook,
            band_config,
            market_maker_config
        }
    }

    fn update_inventory(&mut self, new_inventory: Inventory) {
        todo!()
    }

    fn update_orderbook(&mut self, new_orderbook: CoreOrderBook) {
        todo!()
    }

    fn get_new_orders(&self) -> Vec<Order> {
        todo!()
    }

    fn get_cancellable_orders(&self) -> Vec<Order> {
        todo!()
    }

    fn get_target_price(&self) -> UD256 {
        todo!()
    }

    fn should_rebalance(&self) -> bool {
        todo!()
    }
}

impl Strategy for MarketMakerStrategy {
    fn execute_strategy(&self) -> Result<StateUpdate, StrategyError> {
        todo!()
    }

    fn process_fills(&mut self, filled_orders: &Vec<Order>) {
        todo!()
    }
}