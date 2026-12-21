//! # Fixture::Environment: the store fixture's environment checks
//!
//! ## Contract
//!
//! - `Check(StorePath, SourceRoot) -> Result<(), String>`: runs every
//!   environment check over the ingested store fixture - baseline determinism
//!   and provenance, source digests, poison detection on a scratch copy, and
//!   the test-fixture exclusion - returning the first failure.
//! - `Baseline`, `Digests_Match`, `Poison_Store_Row`, `Poison_Source_Byte`,
//!   `No_Test_Fixtures`: the individual checks; the test target calls them one
//!   by one.
//! - A missing store is `Ok(())` (`NotEvaluated`): the gate does not fail on an
//!   absent store.
//! - `MUST` fail when a tampered store row leaves the fixture text unchanged,
//!   when an empty channel id is accepted, when a recorded source digest does
//!   not equal the module file, when provenance does not resolve, or when a
//!   test path leaks into the ingested rows.
//!
//! ## Limits
//!
//! - Reads the current store; does not re-run ingestion.
//! - `Poison_Store_Row` copies the store into a scratch directory and removes
//!   it before returning.
//! - `Digests_Match` hashes each channel module that carries a digest.

use std::path::Path;

use sha2::{Digest, Sha256};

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

	let Baseline = Fixture(StorePath);

	let Scratch = std::env::temp_dir()
		.join(format!("maintain-fixture-env-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	std::fs::create_dir_all(&Scratch)
		.map_err(|Each| format!("scratch directory: {Each}"))?;

	let Poisoned = Scratch.join("Knowledge.redb");

	std::fs::copy(StorePath, &Poisoned)
		.map_err(|Each| format!("store copy: {Each}"))?;

	let mut Rows = Store::Channel::Read(&Poisoned)
		.map_err(|Each| format!("channels read: {Each}"))?;

	if Rows.is_empty() {
		let _ = std::fs::remove_dir_all(&Scratch);

		return Ok(());
	}

	Rows[0].ID = format!("{}-poisoned", Rows[0].ID);

	Store::Channel::Write(&Poisoned, &Rows)
		.map_err(|Each| format!("poisoned write: {Each}"))?;

	let After = Fixture(&Poisoned);

	if Baseline == After {
		let _ = std::fs::remove_dir_all(&Scratch);

		return Err(String::from(
			"a tampered store row left the fixture text unchanged",
		));
	}

	let mut Invalid = Rows.clone();

	Invalid[0].ID = String::new();

	let Refused = Store::Channel::Write(&Poisoned, &Invalid).is_err();

	let _ = std::fs::remove_dir_all(&Scratch);

	if !Refused {
		return Err(String::from(
			"an empty channel id was accepted by the store",
		));
	}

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

	Ok(())
}
