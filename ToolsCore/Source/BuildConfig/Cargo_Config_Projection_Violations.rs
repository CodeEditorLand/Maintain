//! # ToolsCore::BuildConfig::Cargo_Config_Projection_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Cargo_Config_Projection_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Drift between root `.cargo/config.toml` and the TemplateCore CargoConfig
/// Head/Tail owner. The projection is the exact concatenation of the two
/// authored TOML sources; any other content is stale or hand-edited.
pub(super) fn Fn(Root: &Path) -> Vec<String> {
	let Head = std::fs::read_to_string(Root.join(CARGO_CONFIG_HEAD));

	let Tail = std::fs::read_to_string(Root.join(CARGO_CONFIG_TAIL));

	let Actual = std::fs::read_to_string(Root.join(CARGO_CONFIG));

	match (Head, Tail, Actual) {
		(Ok(Head), Ok(Tail), Ok(Actual)) => {
			let Expected = format!("{Head}{Tail}");

			if Actual == Expected {
				return Vec::new();
			}

			let mut Line = 0usize;

			for (Index, (Left, Right)) in
				Actual.lines().zip(Expected.lines()).enumerate()
			{
				if Left != Right {
					Line = Index + 1;

					break;
				}
			}

			if Line == 0 {
				Line = Actual.lines().count().min(Expected.lines().count()) + 1;
			}

			vec![format!(
				"{CARGO_CONFIG}: differs from the TemplateCore CargoConfig Head/Tail projection (first differing line {Line}); regenerate with `cargo run -q -p Maintain -- Template`"
			)]
		},

		(Err(Why), ..) => {
			vec![format!("{CARGO_CONFIG_HEAD}: {Why}")]
		},

		(_, Err(Why), _) => {
			vec![format!("{CARGO_CONFIG_TAIL}: {Why}")]
		},

		(_, _, Err(Why)) => {
			vec![format!("{CARGO_CONFIG}: {Why}")]
		},
	}
}


use super::Cargo_Config::Const as CARGO_CONFIG;
use super::Cargo_Config_Head::Const as CARGO_CONFIG_HEAD;
use super::Cargo_Config_Tail::Const as CARGO_CONFIG_TAIL;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
