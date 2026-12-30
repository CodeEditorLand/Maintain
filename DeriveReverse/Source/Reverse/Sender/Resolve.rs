//! # DeriveReverse::Reverse::Sender::Resolve: the expression and identifier resolution behind the sender scan.
//!
//! ## Contract
//!
//! - `Add`: record one resolved key with its file and optional sender kind.
//! - `Is_Identifier`: whether `Value` is a plain Rust identifier.
//! - `Normalize`: strip the leading `&` and trailing conversion method from an
//!   expression.
//! - `Resolve_Prefix`: resolve a `Target::Enum::<Variant>` prefix expression.
//! - `Resolve_Format`: resolve one `format!("...", ...)` method expression.
//! - `Resolve_Direct`: resolve a direct string literal, `format!` or vocabulary
//!   constant.
//! - `Resolve_Method_Expr`: resolve a method argument expression at a call
//!   position.
//!
//! ## Limits
//!
//! - Does not parse Rust; it reads the comment-stripped text with the scan
//!   patterns.
//!
//! Because: the sender scan resolves keys from literals, `format!` templates
//! and vocabulary constants through one set of expression helpers.

#[path = "Resolve/Add.rs"]
pub mod Add;

#[path = "Resolve/Is_Identifier.rs"]
pub mod Is_Identifier;

#[path = "Resolve/Normalize.rs"]
pub mod Normalize;

#[path = "Resolve/Resolve_Direct.rs"]
pub mod Resolve_Direct;

#[path = "Resolve/Resolve_Format.rs"]
pub mod Resolve_Format;

#[path = "Resolve/Resolve_Method_Expr.rs"]
pub mod Resolve_Method_Expr;

#[path = "Resolve/Resolve_Prefix.rs"]
pub mod Resolve_Prefix;
