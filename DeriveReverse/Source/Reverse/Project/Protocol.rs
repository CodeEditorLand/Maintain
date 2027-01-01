//! # DeriveReverse::Reverse::Project::Protocol: the ExtHost protocol projection selected from the Rest fact rows
//!
//! ## Contract
//!
//! - `Struct`: the `ExtHost*` proxy rows (`ID`, `Interface`) and the `ExtHost*`
//!   interface shape rows (`Name`, `$` method names) selected from the Rest
//!   `Store::Contract::Proxy` and `Store::Contract::Schema` rows.
//! - `Fn(Proxies, Schemas) -> Struct`: select the proxy rows whose `ID` starts
//!   with `ExtHost`, and the interface rows of
//!   `vs/workbench/api/common/extHost.protocol.ts` whose `Name` starts with
//!   `ExtHost`, keeping each shape's unique `$` member names in deterministic
//!   order.
//! - `MUST` mirror the retired audit reader's filter: `ExtHost*` proxy IDs,
//!   interface kind, protocol module, `ExtHost*` interface names and
//!   `$`-prefixed members only (mechanism: one pass over the fact rows).
//! - `MUST` NOT resolve `Extends` or include non-`$` members (mechanism: only
//!   declared `$` members are collected).
//!
//! ## Limits
//!
//! - Reads the already-read Rest fact rows; it does not open the store, parse
//!   TypeScript or include MainThread shapes.
//! - Does not validate the projection; `DeriveReverse::Reverse::Fn::Derive`
//!   owns the derivation contract and `CodegenReverse::Reverse::RenderProtocol`
//!   validates the rendered TypeScript.
//!
//! Because: the Cocoon reverse audit needs the ExtHost proxy and shape rows
//! from the same redb-backed facts as the reverse route derivation, never from
//! the retired JSON fact files.

#[path = "Protocol/Fn.rs"]
pub mod Fn;

#[path = "Protocol/Proxy.rs"]
pub mod Proxy;

#[path = "Protocol/Shape.rs"]
pub mod Shape;

#[path = "Protocol/Struct.rs"]
pub mod Struct;
