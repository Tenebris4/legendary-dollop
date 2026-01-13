use fastnum::UD256;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

pub enum OrderStatus {
    Matched, //	Order placed and matched with an existing resting order:
    // Your order price crossed the spread
    // (e.g., you offered to buy at 50¢ and someone was already selling at 50¢).
    // The trade happened instantly. You now own the shares (or have sold them).
    Live, // Order placed and resting on the book.
    // Your order was successfully added to the Order Book but did not match with anyone yet.
    // It is now "resting" there, waiting for another trader to come along and take your offer.
    // You are now a "Maker" providing liquidity.
    Cancelled, // Order cancelled
}

pub enum OrderSide {
    Buy,
    Sell,
}

// current limit orders
pub struct OrderBook<'a> {
    pub bids: BinaryHeap<&'a mut Order>,
    pub asks: BinaryHeap<&'a mut Order>,
    pub order_map: HashMap<String, Order>,
}

// If side = BUY
// The Maker wants to buy the tokenId.
// makerAmount: The amount of Collateral/Currency (e.g., USDC) the Maker is putting up to pay for the trade.
// takerAmount: The number of Outcome Tokens (tokenId) the Maker expects to receive.
//
// If side = SELL
// The Maker wants to sell the tokenId.
// makerAmount: The number of Outcome Tokens (tokenId) the Maker is selling.
// takerAmount: The amount of Collateral/Currency (e.g., USDC) the Maker expects to receive in exchange.

pub struct Order {
    pub order_id: String,
    pub token_id: String, // token id of yes outcome token or of no outcome token
    pub order_status: OrderStatus,
    pub order_side: OrderSide,
    pub side: OrderSide,
    pub price: UD256,
    pub size: UD256,
}

// current filled orders
pub struct Inventory {}
