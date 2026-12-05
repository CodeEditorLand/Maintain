
//! # Run::Config: the resolved run configuration
//!
//! ## What this is
//!
//! Everything one run has decided: the profile name, the workbench, the
//! resolved environment, the hot-reload and watch switches, the live-reload
//! port, the command, and the working directory.
//!
//! ## Why it exists
//!
//! The standalone entry resolves a profile into values once, then reads them
//! from here. One struct means the header, the command and the child
//! environment all read the same decision.
//!
//! ## What it refuses
//!
//! - A second default: the fallbacks live in `Fallback`.
//! - A derived key: every field pins the shipped spelling, so a PascalCase
//!   identifier never renames a serialized field.
//! - A guessed workbench: an absent flag reads the environment in one fixed
//!   order.
//!
//! Implementation detail: `BrowserEnv`, `WindEnv`, `MountainEnv` and
//! `ElectronEnv` are the four workbench flags this struct's own query reads,
//! and no other definition reads them.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Run::Argument::Struct as Argument;
use crate::Run::Fallback::DebugEnv::Const as DebugEnv;

/// The variable enabling the browser workbench.
const BrowserEnv:&str = "Browser";

/// The variable enabling the Wind workbench.
const WindEnv:&str = "Wind";

/// The variable enabling the Mountain workbench.
const MountainEnv:&str = "Mountain";

/// The variable enabling the Electron workbench.
const ElectronEnv:&str = "Electron";

/// The resolved configuration of one development run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// The profile name this run resolved.
	#[serde(rename = "profile_name")]
	pub ProfileName:String,

	/// The workbench the flags selected.
	#[serde(rename = "workbench")]
	pub Workbench:Option<String>,

	/// The environment the run resolved.
	#[serde(rename = "env_vars")]
	pub EnvVars:HashMap<String, String>,

	/// Whether hot reload is enabled.
	#[serde(rename = "hot_reload")]
	pub HotReload:bool,

	/// Whether watch mode is enabled.
	#[serde(rename = "watch")]
	pub Watch:bool,

	/// The port the live-reload client connects to.
	#[serde(rename = "live_reload_port")]
	pub LiveReloadPort:u16,

	/// The command to execute.
	#[serde(rename = "command")]
	pub Command:Vec<String>,

	/// The directory the command runs in.
	#[serde(rename = "working_dir")]
	pub WorkingDir:PathBuf,
}

impl Struct {
	/// Build one configuration from the switches and a resolved environment.
	pub fn New(Argument:&Argument, EnvVars:HashMap<String, String>) -> Self {
		Self {
			ProfileName:Argument.Profile.clone(),
			Workbench:Argument.Workbench.clone(),
			EnvVars,
			HotReload:Argument.HotReload,
			Watch:Argument.Watch,
			LiveReloadPort:Argument.LiveReloadPort,
			Command:Argument.Command.clone(),
			WorkingDir:Argument.Directory.clone(),
		}
	}

	/// Whether the resolved environment marks this run as a debug run.
	pub fn IsDebug(&self) -> bool {
		self.EnvVars
			.get(DebugEnv)
			.map(|Value| Value == "true")
			.unwrap_or(false)
	}

	/// The workbench the explicit flag names, or the first one enabled.
	pub fn Selected(&self) -> Option<String> {
		let Candidates = [
			(BrowserEnv, "Browser"),
			(WindEnv, "Wind"),
			(MountainEnv, "Mountain"),
			(ElectronEnv, "Electron"),
		];

		match self.Workbench.clone() {
			Some(Chosen) => {
				return Some(Chosen);
			}

			None => {}
		}

		for (Variable, Name) in Candidates {
			let Enabled = self
				.EnvVars
				.get(Variable)
				.map(|Value| Value == "true")
				.unwrap_or(false);

			match Enabled {
				true => {
					return Some(Name.to_string());
				}

				false => {}
			}
		}

		None
	}
}
