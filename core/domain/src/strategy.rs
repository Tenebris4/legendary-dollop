use crate::config::{BandConfig, MarketMakerConfig, MIN_SIZE};
use crate::errors::StrategyError;
use crate::orderbook::{CoreOrderBook, Inventory, LimitOrderBook, Order, OrderSide};
use ftlog::warn;
use std::cmp::{PartialEq, min};
use utils::math::abs;

// strategies only handle the logic, execution, as in interacting with clients to place, execute orders is handled by engines
// anything internally, like maintaining state, calculating new orders to place, orders to cancel, is handled by strategies
// tracking positions, inventory, etc is also handled by strategies
pub trait Strategy {
    fn execute_strategy(
        &self,
        live_order_book: LimitOrderBook,
    ) -> Result<StateUpdate, StrategyError>;
    fn process_fills(&mut self, filled_orders: &Vec<Order>);
}

pub struct StateUpdate {
    pub cancellable_orders: Vec<String>,
    pub new_orders: Vec<String>,
}

pub struct MarketMakerStrategy {
    // Add any necessary fields for the SimpleStrategy
    pub inventory: Inventory,
    pub orderbook: CoreOrderBook,
    pub band_config: BandConfig,
    pub market_maker_config: MarketMakerConfig,
    pub last_rebalance_price: Option<f64>,
    pub position: f64, // current position
    pub fund: f64,     // current cash
}

impl PartialEq for OrderSide {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (OrderSide::Buy, OrderSide::Buy) => true,
            (OrderSide::Sell, OrderSide::Sell) => true,
            _ => false,
        }
    }
}

impl MarketMakerStrategy {
    pub fn new(
        inventory: Inventory,
        orderbook: CoreOrderBook,
        band_config: BandConfig,
        market_maker_config: MarketMakerConfig,
    ) -> Self {
        Self {
            inventory,
            orderbook,
            band_config,
            market_maker_config,
            last_rebalance_price: None,
            position: 0.0,
            fund: 0.0,
        }
    }

    fn update_inventory(&mut self, new_inventory: Inventory) {
        todo!()
    }

    fn update_orderbook(&mut self, new_orderbook: CoreOrderBook) {
        todo!()
    }

    fn get_target_price(&self, live_order_book: LimitOrderBook) -> Result<f64, StrategyError> {
        let best_bid = live_order_book.best_bid().ok_or_else(|| {
            StrategyError::OrderBookError("No bids available in the order book".to_string())
        })?;

        let best_ask = live_order_book.best_ask().ok_or_else(|| {
            StrategyError::OrderBookError("No bids available in the order book".to_string())
        })?;

        let bid_volume = live_order_book.bid_volume();
        let ask_volume = live_order_book.ask_volume();
        let total_volume = bid_volume + ask_volume;
        let mid_price = (best_bid.price + best_ask.price) / 2.0;

        if total_volume == 0.0 {
            warn!(
                "Total volume in order book is zero, cannot compute micro price, fallback to mid point"
            );
            return Ok(mid_price);
        }

        match self.market_maker_config.target_price_method {
            crate::config::PriceMethod::MidPrice => Ok(mid_price),
            crate::config::PriceMethod::MicroPrice => {
                Ok((best_bid.price * bid_volume + best_ask.price * ask_volume) / total_volume)
            }
        }
    }

    fn should_rebalance(&self) -> bool {
        if let Some(last_price) = self.last_rebalance_price {
            // Placeholder for actual price comparison logic
            let price_change = (last_price - last_price).abs() / last_price;
            price_change >= self.market_maker_config.rebalance_threshold
        } else {
            true
        }
    }

    fn get_cancellable_orders(&self, target_price: Result<f64, StrategyError>) -> Vec<&Order> {
        let mut cancellable_orders: Vec<&Order> = Vec::new();
        let target_price = match target_price {
            Ok(price) => price,
            Err(_) => return self.orderbook.get_current_orders(),
        };
        let mut inband_orders: Vec<&Order> = self
            .get_inband_orders(target_price)
            .into_iter()
            .collect();

        let mut band_amount = inband_orders.iter().map(|order| order.size).sum::<f64>();

        // cancel out of band orders
        let out_of_band_orders: Vec<&Order> = self
            .orderbook
            .get_current_orders()
            .into_iter()
            .filter(|order| !inband_orders.contains(order))
            .collect();

        cancellable_orders.extend(out_of_band_orders);
        inband_orders.sort_by(|ord_a, ord_b| ord_a.size.total_cmp(&ord_b.size));

        // get excessive orders
        while band_amount > self.market_maker_config.band_config.max_amount {
            if let Some(order) = inband_orders.pop() {
                cancellable_orders.push(order);
                band_amount -= order.size;
            } else {
                break;
            }
        }

        cancellable_orders
    }

    fn get_inband_orders(&self, target_price: f64) -> Vec<&Order> {
        let min_price = target_price - self.band_config.max_margin;
        let max_price = target_price - self.band_config.min_margin;
        self.orderbook
            .current_orders
            .iter()
            .filter(|order| {
                let price = order.1.price;
                let price_diff = (price - target_price).abs();
                min_price < price_diff && price_diff < max_price
            })
            .map(|order| order.1)
            .collect()
    }

    fn get_new_orders(&self, target_price: Result<f64, StrategyError>) -> Vec<Order> {
        let target_price = match target_price {
            Ok(price) => price,
            Err(_) => return vec![],
        };
        let pending_buy_amount: f64 = self
            .orderbook
            .current_orders
            .values()
            .filter(|order| order.side == OrderSide::Buy)
            .map(|order| order.size)
            .sum();

        let pending_sell_amount: f64 = self
            .orderbook
            .current_orders
            .values()
            .filter(|order| order.side == OrderSide::Sell)
            .map(|order| order.size)
            .sum();

        let sell_price = target_price + self.band_config.avg_margin;
        let buy_price = target_price - self.band_config.avg_margin;
        let inband_orders = self.get_inband_orders(target_price);
        let band_amount = inband_orders.iter().map(|order| order.size).sum::<f64>();

        let orders: Vec<Order> = vec![];

        if band_amount < self.market_maker_config.band_config.min_amount {
            let needed_amount = self.market_maker_config.band_config.avg_amount - band_amount;


            let max_sell_size = needed_amount
                .min(self.position)
                .min(self.market_maker_config.max_position + self.position - pending_sell_amount);

            if max_sell_size >= MIN_SIZE {
                // create sell order
                // update positions, etc.
            }
        }

        if band_amount < self.band_config.avg_amount {
            // calculate buy orders

            let max_buy_size = (self.band_config.avg_amount - band_amount).min(self.fund / buy_price).min(
                self.market_maker_config.max_position - (self.position + pending_buy_amount),
            );

            if max_buy_size >= MIN_SIZE {
                // create buy order
                // update positions, etc.
            }
        }

        vec![]
    }
}

impl Strategy for MarketMakerStrategy {
    fn execute_strategy(
        &self,
        live_order_book: LimitOrderBook,
    ) -> Result<StateUpdate, StrategyError> {
        todo!()
    }

    fn process_fills(&mut self, filled_orders: &Vec<Order>) {
        todo!()
    }
}
