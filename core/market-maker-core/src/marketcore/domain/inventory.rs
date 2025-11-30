use crate::marketcore::domain::order::Order;

// what we currently have i.e filled orders
pub struct Inventory {
    // transaction history
    filled_orders: Vec<Order>,
}
