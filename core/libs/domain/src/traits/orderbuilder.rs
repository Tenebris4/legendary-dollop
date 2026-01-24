use crate::models::order::{Order, OrderSide};

pub trait OrderBuilder {
    fn build_order(&self, price: f64, size: f64, maker: Option<String>, taker: Option<String>, side: OrderSide) -> Order;
}