//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ParseMountainSources: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ParseMountainSources` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Build the index from already-read `(normalized path, text)` pairs. Tests
/// use this to exercise inference without touching the filesystem.
pub fn Fn(Texts: &[(String, String)]) -> MountainIndex {
	let mut Index = MountainIndex::default();

	for (File, Text) in Texts {
		let Normalized = File.replace('\\', "/").to_ascii_lowercase();

		Index.Files.insert(Normalized.clone(), Text.clone());

		for Literal in ExtractQuoted(Text) {
			Index.FieldReads.insert(Literal.clone());

			Index
				.Literals
				.entry(Literal)
				.or_default()
				.insert(Normalized.clone());
		}

		if IsHandler(&Normalized) {
			ParseArms(File, Text, &mut Index);

			ParseComments(File, Text, &mut Index);
		}

		if Normalized.ends_with("/dispatcher/routes.rs") {
			ParseRoutes(Text, &mut Index);
		}
	}

	Index
}


use super::IsHandler::Fn as IsHandler;
use super::ExtractQuoted::Fn as ExtractQuoted;
use super::ParseArms::Fn as ParseArms;
use super::ParseComments::Fn as ParseComments;
use super::ParseRoutes::Fn as ParseRoutes;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
