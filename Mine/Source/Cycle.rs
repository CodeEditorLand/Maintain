//! # Mine::Cycle: round, propose, unclaimed, rank and test-sample leaves
//!
//! ## Contract
//!
//! - Declares the `Cycle` children of `Mine`: `Propose`, `Rank`, `Round`,
//!   `TestSample` and `Unclaimed`; each is read from `Mine/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Propose.rs"]
pub mod Propose;

#[path = "Rank.rs"]
pub mod Rank;

#[path = "Round.rs"]
pub mod Round;

#[path = "TestSample.rs"]
pub mod TestSample;

#[path = "Unclaimed.rs"]
pub mod Unclaimed;
