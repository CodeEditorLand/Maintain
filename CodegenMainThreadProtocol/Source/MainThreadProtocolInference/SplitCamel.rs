//! # CodegenMainThreadProtocol::MainThreadProtocolInference::SplitCamel: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::SplitCamel` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Text: &str) -> Vec<String> {
	let mut Words: Vec<String> = Vec::new();

	let mut Current = String::new();

	let Chars: Vec<char> = Text.chars().collect();

	for (Position, Character) in Chars.iter().enumerate() {
		if Character.is_ascii_uppercase()
			&& Position > 0
			&& (Chars[Position - 1].is_ascii_lowercase()
				|| Chars[Position - 1].is_ascii_digit())
		{
			if !Current.is_empty() {
				Words.push(Current);

				Current = String::new();
			}
		}

		if Character.is_ascii_alphanumeric() {
			Current.push(Character.to_ascii_lowercase());
		}
	}

	if !Current.is_empty() {
		Words.push(Current);
	}

	Words
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
