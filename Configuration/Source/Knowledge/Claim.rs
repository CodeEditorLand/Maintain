//! # Knowledge::Claim: declare a need, and ask who is ready
//!
//! ## Contract
//!
//! - `Declare::Fn(Store, Element, From, Kind, Variant) ->
//!   Result<Store::Workflow::Claim::Type, String>`: writes one claim record for
//!   `(Element, From, Kind, Variant)` under its key, creating the store if
//!   absent.
//! - `All::Fn(Store) -> Result<Vec<Store::Workflow::Claim::Type>, String>`: returns every
//!   declared claim from one snapshot.
//! - `Ready::Fn(Store) -> Result<(Vec<String>, Vec<String>), String>`: evaluates
//!   each claim through `Store::Runtime::Poll::Fn`, returning ready and waiting labels.
//! - `Declare_All::Fn(Store) -> Result<usize, String>`: declares the static
//!   `Declared::Const` table and returns how many it declared.
//! - `MUST` refuse a claim where `Element == From` (mechanism: `Result` returns
//!   an error).
//! - Refuses an absent store in `All`/`Ready` (mechanism: `Store.is_file` guard
//!   returns `Result`).
//!
//! ## Limits
//!
//! - `Declared::Const` carries one need (`Mountain` from `Sky`, `Pages`, empty
//!   variant); `Declare_All::Fn` does not discover needs.
//! - Does not verify that a producer exists beyond `Store::Runtime::Poll::Fn`'s readiness
//!   check.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod All;

pub mod Declare;

pub mod Declare_All;

pub mod Declared;

pub mod Ready;
