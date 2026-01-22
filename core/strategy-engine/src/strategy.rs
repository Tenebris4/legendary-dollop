use log::{error, info, warn};
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;
use domain::config::{BandConfig, MarketMakerConfig, PriceMethod, MIN_SIZE};
use domain::errors::StrategyError;
use domain::logging::LogEntry;
use domain::models::inventory::Inventory;
use domain::models::order::{Order, OrderSide, TokenType};
use domain::traits::orderbuilder::OrderBuilder;
use domain::models::orderbook::LimitOrderBook;

// strategies only handle the logic, execution, as in interacting with clients to place, execute orders is handled by engines
// anything internally, like maintaining state, calculating new orders to place, orders to cancel, is handled by strategies
// tracking positions, inventory, etc is also handled by strategies
pub trait Strategy {
    fn execute_strategy(
        &mut self,
        live_order_book: &LimitOrderBook,
        current_orders: &Rc<HashMap<String, &Order>>
    ) -> Result<(Vec<String>, Vec<Order>), StrategyError>;
    fn process_fills(&mut self, _filled_orders: &Vec<Order>, current_orders: &Rc<HashMap<String, &Order>>);
    fn log_entry(&self, live_order_book: &LimitOrderBook) -> LogEntry;
}

pub struct MarketMakerStrategy<B: OrderBuilder> {
    // Add any necessary fields for the SimpleStrategy
    pub inventory: Inventory,
    pub band_config: BandConfig,
    pub market_maker_config: MarketMakerConfig,
    pub order_builder: B,
}


impl<B: OrderBuilder> MarketMakerStrategy<B> {
    pub fn new(
        inventory: Inventory,
        band_config: BandConfig,
        market_maker_config: MarketMakerConfig,
        builder: B,
    ) -> Self {
        Self {
            inventory,
            band_config,
            market_maker_config,
            order_builder: builder,
        }
    }

    fn get_target_price(&self, live_order_book: &LimitOrderBook) -> Result<f64, StrategyError> {
        info!("Calculating target price...");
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

        let target_price = match self.market_maker_config.target_price_method {
            PriceMethod::MidPrice => mid_price,
            PriceMethod::MicroPrice => {
                (best_bid.price * bid_volume + best_ask.price * ask_volume) / total_volume
            }
        };
        info!("Calculated target price: {}", target_price);
        Ok(target_price)
    }

    fn should_rebalance(&self, target_price: f64) -> bool {
        if let Some(last_price) = self.inventory.last_rebalance_price() {
            let price_change = (target_price - last_price).abs() / last_price;
            let rebalance = price_change >= self.market_maker_config.rebalance_threshold;
            info!(
                "Should rebalance: {} (price_change: {}, threshold: {})",
                rebalance, price_change, self.market_maker_config.rebalance_threshold
            );
            rebalance
        } else {
            info!("Should rebalance: true (no last rebalance price)");
            true
        }
    }

    fn get_cancellable_orders(
        &self,
        target_price: Option<f64>,
        current_orders: &Rc<HashMap<String, &Order>>
    ) -> Vec<String> {
        info!("Getting cancellable orders...");
        let mut cancellable_orders: Vec<String> = Vec::new();
        let _target_price = match target_price {
            Some(price) => price,
            None => {
                info!("No target price, cancelling all existing orders.");
                return Rc::clone(&current_orders).values().map(|o|o.order_id.clone()).collect();
            }
        };

        let mut band_amount = self.get_band_amount(_target_price, current_orders);
        let mut inband_orders: Vec<&Order> = Rc::clone(&current_orders)
            .values()
            .filter(|order| {
                let price_diff = (order.price - _target_price).abs();
                price_diff >= self.band_config.min_margin
                    && price_diff <= self.band_config.max_margin
            }).copied().collect();

        // cancel out of band orders
        let out_of_band_orders: Vec<String> = current_orders
            .values()
            .filter(|order| {
                inband_orders.contains(order)
            }).map(|order| order.order_id.clone())
            .collect();

        if !out_of_band_orders.is_empty() {
            info!(
                "Cancelling {} out of band orders.",
                out_of_band_orders.len()
            );
            cancellable_orders.extend(out_of_band_orders);
        }

        inband_orders.sort_by(|ord_a, ord_b| ord_a.size.total_cmp(&ord_b.size));

        // get excessive orders
        if band_amount > self.market_maker_config.band_config.max_amount {
            info!(
                "In-band amount {} exceeds max_amount {}. Cancelling excessive orders.",
                band_amount, self.market_maker_config.band_config.max_amount
            );
            while band_amount > self.market_maker_config.band_config.max_amount {
                if let Some(order) = inband_orders.pop() {
                    info!(
                        "Cancelling excessive order: id={}, size={}",
                        order.order_id, order.size
                    );
                    cancellable_orders.push(order.order_id.clone());
                    band_amount -= order.size;
                } else {
                    break;
                }
            }
        }

        cancellable_orders
    }

    fn get_band_amount(&self, target_price: f64, current_orders: &Rc<HashMap<String, &Order>>) -> f64 {
            Rc::clone(&current_orders)
            .values()
            .filter(|order| {
                let price_diff = (order.price - target_price).abs();
                price_diff >= self.band_config.min_margin
                    && price_diff <= self.band_config.max_margin
            }).map(|order| order.size).sum()
    }

    fn get_new_orders(&self, target_price: Option<f64>, band_amount: f64, current_orders: Rc<HashMap<String, &Order>>) -> Vec<Order> {
        info!("Getting new orders to place...");
        let target_price = match target_price {
            Some(price) => price,
            None => {
                info!("No target price, so no new orders will be created.");
                return vec![];
            }
        };
        let pending_buy_amount: f64 =
            current_orders
            .values()
            .filter(|order| order.side == OrderSide::Buy)
            .map(|order| order.size)
            .sum();

        let pending_sell_amount: f64 =
            current_orders
            .values()
            .filter(|order| order.side == OrderSide::Sell)
            .map(|order| order.size)
            .sum();

        let sell_price = target_price + self.band_config.avg_margin;
        let buy_price = target_price - self.band_config.avg_margin;

        info!(
            "Current in-band amount: {}. Min amount: {}. Avg amount: {}",
            band_amount,
            self.market_maker_config.band_config.min_amount,
            self.market_maker_config.band_config.avg_amount
        );

        let mut orders: Vec<Order> = vec![];

        if band_amount < self.market_maker_config.band_config.min_amount {
            let needed_amount = self.market_maker_config.band_config.avg_amount - band_amount;

            let max_sell_size = needed_amount.min(self.inventory.position()).min(
                self.market_maker_config.max_position + self.inventory.position()
                    - pending_sell_amount,
            );

            if max_sell_size >= MIN_SIZE {
                info!(
                    "Creating sell order: price={}, size={}",
                    sell_price, max_sell_size
                );
                orders.push(self.order_builder.build_order(
                    sell_price,
                    max_sell_size,
                    None,
                    None,
                    OrderSide::Sell,
                ));
            }
        }

        if band_amount < self.band_config.avg_amount {
            let max_buy_size = (self.band_config.avg_amount - band_amount)
                .min(self.inventory.fund() / buy_price)
                .min(
                    self.market_maker_config.max_position
                        - (self.inventory.position() + pending_buy_amount),
                );

            if max_buy_size >= MIN_SIZE {
                info!(
                    "Creating buy order: price={}, size={}",
                    buy_price, max_buy_size
                );
                orders.push(self.order_builder.build_order(
                    buy_price,
                    max_buy_size,
                    None,
                    None,
                    OrderSide::Buy,
                ));
            }
        }

        orders
    }

    fn get_mid_price(&self, live_order_book: &LimitOrderBook) -> Result<f64, StrategyError> {
        info!("Calculating target price...");
        let best_bid = live_order_book.best_bid().ok_or_else(|| {
            StrategyError::OrderBookError("No bids available in the order book".to_string())
        })?;

        let best_ask = live_order_book.best_ask().ok_or_else(|| {
            StrategyError::OrderBookError("No bids available in the order book".to_string())
        })?;

        Ok((best_bid.price + best_ask.price) / 2.0)
    }
}

impl<B: OrderBuilder> Strategy for MarketMakerStrategy<B> {
    fn execute_strategy(
        &mut self,
        live_order_book: &LimitOrderBook,
        current_orders: &Rc<HashMap<String, &Order>>
    ) -> Result<(Vec<String>, Vec<Order>), StrategyError> {
        info!("Executing strategy...");
        let target_price = self.get_target_price(live_order_book);

        if let Err(e) = &target_price {
            error!("Failed to get target price: {}", e);
            return Err(e.clone());
        }
        let target_price = target_price.unwrap();

        let should_rebalance = self.should_rebalance(target_price);

        if !should_rebalance {
            info!("No rebalance needed. Skipping order updates.");
            return Ok((vec![], vec![]));
        }

        let band_amount: f64 = self.get_band_amount(target_price, current_orders);

        let cancellable_orders = self.get_cancellable_orders(Some(target_price), current_orders);
        let position_gain: f64 = Rc::clone(&current_orders).iter().filter(
            |order|
                cancellable_orders.contains(order.0)
        ).map(|order| order.1.size).sum();
        let new_orders_vec = self.get_new_orders(Some(target_price), band_amount, Rc::clone(&current_orders));
        info!(
            "Strategy suggests cancelling {} orders and creating {} new orders.",
            cancellable_orders.len(),
            new_orders_vec.len()
        );
        let position_loss: f64 = new_orders_vec.iter().map(|order| order.size).sum();

        self.inventory.update_position(position_loss, position_gain);
        self.inventory
            .update_last_rebalance_price(Some(target_price));

        Ok((cancellable_orders, new_orders_vec))
    }

    fn process_fills(&mut self, filled_orders: &Vec<Order>, current_orders: &Rc<HashMap<String, &Order>>) {
        for order in filled_orders {
            match order.side {
                OrderSide::Buy => {
                    let new_fund = self.inventory.fund() - (order.price * order.size);
                    self.inventory.update_fund(new_fund);
                }
                OrderSide::Sell => {
                    let new_fund = self.inventory.fund() + (order.price * order.size);
                    self.inventory.update_fund(new_fund);
                }
            }
            // self.orderbook
            //     .update_order(order.order_id.as_str(), order.size);
            info!(
                "Processed filled order: id={}, side={:?}, size={}, price={}",
                order.order_id, order.side, order.size, order.price
            );
        }

        let yes_tokens = Rc::clone(&current_orders)
            .values()
            .filter(|order| order.token_type == TokenType::Yes)
            .map(|order| order.size)
            .sum::<f64>();

        let no_tokens = Rc::clone(&current_orders)
            .values()
            .filter(|order| order.token_type == TokenType::No)
            .map(|order| order.size)
            .sum::<f64>();

        if yes_tokens == no_tokens {
            // merge tokens
        }
    }

    fn log_entry(&self, live_orderbook: &LimitOrderBook) -> LogEntry {
        // needs unrealized_pnl, cash, position
        let price = self.get_mid_price(live_orderbook).unwrap_or_else(|e| {
            error!("Mid price error: {}", e);
            0.0
        });

        let unrealized_pnl = self.inventory.fund() + self.inventory.position() * price;
        let entry = LogEntry::new(
            unrealized_pnl,
            self.inventory.fund(),
            self.inventory.position(),
        );

        info!("Entry: {}", entry);
        entry
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use std::collections::HashMap;
//     use std::sync::Once;
//
//     static INIT: Once = Once::new();
//
//     fn setup() {
//         INIT.call_once(|| {
//             env_logger::builder().try_init().unwrap();
//         });
//     }
//
//     // Mock OrderBuilder for testing
//     struct MockOrderBuilder;
//
//     impl OrderBuilder for MockOrderBuilder {
//         fn build_order(
//             &self,
//             price: f64,
//             size: f64,
//             _maker: Option<String>,
//             _taker: Option<String>,
//             side: OrderSide,
//         ) -> Order {
//             // Dummy order_id for testing
//             let order_id = format!(
//                 "test-order-{}-{}-{}",
//                 price,
//                 size,
//                 match side {
//                     OrderSide::Buy => "BUY",
//                     OrderSide::Sell => "SELL",
//                 }
//             );
//             Order::new(
//                 order_id,
//                 price,
//                 size,
//                 Some("test_maker".to_string()), // Dummy maker
//                 Some("test_taker".to_string()), // Dummy taker
//                 side,
//                 TokenType::Yes,
//                 OrderStatus::Open,
//             )
//         }
//     }
//
//     // Helper to create a mock order
//     fn create_mock_order(order_id: &str, price: f64, size: f64, side: OrderSide) -> Order {
//         Order::new(
//             order_id.to_string(),
//             price,
//             size,
//             Some("test_maker".to_string()),
//             Some("test_taker".to_string()),
//             side,
//             TokenType::Yes,
//             OrderStatus::Open,
//         )
//     }
//
//     // Helper to create a mock trade
//     fn create_mock_trade(price: f64, size: f64) -> Trade {
//         setup();
//         Trade { price, size }
//     }
//
//     // Helper to create a default BandConfig
//     fn create_mock_band_config() -> BandConfig {
//         setup();
//         BandConfig::new(0.01, 0.02, 0.03, 100.0, 200.0, 300.0)
//     }
//
//     // Helper to create a default MarketMakerConfig
//     fn create_mock_market_maker_config() -> MarketMakerConfig {
//         setup();
//         MarketMakerConfig {
//             band_config: create_mock_band_config(),
//             initial_cash: 10000.0,
//             initial_position: 0.0,
//             target_price_method: PriceMethod::MidPrice,
//             rebalance_threshold: 0.005,
//             max_position: 1000.0,
//         }
//     }
//
//     // Helper to create a default Inventory
//     fn create_mock_inventory() -> Inventory {
//         setup();
//         Inventory::new(0.0, 10000.0, None) // initial position, fund, and last_rebalance_price
//     }
//
//     // Helper to create a MarketMakerStrategy instance for tests
//     fn create_market_maker_strategy(
//         inventory: Inventory,
//         orderbook: CoreOrderBook,
//         band_config: BandConfig,
//         market_maker_config: MarketMakerConfig,
//     ) -> MarketMakerStrategy<MockOrderBuilder> {
//         setup();
//         MarketMakerStrategy::new(
//             inventory,
//             orderbook,
//             band_config,
//             market_maker_config,
//             MockOrderBuilder,
//         )
//     }
//
//     // Test for get_target_price
//     // Verifies that the target price is correctly calculated as the mid-point between the best bid and ask.
//     #[test]
//     fn test_get_target_price_mid_price() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![create_mock_trade(0.50, 10.0), create_mock_trade(0.49, 5.0)],
//             asks: vec![create_mock_trade(0.51, 8.0), create_mock_trade(0.52, 12.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy, // This field isn't used in get_target_price
//         };
//
//         let target_price = strategy.get_target_price(&live_order_book).unwrap();
//         assert_eq!(target_price, 0.505); // (0.50 + 0.51) / 2
//     }
//
//     // Verifies that the target price is correctly calculated as the volume-weighted micro-price.
//     #[test]
//     fn test_get_target_price_micro_price() {
//         let band_config = create_mock_band_config();
//         let mut market_maker_config = create_mock_market_maker_config();
//         market_maker_config.target_price_method = PriceMethod::MicroPrice;
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![create_mock_trade(0.50, 10.0)],
//             asks: vec![create_mock_trade(0.51, 20.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         let target_price = strategy.get_target_price(&live_order_book).unwrap();
//         // (0.50 * 10.0 + 0.51 * 20.0) / (10.0 + 20.0) = (5.0 + 10.2) / 30.0 = 15.2 / 30.0 = 0.506666...
//         assert!((target_price - 0.5066666666666667).abs() < 1e-9);
//     }
//
//     // Verifies that `get_target_price` returns an error if the order book contains no bids.
//     #[test]
//     fn test_get_target_price_no_bids() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![],
//             asks: vec![create_mock_trade(101.0, 8.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         let result = strategy.get_target_price(&live_order_book);
//         assert!(matches!(result, Err(StrategyError::OrderBookError(_))));
//     }
//
//     // Verifies that `get_target_price` returns an error if the order book contains no asks.
//     #[test]
//     fn test_get_target_price_no_asks() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![create_mock_trade(100.0, 10.0)],
//             asks: vec![],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         let result = strategy.get_target_price(&live_order_book);
//         assert!(matches!(result, Err(StrategyError::OrderBookError(_))));
//     }
//
//     // Test for should_rebalance
//     // Verifies that `should_rebalance` returns true on the initial run when no `last_rebalance_price` is set.
//     #[test]
//     fn test_should_rebalance_initial() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         assert!(strategy.should_rebalance(0.5));
//     }
//
//     // Verifies that `should_rebalance` returns false when the price change is below the defined threshold.
//     #[test]
//     fn test_should_rebalance_below_threshold() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let mut strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//         strategy.inventory.update_last_rebalance_price(Some(0.5)); // Simulate last rebalance price
//
//         assert!(!strategy.should_rebalance(0.501));
//     }
//
//     // Verifies that `should_rebalance` returns true when the price change is above the defined threshold.
//     #[test]
//     fn test_should_rebalance_above_threshold() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let mut strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//         strategy.inventory.update_last_rebalance_price(Some(0.5)); // Simulate last rebalance price
//
//         assert!(strategy.should_rebalance(0.51));
//     }
//
//     // Test for get_cancellable_orders
//     // Verifies that all existing orders are marked for cancellation when no target price is provided.
//     #[test]
//     fn test_get_cancellable_orders_no_target_price() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         orderbook.add_order(create_mock_order("id1", 99.0, 10.0, OrderSide::Buy));
//         orderbook.add_order(create_mock_order("id2", 101.0, 10.0, OrderSide::Sell));
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let cancellable = strategy.get_cancellable_orders(None, vec![]);
//         assert_eq!(cancellable.len(), 2);
//         assert!(cancellable.iter().any(|o| o.order_id == "id1"));
//         assert!(cancellable.iter().any(|o| o.order_id == "id2"));
//     }
//
//     // Verifies that only orders outside the configured price band are marked for cancellation.
//     #[test]
//     fn test_get_cancellable_orders_out_of_band() {
//         let band_config = BandConfig::new(0.01, 0.02, 0.03, 100.0, 200.0, 300.0);
//         let market_maker_config = create_mock_market_maker_config();
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         orderbook.add_order(create_mock_order(
//             "out_of_band_buy",
//             0.4,
//             10.0,
//             OrderSide::Buy,
//         ));
//         orderbook.add_order(create_mock_order("in_band_buy", 0.48, 10.0, OrderSide::Buy));
//         orderbook.add_order(create_mock_order(
//             "in_band_sell",
//             0.52,
//             10.0,
//             OrderSide::Sell,
//         ));
//         orderbook.add_order(create_mock_order(
//             "out_of_band_sell",
//             0.6,
//             10.0,
//             OrderSide::Sell,
//         ));
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let inband_orders = strategy.get_inband_orders(0.5);
//         let cancellable = strategy.get_cancellable_orders(Some(0.5), inband_orders);
//         assert_eq!(cancellable.len(), 2);
//         assert!(cancellable.iter().any(|o| o.order_id == "out_of_band_buy"));
//         assert!(cancellable.iter().any(|o| o.order_id == "out_of_band_sell"));
//     }
//
//     // Verifies that the largest in-band orders are cancelled when the total band amount exceeds `max_amount`.
//     #[test]
//     fn test_get_cancellable_orders_excessive_amount() {
//         setup();
//         let band_config = BandConfig::new(0.01, 0.02, 0.03, 10.0, 20.0, 30.0); // max_amount = 30
//         let market_maker_config = MarketMakerConfig {
//             band_config: band_config.clone(),
//             ..create_mock_market_maker_config()
//         };
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         orderbook.add_order(create_mock_order("id1", 0.48, 10.0, OrderSide::Buy));
//         orderbook.add_order(create_mock_order("id2", 0.485, 15.0, OrderSide::Buy));
//         orderbook.add_order(create_mock_order("id3", 0.515, 20.0, OrderSide::Sell));
//         orderbook.add_order(create_mock_order("id4", 0.52, 10.0, OrderSide::Sell));
//         // Total band amount = 10 + 15 + 20 + 10 = 55.0
//         // max_amount = 30.0. We need to cancel 25.0
//         // It sorts by size and pops the largest: id3(20), then id2(15).
//
//         let strategy = create_market_maker_strategy(
//             inventory,
//             orderbook,
//             market_maker_config.band_config.clone(),
//             market_maker_config,
//         );
//
//         info!("Current Orders: {:?}", strategy.orderbook.current_orders());
//
//         let inband_orders = strategy.get_inband_orders(0.5);
//         let cancellable = strategy.get_cancellable_orders(Some(0.5), inband_orders);
//         assert_eq!(cancellable.len(), 2);
//         assert!(cancellable.iter().any(|o| o.order_id == "id2"));
//         assert!(cancellable.iter().any(|o| o.order_id == "id3"));
//     }
//
//     // Test for get_new_orders
//     // Verifies that new orders are created to reach `avg_amount` when the current band amount is below `min_amount`.
//     #[test]
//     fn test_get_new_orders_below_min_amount() {
//         setup();
//         let band_config = BandConfig::new(0.01, 0.02, 0.03, 100.0, 200.0, 300.0); // min_amount = 100, avg_amount = 200
//         let market_maker_config = MarketMakerConfig {
//             band_config: band_config.clone(),
//             max_position: 500.0,
//             ..create_mock_market_maker_config()
//         };
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         // Set inventory position to 0, so no sell orders can be created
//         let inventory = Inventory::new(0.0, 10000.0, None);
//
//         // Place one order in-band
//         orderbook.add_order(create_mock_order("id1", 0.48, 50.0, OrderSide::Buy));
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         // target_price is 0.5, avg_margin is 0.02, so buy_price is 0.48
//         // band_amount is 50, which is < min_amount (100).
//         // needed_amount is avg_amount (200) - band_amount (50) = 150.
//         // The code creates a buy order for the needed_amount.
//         let new_orders = strategy.get_new_orders(Some(0.5), 50.0);
//         assert_eq!(new_orders.len(), 1);
//
//         let new_buy_order = new_orders.first().unwrap();
//         assert_eq!(new_buy_order.side, OrderSide::Buy);
//         assert_eq!(new_buy_order.price, 0.48); // 0.5 (target) - 0.02 (avg_margin)
//         assert!((new_buy_order.size - 150.0).abs() < 1e-9);
//     }
//
//     // Verifies that new orders are created to top up to average amount when current band amount is between min and avg.
//     #[test]
//     fn test_get_new_orders_tops_up_to_average() {
//         setup();
//         let band_config = BandConfig::new(0.01, 0.02, 0.03, 100.0, 300.0, 400.0); // min_amount = 100, avg_amount = 300
//         let market_maker_config = MarketMakerConfig {
//             band_config: band_config.clone(),
//             ..create_mock_market_maker_config()
//         };
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = Inventory::new(10.0, 10000.0, None); // give some position for sell order
//
//         orderbook.add_order(create_mock_order("id1", 0.49, 75.0, OrderSide::Buy));
//         orderbook.add_order(create_mock_order("id2", 0.51, 75.0, OrderSide::Sell));
//         // band amount is 150. avg_amount is 300. It should create orders to top up to 300.
//
//         let strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//
//         let new_orders = strategy.get_new_orders(Some(0.5), 150.0);
//         // It should create a buy order.
//         // `if band_amount < min_amount` is false. So no sell order.
//         // `if band_amount < avg_amount` is true. So a buy order is created.
//         // `max_buy_size` is 150. So one buy order of size 150.
//         assert_eq!(new_orders.len(), 1);
//         let new_order = new_orders.first().unwrap();
//         assert_eq!(new_order.side, OrderSide::Buy);
//         assert!((new_order.size - 150.0).abs() < 1e-9);
//     }
//
//     // Verifies that the strategy returns no orders to cancel or create when a rebalance is not triggered.
//     #[test]
//     fn test_execute_strategy_no_rebalance() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let mut strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//         strategy.inventory.update_last_rebalance_price(Some(0.5));
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![create_mock_trade(0.50, 10.0)],
//             asks: vec![create_mock_trade(0.502, 10.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         let state_update = strategy.execute_strategy(&live_order_book).unwrap();
//         assert!(state_update.0.is_empty());
//         assert!(state_update.1.is_empty());
//     }
//
//     // Verifies the full strategy execution flow when a rebalance is triggered.
//     #[test]
//     fn test_execute_strategy_with_rebalance() {
//         let band_config = BandConfig::new(0.01, 0.02, 0.03, 100.0, 200.0, 300.0);
//         let mut market_maker_config = MarketMakerConfig {
//             rebalance_threshold: 0.0, // Force rebalance for this test
//             band_config: band_config.clone(),
//             max_position: 500.0,
//             ..create_mock_market_maker_config()
//         };
//         market_maker_config.target_price_method = PriceMethod::MidPrice;
//
//         let mut orderbook = CoreOrderBook::new(HashMap::new());
//         // Set inventory position to 0, so no new sell orders can be placed
//         let inventory = Inventory::new(0.0, 10000.0, None);
//
//         // This order is out-of-band and should be cancelled
//         orderbook.add_order(create_mock_order("cancel_id_1", 0.4, 10.0, OrderSide::Buy));
//         // This order is in-band
//         orderbook.add_order(create_mock_order("inband_id_1", 0.48, 50.0, OrderSide::Buy));
//
//         let mut strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//         strategy.inventory.update_last_rebalance_price(Some(0.45)); // Set a last rebalance price
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![create_mock_trade(0.50, 10.0)],
//             asks: vec![create_mock_trade(0.51, 10.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         // target_price will be 0.505. Price change is > rebalance_threshold, so rebalance occurs.
//         // Out-of-band order "cancel_id_1" (price 0.4) will be cancelled.
//         // In-band order "inband_id_1" (price 0.48) is kept. Band amount is 50.
//         // New orders are needed to bring band amount to avg_amount (200).
//         // A new buy order of size 150 will be created at price 0.485 (0.505 - 0.02).
//         let state_update = strategy.execute_strategy(&live_order_book).unwrap();
//
//         assert_eq!(state_update.0.len(), 1);
//         assert!(state_update.0.contains(&"cancel_id_1".to_string()));
//
//         assert_eq!(state_update.1.len(), 1);
//         let new_order = state_update.1.first().unwrap();
//         assert!(new_order.order_id.starts_with("test-order-0.485-150-BUY"));
//     }
//
//     // Verifies that the strategy returns an error if the target price calculation fails.
//     #[test]
//     fn test_execute_strategy_target_price_error() {
//         let band_config = create_mock_band_config();
//         let market_maker_config = create_mock_market_maker_config();
//         let orderbook = CoreOrderBook::new(HashMap::new());
//         let inventory = create_mock_inventory();
//
//         let mut strategy =
//             create_market_maker_strategy(inventory, orderbook, band_config, market_maker_config);
//         strategy.inventory.update_last_rebalance_price(Some(90.0));
//
//         let live_order_book = LimitOrderBook {
//             bids: vec![],
//             asks: vec![create_mock_trade(101.0, 10.0)],
//             timestamp: 0,
//             token_id: "test".to_string(),
//             order_side: OrderSide::Buy,
//         };
//
//         let result = strategy.execute_strategy(&live_order_book);
//         assert!(result.is_err());
//         assert!(matches!(result, Err(StrategyError::OrderBookError(_))));
//     }
// }
