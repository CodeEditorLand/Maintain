//! # GeneratorRegistry::Input: registry input declarations, input kinds and declaration constructors
//!
//! ## Contract
//!
//! - Declares the `Input` family leaves; consumers use path-qualified names
//!   such as `Module::Item::Fn` through the declared `pub mod` children.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Declare_Digest;

pub mod Declare_File;

pub mod Declare_Owner;

pub mod Derived;

pub mod Input_Declaration;

pub mod Input_Kind;
