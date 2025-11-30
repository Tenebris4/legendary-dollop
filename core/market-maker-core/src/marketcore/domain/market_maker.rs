pub trait MarketMaker {
    fn check_rebalance(); // check rebalance to avoid holding onto too much inventory / taking on
    // risk
    fn calc_target_price(); // calculate target price to determine next step, target_price +-
    // spread
    fn update_inventory(); // process fills
    fn cancellable_orders(); // check_rebalance -> cancellable_orders()
    fn determine_new_orders(); // calc_target_price -> determine new orders
}
