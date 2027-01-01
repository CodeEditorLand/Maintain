//! # DeriveChannel::Channel::Project: the event table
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

#[path = "Project/Alias.rs"]
pub mod Alias;

#[path = "Project/Call.rs"]
pub mod Call;

#[path = "Project/Event.rs"]
pub mod Event;

#[path = "Project/Name.rs"]
pub mod Name;

#[path = "Project/Predicate.rs"]
pub mod Predicate;

#[path = "Project/Relay.rs"]
pub mod Relay;

#[path = "Project/Route.rs"]
pub mod Route;

#[path = "Project/Swallow.rs"]
pub mod Swallow;

#[path = "Project/Tier.rs"]
pub mod Tier;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Channel.Event/0";
