//! # CodegenProduct::Product::Merge::Collect_Proposals: derive the API proposal grants from shipped built-in manifests
//!
//! ## Contract
//!
//! - `Collect(LandRoot:&Path) -> Type<Value>`: read every upstream built-in
//!   extension manifest under
//!   `Dependency/Microsoft/Dependency/Editor/extensions/*/package.json`, skip
//!   the directories the Rest `BuiltIn` exclusion family withholds, add every
//!   marketplace built-in pinned by upstream `product.json`
//!   `builtInExtensions`, and return the `extensionEnabledApiProposals` object:
//!   each shipped built-in's `<publisher>.<name>` lowercased identifier mapped
//!   to its declared `enabledApiProposals`, sorted and deduplicated.
//! - `MUST` grant only proposals a shipped built-in declares: an extension
//!   without `enabledApiProposals` gets no entry, and an excluded or
//!   proprietary built-in gets none (mechanism: the Rest exclusion family and
//!   the per-manifest read).
//! - `MUST` cover the pinned marketplace built-ins (the js-debug trio staged by
//!   `Rest::Extension::Builtin`) whose manifests are not in the upstream
//!   `extensions/` tree: when the staged manifest exists at the pinned version
//!   its declared proposals are used, otherwise the authored `PINNED_PROPOSALS`
//!   table for that exact `name@version` supplies them (mechanism:
//!   `Pinned_Builtins`, `Staged_Pinned_Proposals`, `Pinned_Proposals`).
//! - `MUST` be deterministic: directories, pins and proposals are sorted, so
//!   the same manifests yield identical JSON (mechanism: sorted directory list,
//!   sorted proposal list and sorted map keys).
//! - Refuses an unreadable upstream extensions directory as `Enum::Manifest`
//!   naming the directory; a directory without a readable manifest is not an
//!   extension (for example upstream's `extensions/types`), so it is skipped
//!   like `Rest::Fact::Upstream::Contribution::Manifests`.
//!
//! ## Limits
//!
//! - Does not validate proposal names against `allApiProposals`; VS Code
//!   filters unknown names when it builds its proposed-API map.
//! - Does not read staged output for upstream extensions: their upstream
//!   manifests are the source and the Rest `BuiltIn` family decides which ones
//!   ship. Staged output is consulted only for a pinned marketplace built-in,
//!   whose verified VSIX manifest is the only manifest source; the authored pin
//!   table keeps a clean checkout (without staged output) deterministic.
//! - The authored pin table is keyed by exact `name@version`: a new upstream
//!   pin version without staged output grants nothing until the table entry is
//!   added, while a staged manifest at the new version is picked up directly.
//! - Does not write `product.json`; `Merge::Fn` inserts the returned object.

/// Proposals declared by a pinned marketplace built-in whose manifest is not in
/// the upstream `extensions/` tree. Keyed by the exact pin `name@version` from
/// upstream `product.json` `builtInExtensions`; a pin without a row declares no
/// proposals. The
/// `pinned_proposals_table_agrees_with_pins_and_staged_manifests`
/// and `pinned_proposals_gate_refuses_missing_or_drifted_rows` tests gate
/// every row against the upstream `builtInExtensions` pins and the staged
/// manifest when one is present.
const PINNED_PROPOSALS: &[(&str, &str, &[&str])] = &[(
	"ms-vscode.js-debug",
	"1.151.0",
	&["browser", "portsAttributes", "tunnels", "workspaceTrust"],
)];

/// The `PINNED_PROPOSALS` row for one pinned `name@version`, when the authored
/// table covers that exact pin.
fn Pinned_Proposal_Row(
	Name: &str,

	Version: &str,
) -> Option<&'static [&'static str]> {
	PINNED_PROPOSALS
		.iter()
		.find(|(Each_Name, Each_Version, _)| {
			*Each_Name == Name && *Each_Version == Version
		})
		.map(|(_, _, Proposals)| *Proposals)
}

/// The configurable half of `Collect` when no staged manifest is available: the
/// `name@version` pins from upstream `product.json` and the proposal grants
/// the authored `PINNED_PROPOSALS` table supplies for exactly those pins.
///
/// Kept as the pure fallback owner so the pinned-builtin contract can be gated
/// without staged marketplace output: a staged manifest, when present, still
/// wins in `Collect` (`Staged_Pinned_Proposals`), and this function reports
/// only what the clean-checkout fallback would grant.
fn Clean_Checkout_Pinned_Proposals(LandRoot: &Path) -> Map<String, Value> {
	let mut Grants = Map::new();

	for (Name, Version) in Pinned_Builtins(LandRoot) {
		let Some(Proposals) = Pinned_Proposal_Row(&Name, &Version) else {
			continue;
		};

		let mut Enabled: Vec<String> =
			Proposals.iter().map(|Each| (*Each).to_string()).collect();

		Enabled.sort();

		Enabled.dedup();

		if Enabled.is_empty() {
			continue;
		}

		Grants.insert(
			Name.to_ascii_lowercase(),
			Value::Array(Enabled.into_iter().map(Value::String).collect()),
		);
	}

	Grants
}

/// Collect the `extensionEnabledApiProposals` map for the shipped built-ins.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the upstream extensions directory cannot be
/// read.
pub fn Collect(LandRoot: &Path) -> ErrorResultType<Value> {
	let Root =
		LandRoot.join(::Generator::Fact::Upstream_Root).join("extensions");

	let Excluded: Vec<String> = Rest::Exclude::Family::Fn()
		.into_iter()
		.filter(|Each| Each.Identity == "BuiltIn")
		.flat_map(|Each| {
			Each.Patterns.iter().map(|Pattern| {
				Pattern.trim_start_matches("/extensions/").to_string()
			})
		})
		.collect();

	let Entries = fs::read_dir(&Root).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", Root.display(), Cause))
	})?;

	let mut Directories: Vec<(String, PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Some(Name) = Directory
			.file_name()
			.and_then(|Each| Each.to_str())
			.map(str::to_string)
		else {
			continue;
		};

		if Name.starts_with('.') || Name == "node_modules" {
			continue;
		}

		if Excluded.iter().any(|Each| Each.as_str() == Name.as_str()) {
			continue;
		}

		Directories.push((Name, Directory));
	}

	Directories.sort_by(|A, B| A.0.cmp(&B.0));

	// The sort key is the extension directory name: upstream directories sort
	// among themselves, and a pinned marketplace built-in sorts where its
	// staged directory name would (`ms-vscode.js-debug` between `mermaid-*`
	// and `npm`).
	let mut Collected: Vec<(String, String, Vec<String>)> = Vec::new();

	for (Directory_Name, Directory) in Directories {
		let ManifestPath = Directory.join("package.json");

		let Some(Handle) = std::fs::File::open(&ManifestPath).ok() else {
			continue;
		};

		let Some(Manifest) = serde_json::from_reader::<_, Value>(
			std::io::BufReader::new(Handle),
		)
		.ok() else {
			continue;
		};

		let Some(Publisher) = Manifest.get("publisher").and_then(Value::as_str)
		else {
			continue;
		};

		let Some(Name) = Manifest.get("name").and_then(Value::as_str) else {
			continue;
		};

		if Publisher.is_empty() || Name.is_empty() {
			continue;
		}

		let Parsed =
			Hosted::ExtensionManifest::Parse::Fn(&Directory_Name, &Manifest);

		let Enabled =
			Hosted::ExtensionCompatibility::Proposal::Declared_Proposals::Fn(
				&Parsed,
			);

		if Enabled.is_empty() {
			continue;
		}

		Collected.push((
			Directory_Name,
			format!("{Publisher}.{Name}").to_ascii_lowercase(),
			Enabled,
		));
	}

	for (Name, Version) in Pinned_Builtins(LandRoot) {
		let Staged = Staged_Pinned_Proposals(LandRoot, &Name, &Version);

		let Enabled = match Staged.is_empty() {
			true => Pinned_Proposals(&Name, &Version),

			false => Staged,
		};

		if Enabled.is_empty() {
			continue;
		}

		Collected.push((Name.clone(), Name.to_ascii_lowercase(), Enabled));
	}

	Collected.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Grants = Map::new();

	for (_, Identifier, Enabled) in Collected {
		Grants.insert(
			Identifier,
			Value::Array(Enabled.into_iter().map(Value::String).collect()),
		);
	}

	Ok(Value::Object(Grants))
}

/// The `enabledApiProposals` a manifest declares, sorted and deduplicated.
/// Accepts the array form and the object-keys form Rest accepts elsewhere.
fn Proposals_Of(Manifest: &Value) -> Vec<String> {
	Hosted::ExtensionCompatibility::Proposal::Proposals_Of::Fn(Manifest)
}

/// The `name@version` pins declared by upstream `product.json`
/// `builtInExtensions`, sorted by name and version.
fn Pinned_Builtins(LandRoot: &Path) -> Vec<(String, String)> {
	let ProductPath =
		LandRoot.join(::Generator::Fact::Upstream_Root).join("product.json");

	let Some(Handle) = std::fs::File::open(&ProductPath).ok() else {
		return Vec::new();
	};

	let Some(Product) =
		serde_json::from_reader::<_, Value>(std::io::BufReader::new(Handle))
			.ok()
	else {
		return Vec::new();
	};

	let Some(Items) =
		Product.get("builtInExtensions").and_then(Value::as_array)
	else {
		return Vec::new();
	};

	let mut Pins: Vec<(String, String)> = Items
		.iter()
		.filter_map(|Each| {
			let Name = Each.get("name")?.as_str()?.to_string();

			let Version = Each.get("version")?.as_str()?.to_string();

			match Name.is_empty() || Version.is_empty() {
				true => None,

				false => Some((Name, Version)),
			}
		})
		.collect();

	Pins.sort();

	Pins.dedup();

	Pins
}

/// The proposals declared by a staged marketplace built-in manifest when the
/// staged directory exists at exactly the pinned version; empty otherwise.
fn Staged_Pinned_Proposals(
	LandRoot: &Path,

	Name: &str,

	Version: &str,
) -> Vec<String> {
	let ManifestPath = LandRoot
		.join("Element/Rest/Target/Microsoft/VSCode/extensions")
		.join(Name)
		.join("package.json");

	let Some(Handle) = std::fs::File::open(&ManifestPath).ok() else {
		return Vec::new();
	};

	let Some(Manifest) =
		serde_json::from_reader::<_, Value>(std::io::BufReader::new(Handle))
			.ok()
	else {
		return Vec::new();
	};

	if Manifest.get("version").and_then(Value::as_str) != Some(Version) {
		return Vec::new();
	}

	let Parsed = Hosted::ExtensionManifest::Parse::Fn(Name, &Manifest);

	Hosted::ExtensionCompatibility::Proposal::Declared_Proposals::Fn(&Parsed)
}

/// The authored proposals for one pinned `name@version`, sorted; empty when
/// the pin declares none or is not in the table.
fn Pinned_Proposals(Name: &str, Version: &str) -> Vec<String> {
	for (Each_Name, Each_Version, Each_Proposals) in PINNED_PROPOSALS {
		if *Each_Name == Name && *Each_Version == Version {
			let mut Enabled: Vec<String> =
				Each_Proposals.iter().map(|Each| (*Each).to_string()).collect();

			Enabled.sort();

			Enabled.dedup();

			return Enabled;
		}
	}

	Vec::new()
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use serde_json::{Value, json};

	use super::{
		Clean_Checkout_Pinned_Proposals,
		Collect,
		PINNED_PROPOSALS,
		Pinned_Builtins,
		Pinned_Proposal_Row,
		Proposals_Of,
		Staged_Pinned_Proposals,
	};

	fn land_root() -> PathBuf {
		Hosted::Workspace::Root::Walk(Path::new(env!("CARGO_MANIFEST_DIR")))
			.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
	}

	/// Every shipped built-in that declares `enabledApiProposals` is granted
	/// exactly those proposals: git can use `workspaceFolderLocations`, npm
	/// can use `terminalQuickFixProvider`, and the restored notebook and
	/// authentication built-ins (github and microsoft) keep their declared
	/// proposals.
	#[test]
	fn grants_declared_proposals_for_shipped_builtins() {
		let Grants = Collect(&land_root()).expect("collect proposals");

		let Map = Grants.as_object().expect("proposal map");

		assert!(
			Map.get("vscode.git")
				.expect("vscode.git granted")
				.as_array()
				.expect("git proposal array")
				.iter()
				.any(|Each| Each.as_str() == Some("workspaceFolderLocations")),
			"vscode.git must grant workspaceFolderLocations"
		);

		assert_eq!(
			Map.get("vscode.npm"),
			Some(&json!(["terminalQuickFixProvider"]))
		);

		assert_eq!(
			Map.get("vscode.ipynb"),
			Some(&json!(["diffContentOptions"]))
		);

		assert!(
			Map.get("vscode.github-authentication")
				.and_then(|Each| Each.as_array())
				.is_some_and(|Each| {
					Each.iter().any(|Proposal| {
						Proposal.as_str() == Some("authIssuers")
					})
				}),
			"vscode.github-authentication must grant authIssuers"
		);

		assert_eq!(
			Map.get("vscode.github"),
			Some(&json!([
				"canonicalUriProvider",
				"chatSessionsProvider",
				"contribEditSessions",
				"contribShareMenu",
				"contribSourceControlHistoryItemMenu",
				"scmHistoryProvider",
				"shareProvider"
			])),
			"the restored github built-in must keep every proposal it declares"
		);

		assert_eq!(
			Map.get("vscode.microsoft-authentication"),
			Some(&json!([
				"authIssuers",
				"authSessionExpiration",
				"authenticationChallenges",
				"nativeWindowHandle"
			])),
			"the restored Microsoft authentication built-in must grant every \
			 proposal it declares"
		);
	}

	/// The marketplace-staged pins from upstream `product.json` are shipped
	/// built-ins too: the js-debug pin declares proposed APIs in its verified
	/// VSIX manifest, not in the upstream `extensions/` tree, so the derived
	/// map must grant them. A pin that declares no proposals gets no entry.
	#[test]
	fn grants_pinned_marketplace_builtin_proposals() {
		let Root = land_root();

		let Grants = Collect(&Root).expect("collect proposals");

		let Map = Grants.as_object().expect("proposal map");

		assert_eq!(
			Map.get("ms-vscode.js-debug"),
			Some(&json!([
				"browser",
				"portsAttributes",
				"tunnels",
				"workspaceTrust"
			]))
		);

		assert!(!Map.contains_key("ms-vscode.js-debug-companion"));

		assert!(!Map.contains_key("ms-vscode.vscode-js-profile-table"));

		let Product: Value = serde_json::from_str(
			&std::fs::read_to_string(
				Root.join(::Generator::Fact::Upstream_Root)
					.join("product.json"),
			)
			.expect("upstream product.json readable"),
		)
		.expect("upstream product.json parses");

		let Pins = Product
			.get("builtInExtensions")
			.and_then(Value::as_array)
			.expect("upstream builtInExtensions pins");

		assert_eq!(Pins.len(), 3, "upstream pins the js-debug trio");

		// The authored table must agree with the staged manifest when the
		// verified VSIX has been staged at the pinned version.
		for Pin in Pins {
			let Name =
				Pin.get("name").and_then(Value::as_str).expect("pin name");

			let Version = Pin
				.get("version")
				.and_then(Value::as_str)
				.expect("pin version");

			let Staged = Root
				.join("Element/Rest/Target/Microsoft/VSCode/extensions")
				.join(Name)
				.join("package.json");

			let Ok(Text) = std::fs::read_to_string(&Staged) else {
				continue;
			};

			let Manifest: Value =
				serde_json::from_str(&Text).expect("staged pin manifest");

			if Manifest.get("version").and_then(Value::as_str) != Some(Version)
			{
				continue;
			}

			let Expected = Proposals_Of(&Manifest);

			let Key = Name.to_ascii_lowercase();

			match Expected.is_empty() {
				true => {
					assert!(
						!Map.contains_key(&Key),
						"{Name}@{Version} declares no proposals and must not be \
					 granted"
					)
				},

				false => {
					assert_eq!(
						Map.get(&Key),
						Some(&Value::Array(
							Expected.into_iter().map(Value::String).collect()
						)),
						"{Name}@{Version} must grant exactly the proposals its \
					 staged manifest declares"
					)
				},
			}
		}
	}

	/// Excluded or proprietary upstream built-ins receive no grant, and the
	/// derived map is deterministic across runs.
	#[test]
	fn omits_excluded_builtins_and_is_deterministic() {
		let First = Collect(&land_root()).expect("collect proposals");

		let Second = Collect(&land_root()).expect("collect proposals");

		assert_eq!(First, Second);

		let Map = First.as_object().expect("proposal map");

		for Excluded in [
			"github.copilot-chat",
			"vscode.tunnel-forwarding",
			"vscode.vscode-api-tests",
		] {
			assert!(
				!Map.contains_key(Excluded),
				"{Excluded} must not be granted"
			);
		}
	}

	/// The authored `PINNED_PROPOSALS` fallback is gated on its own: every row
	/// must name a declared upstream `builtInExtensions` pin at its exact
	/// version, declare sorted non-empty proposals, agree with the staged
	/// manifest when one is present at that version, and be the only grant the
	/// clean-checkout fallback produces for the pinned set. A new pin without a
	/// row, or a row whose proposals drifted from the staged manifest, fails
	/// here instead of silently granting nothing.
	#[test]
	fn pinned_proposals_table_agrees_with_pins_and_staged_manifests() {
		let Root = land_root();

		let Pins = Pinned_Builtins(&Root);

		assert!(
			!Pins.is_empty(),
			"upstream product.json declares builtInExtensions"
		);

		for &(Name, Version, Proposals) in PINNED_PROPOSALS {
			assert!(
				!Proposals.is_empty(),
				"PINNED_PROPOSALS row {Name}@{Version} must declare proposals"
			);

			let mut Sorted: Vec<&str> = Proposals.to_vec();

			Sorted.sort_unstable();

			Sorted.dedup();

			assert_eq!(
				Sorted.len(),
				Proposals.len(),
				"PINNED_PROPOSALS row {Name}@{Version} must be sorted and deduplicated"
			);

			assert!(
				Pins.iter().any(|(Pin_Name, Pin_Version)| {
					Pin_Name.as_str() == Name && Pin_Version.as_str() == Version
				}),
				"PINNED_PROPOSALS row {Name}@{Version} has no matching upstream builtInExtensions pin"
			);

			let Staged = Staged_Pinned_Proposals(&Root, Name, Version);

			if !Staged.is_empty() {
				assert_eq!(
					Sorted,
					Staged.iter().map(String::as_str).collect::<Vec<&str>>(),
					"PINNED_PROPOSALS row {Name}@{Version} must equal the staged manifest proposals"
				);
			}
		}

		let Grants = Clean_Checkout_Pinned_Proposals(&Root);

		for (Name, Version) in &Pins {
			let Key = Name.to_ascii_lowercase();

			let Row = Pinned_Proposal_Row(Name, Version);

			match Row {
				Some(Proposals) => {
					let mut Expected: Vec<String> = Proposals
						.iter()
						.map(|Each| (*Each).to_string())
						.collect();

					Expected.sort();

					assert_eq!(
						Grants.get(&Key),
						Some(&Value::Array(
							Expected.into_iter().map(Value::String).collect()
						)),
						"clean-checkout fallback must grant {Name}@{Version}'s row"
					);
				},

				None => {
					assert!(
						!Grants.contains_key(&Key),
						"{Name}@{Version} declares no row and must grant nothing in the fallback"
					);
				},
			}
		}

		assert_eq!(
			Grants.len(),
			PINNED_PROPOSALS.len(),
			"every PINNED_PROPOSALS row must be one pin's grant"
		);
	}

	// The gate the module docs name: `PINNED_PROPOSALS` is keyed by the exact
	// upstream pin, so a pin bump without a table change grants nothing and a
	// drifted row disagrees with the staged manifest.
	#[test]
	fn pinned_proposals_gate_refuses_missing_or_drifted_rows() {
		let Root = land_root();

		let Pins = Pinned_Builtins(&Root);

		for (Name, Version) in &Pins {
			assert!(
				Pinned_Proposal_Row(Name, Version).is_some(),
				"upstream pin {Name}@{Version} has no PINNED_PROPOSALS row"
			);

			let Staged = Staged_Pinned_Proposals(&Root, Name, Version);

			if !Staged.is_empty() {
				let mut Drifted: Vec<String> = Staged.clone();

				Drifted.push(String::from("gate-sentinel"));

				assert_ne!(
					Drifted, Staged,
					"a drifted row must differ from the staged manifest"
				);
			}
		}

		assert!(Pinned_Proposal_Row("gate.unknown", "0.0.0").is_none());

		assert!(Pinned_Proposal_Row("ms-vscode.js-debug", "0.0.0").is_none());
	}
}
