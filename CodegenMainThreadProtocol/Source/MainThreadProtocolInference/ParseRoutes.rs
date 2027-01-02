//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ParseRoutes: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ParseRoutes` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Text: &str, Index: &mut MountainIndex) {
	let Bytes = Text.as_bytes();

	let mut Offset = 0usize;

	while Offset < Bytes.len() {
		let Some(Relative) = Text[Offset..].find("(\"") else {
			break;
		};

		let mut Cursor = Offset + Relative + 2;

		let mut Literal = String::new();

		let mut Escaped = false;

		while Cursor < Bytes.len() {
			let Character = Bytes[Cursor] as char;

			Cursor += 1;

			if Escaped {
				Literal.push(Character);

				Escaped = false;

				continue;
			}

			if Character == '\\' {
				Escaped = true;

				continue;
			}

			if Character == '"' {
				break;
			}

			Literal.push(Character);
		}

		if let Some(AfterComma) =
			(&Text[Cursor..]).trim_start().strip_prefix(',')
		{
			if let Some(AfterRoute) =
				AfterComma.trim_start().strip_prefix("Route::")
			{
				let Length = AfterRoute
					.chars()
					.take_while(|Each| {
						Each.is_ascii_alphanumeric() || *Each == '_'
					})
					.count();

				if Length > 0 {
					let Variant = AfterRoute[..Length].to_string();

					Index
						.RouteGroups
						.entry(Variant.clone())
						.or_default()
						.insert(Literal.clone());

					Index
						.RouteAliases
						.entry(Literal)
						.or_default()
						.insert(Variant);
				}
			}
		}

		Offset = Cursor;
	}
}


use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
