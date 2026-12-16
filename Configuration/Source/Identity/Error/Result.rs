//! # Identity::Error::Result: the type every capture returns
//!
//! ## What this is
//!
//! One alias: `Type<T>` is `Result<T, Identity::Error::Enum>`.
//!
//! ## Why it exists
//!
//! A capture either establishes a fact or states why it could not, and every
//! signature in this context says which. Naming the pair once keeps a caller
//! from inventing a second failure type beside it, which is how two error
//! shapes end up describing one failure.
//!
//! ## What it refuses
//!
//! - A boxed error: the reason is a sentence the caller prints, not a cause it
//!   inspects.
//! - A panic: a capture that cannot establish a fact returns, so a build
//!   outside a repository can record `Unresolved` instead of stopping the
//!   compiler.
//! - A second alias: there is one result type in this context.

/// A capture result: the value, or the reason there is none.
pub type Type<T> = std::result::Result<T, super::Enum>;
