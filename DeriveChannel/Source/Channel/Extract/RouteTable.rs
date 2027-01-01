//! # DeriveChannel::Channel::Extract::RouteTable: the channel route metadata read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<(Vec<Alias::ProjectAlias>,
//!   Vec<Predicate::ProjectPredicateRow>, Vec<Tier::ProjectTier>, Vec<Swallow::ProjectSwallow>),
//!   Vec<String>>`: parses the Rust source, finds the `Route` module and
//!   returns the `Alias`, `Predicate`, `Tier` and `Swallow` constants' rows in
//!   declaration order.
//! - `MUST` read the rows from the constants' initialisers, never from a regex
//!   over the file text (mechanism: `syn::parse_file` and
//!   `Derive::Table::Row`).
//! - Refuses a source that does not parse, a missing `Route` module, a missing
//!   `Alias`, `Predicate`, `Tier` or `Swallow` constant, a non-string field and
//!   a row of the wrong arity with `Err(Vec<String>)` prefixed with `Path`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only `Route::Alias` (two-element string tuples), `Route::Predicate`
//!   (string list), `Route::Tier` (two-element string tuples) and
//!   `Route::Swallow` (three-element string tuples); other constants in the
//!   module are ignored.
//! - Does not evaluate a constant path; a row built from a named constant is
//!   refused rather than guessed.
//!
//! Cohesive mechanism: `Fn`, `Const`, `PathAttr`, `ParseModule`, `Constant`,
//! `Aliases`, `Predicates`, `Tiers` and `Swallows` are one extraction pass over
//! the `Route` module.

#[path = "RouteTable/Aliases.rs"]
pub mod Aliases;

#[path = "RouteTable/Const.rs"]
pub mod Const;

#[path = "RouteTable/Constant.rs"]
pub mod Constant;

#[path = "RouteTable/Fn.rs"]
pub mod Fn;

#[path = "RouteTable/ParseModule.rs"]
pub mod ParseModule;

#[path = "RouteTable/PathAttr.rs"]
pub mod PathAttr;

#[path = "RouteTable/Predicates.rs"]
pub mod Predicates;

#[path = "RouteTable/Swallows.rs"]
pub mod Swallows;

#[path = "RouteTable/Tiers.rs"]
pub mod Tiers;
