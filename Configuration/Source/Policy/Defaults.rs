//! # Policy::Defaults: the compiled dependency policy
//!
//! ## Contract
//!
//! - `Fn() -> Policy::MaintainPolicy`: return the complete policy every verb
//!   reads: each key takes its `Policy::Fallback` default and every list is
//!   empty.
//! - `MUST` return a complete policy: every nested shape is constructed here,
//!   so a verb never sees a missing field (mechanism: struct literal).
//! - `MUST NOT` read a file: `Policy.json` is retired; the policy is the
//!   compiled defaults and no authored policy file is consulted.
//!
//! ## Limits
//!
//! - Does not accept overrides: no verb sets a policy key at run time; a key
//!   that a verb needs to vary is an argument of that verb.
//!
//! Because: the policy file was removed from the tree, and a verb that still
//! opened it failed with an I/O error instead of answering from the defaults.

mod Gather;

/// The resolved policy: every key at its compiled default.
pub fn Fn() -> crate::Policy::MaintainPolicy {
	crate::Policy::MaintainPolicy {
		Cargo: crate::Policy::Cargo::PolicyCargo {
			Allow: Vec::new(),

			ExpandVersions:
				crate::Policy::Fallback::Cargo::ExpandVersion::Const,

			IgnoreRustVersion:
				crate::Policy::Fallback::Cargo::IgnoreRustVersion::Const,

			Incompatible: crate::Policy::Fallback::Cargo::Incompatible::Const,

			PinStyle: crate::Policy::Fallback::Cargo::PinStyle::Const
				.to_string(),

			Reject: Vec::new(),
		},

		Comment: None,

		Dangerous: crate::Policy::Dangerous::PolicyDangerous {
			Allow: Vec::new(),

			Comment: None,

			Dependents: false,

			Repos: Vec::new(),
		},

		Mode: crate::Policy::Fallback::General::Mode::Const,

		NPM: crate::Policy::NPM::PolicyNPM {
			Allow: Vec::new(),

			Concurrency: crate::Policy::Fallback::NPM::Concurrency::Const,

			DepGroups: crate::Policy::Defaults::Gather::Fn(
				&crate::Policy::Fallback::NPM::DepGroup::Const,
			),

			Reject: Vec::new(),

			Target: crate::Policy::Fallback::NPM::Target::Const.to_string(),
		},

		Python: crate::Policy::Python::PolicyPython {
			Allow: Vec::new(),

			Comment: None,

			Manager: crate::Policy::Fallback::General::Manager::Const
				.to_string(),

			Reject: Vec::new(),
		},

		Registry: crate::Policy::Registry::PolicyRegistry {
			Chain: Vec::new(),

			Comment: None,

			EffectiveLatest: BBTreeMap::new(),

			Fallback: crate::Policy::Fallback::Registry::Lookup::Const
				.to_string(),

			ProtoOrdinate:
				crate::Policy::Fallback::Registry::ProtoOrdinate::Const
					.to_string(),

			Providers: crate::Policy::Defaults::Gather::Fn(
				&crate::Policy::Fallback::Registry::Provider::Const,
			),
		},

		Schema: None,

		Scope: crate::Policy::Scope::PolicyScopeRow {
			Comment: None,

			Exclude: crate::Policy::Defaults::Gather::Fn(
				&crate::Policy::Fallback::Scope::Exclude::Const,
			),

			Extra: Vec::new(),

			Roots: crate::Policy::Defaults::Gather::Fn(
				&crate::Policy::Fallback::Scope::Root::Const,
			),
		},

		Verify: crate::Policy::Verify::PolicyVerify {
			Command: crate::Policy::Fallback::Verify::VerifyCommand::Const
				.to_string(),

			Comment: None,

			Timeout: crate::Policy::Fallback::Verify::VerifyTimeout::Const,
		},

		Version: crate::Policy::Fallback::General::Version::Const,
	}
}

use bbtree::unsync::BBTreeMap;
