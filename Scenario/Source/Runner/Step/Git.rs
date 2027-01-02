//! # Scenario::Runner::Step::Git: named Git fixture lookup and observation
//!
//! ## Contract
//!
//! - `Fixture::Fn`: looks up a named Git fixture by its recorded index.
//! - `After_Action::Fn`: observes one named Git fixture, stores the observation
//!   and applies the optional typed assertions; `ready_when = "assertions"`
//!   polls the fixture until every typed assertion passes or `ready_timeout_ms`
//!   expires.
//!
//! ## Limits
//!
//! - Looks up and observes registered fixtures only; creates nothing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod After_Action;

pub mod Fixture;
