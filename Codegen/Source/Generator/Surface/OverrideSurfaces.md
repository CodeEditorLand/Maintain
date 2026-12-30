```rust
//! # Override::Surfaces: authored override surface table
//!
//! ## Contract
//!
//! - `Row`: one authored override row (`Surface`, `Tile`, `Match`, `Provider`,
//!   `State`).
//! - `SURFACES`: every authored override row sorted by `Surface`, mirrored from
//!   the typed `Codegen::Generator::Surface::Policy::Authored` overrides.
//! - `MUST NOT` be edited by hand: Maintain Codegen Surface writes this file;
//!   the next Maintain Codegen Surface run overwrites it (mechanism: generated
//!   output).
//!
//! ## Limits
//!
//! - Override rows never rewrite `Configuration/Generated/Surface/Surfaces.rs`; runtime lookup
//!   prefers this table under `Surface_Override`.
//!
//! Schema index: this file declares the authored override surface table.
```
