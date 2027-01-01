//! # Grammar::Closed: the closed Console command grammar expansion
//!
//! ## Contract
//!
//! - `FormClass::ClosedFormClass`, `ClosedDecl::ClosedClosedDecl`, `Pascal::Fn`
//!   and `Expand::Fn`: the `Closed_Forms!` declaration, its parse types and its
//!   expansion.
//!
//! ## Limits
//!
//! - One category router of `Grammar`; each leaf owns one item.

pub(crate) mod ClosedDecl;

pub(crate) mod Expand;

pub(crate) mod FormClass;

pub(crate) mod Pascal;
