//! # Knowledge::Claim: declare a need, and ask who is ready
//!
//! ## Contract
//!
//! - `Declare::Fn(Store, Element, From, Kind, Variant) ->
//!   Result<Store::Workflow::Claim::WorkflowClaim, String>`: writes one claim
//!   record for `(Element, From, Kind, Variant)` under its key, creating the
//!   store if absent.
//! - `All::Fn(Store) -> Result<Vec<Store::Workflow::Claim::WorkflowClaim>,
//!   String>`: returns every declared claim from one snapshot.
//! - `Ready::Fn(Store) -> Result<(Vec<String>, Vec<String>), String>`:
//!   evaluates each claim through `Store::Runtime::Poll::Fn`, returning ready
//!   and waiting labels.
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
//! - Does not verify that a producer exists beyond `Store::Runtime::Poll::Fn`'s
//!   readiness check.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Claim/All.rs"]
pub mod All;

#[path = "Claim/Declare.rs"]
pub mod Declare;

#[path = "Claim/Declare_All.rs"]
pub mod Declare_All;

#[path = "Claim/Declared.rs"]
pub mod Declared;

#[path = "Claim/Ready.rs"]
pub mod Ready;
