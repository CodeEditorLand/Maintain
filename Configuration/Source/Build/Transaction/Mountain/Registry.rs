//! # Build::Transaction::Mountain::Registry: the generated registry tables
//!
//! ## Contract
//!
//! - `SettleExpandedRegistries(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: writes every expanded-only table (commands,
//!   terminals, events, conditions, mined, consumers, schemas) into
//!   `Generated()`.
//! - `EmitRouteRegistration(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: writes the route registration table into
//!   `Generated()`.
//! - `SettleRegistries(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: folds, expands and folds the registry set until it
//!   settles, then writes the final files (including `Settlement.rs`) into
//!   `Generated()`.
//! - `MUST` name the store path and the `Generated` directory here; the table
//!   lists live in `Constructive::Emit` (`Table_Expanded!` / `Table!`).
//! - Refuses a registry set that does not settle (mechanism: `Result` from
//!   `Constructive::Emit`).
//!
//! ## Limits
//!
//! - The legacy `Knowledge.redb` store is optional by design (R17): registry
//!   emission runs only when `Build::Contract::Fact::Legacy::Fn()` is enabled
//!   (`LAND_STORE_LEGACY=1`) and the store exists. Otherwise the checked-in
//!   `Generated` tables are kept and a note is printed. This is deliberate
//!   optional-store reuse, not a stale-fact fallback: the checked-in generated
//!   trees are the default source of truth for a plain build.
//!
//! Because: one place names the store path and `Generated`, so adding a table
//! in `Constructive::Emit` is one line and this script does not change.

pub mod SettleExpandedRegistries;

pub mod EmitRouteRegistration;

pub mod SettleRegistries;
