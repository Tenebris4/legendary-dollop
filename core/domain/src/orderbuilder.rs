use utils::idgen::IdGenerator;
use crate::orderbook::{Order, OrderSide, OrderStatus};

pub trait OrderBuilder {
    fn build_order(&self, price: f64, size: f64, maker: Option<String>, taker: Option<String>, side: OrderSide) -> Order;
}

pub struct SnowFlakeOrderBuilder<G: IdGenerator> {
    id_generator: G,
}

impl<G: IdGenerator> SnowFlakeOrderBuilder<G> {
    pub fn new(id_generator: G) -> Self {
        Self { id_generator }
    }

    pub fn build_order(&self, price: f64, size: f64, maker: Option<String>, taker: Option<String>, side: OrderSide) -> Order {
        let order_id = self.id_generator.generate_id();

        Order::new(
            order_id.to_string(),
            price,
            size,
            maker,
            taker,
            side,
            OrderStatus::Open,
        )
    }
}