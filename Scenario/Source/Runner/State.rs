//! # Scenario::Runner::State: stateful resources one run acquires
//!
//! ## Contract
//!
//! - `Struct`: the report metadata, environment/package/extension/planned-run
//!   and log observations, REPL and CDP clients, the launched packaged process,
//!   owned processes, workspace, Git and extension fixtures, leases, captured
//!   observations, typed outcomes, the run-scoped log directory and artifacts.
//! - `New`: the empty state carrying only the report timestamp and scenario ID.
//! - `Cleanup`: releases every resource in reverse acquisition order.
//!
//! ## Limits
//!
//! - One run only; not shared across threads.
//!
//! Schema index: this file declares its children and owns `Struct`.

pub mod Cleanup;

pub mod New;

/// Stateful resources one run acquires.
pub(in crate::Runner) struct Struct {
	pub(in crate::Runner) Generated_At: String,

	pub(in crate::Runner) Scenario_ID: String,

	pub(in crate::Runner) Environment: Option<BBTreeMap<String, String>>,

	pub(in crate::Runner) Gate: Option<ProductionParity::Environment::Gate>,

	pub(in crate::Runner) Package: Option<Value>,

	pub(in crate::Runner) Extensions: Option<Value>,

	pub(in crate::Runner) Planned_Run: Option<Value>,

	pub(in crate::Runner) Located: Option<Log::Locate::Located>,

	pub(in crate::Runner) Summary: Option<Log::Summary>,

	pub(in crate::Runner) Repl: Option<Adapter::REPL::Client>,

	pub(in crate::Runner) CDP: Option<Adapter::CDP::Client>,

	pub(in crate::Runner) Launched: Option<Adapter::Packaged::Launched>,

	pub(in crate::Runner) Owned: Vec<Adapter::Process::Owned>,

	pub(in crate::Runner) Fixtures: Vec<Fixture::Workspace>,

	pub(in crate::Runner) Git_Fixtures: Vec<Fixture::Git::Repository>,

	pub(in crate::Runner) Git_Index: BBTreeMap<String, usize>,

	pub(in crate::Runner) Leases: Vec<Fixture::Lease>,

	pub(in crate::Runner) Extension_Root: Option<PathBuf>,

	pub(in crate::Runner) Extension_Fixtures: Vec<Fixture::Extension::Staged>,

	pub(in crate::Runner) Extension_Snapshots: Vec<Fixture::Extension::Snapshot_Guard>,

	pub(in crate::Runner) Observations: BBTreeMap<String, Value>,

	pub(in crate::Runner) Outcomes: Vec<Assertion::Outcome>,

	pub(in crate::Runner) Log_Directory: Option<PathBuf>,

	pub(in crate::Runner) Artifacts: BBTreeMap<String, Value>,
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::Adapter;
use crate::Assertion;
use crate::Fixture;
use crate::Log;
use crate::ProductionParity;
