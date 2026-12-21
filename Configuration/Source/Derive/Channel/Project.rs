//! # Derive::Channel::Project: the event table
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Channel.Event/0"` these values
//!   are written against.
//! - Declares the record children `Alias`, `Call`, `Event`, `Predicate`,
//!   `Relay`, `Route`, `Swallow` and `Tier`.
//!
//! ## Limits
//!
//! - Does not read or parse a table; `Extract` owns the parse.
//! - Does not map by key: `Event` is a list in declaration order, and a map
//!   would lose that order.

pub mod Alias;

pub mod Call;

pub mod Event;

pub mod Predicate;

pub mod Relay;

pub mod Route;

pub mod Swallow;

pub mod Tier;

/// The record schema these values are written against.
pub const Schema:&str = "Land.Channel.Event/0";
