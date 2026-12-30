//! # DeriveChannel::Provider: provider rows derived from the channel swallow policy
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Result<Vec<Store::Inventory::Provider::Type>,
//!   String>`: read
//!   `Element/Common/Configuration/Source/Workbench/IPC/Channel.rs` through
//!   `DeriveChannel::Channel::Extract::RouteTable`, turn each `Route::Swallow`
//!   `(Channel, Kind, Owner)` row into a `RendererMain` provider row with an
//!   empty method, handler and mock, state `Active` and a sealed digest.
//! - `MUST` derive every row from `Route::Swallow`, never from a hand table
//!   (mechanism: the single `RouteTable::Fn` call).
//! - `MUST` compute the digest with
//!   `Store::Inventory::Provider::Digest_For::Fn` so every row validates
//!   through `Store::Inventory::Provider::Validate` (mechanism: `Digest_For`).
//! - Refuses an unreadable source or a malformed `Route` table as `Err(String)`
//!   naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Produces only the `RendererMain` plane's channel-level rows; method-level
//!   providers, handlers and mocks are not derived from any source table.
//! - Does not validate the rows; the caller validates before writing.
//!
//! Because: the swallow policy is declared once in
//! `Common::Workbench::IPC::Channel::Route::Swallow`, so the store's provider
//! rows are a projection of that table instead of a second hand-kept list.

#[path = "Provider/Fn.rs"]
pub mod Fn;

#[path = "Provider/Source.rs"]
pub mod Source;
