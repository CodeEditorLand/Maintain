//! # Identity::Configuration::Read: read the configuration the caller states
//!
//! ## What this is
//!
//! The reader: the variables a Cargo build script receives, the target features
//! it resolved, the compiler's own version and commit, and the fixed list of
//! inputs this reader cannot see - folded into one value, returned with its
//! digest and coverage.
//!
//! ## Why it exists
//!
//! Cargo knows the configuration and the build script does not, so the only
//! honest way to state it is to read what Cargo says and to name what it does
//! not. The coverage is derived from that list rather than declared: an empty
//! `Unresolved` is `Complete`, and anything else is `Partial`, so the claim can
//! never be wider than the capture.
//!
//! The readable value is returned beside the digest. It used to be discarded
//! after hashing, so a reader that wanted to know which target triple or which
//! rustflags produced a build had to re-run the capture; the value is now the
//! evidence a later card can store.
//!
//! The environment is an argument rather than a global read, because the same
//! reader has to run inside a build script - where Cargo sets the variables -
//! and inside a test, where it does not. A reader that can only be tested by
//! being a build script is a reader nobody tests.
//!
//! ## What it refuses
//!
//! - A default for a missing variable: `TARGET`, `HOST` and `PROFILE` are
//!   stated by the caller or the reader refuses, instead of inventing `debug`.
//! - A `rustc` that cannot be run: the compiler's identity is not optional, so
//!   the failure is a `Command` refusal.
//! - An unlisted gap: the five inputs below are named in the value, so the seal
//!   covers the admission.
//! - The environment at large: only named variables are asked for, never the
//!   whole environment, so a stray `PATH` or `HOME` cannot move a key.
//! - A digest without its value: the two are returned together, so a caller
//!   cannot keep the key and lose what it names.
//!
//! Implementation detail: `Variable`, `Features` and `Compiler` are used by
//! `Fn` alone.

use super::{
	super::{Coverage, Domain, Profile, Schema},
	Struct,
};

/// The inputs this reader cannot observe, named rather than omitted.
const Unresolved:[&str; 5] =
	["linker", "lto", "codegen-units", "native-toolchain", "generated-sources"];

/// The environment names this reader asks for, in the order it asks.
pub const Names:[&str; 9] = [
	"TARGET",
	"HOST",
	"PROFILE",
	"OPT_LEVEL",
	"DEBUG",
	"CARGO_CFG_PANIC",
	"CARGO_CFG_TARGET_FEATURE",
	"CARGO_ENCODED_RUSTFLAGS",
	"RUSTFLAGS",
];

/// Read one compilation's configuration, as a value and its domain.
pub fn Fn<Lookup:Fn(&str) -> Option<String>>(
	Schema:Schema::Type,
	Profile:Profile::Enum,
	Lookup:Lookup,
) -> super::super::Error::Result::Type<(Struct, Domain::Struct)> {
	let Value = Struct {
		Target:Variable(&Lookup, "TARGET")?,

		Host:Variable(&Lookup, "HOST")?,

		Profile:Variable(&Lookup, "PROFILE")?,

		OptLevel:Variable(&Lookup, "OPT_LEVEL")?,

		Debug:Variable(&Lookup, "DEBUG")?,

		Panic:Variable(&Lookup, "CARGO_CFG_PANIC")?,

		Features:Features(&Variable(&Lookup, "CARGO_CFG_TARGET_FEATURE")?),

		Rustflags:Lookup("CARGO_ENCODED_RUSTFLAGS")
			.or_else(|| Lookup("RUSTFLAGS"))
			.unwrap_or_default(),

		Rustc:Compiler()?,

		Unresolved:Unresolved.iter().map(|Each| Each.to_string()).collect(),
	};

	let Coverage = match Value.Unresolved.is_empty() {
		true => {
			Coverage::Enum::Complete(super::Digest::Fn(Schema, Profile, &Value))
		},

		false => {
			Coverage::Enum::Partial(super::Digest::Fn(Schema, Profile, &Value))
		},
	};

	Ok((Value, Coverage))
}

/// One variable the caller states, or the refusal that says it did not.
fn Variable<Lookup:Fn(&str) -> Option<String>>(
	Lookup:&Lookup,

	Name:&str,
) -> super::super::Error::Result::Type<String> {
	Lookup(Name).ok_or_else(|| {
		super::super::Error::Enum::Refused(format!(
			"{Name} is not stated by the caller"
		))
	})
}

/// The enabled target features, sorted and deduplicated.
fn Features(Value:&str) -> Vec<String> {
	let mut Out:Vec<String> = Value
		.split(',')
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// The compiler's release and commit, as `rustc -vV` reports them.
fn Compiler() -> super::super::Error::Result::Type<String> {
	let Program =
		std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());

	let Output = std::process::Command::new(&Program)
		.arg("-vV")
		.output()
		.map_err(|Each| {
			super::super::Error::Enum::Command(format!("{Program} -vV: {Each}"))
		})?;

	let Text = String::from_utf8_lossy(&Output.stdout);

	let mut Release = String::new();

	let mut Commit = String::new();

	for Line in Text.lines() {
		match Line.strip_prefix("release: ") {
			Some(Each) => Release = Each.trim().to_string(),

			None => {},
		}

		match Line.strip_prefix("commit-hash: ") {
			Some(Each) => Commit = Each.trim().to_string(),

			None => {},
		}
	}

	match Release.is_empty() {
		true => {
			Err(super::super::Error::Enum::Command(format!(
				"{Program} -vV named no release"
			)))
		},

		false => Ok(format!("{Release} {Commit}").trim().to_string()),
	}
}
