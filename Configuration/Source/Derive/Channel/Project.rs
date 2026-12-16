//! # Derive::Channel::Project: the event table
//!
//! ## What this is
//!
//! The schema constant and the record declaration for one channel table.
//!
//! ## Why it exists
//!
//! One table, one module: the extraction produces a list of events, and a
//! caller that wants the whole map does not need a second structure.
//!
//! ## What it refuses
//!
//! - A map keyed by string: order is the declaration order, and a map would
//!   lose it.

pub mod Call;

pub mod Event;

pub mod Relay;

pub mod Route;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Channel.Event/0";
