//! # Inventory::Manifest: every crate and package, with its identity
//!
//! ## Contract
//!
//! - `Fn(LandRoot, &Policy::MaintainPolicy) -> Type<()>`: discovers manifests through
//!   `Policy::Scope::Discover`, reads Cargo `package`, Python `project` and NPM
//!   `name`/`version`, and prints one row per manifest plus `total`.
//! - `MUST` use the policy's scope so the inventory sees the same manifests as
//!   the update pass.
//! - `MUST NOT` read dependency blocks; only the manifest's own identity keys.
//! - Refuses a manifest that cannot be read or parsed (mechanism: `Result` with
//!   `Enum::Manifest`), and a discovery error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not invent a name or version; an undeclared value prints `-`.
//! - Cargo workspace inheritance is resolved only from the Land root's
//!   `workspace.package.version`; other inheritance forms are not resolved.
//! - Parallel row building preserves discovery order and reports the first
//!   error in that order (mechanism: `Runtime::Pool::Ordered::Fn::Fn`).
//!
//! Implementation detail: `Identity::Fn`, `NPM::Fn`, `Field::Fn`,
//! `Document::Fn`, `Found::Fn`, `Key::Fn`, `Carried::Fn`, `Workspace::Fn`,
//! `Word::Fn` and `Shown::Fn` are used by `Fn` alone.

mod Support;

/// Print every manifest the policy lets the pass see, with its identity.
///
/// # Errors
///
/// Returns the discovery error, and `Enum::Manifest` when a manifest cannot be
/// read or parsed; the pool reports the first such error in discovery order.
pub fn Fn(LandRoot:&Path, Resolved:&crate::Policy::MaintainPolicy) -> ErrorResultType<()> {

	let Found = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	let Inherited =
		crate::Inventory::Manifest::Support::Read::Workspace::Fn(LandRoot);

	// Every manifest is one file read and one parse of its own, so the rows
	// are built on the pool and printed here in discovery order. A manifest
	// that cannot be read still fails the pass with the first error in that
	// order, which is the file a sequential pass would have named.
	let Rows = ::Runtime::Pool::Ordered::Fn::Fn(
		&Found,

		|Each:&::Manifest::ManifestManifest| {
			crate::Inventory::Manifest::Support::Row::Identity::Fn(
				Each,

				Inherited.as_deref(),
			)
		},
	)?;

	for Row in Rows {
		println!(
			"{}	{}	{}	{}",

			crate::Inventory::Manifest::Support::Row::Word::Fn(&Row.Kind),

			Row.Path.display(),

			crate::Inventory::Manifest::Support::Row::Shown::Fn(
				Row.Name.as_deref()
			),

			crate::Inventory::Manifest::Support::Row::Shown::Fn(
				Row.Version.as_deref()
			)
		);
	}

	println!("total	{}", Found.len());

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Manifest::Kind;
