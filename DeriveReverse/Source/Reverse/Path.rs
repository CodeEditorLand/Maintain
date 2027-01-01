//! # DeriveReverse::Reverse::Path: the authored inputs and fact locations the reverse derivation reads.
//!
//! ## Contract
//!
//! - `PolicyPath`: the authored policy table and generated route-fact section.
//! - `ProtocolModule`: the ext-host protocol module the ExtHost projection
//!   selects its interfaces from.
//! - `ProxiesName`: the Rest protocol proxy facts read through
//!   `Build::Contract::Fact::Read::Fn`.
//! - `SchemasName`: the Rest protocol schema facts read through
//!   `Build::Contract::Fact::Read::Fn`.
//! - `StorePath`: the store path used to locate the Land root and the fact
//!   tree.
//!
//! ## Limits
//!
//! - Holds locations only; `DeriveReverse::Reverse::Fn::Fn` owns the
//!   derivation.
//!
//! Because: the policy and fact locations are one authored statement shared by
//! the derivation and its audit.

#[path = "Path/PolicyPath.rs"]
pub mod PolicyPath;

#[path = "Path/ProtocolModule.rs"]
pub mod ProtocolModule;

#[path = "Path/ProxiesName.rs"]
pub mod ProxiesName;

#[path = "Path/SchemasName.rs"]
pub mod SchemasName;

#[path = "Path/StorePath.rs"]
pub mod StorePath;
