//! # DeriveTransport::Transport::Project::SurfaceDescriptor::BuiltInPolicy: built-in extension shipping, proposal and package-closure policy rows
//!
//! ## Contract
//!
//! - `Rows(<Store_Path>, <LandRoot>, <Provenance>) ->
//!   Result<Vec<Common::Surface::Descriptor::Struct>, String>`: emits one
//!   `BuiltInShippingPolicy` descriptor row per upstream built-in extension
//!   from `Store::Upstream::ContributionExtension` (identity, version, enabled
//!   API proposals, extension dependencies/pack) and one row per marketplace
//!   built-in pinned by upstream `product.json` `builtInExtensions`.
//! - The shipping decision comes from the two typed policy owners:
//!   `Rest::Exclude::BuiltIn::Entries` (product-tree omissions: directory,
//!   decision, capability, reason) and
//!   `Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const` (test-only
//!   directories that stay staged for the `Test` switch and are withheld from
//!   the default product inventory). A directory named by neither owner is
//!   `Shipped`; a product-tree omission keeps its `BuiltIn` decision and a
//!   staged test-only directory is `TestOnly` with the `test` capability.
//!   Withheld rows are `Implementation::Disabled` (`State::Owned`,
//!   `Verification::None`, proposals `withheld`); shipped built-ins are
//!   `Implementation::Stock` (`Verification::Static`, proposals `granted`,
//!   matching the product proposal-grant derivation in
//!   `Maintain::CodegenProduct::Product::Merge::Collect_Proposals`). A staged
//!   test-only directory keeps its product-tree staging and its `product.json`
//!   proposal grant so the `Test` switch can admit it through
//!   `Hosted::ExtensionManifest::Inventory::IsIncludedBuiltin::Fn`; the
//!   descriptor row records the default product-inventory decision.
//! - `TypeSignature` and `EffectPolicy` carry the policy fields:
//!   `decision=Shipped|TestOnly|Blocked(<dependency>)|Proprietary|PinnedMarketplace`,
//!   `proposals=granted(<n>)|withheld(<n>)`, `autoUpdate=enabled|disabled`
//!   (upstream `product.json` `builtInExtensionsEnabledWithAutoUpdates`) and
//!   `packageClosure=shipped:deps=<n>;pack=<n>` / `withheld:<reason>` /
//!   `marketplace-pin`.
//! - `MUST` derive only from upstream facts/product.json and the typed shipping
//!   decisions (`Rest::Exclude::BuiltIn` and the shared `TestOnlyExtensions`
//!   policy); no hand-maintained descriptor table exists in Maintain. Missing
//!   or malformed upstream `product.json` yields no pins and no auto-update
//!   names, never an error.
//!
//! ## Limits
//!
//! - Profile/build-variant parameterization: rows carry `Tier = All`; the
//!   test-only variant is recorded in the decision field (`TestOnly`, admitted
//!   only by the opt-in `TestStage`/`Test` switch) rather than as a separate
//!   per-profile row; the canonical `Build::Resolution::Plan` profile
//!   projection remains the owner of variant selection. Whether the `Test`
//!   switch admits a test-only directory is owned by
//!   `Hosted::ExtensionManifest::Inventory::IsIncludedBuiltin::Fn`
//!   (`IncludeTestOnly`), not by this projection.
//! - Package closure records the declared upstream extension dependency/pack
//!   counts and the withheld dependency reason; the runtime package placement
//!   closure itself stays with `Rest::Extension::Packages`.

/// Derives the built-in shipping/proposal/package-closure policy rows.
pub fn Rows(
	Store_Path: &Path,

	LandRoot: &Path,

	Provenance: &str,
) -> Result<Vec<Common::Surface::Descriptor::Struct>, String> {
	let Contribution = Store::Upstream::Contribution::Read(Store_Path)
		.map_err(|Why| {
			format!(
				"surface-descriptor: built-in policy Contribution rows: {Why}"
			)
		})?;

	let Product_Path =
		LandRoot.join(Generator::Fact::Upstream_Root).join("product.json");

	let Product_Text =
		std::fs::read_to_string(&Product_Path).unwrap_or_default();

	let (Pins, Auto_Updates) = Read_Product(&Product_Text);

	let mut Rows: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	let mut Seen: Vec<String> = Vec::new();

	for Each in &Contribution.Extensions {
		let ID = if Each.ID.is_empty() {
			Each.Directory.clone()
		} else {
			Each.ID.clone()
		};

		let Decision = Decision_Of(&Each.Directory);

		let Test_Only = Test_Only_Of(&Each.Directory);

		let Withheld = Decision.is_some() || Test_Only;

		let Auto_Update = Auto_Updates.iter().any(|Name| {
			Name.eq_ignore_ascii_case(&ID)
				|| Name.eq_ignore_ascii_case(&Each.Directory)
		});

		let Decision_Text = match Decision {
			Some(Entry) => Decision_Key(&Entry.Decision),

			None if Test_Only => String::from("TestOnly"),

			None => String::from("Shipped"),
		};

		let Capability = match Decision {
			Some(Entry) => Entry.Capability.to_string(),

			None if Test_Only => String::from("test"),

			None => String::from("ExtensionManagement"),
		};

		let Closure = match Decision {
			Some(Entry) => format!("withheld:{}", Entry.Reason),

			None if Test_Only => {
				String::from(
					"withheld:test-only extension withheld from the default product inventory by Common::Probe::ExtensionScan::Deny::TestOnlyExtensions until the Test switch admits it",
				)
			},

			None => {
				format!(
					"shipped:deps={};pack={}",
					Each.ExtensionDependencies.len(),
					Each.ExtensionPack.len()
				)
			},
		};

		let Mut_Out = Built_In_Row(
			&ID,
			&Each.Version,
			&Decision_Text,
			Withheld,
			Each.EnabledAPIProposals.len(),
			Auto_Update,
			&Closure,
			&Capability,
			Provenance,
		);

		Rows.push(Mut_Out);

		Seen.push(ID.to_ascii_lowercase());
	}

	for (Name, Version) in Pins {
		if Seen.iter().any(|Each| Each == &Name.to_ascii_lowercase()) {
			continue;
		}

		let Auto_Update =
			Auto_Updates.iter().any(|Each| Each.eq_ignore_ascii_case(&Name));

		Rows.push(Built_In_Row(
			&Name,
			&Version,
			"PinnedMarketplace",
			false,
			0,
			Auto_Update,
			"marketplace-pin",
			"ExtensionManagement",
			Provenance,
		));
	}

	Ok(Rows)
}

/// Builds one built-in shipping policy descriptor row.
fn Built_In_Row(
	ID: &str,

	Version: &str,

	Decision_Text: &str,

	Withheld: bool,

	Proposals: usize,

	Auto_Update: bool,

	Closure: &str,

	Capability: &str,

	Provenance: &str,
) -> Common::Surface::Descriptor::Struct {
	let Auto = if Auto_Update { "enabled" } else { "disabled" };

	let Grant = if Withheld { "withheld" } else { "granted" };

	let mut Out = super::Row::Base::Fn(
		Kind::Enum::Contribution,
		Pattern::Enum::LocalOnly,
		"BuiltInExtension",
		ID,
		Provenance,
	);

	Out.TypeSignature = format!(
		"BuiltInExtension<{}@{}>:decision={};proposals={};autoUpdate={};packageClosure={}",
		ID,
		Version,
		Decision_Text,
		Proposal_Grant(Withheld, Proposals),
		Auto,
		Closure
	);

	Out.Direction = "Local".to_string();

	Out.Codec = "None".to_string();

	Out.Owner = "Rest".to_string();

	Out.ReplyPolicy = "None".to_string();

	Out.EffectPolicy = format!(
		"ProposalGrant:{};AutoUpdate:{};PackageClosure:{}",
		Grant,
		Auto,
		if Withheld { "withheld" } else { "shipped" }
	);

	Out.Guard = "BuiltInShippingPolicy".to_string();

	Out.SessionScope = "Global".to_string();

	Out.Capability = Capability.to_string();

	Out.Tier = "All".to_string();

	Out.Family = "BuiltInShippingPolicy".to_string();

	Out.Source = "Store::Upstream::ContributionExtension + Rest::Exclude::BuiltIn + Common::Probe::ExtensionScan::Deny::TestOnlyExtensions + upstream product.json".to_string();

	Out.Tests = "Element/Rest/Test/Exclude/BuiltIn.rs;Element/Rest/Test/Accounts/accounts-auth-sync.selftest.mjs".to_string();

	Out.State = State::Lifecycle::Enum::Owned;

	Out.Implementation = Implementation_Of(Withheld);

	Out.Verification = Verification_Of(Withheld);

	Out.Weight = 1;

	Out
}

/// Finds the typed shipping decision for one upstream extension directory.
fn Decision_Of(
	Directory: &str,
) -> Option<&'static Rest::Exclude::BuiltIn::Entry> {
	Rest::Exclude::BuiltIn::Entries
		.iter()
		.find(|Each| Each.Directory == Directory)
}

/// Whether the shared test-only policy withholds one staged upstream extension
/// directory from the default product inventory.
fn Test_Only_Of(Directory: &str) -> bool {
	Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const
		.iter()
		.any(|Each| *Each == Directory)
}

/// Stable key of one typed shipping decision.
fn Decision_Key(Decision: &Rest::Exclude::BuiltIn::Decision) -> String {
	match Decision {
		Rest::Exclude::BuiltIn::Decision::TestOnly => String::from("TestOnly"),

		Rest::Exclude::BuiltIn::Decision::Blocked { Dependency } => {
			format!("Blocked({Dependency})")
		},

		Rest::Exclude::BuiltIn::Decision::Proprietary => {
			String::from("Proprietary")
		},
	}
}

/// Proposal-grant policy field: shipped built-ins are granted, withheld are
/// not.
fn Proposal_Grant(Withheld: bool, Proposals: usize) -> String {
	match Withheld {
		true => format!("withheld({Proposals})"),

		false => format!("granted({Proposals})"),
	}
}

/// Verified Contract Unit implementation for one shipping state.
fn Implementation_Of(Withheld: bool) -> State::Implementation::Enum {
	match Withheld {
		true => State::Implementation::Enum::Disabled,

		false => State::Implementation::Enum::Stock,
	}
}

/// Verification level of one shipping state: withheld rows are explicit owned
/// disable decisions and stay unverified; shipped rows carry static proof.
fn Verification_Of(Withheld: bool) -> State::Verification::Enum {
	match Withheld {
		true => State::Verification::Enum::None,

		false => State::Verification::Enum::Static,
	}
}

/// Reads the pinned marketplace built-ins and auto-update names from upstream
/// `product.json`; missing or malformed input yields empty lists.
fn Read_Product(Text: &str) -> (Vec<(String, String)>, Vec<String>) {
	let Ok(Product) = serde_json::from_str::<serde_json::Value>(Text) else {
		return (Vec::new(), Vec::new());
	};

	let mut Pins: Vec<(String, String)> = Product
		.get("builtInExtensions")
		.and_then(serde_json::Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| {
					let Name =
						Each.get("name").and_then(serde_json::Value::as_str)?;

					let Version = Each
						.get("version")
						.and_then(serde_json::Value::as_str)?;

					Some((Name.to_string(), Version.to_string()))
				})
				.collect()
		})
		.unwrap_or_default();

	Pins.sort();

	Pins.dedup();

	let mut Auto: Vec<String> = Product
		.get("builtInExtensionsEnabledWithAutoUpdates")
		.and_then(serde_json::Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| {
					Each.as_str().map(|Name| Name.to_ascii_lowercase())
				})
				.collect()
		})
		.unwrap_or_default();

	Auto.sort();

	Auto.dedup();

	(Pins, Auto)
}

#[cfg(test)]
mod Test {
	use Common::Surface::State;
	use Rest::Exclude::BuiltIn::Decision;

	use super::{
		Decision_Key,
		Implementation_Of,
		Proposal_Grant,
		Read_Product,
		Test_Only_Of,
		Verification_Of,
	};

	/// Product pins and auto-update names come from upstream product.json.
	#[test]
	fn reads_pins_and_auto_updates_from_product_json() {
		let (Pins, Auto) = Read_Product(
			"{\"builtInExtensions\":[{\"name\":\"ms-vscode.js-debug\",\"version\":\"1.151.0\"}],\"builtInExtensionsEnabledWithAutoUpdates\":[\"vscode.git\"]}",
		);

		assert_eq!(
			Pins,
			vec![(String::from("ms-vscode.js-debug"), String::from("1.151.0"))]
		);

		assert_eq!(Auto, vec![String::from("vscode.git")]);
	}

	/// Missing or malformed product.json yields no pins and no auto-updates.
	#[test]
	fn tolerates_missing_or_malformed_product_json() {
		assert_eq!(Read_Product(""), (Vec::new(), Vec::new()));

		assert_eq!(Read_Product("not json"), (Vec::new(), Vec::new()));

		assert_eq!(Read_Product("{}"), (Vec::new(), Vec::new()));
	}

	/// Withheld built-ins are Disabled (Verification::None) with withheld
	/// proposals; shipped ones are Stock (Verification::Static) with granted
	/// proposals; decisions keep their typed key.
	#[test]
	fn policy_fields_reflect_the_typed_decision() {
		assert_eq!(Decision_Key(&Decision::Proprietary), "Proprietary");

		assert_eq!(
			Decision_Key(&Decision::Blocked { Dependency: "closure" }),
			"Blocked(closure)"
		);

		assert_eq!(Decision_Key(&Decision::TestOnly), "TestOnly");

		assert_eq!(Proposal_Grant(true, 4), "withheld(4)");

		assert_eq!(Proposal_Grant(false, 4), "granted(4)");

		assert_eq!(
			Implementation_Of(true),
			State::Implementation::Enum::Disabled
		);

		assert_eq!(
			Implementation_Of(false),
			State::Implementation::Enum::Stock
		);

		assert_eq!(Verification_Of(true), State::Verification::Enum::None);

		assert_eq!(Verification_Of(false), State::Verification::Enum::Static);
	}

	/// The shared test-only policy withholds staged directories such as the
	/// test resolver without inventing a product-tree omission decision for
	/// them.
	#[test]
	fn staged_test_only_policy_withholds_without_product_tree_omission() {
		use Common::Probe::ExtensionScan::Deny::TestOnlyExtensions;

		assert!(Test_Only_Of("vscode-test-resolver"));

		assert!(
			!Rest::Exclude::BuiltIn::Entries
				.iter()
				.any(|Each| Each.Directory == "vscode-test-resolver"),
			"the staged test resolver is not a product-tree omission"
		);

		for Name in TestOnlyExtensions::Const {
			assert!(
				Test_Only_Of(Name),
				"{Name} must be derived from the test-only policy"
			);
		}
	}
}

use std::path::Path;

use Common::Surface::{Kind, Pattern, State};
