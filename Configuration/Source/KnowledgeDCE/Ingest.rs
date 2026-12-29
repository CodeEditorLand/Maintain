//! # KnowledgeDCE::Ingest: read every DCE source once and digest its raw bytes
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Ingested, String>`: read the eight direct sources, the
//!   generated profile environments and the five Rest fact tables; the four row
//!   tables (`services`, `consumers`, `channels`, `commands`) come from the
//!   typed `Target/Knowledge.redb` tables and `meta` from the remaining staged
//!   the typed `Store::Upstream::FactScan` row; build the normalized `Values`
//!   and the `Digests` map keyed by repo-relative path (the fact inputs and the
//!   profile-env directory fold into one digest each).
//! - `Digests_Only(Root) -> Result<BTreeMap<String, String>, String>`: the
//!   exact `Digests` map of `Fn` without parsing or reading unchanged files
//!   when the opt-in `Hosted::Derivation::Incremental` digest cache is enabled;
//!   used by the Deriver adapter's `Fingerprint` so a cache hit never runs the
//!   full ingest.
//! - `MUST` reuse the Rust owners for every generated mirror: the compiled
//!   profile descriptors (`Build::Resolution::Profile_Descriptor::All`), the
//!   tier capability table (`Codegen::Output::Tier::Table::Capabilities`), the
//!   IPC route tables (`Common::IPC::Channel::Route::{Tier,Alias,Predicate}`),
//!   the channel registry (`Common::IPC::Channel::Enum::All`) and the shared
//!   define table (`Common::Runtime::Build::Define::Table`).
//! - `MUST` parse only the authored TypeScript facts that have no Rust owner
//!   through `Parse` (OXC), and the profile environments through `toml`.
//!
//! ## Limits
//!
//! - Hashes the raw bytes of the generated mirrors too, so a drift between a
//!   mirror and its Rust owner changes the certificate `Inputs` even though the
//!   decision reads the Rust owner.
//! - Does not write.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde_json::Value;

use super::{
	Contract::{
		ChannelRegistrySource,
		ChannelRouteMapSource,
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
	Values::{DefineRow, Descriptor, Facts, Overlay, TierRow, Values},
};

/// The normalized values and raw-byte digests produced by one ingest pass.
#[derive(Clone, Debug)]
pub struct Ingested {
	pub Values:Values,

	pub Digests:BTreeMap<String, String>,
}

/// Convert one `toml::Value` scalar to the string the JavaScript machine saw.
fn Env_String(Value:&toml::Value) -> String {
	match Value {
		toml::Value::String(Each) => Each.clone(),

		toml::Value::Boolean(Each) => Each.to_string(),

		toml::Value::Integer(Each) => Each.to_string(),

		toml::Value::Float(Each) => Each.to_string(),

		Other => Other.to_string(),
	}
}

/// Parse one generated profile `.toml` into its `[env]` string map.
fn Parse_Env(Text:&str) -> BTreeMap<String, String> {
	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	let Ok(Value) = toml::from_str::<toml::Value>(Text) else {
		return Out;
	};

	if let Some(Env) = Value.get("env").and_then(toml::Value::as_table) {
		for (Key, Value) in Env {
			Out.insert(Key.clone(), Env_String(Value));
		}
	}

	Out
}

/// The `String(...)` coercion the graph's `ServicesBySide` uses for a fact row.
fn Fact_String(Value:Option<&Value>) -> String {
	match Value {
		Some(Value::String(Each)) => Each.clone(),

		Some(Value::Null) | None => "unknown".to_string(),

		Some(Value::Bool(Each)) => Each.to_string(),

		Some(Value::Number(Each)) => Each.to_string(),

		Some(Other) => super::JSON::Compact(Other),
	}
}

/// Count an array-valued fact table, or zero when the JSON is not an array.
fn Fact_Length(Value:&Value) -> usize {
	Value.as_array().map(Vec::len).unwrap_or(0)
}

/// Build the compact Rest fact counts from the parsed fact tables.
fn Parse_Facts(Raw:&BTreeMap<String, String>) -> Result<Facts, String> {
	let mut Out = Facts::default();

	let Services:Value = serde_json::from_str(
		Raw.get("services").map(String::as_str).unwrap_or("null"),
	)
	.map_err(|Cause| format!("{FactsDirectory}/services.json: {Cause}"))?;

	if let Some(Rows) = Services.as_array() {
		Out.Services = Rows.len();

		for Row in Rows {
			*Out.ServicesBySide
				.entry(Fact_String(Row.get("Side")))
				.or_insert(0) += 1;

			Out.ServiceIDs.push(Fact_String(Row.get("ID")));
		}
	}

	Out.ServiceIDs.sort();

	for (Name, Target) in [
		("consumers", &mut Out.Consumers),
		("channels", &mut Out.Channels),
		("commands", &mut Out.Commands),
	] {
		*Target = Fact_Length(&{
			let Eliminated:Value = serde_json::from_str(
				Raw.get(Name).map(String::as_str).unwrap_or("null"),
			)
			.map_err(|Cause| {
				format!("{FactsDirectory}/{Name}.json: {Cause}")
			})?;

			Eliminated
		});
	}

	Ok(Out)
}

/// Canonical JSON text of one ingested Rest fact: every row table and the scan
/// coverage metadata come from the shared `Knowledge.redb` store.
fn Fact_Text(Root:&Path, Name:&str) -> Result<String, String> {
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
			let Eliminated:Result<Vec<Value>, String> = match Name {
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

/// Snapshot the compiled-in profile descriptors in name order.
fn Profile_Descriptors() -> Vec<Descriptor> {
	let mut Out:Vec<Descriptor> =
		crate::Build::Resolution::Profile_Descriptor::All()
			.iter()
			.map(|Each| {
				Descriptor {
					Name:Each.Name.to_string(),
					Base:Each.Base.to_string(),
					Reactor:Each.Reactor,
					Cargo_Profile:Each.Cargo_Profile.to_string(),
					Preset:Each.Preset.to_string(),
					Shell:Each.Shell.to_string(),
					Workbench:Each.Workbench.to_string(),
					ExtensionHost:Each.ExtensionHost.to_string(),
					Transport:Each.Transport.to_string(),
					Preset_Compile:Each.Preset_Compile.to_string(),
					LandRoute:Each.LandRoute.to_string(),
					Variant:Each.Variant.to_string(),
					Pack:Each.Pack.to_string(),
					Boot:Each.Boot,
					Product:Each.Product.to_string(),
					Flavor:Each.Flavor.to_string(),
					Icon:Each.Icon.to_string(),
					Route_Features:Each
						.Route_Features
						.iter()
						.map(|Feature| (*Feature).to_string())
						.collect(),
					DevLog:Each.DevLog,
					Features:Each
						.Features
						.iter()
						.map(|Feature| (*Feature).to_string())
						.collect(),
				}
			})
			.collect();

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Out
}

/// The tier capability rows, with each allowed union sorted by code unit.
fn Tier_Rows() -> BTreeMap<String, TierRow> {
	let mut Out:BTreeMap<String, TierRow> = BTreeMap::new();

	for Capability in crate::Codegen::Output::Tier::Table::Capabilities::All() {
		let mut Allowed:Vec<String> =
			Capability.Values.iter().map(|Each| (*Each).to_string()).collect();

		Allowed.sort();

		Out.insert(
			Capability.Name.to_string(),
			TierRow {
				Allowed,
				Default:Capability.Default.to_string(),
				Key:Capability.Name.to_string(),
				TypeCapability:Capability.Name.to_string(),
			},
		);
	}

	Out
}

/// Read the Common IPC route tier table into a prefix -> capability map.
fn Route_Tier() -> BTreeMap<String, String> {
	Common::IPC::Channel::Route::Tier
		.iter()
		.map(|(Prefix, Capability)| {
			((*Prefix).to_string(), (*Capability).to_string())
		})
		.collect()
}

/// Read the Common IPC route alias table into a channel -> prefix map.
fn Route_Alias() -> BTreeMap<String, String> {
	Common::IPC::Channel::Route::Alias
		.iter()
		.map(|(Channel, Prefix)| {
			((*Channel).to_string(), (*Prefix).to_string())
		})
		.collect()
}

/// The channel route prefix projection `Wire.slice(0, Wire.indexOf(":"))` uses.
fn Channel_Prefix(Wire:&str) -> String {
	match Wire.find(':') {
		Some(Index) => Wire[..Index].to_string(),

		None => {
			let End = Wire.len().saturating_sub(1);

			Wire[..End].to_string()
		},
	}
}

/// Every distinct route prefix from the Common channel registry, sorted.
fn Channel_Prefixes() -> Vec<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Variant in Common::IPC::Channel::Enum::All() {
		Out.insert(Channel_Prefix(Variant.AsStr()));
	}

	Out.into_iter().collect()
}

/// The shared define vocabulary from `Common::Runtime::Build::Define::Table`.
fn Define_Rows() -> Vec<DefineRow> {
	Common::Runtime::Build::Define::Table::Const
		.iter()
		.map(|(Define, Env, Default, Kind)| {
			DefineRow {
				Define:(*Define).to_string(),
				Env:(*Env).to_string(),
				Default:(*Default).to_string(),
				Kind:(*Kind).to_string(),
			}
		})
		.collect()
}

/// Digest one repo-relative source through the shared metadata-validated
/// file-digest cache; on a cache/stamp failure fall back to `ReadText` so the
/// error spelling and UTF-8 validation match the full ingest.
fn Digest_Source(Root:&Path, Relative:&str) -> Result<String, String> {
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
/// The eight direct sources, the five fact tables and the profile
/// environment files are hashed with the shared metadata-validated SHA-256
/// cache; the two composite directory digests are composed from those file
/// digests with the same `Canonical`/`Object`/`SHA256` helpers as `Fn`, so
/// the returned map is byte-for-byte identical to `Fn(Root)?.Digests`.
///
/// # Errors
///
/// Returns the same message as `Fn` when a required file cannot be read.
pub fn Digests_Only(Root:&Path) -> Result<BTreeMap<String, String>, String> {
	let mut Digests:BTreeMap<String, String> = BTreeMap::new();

	for Source in [
		ProfileDescriptorsSource,
		TierTableSource,
		ChannelRouteMapSource,
		ChannelRegistrySource,
		MountainOwnedSource,
		ShimLevelSource,
		OverlaysSource,
		DefineTableSource,
	] {
		Digests.insert(Source.to_string(), Digest_Source(Root, Source)?);
	}

	let Env_Directory = Join(Root, ProfileEnvDirectory);

	let mut Env_Names:Vec<String> = Vec::new();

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

	let mut Env_Hashes:Vec<(&str, Value)> = Vec::with_capacity(Env_Names.len());

	for Name in &Env_Names {
		Env_Hashes.push((
			Name.as_str(),
			Value::String(Digest_Source(
				Root,
				&format!("{ProfileEnvDirectory}/{Name}.toml"),
			)?),
		));
	}

	let mut Fact_Hashes:Vec<(&str, Value)> =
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

/// Read every source once, parse it, and digest the raw bytes.
///
/// # Errors
///
/// Returns a message naming the source path when a required file cannot be
/// read, or when a Rest fact table is not valid JSON.
pub fn Fn(Root:&Path) -> Result<Ingested, String> {
	let mut Raw:BTreeMap<String, String> = BTreeMap::new();

	for Source in [
		ProfileDescriptorsSource,
		TierTableSource,
		ChannelRouteMapSource,
		ChannelRegistrySource,
		MountainOwnedSource,
		ShimLevelSource,
		OverlaysSource,
		DefineTableSource,
	] {
		Raw.insert(Source.to_string(), ReadText(Root, Source)?);
	}

	let Env_Directory = Join(Root, ProfileEnvDirectory);

	let mut Env_Names:Vec<String> = Vec::new();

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

	let mut Env_Raw:BTreeMap<String, String> = BTreeMap::new();

	for Name in &Env_Names {
		Env_Raw.insert(
			Name.clone(),
			ReadText(Root, &format!("{ProfileEnvDirectory}/{Name}.toml"))?,
		);
	}

	let mut Fact_Raw:BTreeMap<String, String> = BTreeMap::new();

	for Name in FactTables {
		Fact_Raw.insert((*Name).to_string(), Fact_Text(Root, Name)?);
	}

	let mut Digests:BTreeMap<String, String> = BTreeMap::new();

	for (Source, Text) in &Raw {
		Digests.insert(Source.clone(), SHA256(Text));
	}

	let Fact_Hashes:Vec<(&str, Value)> = FactTables
		.iter()
		.map(|Name| {
			(
				*Name,
				Value::String(SHA256(
					Fact_Raw.get(*Name).map(String::as_str).unwrap_or(""),
				)),
			)
		})
		.collect();

	Digests.insert(
		format!("{FactsDirectory}/*"),
		SHA256(&super::JSON::Canonical(&Object(Fact_Hashes))),
	);

	let Env_Hashes:Vec<(&str, Value)> = Env_Raw
		.iter()
		.map(|(Name, Text)| (Name.as_str(), Value::String(SHA256(Text))))
		.collect();

	Digests.insert(
		format!("{ProfileEnvDirectory}/*"),
		SHA256(&super::JSON::Canonical(&Object(Env_Hashes))),
	);

	let Overlays:BTreeMap<String, Overlay> = super::Parse::Overlays(
		Raw.get(OverlaysSource).map(String::as_str).unwrap_or(""),
	);

	Ok(Ingested {
		Values:Values {
			ProfileDescriptors:Profile_Descriptors(),

			ProfileEnvs:Env_Raw
				.iter()
				.map(|(Name, Text)| (Name.clone(), Parse_Env(Text)))
				.collect(),

			TierRows:Tier_Rows(),

			ChannelRouteTier:Route_Tier(),

			ChannelRouteAlias:Route_Alias(),

			RoutePredicatePrefixes:Common::IPC::Channel::Route::Predicate
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),

			ChannelPrefixes:Channel_Prefixes(),

			MountainOwnedRoutes:super::Parse::Pins(
				Raw.get(MountainOwnedSource).map(String::as_str).unwrap_or(""),
			),

			ShimLevels:super::Parse::ShimLevels(
				Raw.get(ShimLevelSource).map(String::as_str).unwrap_or(""),
			),

			Overlays,

			DefineTable:Define_Rows(),

			Facts:Parse_Facts(&Fact_Raw)?,
		},
		Digests,
	})
}
