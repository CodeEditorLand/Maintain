
//! # Policy::Load: read `Policy.json` and resolve it
//!
//! ## What this is
//!
//! The one reader of the policy file: it reads the file, refuses a key it
//! does not know, merges every present value over the defaults, and returns
//! a complete policy.
//!
//! ## Why it exists
//!
//! The policy file is written by hand and is allowed to be partial. A verb
//! must never see a missing field, so this is the one place that turns a
//! file into a complete policy.
//!
//! ## What it refuses
//!
//! - An unknown top-level key: a misspelt `scope` would otherwise be
//!   silently ignored and the pass would run on defaults.
//! - A partial result: the merge starts from a complete default policy, so
//!   an absent field keeps its default at every depth.
//! - A malformed value: a bad mode, a string where a list belongs, or a top
//!   level that is not an object is a policy error, never a fallback.
//! - A second reader: no other module opens `Policy.json`.
//!
//! Implementation detail: `PolicyFile` names the file, `Known` lists the keys
//! the top level may carry, and `Base`, `Gather` and `Merge` are used by `Fn`
//! alone.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::Policy::Fallback::{
	Concurrency, DepGroups, Exclude, ExpandVersions, IgnoreRustVersion,
	Incompatible, Lookup, Manager, Mode, PinStyle, ProtoOrdinate, Providers,
	Roots, Target, VerifyCommand, VerifyTimeout, Version,
};
use crate::Runtime::Error::{Enum, Result::Type};

/// The file the policy lives in, relative to the Land root.
const PolicyFile:&str = "Policy.json";

/// Every key the policy file may carry at its top level.
const Known:[&str; 11] = [
	"$schema",
	"comment",
	"version",
	"mode",
	"scope",
	"dangerous",
	"cargo",
	"npm",
	"python",
	"verify",
	"registry",
];

/// Read the policy file below `LandRoot` and resolve it.
pub fn Fn(LandRoot:&Path) -> Type<crate::Policy::Struct> {
	let Path = LandRoot.join(PolicyFile);

	let Text = fs::read_to_string(&Path).map_err(Enum::IO)?;

	let Source:Value = serde_json::from_str(&Text).map_err(|Cause| {
		Enum::Policy(format!("{}: {}", Path.display(), Cause))
	})?;

	let Object = Source.as_object().ok_or_else(|| {
		Enum::Policy(format!(
			"{}: the top level must be an object",
			Path.display()
		))
	})?;

	for Key in Object.keys() {
		match Known.contains(&Key.as_str()) {
			true => {}

			false => {
				return Err(Enum::Policy(format!(
					"{}: unknown key '{}'",
					Path.display(),
					Key
				)));
			}
		}
	}

	let mut Resolved = serde_json::to_value(Base())
		.map_err(|Cause| Enum::Policy(Cause.to_string()))?;

	Merge(&mut Resolved, &Source);

	serde_json::from_value(Resolved).map_err(|Cause| {
		Enum::Policy(format!("{}: {}", Path.display(), Cause))
	})
}

/// The policy a file with no keys at all would resolve to.
fn Base() -> crate::Policy::Struct {
	crate::Policy::Struct {
		Schema: None,

		Comment: None,

		Version: Version::Const,

		Mode: Mode::Const,

		Scope: crate::Policy::Scope::Struct {
			Roots: Gather(&Roots::Const),

			Extra: Vec::new(),

			Exclude: Gather(&Exclude::Const),

			Comment: None,
		},

		Dangerous: crate::Policy::Dangerous::Struct {
			Dependents: false,

			Allow: Vec::new(),

			Repos: Vec::new(),

			Comment: None,
		},

		Cargo: crate::Policy::Cargo::Struct {
			Incompatible: Incompatible::Const,

			IgnoreRustVersion: IgnoreRustVersion::Const,

			ExpandVersions: ExpandVersions::Const,

			PinStyle: PinStyle::Const.to_string(),

			Reject: Vec::new(),

			Allow: Vec::new(),
		},

		NPM: crate::Policy::NPM::Struct {
			DepGroups: Gather(&DepGroups::Const),

			Concurrency: Concurrency::Const,

			Target: Target::Const.to_string(),

			Reject: Vec::new(),

			Allow: Vec::new(),
		},

		Python: crate::Policy::Python::Struct {
			Manager: Manager::Const.to_string(),

			Reject: Vec::new(),

			Allow: Vec::new(),

			Comment: None,
		},

		Verify: crate::Policy::Verify::Struct {
			Command: VerifyCommand::Const.to_string(),

			Timeout: VerifyTimeout::Const,

			Comment: None,
		},

		Registry: crate::Policy::Registry::Struct {
			ProtoOrdinate: ProtoOrdinate::Const.to_string(),

			Providers: Gather(&Providers::Const),

			Chain: Vec::new(),

			EffectiveLatest: BTreeMap::new(),

			Fallback: Lookup::Const.to_string(),

			Comment: None,
		},
	}
}

/// Copy a constant list into the owned list the policy holds.
fn Gather(Items:&[&str]) -> Vec<String> {
	Items.iter().map(|Item| Item.to_string()).collect()
}

/// Merge `Source` over `Target`, descending into every shared object.
fn Merge(Target:&mut Value, Source:&Value) {
	match (Target, Source) {
		(Value::Object(Slots), Value::Object(Fields)) => {
			for (Key, Item) in Fields {
				match Slots.get_mut(Key) {
					Some(Slot) => Merge(Slot, Item),

					None => {
						Slots.insert(Key.clone(), Item.clone());
					}
				}
			}
		}

		(Target, Source) => {
			*Target = Source.clone();
		}
	}
}
