//! # KnowledgeDCE::Digest: the digest-only ingest map of the DCE sources
//!
//! ## Contract
//!
//! - `Digests_Only(Root) -> Result<BBTreeMap<String, String>, String>`: the
//!   exact `Digests` map `Ingest::Fn` produces, without parsing or reading
//!   unchanged files when the opt-in `Hosted::Derivation::Incremental` digest
//!   cache is enabled; used by the Deriver adapter's `Fingerprint` and by
//!   `Provenance::Digest`'s certificate resolver so a cache hit never runs the
//!   full ingest.
//! - `Fact_Text(Root, Name)`: the canonical JSON text of one ingested Rest fact
//!   table read from the typed `Target/Knowledge.redb` store.
//! - `MUST` reuse the Rust owners for every generated mirror and the typed
//!   store rows; no JSON fact file is read.
//!
//! ## Limits
//!
//! - Hashes the raw bytes of the generated mirrors too, so a drift between a
//!   mirror and its Rust owner changes the certificate `Inputs` even though the
//!   decision reads the Rust owner.
//! - Does not write.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::{
	Contract::{
		ChannelRegistrySource,
		ChannelRouteMapSource,
		DefaultPipeSource,
		DefineTableSource,
		FactTables,
		FactsDirectory,
		Join,
		MountainOwnedSource,
		OverlaysSource,
		ProfileDescriptorsSource,
		ProfileEnvDirectory,
		ShimLevelSource,
		TierTableSource,
	},
	JSON::{Object, ReadText, SHA256},
};

/// Canonical JSON text of one ingested Rest fact: every row table and the scan
/// coverage metadata come from the shared `Knowledge.redb` store.
pub fn Fact_Text(Root: &Path, Name: &str) -> Result<String, String> {
	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if Name == "meta" {
		let Row = Store::Upstream::FactScan::Read(&Store)
			.map_err(|Cause| {
				format!(
					"Rest fact scan coverage in {}: {Cause}",
					Store.display()
				)
			})?
			.into_iter()
			.next()
			.ok_or_else(|| {
				String::from(
					"Rest fact scan coverage row is missing; run `Rest Inspect Fact`",
				)
			})?;

		return serde_json::to_string(&serde_json::json!({
			"matched": Row
				.Matched
				.iter()
				.map(|Each| (Each.ID.clone(), Each.Count))
				.collect::<Vec<_>>(),
			"scanned": Row.Scanned,
			"skipped": Row.Skipped,
		}))
		.map_err(|Cause| format!("Rest fact scan coverage: {Cause}"));
	}

	serde_json::to_string(
		&{
			let Eliminated: Result<Vec<Value>, String> = match Name {
				"services" => Store::Contract::Service::JSON_Rows(&Store),

				"consumers" => Store::Projection::Consumer::JSON_Rows(&Store),

				"channels" => Store::Contract::Channel::JSON_Rows(&Store),

				"commands" => Store::Contract::Command::JSON_Rows(&Store),

				Other => {
					return Err(format!(
						"{FactsDirectory}/{Other}.json: unknown Rest fact table"
					));
				},
			};

			Eliminated
		}
		.map_err(|Cause| {
			format!("Rest fact table {Name} in {}: {Cause}", Store.display())
		})?,
	)
	.map_err(|Cause| format!("Rest fact table {Name}: {Cause}"))
}

/// Digest one repo-relative source through the shared metadata-validated
/// file-digest cache; on a cache/stamp failure fall back to `ReadText` so the
/// error spelling and UTF-8 validation match the full ingest.
fn Digest_Source(Root: &Path, Relative: &str) -> Result<String, String> {
	let Path = Join(Root, Relative);

	match Hosted::Derivation::Incremental::File_Digest_IO(&Path) {
		Ok((SHA, _)) => Ok(SHA),

		Err(_) => {
			let Text = ReadText(Root, Relative)?;

			Ok(SHA256(&Text))
		},
	}
}

/// Digest-only ingest: the exact `Digests` map `Fn` produces, without
/// parsing or reading unchanged files when the opt-in incremental cache is
/// enabled.
///
/// The nine direct sources, the five fact tables and the profile
/// environment files are hashed with the shared metadata-validated SHA-256
/// cache; the two composite directory digests are composed from those file
/// digests with the same `Canonical`/`Object`/`SHA256` helpers as `Fn`, so
/// the returned map is byte-for-byte identical to `Fn(Root)?.Digests`.
///
/// # Errors
///
/// Returns the same message as `Fn` when a required file cannot be read.
pub fn Digests_Only(Root: &Path) -> Result<BBTreeMap<String, String>, String> {
	let mut Digests: BBTreeMap<String, String> = BBTreeMap::new();

	for Source in [
		ProfileDescriptorsSource,
		TierTableSource,
		ChannelRouteMapSource,
		ChannelRegistrySource,
		MountainOwnedSource,
		ShimLevelSource,
		OverlaysSource,
		DefineTableSource,
		DefaultPipeSource,
	] {
		Digests.insert(Source.to_string(), Digest_Source(Root, Source)?);
	}

	let Env_Directory = Join(Root, ProfileEnvDirectory);

	let mut Env_Names: Vec<String> = Vec::new();

	if let Ok(Entries) = std::fs::read_dir(&Env_Directory) {
		for Entry in Entries.flatten() {
			if let Some(Stem) = Entry
				.file_name()
				.to_string_lossy()
				.to_string()
				.strip_suffix(".toml")
			{
				Env_Names.push(Stem.to_string());
			}
		}
	}

	Env_Names.sort();

	let mut Env_Hashes: Vec<(&str, Value)> =
		Vec::with_capacity(Env_Names.len());

	for Name in &Env_Names {
		Env_Hashes.push((
			Name.as_str(),
			Value::String(Digest_Source(
				Root,
				&format!("{ProfileEnvDirectory}/{Name}.toml"),
			)?),
		));
	}

	let mut Fact_Hashes: Vec<(&str, Value)> =
		Vec::with_capacity(FactTables.len());

	for Name in FactTables {
		Fact_Hashes
			.push((*Name, Value::String(SHA256(&Fact_Text(Root, Name)?))));
	}

	Digests.insert(
		format!("{FactsDirectory}/*"),
		SHA256(&super::JSON::Canonical(&Object(Fact_Hashes))),
	);

	Digests.insert(
		format!("{ProfileEnvDirectory}/*"),
		SHA256(&super::JSON::Canonical(&Object(Env_Hashes))),
	);

	Ok(Digests)
}
