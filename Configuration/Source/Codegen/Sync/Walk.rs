//! # Codegen::Sync::Walk: every source file under one root
//!
//! ## Contract
//!
//! - `Fn::Fn(Root:&Path) -> Vec<PathBuf>`: walk `Root` through the one crate
//!   walker (`Runtime::Walk::Fn::Fn`), skipping build and generated directory
//!   names, and return the file paths in slash-normalised order.
//! - `MUST` use `Runtime::Walk::Fn::Fn`, never a second walker (mechanism:
//!   single call).
//! - `MUST` keep `Runtime::Walk::Skip::Build::Fn` and
//!   `Runtime::Walk::Skip::Generated::Fn` as the skip rule (mechanism: `Keep`).
//! - `MUST` sort by slash-normalised path text so walk order does not depend on
//!   the host separator (mechanism: `sort_by_key`).
//!
//! ## Limits
//!
//! - Does not filter by language; the caller applies
//!   `Eliminate::Contract::Language::Of::Fn` or an extension check.
//!
//! Because: every scan in `Sync` must see the same file set, so the skip rule
//! lives in one helper.
//!
//! Schema index: `Walk` declares its children and owns no definition of its
//! own.

pub mod Fn;

mod Keep;
