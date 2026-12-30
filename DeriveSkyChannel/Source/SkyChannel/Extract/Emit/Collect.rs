//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Collect: the module-level const and tuple bindings of one parsed Rust file.
//!
//! ## Contract
//!
//! - `Collect_Consts`: the module-level `const` bindings in one parsed file
//!   that resolve to a `sky://` target, resolved to a fixed point so one
//!   `const` may name another.
//! - `Collect_Tuples`: the module-level functions in one parsed file whose last
//!   expression resolves to a `sky://` target, mapped to that target.
//!
//! ## Limits
//!
//! - Resolves only bindings whose initializer resolves through the expression
//!   resolver; a `const` built by a call or a macro other than `format!` is
//!   invisible.
//!
//! Because: the const and tuple bindings feed the same expression resolver as
//! the call arguments.

#[path = "Collect/Collect_Consts.rs"]
pub mod Collect_Consts;

#[path = "Collect/Collect_Tuples.rs"]
pub mod Collect_Tuples;
