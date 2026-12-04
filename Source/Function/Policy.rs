//=============================================================================//
// File Path: Element/Maintain/Source/Function/Policy.rs
//=============================================================================//
// Module: Policy
//
// Brief Description: Read `Policy.json` and resolve it into a full policy.
//
// WHY THIS EXISTS:
// ================
//
// The policy file is written by hand and is allowed to be partial. A verb
// must never see a missing field, so this is the one place that turns a
// file into a complete policy: it reads the file, refuses a key it does
// not know, merges every present value over `Variable::Default`, and hands
// the result on.
//
// WHAT IT REFUSES:
// ================
//
// - An unknown top-level key: a misspelt `scope` would otherwise be
//   silently ignored and the pass would run on defaults.
// - A partial result: the merge starts from a complete default policy, so
//   an absent field keeps its default at every depth, not just the first.
// - A malformed value: a bad `mode`, a string where a list belongs, or a
//   top level that is not an object is a policy error, never a fallback.
// - A second reader: no other module opens `Policy.json`.
//
// Exports: `Load`, the only way a policy enters the process.
//=============================================================================//

use std::{collections::BTreeMap, fs, path::Path};

use serde_json::Value;

use crate::{
	Interface::{
		Error::{Error, Result},
		Policy::{
			Cargo::Cargo,
			Dangerous::Dangerous,
			Npm::Npm,
			Policy,
			Python::Python,
			Registry::Registry,
			Scope::Scope,
			Verify::Verify,
		},
	},
	Variable::Default,
};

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
pub fn Load(LandRoot:&Path) -> Result<Policy> {
	let Path = LandRoot.join(PolicyFile);

	let Text = fs::read_to_string(&Path).map_err(Error::Io)?;

	let Source:Value = serde_json::from_str(&Text).map_err(|Cause| {
		Error::Policy(format!("{}: {}", Path.display(), Cause))
	})?;

	let Object = Source.as_object().ok_or_else(|| {
		Error::Policy(format!(
			"{}: the top level must be an object",
			Path.display()
		))
	})?;

	for Key in Object.keys() {
		if !Known.contains(&Key.as_str()) {
			return Err(Error::Policy(format!(
				"{}: unknown key '{}'",
				Path.display(),
				Key
			)));
		}
	}

	let mut Resolved = serde_json::to_value(Base())
		.map_err(|Cause| Error::Policy(Cause.to_string()))?;

	Merge(&mut Resolved, &Source);

	serde_json::from_value(Resolved).map_err(|Cause| {
		Error::Policy(format!("{}: {}", Path.display(), Cause))
	})
}

/// The policy a file with no keys at all would resolve to.
fn Base() -> Policy {
	Policy {
		Schema: None,
		Comment: None,
		Version: Default::Version,
		Mode: Default::Mode,
		Scope: Scope {
			Roots: Gather(&Default::Roots),
			Extra: Vec::new(),
			Exclude: Gather(&Default::Exclude),
			Comment: None,
		},
		Dangerous: Dangerous {
			Dependents: false,
			Allow: Vec::new(),
			Repos: Vec::new(),
			Comment: None,
		},
		Cargo: Cargo {
			Incompatible: Default::Incompatible,
			IgnoreRustVersion: Default::IgnoreRustVersion,
			ExpandVersions: Default::ExpandVersions,
			PinStyle: Default::PinStyle.to_string(),
			Reject: Vec::new(),
			Allow: Vec::new(),
		},
		Npm: Npm {
			DepGroups: Gather(&Default::DepGroups),
			Concurrency: Default::Concurrency,
			Target: Default::Target.to_string(),
			Reject: Vec::new(),
			Allow: Vec::new(),
		},
		Python: Python {
			Manager: Default::Manager.to_string(),
			Reject: Vec::new(),
			Allow: Vec::new(),
			Comment: None,
		},
		Verify: Verify {
			Command: Default::VerifyCommand.to_string(),
			Timeout: Default::VerifyTimeout,
			Comment: None,
		},
		Registry: Registry {
			ProtoOrdinate: Default::ProtoOrdinate.to_string(),
			Providers: Gather(&Default::Providers),
			Chain: Vec::new(),
			EffectiveLatest: BTreeMap::new(),
			Fallback: Default::Fallback.to_string(),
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
		(Value::Object(Into), Value::Object(From)) => {
			for (Key, Item) in From {
				match Into.get_mut(Key) {
					Some(Slot) => Merge(Slot, Item),
					None => {
						Into.insert(Key.clone(), Item.clone());
					}
				}
			}
		}
		(Target, Source) => {
			*Target = Source.clone();
		}
	}
}
