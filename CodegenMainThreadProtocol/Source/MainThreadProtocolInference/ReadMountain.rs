//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ReadMountain: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ReadMountain` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Read all Mountain customer Rust sources and build the inference index.
///
/// # Errors
///
/// Returns a message when the Mountain source directory or one of its `.rs`
/// files cannot be read.
pub fn Fn(LandRoot: &Path) -> Result<MountainIndex, String> {
	let mut Files: Vec<std::path::PathBuf> = Vec::new();

	CollectFiles(&LandRoot.join(MountainSource), &mut Files)?;

	Files.sort();

	let mut Texts: Vec<(String, String)> = Vec::new();

	for Path in Files {
		let Text = std::fs::read_to_string(&Path).map_err(|Why| {
			format!(
				"main-thread protocol inference: mountain source {} not readable: {Why}",
				Path.display()
			)
		})?;

		Texts.push((NormalizePath(&Path), Text));
	}

	Ok(ParseMountainSources(&Texts))
}


use super::CollectFiles::Fn as CollectFiles;
use super::NormalizePath::Fn as NormalizePath;
use super::ParseMountainSources::Fn as ParseMountainSources;
use super::MountainSource::Const as MountainSource;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
