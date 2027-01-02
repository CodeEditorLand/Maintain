//! # Scenario::Runner::Execute::Fixture: workspace, extension and Git fixture actions
//!
//! ## Contract
//!
//! - Declares the fixture actions: `FixtureWorkspace` (create and register one
//!   workspace fixture), `ExtensionFixture` (snapshot and optionally stage one
//!   extension fixture), `GitFixture` (create, register and observe one Git
//!   fixture), `GitObserve` (observe one named Git fixture) and `GitStage` /
//!   `GitUnstage` (stage or unstage paths then observe).
//! - Every fixture creation registers the acquired resource in `State` so
//!   `State::Cleanup` releases it in reverse acquisition order.
//! - `DryRun` returns `Skip` before creating anything.
//!
//! ## Limits
//!
//! - Creates and observes fixtures only; Git operations route through
//!   `Scenario::Fixture`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtensionFixture;

pub mod FixtureWorkspace;

pub mod GitFixture;

pub mod GitObserve;

pub mod GitStage;

pub mod GitUnstage;
