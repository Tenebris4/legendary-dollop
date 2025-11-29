pub trait PolyClientTrait {
    fn create_limit_order(&self, order: Order);
    fn cancel_orders(&self, order_ids: Vec<&str>);
}
