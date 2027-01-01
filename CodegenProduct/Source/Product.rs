//! # CodegenProduct::Product: the product document and the merge that fills it
//!
//! ## Contract
//!
//! - `Struct::CodegenProductProduct`: the product document as `Path`, the `Text` it was read
//!   from and the parsed `Data`.
//! - `MUST` keep the original text and parsed value together so an unchanged
//!   write can be skipped and unknown keys survive a round trip (mechanism: the
//!   three fields and `Merge`'s text comparison).
//! - `Schema index`: declares `Environment`, `Merge`, `Production`, `Read` and
//!   `Struct`; the children own the passes.
//!
//! ## Limits
//!
//! - Does not model a typed schema: `Data` is a generic JSON value, so a field
//!   Land does not model is written back untouched.
//! - Does not parse the document itself; `Read` owns the strict-JSON rule and
//!   `Merge` owns the write.
//!
//! Because: `Element/Sky/Public/product.json` is the single source of truth
//! for identity, and only the original text proves whether a write changed
//! it. Its `extensionEnabledApiProposals` field is derived by `Merge` from the
//! shipped built-in extension manifests (upstream manifests minus Rest's
//! `BuiltIn` exclusion family, plus the marketplace built-ins pinned by
//! upstream `product.json` `builtInExtensions`), so runtime API-proposal grants
//! follow the extensions that actually ship.
//!
//! Schema index: `Product` declares its children and owns no definition of its
//! own.

pub mod Environment;

pub mod Merge;

pub mod Production;

pub mod Read;

pub mod RestBundle;

pub mod Struct;
