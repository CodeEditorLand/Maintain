//! # DeriveTrack::Track::Extract::Form: the predicate forms and operation literals read from a domain module.
//!
//! ## Contract
//!
//! - `Forms`: the predicate forms one `Matches` body states.
//! - `ExprForms`: the predicate forms one expression states, when the predicate
//!   is not a match.
//! - `Arms`: the operation literals one `CreateEffect` body implements.
//! - `Patterns`: the string literals one pattern names.
//! - `IsMethod`: whether an expression is the named binding.
//! - `Literal`: the string literal an expression is, when it is one.
//! - `Text`: the source text of one expression, for an unclassified form.
//!
//! ## Limits
//!
//! - A condition this vocabulary does not classify becomes `Other`, never a
//!   prefix.
//!
//! Because: the claimed predicate forms and the implemented operation arms are
//! two projections of the same structural read.

#[path = "Form/Arms.rs"]
pub mod Arms;

#[path = "Form/ExprForms.rs"]
pub mod ExprForms;

#[path = "Form/Forms.rs"]
pub mod Forms;

#[path = "Form/IsMethod.rs"]
pub mod IsMethod;

#[path = "Form/Literal.rs"]
pub mod Literal;

#[path = "Form/Patterns.rs"]
pub mod Patterns;

#[path = "Form/Text.rs"]
pub mod Text;
