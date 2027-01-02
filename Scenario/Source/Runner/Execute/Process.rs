//! # Scenario::Runner::Execute::Process: one-shot, owned, packaged and extension-suite process actions
//!
//! ## Contract
//!
//! - Declares `ProcessRun` (one bounded one-shot process through
//!   `Adapter::Process::Run`), `ProcessLaunch` (one owned long-lived process
//!   through `Adapter::Process::Owned::Spawn`), `PackagedLaunch` (the packaged
//!   Mountain launch lifecycle through `Adapter::Packaged::Launch`) and
//!   `ExtensionSuite` (run every selected extension suite launch row through
//!   `Adapter::Process::Run`).
//! - Every created process is registered in `State` so `State::Cleanup` stops
//!   or releases it in reverse acquisition order.
//! - `DryRun` returns `Skip` before launching anything.
//!
//! ## Limits
//!
//! - Owns orchestration and reporting only; process and launch mechanics stay
//!   in `Scenario::Adapter`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtensionSuite;

pub mod PackagedLaunch;

pub mod ProcessLaunch;

pub mod ProcessRun;
