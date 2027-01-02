//! # Scenario::Runner::Context: the inputs shared by every step of one run
//!
//! ## Contract
//!
//! - `Struct`: the inputs shared by every step of one run: the Land root, the
//!   neutral in-repo run root (`Target/scenario` unless `run_root` overrides it),
//!   the dry-run flag and the `--Scenario-Argument` overrides.
//! - `New`, `Package_Directory`, `Extension_Source`, `Runs_Directory`, `Host`
//!   and `Port` read the run inputs and overrides; `As_Container` wraps the row
//!   as the canonical `ScenarioContext` Container row (`Type`).
//!
//! ## Limits
//!
//! - Carries inputs only; `State` owns acquired resources.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Extension_Source;

pub mod Host;

pub mod New;

pub mod Package_Directory;

pub mod Port;

pub mod Runs_Directory;

/// The inputs shared by every step of one run.
#[derive(Clone, Debug)]
pub struct Struct {
	/// The Land repository root.
	pub Land_Root: PathBuf,

	/// The neutral in-repo run root holding scenario outputs
	/// (`Target/scenario` unless `run_root` overrides it).
	pub Run_Root: PathBuf,

	/// Whether mutating and launching actions are suppressed.
	pub DryRun: bool,

	/// `--Scenario-Argument` overrides.
	pub Overrides: BBTreeMap<String, String>,
}

// Canonical ScenarioContext Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	Kind,
	"ScenarioContext",
	Struct,
	Columns = ["Land_Root", "Run_Root", "DryRun", "Overrides"]
);

/// Canonical Container row for one Context.
pub type Type = Carrier::Row<Kind>;

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
