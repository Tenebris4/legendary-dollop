# Market Maker Development Plan

This document outlines a phased development plan for building a market maker bot. The plan is structured in the recommended order of implementation, starting with the foundational components and progressively adding more advanced features.

## Recommended Order of Development

The development is broken down into five phases. It is recommended to follow them in order:

1.  **Phase 1: Foundation and Exchange Connectivity**: The absolute first step. You can't do anything without connecting to the exchange.
2.  **Phase 2: Core Strategy and Order Management**: Once you have data, you can start implementing the basic logic of your market maker.
3.  **Phase 3: Persistence and Risk Management**: With a basic bot working, you should immediately focus on making it robust and track its performance.
4.  **Phase 4: Configuration and Usability**: Make the bot easier to use and configure.
5.  **Phase 5: Testing and Deployment**: Thoroughly test your bot and prepare it for live trading.

---

## Development Phases in Detail

### Phase 1: Foundation and Exchange Connectivity

*   **What to create first:**
    1.  **`poly-client` library**: This is your top priority. Implement the connection to the blockchain and the DEX.
        -   Establish a connection to the Polygon-like blockchain.
        -   Implement functions to fetch real-time market data (e.g., order books, prices).
        -   Implement basic functions to send transactions (e.g., for placing orders).
    2.  **`logger` library**: Set up logging early. It will be invaluable for debugging.
    3.  **`market-maker-runner` executable**: A minimal runner to test your `poly-client` and `logger`.
        -   Initialize the logger.
        -   Initialize the `poly-client`.
        -   Fetch some data and print it to the logs to verify everything is working.

### Phase 2: Core Strategy and Order Management

*   **What to create first:**
    1.  **`market-maker-core` library**: This is where the trading logic lives.
        -   Define data structures for market data (`OrderBook`, `Trade`, etc.).
        -   Implement a simple market-making strategy (e.g., placing orders with a fixed spread around the mid-price).
    2.  **Enhance `market-maker-runner`**:
        -   Integrate the `market-maker-core`.
        -   Create the main loop: fetch data -> pass to core -> get orders -> execute orders.
    3.  **Enhance `poly-client`**:
        -   Implement robust order management: placing, tracking, and canceling orders.

### Phase 3: Persistence and Risk Management

*   **What to create first:**
    1.  **`db` library**:
        -   Choose a database (SQLite is a good, simple choice to start).
        -   Define a schema for storing trades and orders.
        -   Implement functions to write to the database.
    2.  **Integrate `db` into `market-maker-runner`**:
        -   Log every executed trade and order status change to the database.
    3.  **Add Risk Management to `market-maker-core`**:
        -   Implement basic risk rules like maximum position size and a kill switch.

### Phase 4: Configuration and Usability

*   **What to create first:**
    1.  **Configuration system**:
        -   Create a `config.toml` file for all your settings.
        -   Load settings from this file instead of hardcoding them.
    2.  **Command-Line Interface (CLI) in `market-maker-runner`**:
        -   Use a library like `clap` to create a proper CLI for your bot.

### Phase 5: Testing and Deployment

*   **What to create first:**
    1.  **Unit and Integration Tests**:
        -   Write tests for your strategy logic in `market-maker-core`.
        -   Write tests for your `poly-client` that interact with a testnet.
    2.  **Backtesting Framework (Advanced)**:
        -   This is a larger project, but it's the best way to test your strategy.
    3.  **Deployment scripts and documentation**:
        -   Write a `README.md` with instructions on how to run the bot.
        -   Consider creating a `Dockerfile` for easy deployment.
