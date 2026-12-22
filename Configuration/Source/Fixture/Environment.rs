//! # Maintain::Fixture::Environment: the store fixture's environment checks
//!
//! ## Contract
//!
//! - Declares the leaves: `Scratch_Store`, `With_Scratch`, `Channel_Rows`,
//!   `Write_Channel_Rows`, `Poison_Tamper_Row`, `Poison_Empty_Channel_ID`,
//!   `Poison_Digest_Mismatch`, `Poison_Missing_Module`, `Poison_Line_Past_End`,
//!   `Poison_Test_Path`, `Poison_Duplicate_Row`, `Poison_Truncated_Store`,
//!   `Extract`, `Poison_Append_Comment`, `Poison_Append_Whitespace`,
//!   `Cosmetic` (`Fn`) and `Command_Collector` (the OXC visitor struct).
//! - `Check(StorePath, SourceRoot) -> Result<(), String>`: runs every
//!   environment check over the ingested store fixture - baseline determinism
//!   and provenance, source digests, poison detection on a scratch copy, and
//!   the test-fixture exclusion - returning the first failure.
//! - `Baseline`, `Digests_Match`, `Poison_Store_Row`, `Poison_Source_Byte`,
//!   `No_Test_Fixtures`: the individual checks; the test target calls them one
//!   by one.
//! - `Poison` and `Poisons()`: the poison table, one row per poison (`Name`,
//!   `Kind`, `Expect`, `Apply`). Adding a poison is one row, not a new branch
//!   in `Check`.
//! - `Poison_Table(StorePath, SourceRoot) -> Vec<(String, String, bool)>`: runs
//!   every row over a scratch copy and reports `(Name, Kind, Passed)`.
//! - Two poison directions: `semantic` poisons MUST be detected (the fixture
//!   changes, the store refuses the write, or an environment check fails);
//!   `cosmetic` poisons MUST leave the extracted fact rows unchanged.
//! - A missing store is `Ok(())` (`NotEvaluated`): the gate does not fail on an
//!   absent store.
//! - `MUST` fail when a tampered store row leaves the fixture text unchanged,
//!   when an empty channel id is accepted, when a duplicate row key is
//!   accepted, when a recorded source digest does not equal the module file,
//!   when provenance does not resolve (missing module or line past the end),
//!   when a truncated store still reads, or when a test path leaks into the
//!   ingested rows.
//!
//! ## Limits
//!
//! - Reads the current store; does not re-run ingestion.
//! - Each poison row copies the store into a scratch directory and removes it
//!   before returning.
//! - `Digests_Match` hashes each channel module that carries a digest.
//! - The cosmetic rows extract command fact rows with OXC from the pinned
//!   `windowActions.ts` module; they do not re-run ingestion.

use std::path::Path;

use sha2::{Digest, Sha256};

pub mod Channel_Rows;

pub mod Command_Collector;

pub mod Cosmetic;

pub mod Extract;

pub mod Poison_Append_Comment;

pub mod Poison_Append_Whitespace;

pub mod Poison_Digest_Mismatch;

pub mod Poison_Duplicate_Row;

pub mod Poison_Empty_Channel_ID;

pub mod Poison_Line_Past_End;

pub mod Poison_Missing_Module;

pub mod Poison_Tamper_Row;

pub mod Poison_Test_Path;

pub mod Poison_Truncated_Store;

pub mod Scratch_Store;

pub mod With_Scratch;

pub mod Write_Channel_Rows;

/// Whether a module path names a test fixture rather than product source.
pub fn Is_Test(Module:&str) -> bool {
	let Segments:Vec<&str> = Module.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))
	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")
		|| Name.ends_with(".test.tsx")
		|| Name.ends_with(".test.mts")
}

/// Whether a row's module exists under `Root` and a recorded line is in range.
pub fn Resolves(Root:&Path, Module:&str, Line:Option<u32>) -> bool {
	if Module.is_empty() {
		return false;
	}

	let Ok(Text) = std::fs::read_to_string(Root.join(Module)) else {
		return false;
	};

	match Line {
		Some(Value) => Value >= 1 && (Value as usize) <= Text.lines().count(),

		None => true,
	}
}

/// The SHA-256 hex of one byte slice.
pub fn Sha(Bytes:&[u8]) -> String {
	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	Hasher
		.finalize()
		.iter()
		.map(|Byte| format!("{Byte:02x}"))
		.collect::<String>()
}

/// Render the fixture text from the store ingestion rows.
pub fn Fixture(StorePath:&Path) -> String {
	let mut Lines:Vec<String> = Vec::new();

	for Each in Store::Channel::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"channel|{}|{}|{:?}|{:?}|{}",
			Each.ID, Each.Module, Each.Line, Each.SourceSha256, Each.Side
		));
	}

	for Each in Store::Service::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"service|{}|{}|{}|{:?}|{:?}|{}",
			Each.ID,
			Each.Symbol,
			Each.Module,
			Each.Line,
			Each.SourceSha256,
			Each.Side
		));
	}

	Lines.sort();

	Lines.join("\n")
}

/// The fixture render is deterministic and its provenance resolves.
pub fn Baseline(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	let First = Fixture(StorePath);

	let Second = Fixture(StorePath);

	if First != Second {
		return Err(String::from("fixture render is not deterministic"));
	}

	if First.is_empty() {
		return Err(String::from("the store fixture is empty"));
	}

	let Channels = Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?;

	if Channels.is_empty() {
		return Err(String::from("channels are not ingested"));
	}

	for Each in &Channels {
		if !Resolves(SourceRoot, &Each.Module, Each.Line) {
			return Err(format!(
				"channel {} provenance does not resolve: {}:{:?}",
				Each.ID, Each.Module, Each.Line
			));
		}
	}

	let Services = Store::Service::Read(StorePath)
		.map_err(|Each| format!("services read: {Each}"))?;

	if Services.is_empty() {
		return Err(String::from("services are not ingested"));
	}

	for Each in &Services {
		if !Resolves(SourceRoot, &Each.Module, Each.Line) {
			return Err(format!(
				"service {} provenance does not resolve: {}:{:?}",
				Each.ID, Each.Module, Each.Line
			));
		}
	}

	Ok(())
}

/// Every recorded source digest equals the module file's SHA-256.
pub fn Digests_Match(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	for Each in Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
	{
		let Some(Digest) = &Each.SourceSha256 else {
			continue;
		};

		let Bytes =
			std::fs::read(SourceRoot.join(&Each.Module)).map_err(|Error| {
				format!("channel {} module read: {Error}", Each.ID)
			})?;

		if Sha(&Bytes) != *Digest {
			return Err(format!(
				"channel {} source digest does not match the file",
				Each.ID
			));
		}
	}

	Ok(())
}

/// A tampered store row changes the fixture, and an empty id is refused.
pub fn Poison_Store_Row(StorePath:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	Poison_Tamper_Row::Fn(StorePath, Path::new(""))?;

	Poison_Empty_Channel_ID::Fn(StorePath, Path::new(""))?;

	Ok(())
}

/// One appended source byte changes the digest the environment compares.
pub fn Poison_Source_Byte(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	let Row = Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
		.into_iter()
		.find(|Each| Each.SourceSha256.is_some() && !Each.Module.is_empty());

	let Some(Row) = Row else {
		return Ok(());
	};

	let Bytes = std::fs::read(SourceRoot.join(&Row.Module))
		.map_err(|Each| format!("module read: {Each}"))?;

	let Real = Sha(&Bytes);

	let Recorded = Row.SourceSha256.as_ref().expect("digest").clone();

	if Real != Recorded {
		return Err(format!(
			"channel {} recorded digest does not match the source",
			Row.ID
		));
	}

	let mut Poisoned = Bytes.clone();

	Poisoned.push(b' ');

	if Sha(&Poisoned) == Real {
		return Err(String::from(
			"one appended byte did not change the source digest",
		));
	}

	Ok(())
}

/// No ingested row comes from a test fixture path.
pub fn No_Test_Fixtures(StorePath:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	for Each in Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
	{
		if Is_Test(&Each.Module) {
			return Err(format!(
				"channel {} is from a test path: {}",
				Each.ID, Each.Module
			));
		}
	}

	for Each in Store::Service::Read(StorePath)
		.map_err(|Each| format!("services read: {Each}"))?
	{
		if Is_Test(&Each.Module) {
			return Err(format!(
				"service {} is from a test path: {}",
				Each.ID, Each.Module
			));
		}
	}

	Ok(())
}

/// One row of the poison table: a named poison, its direction, the expected
/// outcome and the function that applies and verifies it.
pub struct Poison {
	/// Stable row name.
	pub Name:&'static str,

	/// `semantic` (must be detected) or `cosmetic` (must not change facts).
	pub Kind:&'static str,

	/// `detected`, `refused` or `unchanged`.
	pub Expect:&'static str,

	/// Applies the poison to a scratch store (and source root) and returns
	/// `Ok(())` only when the expected outcome is observed.
	pub Apply:fn(&Path, &Path) -> Result<(), String>,
}

/// The poison table: semantic poisons must be detected, cosmetic poisons must
/// leave the extracted fact rows unchanged.
pub fn Poisons() -> &'static [Poison] {
	&[
		Poison {
			Name:"tamper-store-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Tamper_Row::Fn,
		},
		Poison {
			Name:"empty-channel-id",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Empty_Channel_ID::Fn,
		},
		Poison {
			Name:"digest-mismatch",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Digest_Mismatch::Fn,
		},
		Poison {
			Name:"missing-module",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Missing_Module::Fn,
		},
		Poison {
			Name:"line-past-end",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Line_Past_End::Fn,
		},
		Poison {
			Name:"test-path-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Test_Path::Fn,
		},
		Poison {
			Name:"duplicate-row",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Duplicate_Row::Fn,
		},
		Poison {
			Name:"truncated-store",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Truncated_Store::Fn,
		},
		Poison {
			Name:"append-comment",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Comment::Fn,
		},
		Poison {
			Name:"append-whitespace",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Whitespace::Fn,
		},
	]
}

/// Run every poison row over a scratch copy and report `(Name, Kind, Passed)`.
pub fn Poison_Table(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Vec<(String, String, bool)> {
	if !StorePath.exists() {
		return Vec::new();
	}

	Poisons()
		.iter()
		.map(|Each| {
			let Passed = With_Scratch::Fn(StorePath, Each.Name, |Scratch| {
				(Each.Apply)(Scratch, SourceRoot)
			})
			.is_ok();

			(Each.Name.to_string(), Each.Kind.to_string(), Passed)
		})
		.collect()
}

/// Run every environment check in order and return the first failure.
pub fn Check(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	Baseline(StorePath, SourceRoot)?;

	Digests_Match(StorePath, SourceRoot)?;

	Poison_Store_Row(StorePath)?;

	Poison_Source_Byte(StorePath, SourceRoot)?;

	No_Test_Fixtures(StorePath)?;

	for (Name, Kind, Passed) in Poison_Table(StorePath, SourceRoot) {
		if !Passed {
			return Err(format!(
				"{Kind} poison `{Name}` did not meet its expected outcome"
			));
		}
	}

	Ok(())
}
