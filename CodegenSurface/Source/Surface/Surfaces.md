```rust
//! # Generated::Surfaces: Mountain surface dispatch table
//!
//! ## Contract
//!
//! - `Row`: one generated surface row: `Surface`, `Tile`, `Match`, `Provider`
//!   and `State`.
//! - `SURFACES`: every declared `VSCodeAPI/*`, `ExtHostRPC/*` and `Node/*`
//!   surface sorted by `Surface`; `Provider` is `Native` for a parity-shortcut
//!   surface and `Passthrough` otherwise, and `State` is `ProductTile`.
//! - `Handler`: one recorded Native handler entry (`Surface`, `Kind`, `Args`,
//!   `Result`).
//! - `NATIVE`: the recorded Native handler rows sorted by `Surface` then `Args`.
//! - `MUST NOT` be edited by hand: Maintain Codegen Surface writes this file;
//!   the next Maintain Codegen Surface run overwrites it (mechanism: generated
//!   output).
//!
//! ## Limits
//!
//! - Emits every declared surface from the upstream facts and the typed policy;
//!   no probe ledger filters the rows.
//! - Authored override rows live in `Configuration/Override/Surface/Surfaces.rs`
//!   and win at runtime under `Surface_Override`.
//!
//! Schema index: this file declares the generated surface table.
```
