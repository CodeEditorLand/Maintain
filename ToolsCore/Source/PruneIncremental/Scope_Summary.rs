//! # ToolsCore::PruneIncremental::Scope_Summary: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Scope_Summary` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Names of the scopes that contributed a section, for the summary line.
pub(super) fn Fn(Report: &Report, Options: &Options) -> String {
	if Report.Sections.is_empty() {
		return "no candidates".to_string();
	}

	match Options.Scope {
		Scope::Incremental => {
			let Profiles: Vec<String> = Report
				.Sections
				.iter()
				.filter_map(|Each| Each.Profile.clone())
				.collect();

			if Profiles.is_empty() {
				"no profiles".to_string()
			} else {
				Profiles.join(", ")
			}
		},

		Scope::Temp => "tmp".to_string(),

		Scope::Cache => "build-reactor".to_string(),

		Scope::All => "incremental, tmp, build-reactor".to_string(),
	}
}


use super::Options::Struct as Options;
use super::Report::Struct as Report;
use super::Scope::Enum as Scope;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
