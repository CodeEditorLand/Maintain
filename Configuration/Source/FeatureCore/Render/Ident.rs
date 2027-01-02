//! # FeatureCore::Render::Ident: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Ident` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// A deterministic Rust identifier for a registry feature ID.
pub(super) fn Fn(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len() + 1);

	for (Index, Character) in Text.chars().enumerate() {
		if Character.is_ascii_alphanumeric() || Character == '_' {
			if Index == 0 && Character.is_ascii_digit() {
				Out.push('_');
			}

			Out.push(Character);
		} else {
			Out.push('_');
		}
	}

	if Out.is_empty() {
		Out.push_str("Feature");
	}

	if {
		let Eliminated: &[&str] = &[
			"as", "async", "await", "break", "const", "continue", "crate",
			"dyn", "else", "enum", "extern", "false", "fn", "for", "if",
			"impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
			"ref", "return", "self", "Self", "static", "struct", "super",
			"trait", "true", "type", "unsafe", "use", "where", "while",
		];

		Eliminated
	}
	.contains(&Out.as_str())
	{
		Out.push('_');
	}

	Out
}


use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
