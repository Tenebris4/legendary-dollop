# Plan: Rewriting `py-clob-client` to Rust

This document outlines the plan for scaffolding a new Rust library, `poly-client`, based on the existing Python `py-clob-client`. The goal is to create all the necessary files, functions, interfaces, and data structures, while leaving the internal implementation logic to be filled in later.

### 1. Project Setup & Dependencies

-   **File to be modified**: `libs/poly-client/Cargo.toml`
-   **Action**: Update the `[dependencies]` section to include the necessary Rust crates.
    -   **`reqwest` and `tokio`**: For making asynchronous HTTP requests to the CLOB API.
    -   **`ethers`**: For Ethereum-related functionality, including wallet management, signing, and common types (`Address`, `U256`, etc.).
    -   **`serde` and `serde_json`**: For serializing Rust structs into JSON for API requests and deserializing JSON responses back into Rust structs.
    -   **`thiserror` and `anyhow`**: For robust and idiomatic error handling.
    -   **`hmac` and `sha2`**: For implementing HMAC-based authentication signatures.
    -   **`url`**: For safe URL parsing and manipulation.
    -   **`async-trait`**: To allow using async functions in traits.

### 2. Define Data Structures

-   **File to be created**: `libs/poly-client/src/types.rs`
-   **Action**: Translate all Python dataclasses from `py_clob_client/clob_types.py` into corresponding Rust structs and enums.
    -   **Structs**: `ApiCreds`, `OrderArgs`, `MarketOrderArgs`, `OrderBookSummary`, `TradeParams`, etc.
    -   **Enums**: `OrderType`, `AssetType`, `Side`.
    -   All data structures will derive `Serialize` and `Deserialize` from `serde` to handle JSON conversion.

### 3. Scaffold the `ClobClient`

-   **File to be created**: `libs/poly-client/src/client.rs`
-   **Action**: Define the main `ClobClient` struct and its public API.
    -   The `ClobClient` struct will hold its configuration (host, chain ID, signer, credentials).
    -   Define all public methods from the Python client as Rust functions (e.g., `get_ok`, `get_server_time`, `create_order`, `post_order`, `cancel`, `get_orders`).
    -   As requested, the function bodies will be left empty and will contain a `todo!()` macro, making the project compilable but leaving the implementation pending.

### 4. Define Signing & Order Building Logic

-   **File to be created**: `libs/poly-client/src/signer.rs`
    -   **Action**: Define a `Signer` struct that wraps an `ethers` wallet instance to provide a consistent interface for cryptographic signing.
-   **File to be created**: `libs/poly-client/src/order_builder.rs`
    -   **Action**: Define an `OrderBuilder` struct. This struct will be responsible for the complex logic of constructing and signing orders, mirroring the functionality of `py_clob_client/order_builder/builder.py`. The implementation will be left empty.

### 5. Add Configuration and Constants

-   **File to be created**: `libs/poly-client/src/endpoints.rs`
    -   **Action**: Define `const` strings for all API URL paths.
-   **File to be created**: `libs/poly-client/src/config.rs`
    -   **Action**: Create a function to provide contract addresses based on a given chain ID.
-   **File to be created**: `libs/poly-client/src/constants.rs`
    -   **Action**: Store shared constants like `BUY`, `SELL`, `ZERO_ADDRESS`, etc.

### 6. Final Assembly

-   **File to be modified**: `libs/poly-client/src/lib.rs`
-   **Action**:
    -   Declare all the newly created modules (`client`, `types`, `signer`, etc.) using the `mod` keyword.
    -   Publicly re-export the key data structures and the `ClobClient` using the `pub use` keyword, creating a clean public interface for the library.
    -   Remove the placeholder `add` function and its associated test.

This plan will result in a well-structured, compilable Rust library skeleton, ready for the detailed implementation work.
