//! # Policy::Load: read `Policy.json` and resolve it
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Type<Policy::Struct>`: read `Policy.json` below
//!   `LandRoot`, check it against the schema, merge every present value over
//!   the defaults and return a complete policy.
//! - `MUST` refuse a document that violates the schema at any depth: the parsed
//!   value is checked by `Policy::Check::Fn` before the merge (mechanism:
//!   `Result` from `Check::Fn`).
//! - `MUST` return a complete policy: the merge starts from `Base()`, so an
//!   absent key keeps its default at every depth.
//! - `MUST` refuse a malformed file: an unreadable file is `Enum::IO`, and
//!   invalid JSON, a schema violation or a value serde rejects is
//!   `Enum::Policy`, never a fallback.
//! - `MUST NOT` be duplicated: no other module opens `Policy.json`.
//!
//! ## Limits
//!
//! - Does not merge arrays element by element: a present list replaces the
//!   default list.
//! - Checks the document as written, not the merged result; the defaults
//!   themselves are Rust values and are not walked.
//!
//! Because: the policy file is written by hand and may be partial, so a verb
//! must never see a missing field.
//!
//! Implementation detail: `PolicyFile` names the file, and `Base`, `Gather`
//! and `Merge` are used by `Fn` alone.

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::{
	Policy::Fallback::{
		Concurrency,
		DepGroup,
		Exclude,
		ExpandVersion,
		IgnoreRustVersion,
		Incompatible,
		Lookup,
		Manager,
		Mode,
		PinStyle,
		ProtoOrdinate,
		Provider,
		Root,
		Target,
		VerifyCommand,
		VerifyTimeout,
		Version,
	},
	Runtime::Error::{Enum, Result::Type},
};

/// The file the policy lives in, relative to the Land root.
const PolicyFile:&str = "Policy.json";

/// Read the policy file below `LandRoot` and resolve it.
///
/// # Errors
///
/// Returns `Enum::IO` when `Policy.json` cannot be read, and `Enum::Policy`
/// when it is not valid JSON, violates the schema, or does not deserialize
/// into a `Policy::Struct`.
pub fn Fn(LandRoot:&Path) -> Type<crate::Policy::Struct> {
	let Path = LandRoot.join(PolicyFile);

	let Text = fs::read_to_string(&Path).map_err(Enum::IO)?;

	let Source:Value = serde_json::from_str(&Text).map_err(|Cause| {
		Enum::Policy(format!("{}: {}", Path.display(), Cause))
	})?;

	// The schema is the authority for the file's shape: unknown keys, wrong
	// types and values outside an enum fail here, at any depth.
	crate::Policy::Check::Fn(&Source)?;

	let mut Resolved = serde_json::to_value(Base())
		.map_err(|Cause| Enum::Policy(Cause.to_string()))?;

	Merge(&mut Resolved, &Source);

	serde_json::from_value(Resolved)
		.map_err(|Cause| Enum::Policy(format!("{}: {}", Path.display(), Cause)))
}

/// The policy a file with no keys at all would resolve to.
fn Base() -> crate::Policy::Struct {
	crate::Policy::Struct {
		Cargo:crate::Policy::Cargo::Struct {
			Allow:Vec::new(),

			ExpandVersions:ExpandVersion::Const,

			IgnoreRustVersion:IgnoreRustVersion::Const,

			Incompatible:Incompatible::Const,

			PinStyle:PinStyle::Const.to_string(),

			Reject:Vec::new(),
		},

		Comment:None,

		Dangerous:crate::Policy::Dangerous::Struct {
			Allow:Vec::new(),

			Comment:None,

			Dependents:false,

			Repos:Vec::new(),
		},

		Mode:Mode::Const,

		NPM:crate::Policy::NPM::Struct {
			Allow:Vec::new(),

			Concurrency:Concurrency::Const,

			DepGroups:Gather(&DepGroup::Const),

			Reject:Vec::new(),

			Target:Target::Const.to_string(),
		},

		Python:crate::Policy::Python::Struct {
			Allow:Vec::new(),

			Comment:None,

			Manager:Manager::Const.to_string(),

			Reject:Vec::new(),
		},

		Registry:crate::Policy::Registry::Struct {
			Chain:Vec::new(),

			Comment:None,

			EffectiveLatest:BBTreeMap::new(),

			Fallback:Lookup::Const.to_string(),

			ProtoOrdinate:ProtoOrdinate::Const.to_string(),

			Providers:Gather(&Provider::Const),
		},

		Schema:None,

		Scope:crate::Policy::Scope::Struct {
			Comment:None,

			Exclude:Gather(&Exclude::Const),

			Extra:Vec::new(),

			Roots:Gather(&Root::Const),
		},

		Verify:crate::Policy::Verify::Struct {
			Command:VerifyCommand::Const.to_string(),

			Comment:None,

			Timeout:VerifyTimeout::Const,
		},

		Version:Version::Const,
	}
}

/// Copy a constant list into the owned list the policy holds.
fn Gather(Items:&[&str]) -> Vec<String> {
	Items.iter().map(|Item| Item.to_string()).collect()
}

/// Merge `Source` over `Target`, descending into every shared object; any
/// other value replaces the target.
fn Merge(Target:&mut Value, Source:&Value) {
	match (Target, Source) {
		(Value::Object(Slots), Value::Object(Field)) => {
			for (Key, Item) in Field {
				match Slots.get_mut(Key) {
					Some(Slot) => Merge(Slot, Item),

					None => {
						Slots.insert(Key.clone(), Item.clone());
					},
				}
			}
		},

		(Target, Source) => {
			*Target = Source.clone();
		},
	}
}
