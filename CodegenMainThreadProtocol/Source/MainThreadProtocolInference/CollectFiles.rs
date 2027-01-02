//! # CodegenMainThreadProtocol::MainThreadProtocolInference::CollectFiles: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::CollectFiles` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Directory: &Path,

	Out: &mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory).map_err(|Why| {
		format!(
			"main-thread protocol inference: directory {} not readable: {Why}",
			Directory.display()
		)
	})?;

	for Entry in Entries {
		let Path = Entry
			.map_err(|Why| {
				format!("main-thread protocol inference: entry error: {Why}")
			})?
			.path();

		if Path.is_dir() {
			CollectFiles(&Path, Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")
		{
			Out.push(Path);
		}
	}

	Ok(())
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
