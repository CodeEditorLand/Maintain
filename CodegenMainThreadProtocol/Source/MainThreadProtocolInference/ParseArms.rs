//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ParseArms: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ParseArms` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(File: &str, Text: &str, Index: &mut MountainIndex) {
	let Lines: Vec<&str> = Text.lines().collect();

	let mut Offset = 0usize;

	while Offset < Lines.len() {
		let Raw = Lines[Offset];

		let Trimmed = Raw.trim();

		let Indent = Raw.chars().take_while(|Each| *Each == '\t').count();

		if Trimmed.starts_with("//") {
			Offset += 1;

			continue;
		}

		if Indent <= 2
			&& (Trimmed.starts_with('"') || Trimmed.starts_with('|'))
			&& Trimmed.contains('"')
		{
			let mut End = Offset;

			let mut Literals: Vec<String> = Vec::new();

			while End < Lines.len() && End < Offset + 24 {
				let Line = Lines[End];

				Literals.extend(ExtractQuoted(match Line.find("=>") {
					Some(Index_) => &Line[..Index_],

					None => Line,
				}));

				if Line.contains("=>") {
					break;
				}

				let Next = Lines.get(End + 1).copied().unwrap_or("");

				if !(Next.trim_start().starts_with('|')
					|| Next.trim_start().starts_with('"'))
				{
					break;
				}

				End += 1;
			}

			if !Literals.is_empty() {
				let mut Unique: BBTreeSet<String> = BBTreeSet::new();

				for Literal in Literals {
					Unique.insert(Literal);
				}

				Index.Arms.push(Arm {
					File: File.to_string(),
					Line: Offset + 1,
					End: End + 1,
					Literals: Unique.into_iter().collect(),
				});
			}

			Offset = End + 1;

			continue;
		}

		Offset += 1;
	}
}


use super::ExtractQuoted::Fn as ExtractQuoted;
use super::Arm::Struct as Arm;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
