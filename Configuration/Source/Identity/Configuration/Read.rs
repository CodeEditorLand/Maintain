//! # Identity::Configuration::Read: read the configuration the caller states
//!
//! ## What this is
//!
//! The reader: the variables the inventory declares, read through the caller's
//! lookup, folded with the target features Cargo resolved, the compiler's own
//! version and commit, and the fixed list of inputs this reader cannot see -
//! into one value, returned with its digest and coverage.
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
//! The names are not stated here. The reader asks the lookup for the
//! inventory's list and for nothing else, and then reads its fields out of what
//! came back, so a name it needs and the inventory omits is a refusal rather
//! than a second read. The compiler's own program name is one of those names:
//! `RUSTC` is declared, looked up through the same seam, and never read from
//! the process.
//!
//! ## What it refuses
//!
//! - A default for a missing variable: `TARGET`, `HOST` and `PROFILE` are
//!   stated by the caller or the reader refuses, instead of inventing `debug`.
//! - A name the inventory does not declare: the reader cannot ask for one, so a
//!   required name the inventory omits is a refusal that says so.
//! - A `rustc` that cannot be run: the compiler's identity is not optional, so
//!   the failure is a `Command` refusal.
//! - An unlisted gap: the five inputs below are named in the value, so the seal
//!   covers the admission.
//! - The environment at large: only named variables are asked for, never the
//!   whole environment, so a stray `PATH` or `HOME` cannot move a key.
//! - A digest without its value: the two are returned together, so a caller
//!   cannot keep the key and lose what it names.
//!
//! Implementation detail: `Declared`, `Variable`, `Optional` and `Compiler` are
//! used by `Fn` alone.

use FactoryMacro::T;

use super::{
	super::{Coverage, Domain, Inventory, Profile, Schema},
	Struct,
};

/// The inputs this reader cannot observe, named rather than omitted.
const Unresolved:[&str; 5] =
	["linker", "lto", "codegen-units", "native-toolchain", "generated-sources"];

/// Read one compilation's configuration, as a value and its domain.
pub fn Fn<Lookup:Fn(&str) -> Option<String>>(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Inventory:&Inventory::Struct,

	Lookup:Lookup,
) -> super::super::Error::Result::Type<(Struct, Domain::Struct)> {
	let Stated = Declared(Inventory, &Lookup);

	let Value = Struct {
		Target:Variable(&Stated, "TARGET")?,

		Host:Variable(&Stated, "HOST")?,

		Profile:Variable(&Stated, "PROFILE")?,

		OptLevel:Variable(&Stated, "OPT_LEVEL")?,

		Debug:Variable(&Stated, "DEBUG")?,

		Panic:Variable(&Stated, "CARGO_CFG_PANIC")?,

		Features:Features(&Variable(&Stated, "CARGO_CFG_TARGET_FEATURE")?),

		Rustflags:T!(Optional(&Stated, "CARGO_ENCODED_RUSTFLAGS")
			.or_else(|| Optional(&Stated, "RUSTFLAGS"))
			|> Default),

		Rustc:Compiler(
			&Optional(&Stated, "RUSTC").unwrap_or_else(|| "rustc".to_string()),
		)?,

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

/// Every declared name, asked once, in inventory order.
///
/// This is the only call site of the lookup: a name the inventory does not list
/// is never asked for, and a field read below can only answer from this list.
fn Declared<Lookup:Fn(&str) -> Option<String>>(
	Inventory:&Inventory::Struct,

	Lookup:&Lookup,
) -> Vec<(String, Option<String>)> {
	Inventory
		.Environment
		.iter()
		.map(|Each| (Each.Name.clone(), Lookup(&Each.Name)))
		.collect()
}

/// One variable the caller states, or the refusal that says it did not.
fn Variable(
	Stated:&[(String, Option<String>)],

	Name:&str,
) -> super::super::Error::Result::Type<String> {
	match Stated.iter().find(|Each| Each.0 == Name) {
		Some((_, Some(Each))) => Ok(Each.clone()),

		Some((_, None)) => {
			Err(super::super::Error::Enum::Refused(format!(
				"{Name} is not stated by the caller"
			)))
		},

		None => {
			Err(super::super::Error::Enum::Refused(format!(
				"the inventory does not declare {Name}, so the configuration \
				 cannot be named"
			)))
		},
	}
}

/// One optional variable, or none when the inventory omits or does not state
/// it.
fn Optional(Stated:&[(String, Option<String>)], Name:&str) -> Option<String> {
	Stated.iter().find(|Each| Each.0 == Name).and_then(|Each| Each.1.clone())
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
fn Compiler(Program:&str) -> super::super::Error::Result::Type<String> {
	let Output = std::process::Command::new(Program)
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
