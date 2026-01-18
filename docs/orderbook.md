# Orderbook Design

Note: In our trading platform, there are two kinds of orderbooks:
- The live order book taken from the polymarket exchange
- The core/internal orderbook for tracking orders. This design document focuses on the core/internal orderbook.

## Overview

The orderbook is a critical component of our trading platform, responsible for maintaining and managing buy and sell orders for various assets. It ensures that orders are matched efficiently and accurately, providing liquidity and facilitating smooth trading operations.
The orderbook in business logic needs to be designed around the band configuration, which defines the price bands for orders. Each band represents a range of prices within which orders can be placed.
As such the orderbook need to be designed to handle orders in these bands. Such as:
- Calculating the total volume of orders within the specific band.

The orderbook would currently look like this:

``` rust 
let CoreOrderBook: Hashmap<String, Order> = Hashmap::new();
```

```json
{
    "order_id_1": {
        "order_id": "order_id_1",
        "token_id": "token_123",
        "price": 0.9999,
        "size": 45000.123,
        "side": "buy",
        "status": "open",
        "timestamp": "2024-06-01T12:00:00Z"
    },
    "order_id_2": {
        "order_id": "order_id_2",
        "token_id": "token_456",
        "price": 0.0001,
        "size": 12300.456,
        "side": "sell",
        "status": "open",
        "timestamp": "2024-06-01T12:05:00Z"
    }
}


```
## Orderbook Flow

## 