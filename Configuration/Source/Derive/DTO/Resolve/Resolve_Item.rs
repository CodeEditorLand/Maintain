//! # Derive::DTO::Resolve::Resolve_Item: Resolve a type path to one derived item.
//!
//! ## Contract
//!
//! - `Fn`: Resolve a type path to one derived item.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Resolve`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::DTO::Manifest::Family::Struct as Family;

/// Resolve a type path to one derived item.
pub(crate) fn Fn(
	All:&BTreeMap<(String, String), String>,

	Family:&str,

	Module:&[String],

	Imports:&BTreeMap<String, Vec<String>>,

	Segments:&[String],

	Depth:usize,
) -> Option<(String, String)> {
	if Depth > 16 {
		return None;
	}

	if Segments.is_empty() {
		return None;
	}

	if Segments[0] == "self" {
		let mut Full = Module.to_vec();

		Full.extend(Segments[1..].iter().cloned());

		return Fn(All, Family, Module, Imports, &Full, Depth + 1);
	}

	if Segments[0] == "super" {
		let mut Up = 0usize;

		while Up < Segments.len() && Segments[Up] == "super" {
			Up += 1;
		}

		let mut Full =
			Module[..Module.len().saturating_sub(Up)].to_vec();

		Full.extend(Segments[Up..].iter().cloned());

		return Fn(All, Family, Module, Imports, &Full, Depth + 1);
	}

	let Join = |Parts:&[String]| Parts.join("::");

	// A `use` alias substitutes its normalized path.
	if let Some(Target) = Imports.get(&Segments[0]) {
		let mut Full = Target.clone();

		Full.extend(Segments[1..].iter().cloned());

		if Full != Segments {
			return Fn(
				All,
				Family,
				Module,
				Imports,
				&Full,
				Depth + 1,
			);
		}
	}

	if Segments[0] == "crate" {
		let Rest = &Segments[1..];

		if Rest.len() >= 3 && Rest[1] == "DTO" {
			let Family = &Rest[0];

			let Key = Join(&Rest[2..]);

			if All.contains_key(&(Family.clone(), Key.clone())) {
				return Some((Family.clone(), Key));
			}
		}

		if Rest.len() >= 2 {
			let Family = &Rest[0];

			let Key = Join(&Rest[1..]);

			if All.contains_key(&(Family.clone(), Key.clone())) {
				return Some((Family.clone(), Key));
			}
		}

		return None;
	}

	// Relative to the current module or one of its parents.
	for Depth in (0..=Module.len()).rev() {
		let mut Candidate = Module[..Depth].to_vec();

		Candidate.extend(Segments.iter().cloned());

		let Key = Join(&Candidate);

		if All.contains_key(&(Family.to_string(), Key.clone())) {
			return Some((Family.to_string(), Key));
		}
	}

	// Any item in the family whose key ends with the path.
	let Suffix = Join(Segments);

	let Matches:Vec<(String, String)> = All
		.keys()
		.filter(|(Each_Family, Key)| {
			Each_Family == Family
				&& (Key == &Suffix || Key.ends_with(&format!("::{Suffix}")))
		})
		.cloned()
		.collect();

	if Matches.len() == 1 {
		return Some(Matches[0].clone());
	}

	// A fully qualified `Family::DTO::Path` reference.
	if Segments.len() >= 3 && Segments[1] == "DTO" {
		let Family = &Segments[0];

		let Key = Join(&Segments[2..]);

		if All.contains_key(&(Family.clone(), Key.clone())) {
			return Some((Family.clone(), Key));
		}

		// The source may name a re-exported module path rather than the
		// physical category path (for example `LanguageFeature::DTO::Range`
		// for the item declared at `LanguageFeature::DTO::Span::Range`).
		let Matches:Vec<(String, String)> = All
			.keys()
			.filter(|(Each_Family, Each_Key)| {
				Each_Family == Family
					&& (Each_Key == &Key
						|| Each_Key.ends_with(&format!("::{Key}")))
			})
			.cloned()
			.collect();

		if Matches.len() == 1 {
			return Some(Matches[0].clone());
		}
	}

	None
}
