//! # Template::Profiles::Digest: semantic input identities for generated profile outputs
//!
//! ## Contract
//!
//! - `Profile(Resolved) -> String`: digest of exactly the fields
//!   `Render::Profile::Fn` reads (`Name`, `Cargo_Profile`, `ExtensionHost` and
//!   the sorted `Environment` map).
//! - `Pairings(&[Resolved]) -> String`, `Aliases(&[Resolved]) -> String` and
//!   `Descriptors(&[Resolved]) -> String`: digests of the fields each aggregate
//!   renderer reads, in profile order.
//! - `MUST` be deterministic: every string field is length-prefixed and the
//!   environment map is hashed in sorted key order, so map iteration order
//!   never changes the digest.
//!
//! ## Limits
//!
//! - Owns input identity only; rendering and file projection stay in `Render`
//!   and `Project`.

/// The semantic generator version prefix shared by every profile output
/// identity; bump when profile output semantics change (never on an unrelated
/// package-version bump).
pub const Version: &str = "Maintain.Template.Profiles@1";

/// Semantic digest of one generated profile config file.
pub fn Profile(Profile: &Resolved) -> String {
	let mut Text = String::new();

	Field(&mut Text, &Profile.Name);

	Field(&mut Text, &Profile.Cargo_Profile);

	Field(&mut Text, &Profile.ExtensionHost);

	Environment_Fields(&mut Text, &Profile.Environment);

	Hash("land.template-profile/1", &Text)
}

/// Semantic digest of the generated pairing manifest.
pub fn Pairings(Profiles: &[Resolved]) -> String {
	let mut Text = String::new();

	let _ = write!(Text, "{}:", Profiles.len());

	for Profile in Profiles {
		Field(&mut Text, &Profile.Name);

		Field(&mut Text, &Profile.Cargo_Profile);

		Field(&mut Text, &Profile.Alias_Package);

		Fields(&mut Text, &Profile.Alias_Features);

		Fields(&mut Text, &Profile.Features);

		Field(&mut Text, &Profile.Preset);

		Field(&mut Text, &Profile.Variant);
	}

	Hash("land.template-pairings/1", &Text)
}

/// Semantic digest of the generated Cargo alias table.
pub fn Aliases(Profiles: &[Resolved]) -> String {
	let mut Text = String::new();

	let _ = write!(Text, "{}:", Profiles.len());

	for Profile in Profiles {
		Field(&mut Text, &Profile.Name);

		Field(&mut Text, &Profile.Alias_Package);

		Fields(&mut Text, &Profile.Alias_Features);
	}

	Hash("land.template-aliases/1", &Text)
}

/// Semantic digest of the generated Rust profile descriptor table.
pub fn Descriptors(Profiles: &[Resolved]) -> String {
	let mut Text = String::new();

	let _ = write!(Text, "{}:", Profiles.len());

	for Profile in Profiles {
		Field(&mut Text, &Profile.Name);

		Field(&mut Text, &Profile.Base);

		Field(&mut Text, if Profile.Reactor { "true" } else { "false" });

		Field(&mut Text, &Profile.Cargo_Profile);

		Field(&mut Text, &Profile.Preset);

		Field(&mut Text, &Profile.Shell);

		Field(&mut Text, &Profile.Workbench);

		Field(&mut Text, &Profile.ExtensionHost);

		Field(&mut Text, &Profile.Transport);

		Field(&mut Text, &Profile.Preset_Compile);

		Field(&mut Text, &Profile.LandRoute);

		Field(&mut Text, &Profile.Variant);

		Field(&mut Text, &Profile.Pack);

		Field(&mut Text, if Profile.Boot { "true" } else { "false" });

		Field(&mut Text, &Profile.Product);

		Field(&mut Text, &Profile.Flavor);

		Field(&mut Text, &Profile.Icon);

		Fields(&mut Text, &Profile.Route_Features);

		Field(&mut Text, if Profile.DevLog { "true" } else { "false" });

		Fields(&mut Text, &Profile.Features);
	}

	Hash("land.template-descriptors/1", &Text)
}

fn Hash(Tag: &str, Text: &str) -> String {
	Hosted::Stage::Digest_Parts(&[Tag, Version, Text])
}

fn Field(Out: &mut String, Value: &str) {
	let _ = write!(Out, "{}:{}", Value.len(), Value);
}

fn Fields<T: AsRef<str>>(Out: &mut String, Values: &[T]) {
	let _ = write!(Out, "{}:", Values.len());

	for Value in Values {
		Field(Out, Value.as_ref());
	}
}

fn Environment_Fields(
	Out: &mut String,

	Environment: &BBTreeMap<String, String>,
) {
	let _ = write!(Out, "{}:", Environment.len());

	for (Key, Value) in Environment {
		Field(Out, Key);

		Field(Out, Value);
	}
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;

use crate::Template::Profiles::Resolve::Resolved;
