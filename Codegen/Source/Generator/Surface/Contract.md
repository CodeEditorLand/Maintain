```rust
//! # Generated::Contract: the generated surface contract and registry
//!
//! ## Contract
//!
//! - `Surface`: the trait every generated tile and authored override implements
//!   (`TILE`, `SURFACE`, `Handle`).
//! - `Registry`: backed by `Surfaces::SURFACES` (`TABLE`, `Find`), replaying
//!   recorded Native handlers through `Surfaces::NATIVE` (`Native`) and
//!   dispatching on `(Provider, State)` (`Handle`).
//! - `MUST NOT` be edited by hand: Maintain Codegen Surface writes this file;
//!   the next Maintain Codegen Surface run overwrites it (mechanism: generated
//!   output).
//!
//! ## Limits
//!
//! - `Handle` classifies a row; a `Relay` row answers `Relay:<Surface>` and a
//!   `Passthrough` row answers `Passthrough:<Surface>`.
//!
//! Schema index: this file declares the generated surface contract.
```
