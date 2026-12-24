//! # Codegen::Sync::Registry::SkyChannel::RequestCollector: the one selection pass over a parsed Rust module for `SendUserInterfaceRequest` call sites
//!
//! ## Contract
//!
//! - `Struct`: the one selection pass over a parsed Rust module for
//!   `SendUserInterfaceRequest` call sites.
//! - `ImplVisit`: the `syn::visit::Visit<'ast>` implementation that records
//!   the calls, local bindings and macro token groups.
//! - `Record`: record one call when its argument at `Index` resolves to a
//!   `sky://` wire.
//! - `Wire`: the `sky://` wire an expression resolves to, when it resolves.
//!
//! ## Limits
//!
//! - One leaf module of `Codegen::Sync::Registry::SkyChannel`; the parent
//!   module owns the shared contract.

#[path = "RequestCollector/ImplVisit.rs"]
pub mod ImplVisit;

#[path = "RequestCollector/Record.rs"]
pub mod Record;

#[path = "RequestCollector/Struct.rs"]
pub mod Struct;

#[path = "RequestCollector/Wire.rs"]
pub mod Wire;
