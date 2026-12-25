//! # Console::Dispatch::Schema::Declarations: Declarations category router
//!
//! ## Contract
//!
//! - Declares the `Declarations` children of `Console::Dispatch::Schema`:
//!   `Schemas`, `Adapters`, `Adapter`, `Extensions`, `Type`; each is read from
//!   `Schema/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Schemas.rs"]
pub mod Schemas;

#[path = "Adapters.rs"]
pub mod Adapters;

#[path = "Adapter.rs"]
pub mod Adapter;

#[path = "Extensions.rs"]
pub mod Extensions;

#[path = "Type.rs"]
pub mod Type;
