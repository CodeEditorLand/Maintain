```rust
//! # Vine::Generated::RPC: Vine RPC handler rows
//!
//! ## Contract
//!
//! - `Handler`: one generated row for an `ExtHostRPC/<Shape>` surface, with
//!   `Surface`, `Shape`, `Side`, `Tile`, `Match`, `Provider` and `State`.
//! - `HANDLERS`: the rows sorted by `Surface`; `DIGEST` is the SHA-256 over
//!   each row's `|`-joined cells and equals Mountain's `Generated::RPC::DIGEST`
//!   for the same surface rows; `COUNT` is the row count. The table uses a
//!   private `STRINGS` pool and packed `u16` columns decoded by a const builder,
//!   preserving the public row struct, constants and sorted slice.
//! - `Find(<Surface>) -> Option<&'static Handler>` and `Known(<Surface>) ->
//!   bool` binary-search the sorted handler rows by exact surface name.
//! - `MUST NOT` be edited by hand: Maintain Codegen Protocol writes this file;
//!   the next Maintain Codegen Protocol run overwrites it (mechanism:
//!   generated output).
//!
//! ## Limits
//!
//! - Handler rows only: proto service/method entries live in `Protocol.proto`
//!   written from the same rows; tonic services are not wired yet.
//! - Covers only `ExtHostRPC/*` surfaces derived from the upstream
//!   `extHost.protocol.ts` shape names and proxy order.
//!
//! Schema index: this file declares the generated Vine RPC handler rows.
```
