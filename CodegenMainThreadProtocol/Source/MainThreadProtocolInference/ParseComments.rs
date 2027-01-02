//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ParseComments: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ParseComments` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(File: &str, Text: &str, Index: &mut MountainIndex) {
	let Lines: Vec<&str> = Text.lines().collect();

	let mut Offset = 0usize;

	while Offset < Lines.len() {
		if !Lines[Offset].trim().starts_with("//") {
			Offset += 1;

			continue;
		}

		let Start = Offset;

		let mut Block: Vec<&str> = Vec::new();

		while Offset < Lines.len() && Lines[Offset].trim().starts_with("//") {
			Block.push(Lines[Offset]);

			Offset += 1;
		}

		Index.Comments.push(Comment {
			File: File.to_string(),
			Start: Start + 1,
			End: Offset,
			Text: Block.join("\n"),
		});
	}
}


use super::Comment::Struct as Comment;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
