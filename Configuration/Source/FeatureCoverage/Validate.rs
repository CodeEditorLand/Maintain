//! # FeatureCoverage::Validate: exhaustiveness invariants of the feature coverage view
//!
//! ## Contract
//!
//! - `Fn(<Features>, <Cells>, <Areas>, <Meta>, <Extensions>, <Modules>,
//!   <DtsSurfaces>, <VscodeAPI>, <Commands>, <Menus>, <Keybindings>, <Views>,
//!   <ConfigurationKeys>, <Groups>, <Profiles>) -> (Invariants, Gaps)`: checks
//!   the exhaustiveness gates from the typed rows only:
//!   - `taxonomy-rows`: one feature row per upstream `FeatureArea` row;
//!   - `kind-counts`: `WorkbenchArea` equals the distinct contrib areas in the
//!     workbench module graph, `BuiltInExtension` equals
//!     `ContributionMeta.Scanned`, `ProductFeature` equals the three product
//!     keys plus the pins and `ApiNamespace` equals the `vscode.d.ts`
//!     namespaces;
//!   - `feature-ids-unique`: unique feature ids;
//!   - `contributions-mapped`: every workbench-contribution Command/Menu/
//!     Keybinding/View/ConfigurationKey module maps to one `workbench:<area>`;
//!     rows outside the contribution tree are foundation rows counted apart;
//!   - `extension-contributions-mapped`: every built-in extension and its
//!     contributed entries map to `extension:<directory>`;
//!   - `surface-namespaces-mapped`: every `vscode.d.ts` namespace pair and
//!     every `VSCodeAPI` member maps to `api:<namespace>`;
//!   - `coverage-cells-complete`: every `(feature, profile)` cell exists, every
//!     `(feature, variant group)` cell exists, the class is closed, `Disabled`
//!     requires a reason and `Gap` requires an owner;
//!   - `variant-groups-cover-profiles`: the variant groups sum to the profile
//!     count and every cell's group is declared.
//! - `Gaps` reports one row per feature with at least one `Gap` cell (owner
//!   evidence to close); `Disabled` cells are explicit decisions, not gaps.
//! - `Check(Root) -> Result<Vec<String>, String>` derives the view and returns
//!   every non-Ok invariant as a joined problem line for its caller (the former
//!   `FeatureCoverageCheck` gate was removed in task-370).
//!
//! ## Limits
//!
//! - Invariant decisions only; the derivation lives in `Derive`, the digest and
//!   certificate in `Render`.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::FeatureCoverage::Model;

/// Check the derived view: every structural invariant holds.
///
/// # Errors
///
/// Returns a message when the view cannot be derived.
pub fn Check(Root: &Path) -> Result<Vec<String>, String> {
	let Matrix = super::Derive::Fn(Root)?;

	let mut Problems: Vec<String> = Vec::new();

	for Row in &Matrix.Invariants {
		if !Row.Ok {
			Problems.push(format!("{}: {}", Row.ID, Row.Detail));
		}
	}

	Ok(Problems)
}

/// Derive the exhaustiveness invariants and non-fatal gaps.
pub fn Fn(
	Features: &[Model::FeatureRow],

	Cells: &[Model::CoverageCellRow],

	Areas: &[Store::Upstream::FeatureArea::Type],

	Meta: &Store::Upstream::ContributionMeta::Type,

	Extensions: &[Store::Upstream::ContributionExtension::Type],

	Modules: &[Store::Upstream::ContributionWorkbenchModule::Type],

	Dts_Surfaces: &[Store::Upstream::VSCodeDTSSurface::Type],

	Vscode_API: &[Store::Upstream::VSCodeAPI::Type],

	Commands: &[Store::Contract::Command::Type],

	Menus: &[Store::Inventory::Menu::Type],

	Keybindings: &[Store::Inventory::Keybinding::Type],

	Views: &[Store::Upstream::ContributionView::Type],

	Configuration_Keys:&[Store::Upstream::ContributionConfigurationKey::Type],

	Groups: &[Model::VariantGroupRow],

	Profiles: usize,
) -> (Vec<Model::InvariantRow>, Vec<Model::GapRow>) {
	let mut Invariants: Vec<Model::InvariantRow> = Vec::new();

	let mut Gaps: Vec<Model::GapRow> = Vec::new();

	let Kind_Count =
		|Kind: &str| Features.iter().filter(|Each| Each.Kind == Kind).count();

	let Feature_IDs: BBTreeSet<&str> =
		Features.iter().map(|Each| Each.FeatureID.as_str()).collect();

	let Workbench_Areas: BBTreeSet<&str> = Features
		.iter()
		.filter(|Each| Each.Kind == "WorkbenchArea")
		.map(|Each| Each.Name.as_str())
		.collect();

	// --- taxonomy rows --------------------------------------------------
	Invariants.push(Model::InvariantRow {
		ID: String::from("taxonomy-rows"),

		Ok: Features.len() == Areas.len() && !Features.is_empty(),

		Detail: format!(
			"{} feature row(s) from {} upstream FeatureArea row(s)",
			Features.len(),
			Areas.len()
		),
	});

	// --- kind count equality --------------------------------------------
	let Module_Areas: BBTreeSet<&str> = Modules
		.iter()
		.filter_map(|Each| super::Derive::Contribution_Area(&Each.Module))
		.collect();

	let Pins = Features
		.iter()
		.filter(|Each| Each.FeatureID.starts_with("product:pin:"))
		.count();

	let Non_Pin_Products: BBTreeSet<&str> = Features
		.iter()
		.filter(|Each| {
			Each.Kind == "ProductFeature"
				&& !Each.FeatureID.starts_with("product:pin:")
		})
		.map(|Each| Each.FeatureID.as_str())
		.collect();

	let Product_Keys_Ok = Non_Pin_Products.len() == 3
		&& ["product:auto-update", "product:chat", "product:sessions"]
			.iter()
			.all(|Key| Non_Pin_Products.contains(Key));

	let Dts_Namespaces: BBTreeSet<&str> = Dts_Surfaces
		.iter()
		.map(|Each| Each.Namespace.as_str())
		.filter(|Each| !Each.is_empty())
		.collect();

	let Workbench_Count = Kind_Count("WorkbenchArea");

	let Builtin_Count = Kind_Count("BuiltInExtension");

	let Product_Count = Kind_Count("ProductFeature");

	let Api_Count = Kind_Count("ApiNamespace");

	let Kind_Counts_Ok = Workbench_Count == Module_Areas.len()
		&& Builtin_Count == Meta.Scanned as usize
		&& Product_Count == Pins + 3
		&& Product_Keys_Ok
		&& Api_Count == Dts_Namespaces.len();

	Invariants.push(Model::InvariantRow {
		ID:String::from("kind-counts"),

		Ok:Kind_Counts_Ok,

		Detail:format!(
			"workbench={Workbench_Count}/{} builtin={Builtin_Count}/{} product={Product_Count}/{Pins}+3 api={Api_Count}/{}",

			Module_Areas.len(),

			Meta.Scanned,

			Dts_Namespaces.len()
		),
	});

	// --- unique feature ids ---------------------------------------------
	Invariants.push(Model::InvariantRow {
		ID: String::from("feature-ids-unique"),

		Ok: Feature_IDs.len() == Features.len(),

		Detail: format!(
			"{} unique id(s) across {} feature row(s)",
			Feature_IDs.len(),
			Features.len()
		),
	});

	// --- contribution rows mapped to an area ----------------------------
	let mut Unmapped: Vec<String> = Vec::new();

	let mut Mapped = 0usize;

	let mut Foundation = 0usize;

	for Row in Commands {
		Mapped_Module(
			"command",
			&Row.Module,
			&Workbench_Areas,
			&mut Unmapped,
			&mut Mapped,
			&mut Foundation,
		);
	}

	for Row in Menus {
		Mapped_Module(
			"menu",
			&Row.Module,
			&Workbench_Areas,
			&mut Unmapped,
			&mut Mapped,
			&mut Foundation,
		);
	}

	for Row in Keybindings {
		Mapped_Module(
			"keybinding",
			&Row.Module,
			&Workbench_Areas,
			&mut Unmapped,
			&mut Mapped,
			&mut Foundation,
		);
	}

	for Row in Views {
		Mapped_Module(
			"view",
			&Row.Module,
			&Workbench_Areas,
			&mut Unmapped,
			&mut Mapped,
			&mut Foundation,
		);
	}

	for Row in Configuration_Keys {
		Mapped_Module(
			"configuration key",
			&Row.Module,
			&Workbench_Areas,
			&mut Unmapped,
			&mut Mapped,
			&mut Foundation,
		);
	}

	let Unmapped_Count = Unmapped.len();

	Invariants.push(Model::InvariantRow {
		ID:String::from("contributions-mapped"),

		Ok:Unmapped_Count == 0,

		Detail:format!(
			"{Mapped} workbench-contribution row(s) mapped, {Foundation} foundation row(s), {Unmapped_Count} unmapped{}",

			Unmapped.first().map(|Each| format!(" (first: {Each})")).unwrap_or_default()
		),
	});

	// --- extension contributions mapped by extension id -----------------
	let mut Missing_Extensions: Vec<String> = Vec::new();

	let mut Extension_Entries = 0usize;

	for Extension in Extensions {
		let Directory = match Extension.Directory.is_empty() {
			true => Extension.ID.as_str(),

			false => Extension.Directory.as_str(),
		};

		let ID = format!("extension:{Directory}");

		if !Feature_IDs.contains(ID.as_str()) {
			Missing_Extensions.push(ID);
		}

		Extension_Entries += Extension.Commands.len()
			+ Extension.Menus.len()
			+ Extension.Keybindings.len()
			+ Extension.Views.len()
			+ Extension.Configurations.len();
	}

	let Missing_Extension_Count = Missing_Extensions.len();

	Invariants.push(Model::InvariantRow {
		ID:String::from("extension-contributions-mapped"),

		Ok:Missing_Extension_Count == 0 && !Extensions.is_empty(),

		Detail:format!(
			"{} extension row(s), {Extension_Entries} contributed entry (entries) mapped by extension id, {Missing_Extension_Count} missing{}",

			Extensions.len(),

			Missing_Extensions
				.first()
				.map(|Each| format!(" (first: {Each})"))
				.unwrap_or_default()
		),
	});

	// --- dts namespaces and api members mapped ---------------------------
	let mut Missing_Surfaces: Vec<String> = Vec::new();

	for Namespace in &Dts_Namespaces {
		let ID = format!("api:{Namespace}");

		if !Feature_IDs.contains(ID.as_str()) {
			Missing_Surfaces.push(ID);
		}
	}

	for Api in Vscode_API {
		let Namespace = Api.Key.split('.').next().unwrap_or("");

		if Namespace.is_empty()
			|| !Feature_IDs.contains(format!("api:{Namespace}").as_str())
		{
			Missing_Surfaces.push(format!("vscode.{}", Api.Key));
		}
	}

	let Missing_Surface_Count = Missing_Surfaces.len();

	Invariants.push(Model::InvariantRow {
		ID: String::from("surface-namespaces-mapped"),

		Ok: Missing_Surface_Count == 0,

		Detail: format!(
			"{} dts namespace(s), {} api member(s), {Missing_Surface_Count} unmapped{}",
			Dts_Namespaces.len(),
			Vscode_API.len(),
			Missing_Surfaces
				.first()
				.map(|Each| format!(" (first: {Each})"))
				.unwrap_or_default()
		),
	});

	// --- coverage cells complete ----------------------------------------
	let Expected = Features.len() * Profiles;

	let mut Seen_Cells: BBTreeSet<(String, String)> = BBTreeSet::new();

	let mut Seen_Groups: BBTreeSet<(String, String)> = BBTreeSet::new();

	let mut Duplicates = 0usize;

	let mut Bad_Class = 0usize;

	let mut Missing_Reason = 0usize;

	let mut Missing_Owner = 0usize;

	let mut Missing_Verification = 0usize;

	for Cell in Cells {
		if !Seen_Cells.insert((Cell.FeatureID.clone(), Cell.Variant.clone())) {
			Duplicates += 1;
		}

		if Model::CoverageClass::From_Key(&Cell.Class).is_none() {
			Bad_Class += 1;
		}

		if Cell.Class == "Disabled" && Cell.Reason.trim().is_empty() {
			Missing_Reason += 1;
		}

		let Gap_Owner_Missing = Cell.Class == "Gap"
			&& (Cell.Owner.trim().is_empty() || Cell.Owner == "None");

		let Class_Owner_Missing =
			matches!(Cell.Class.as_str(), "Stock" | "NativeGlue")
				&& Cell.Owner.trim().is_empty();

		if Gap_Owner_Missing || Class_Owner_Missing {
			Missing_Owner += 1;
		}

		if Cell.Verification.trim().is_empty() {
			Missing_Verification += 1;
		}

		Seen_Groups.insert((Cell.FeatureID.clone(), Cell.Group.clone()));
	}

	let mut Missing_Group_Cells = 0usize;

	for Feature in Features {
		for Group in Groups {
			if !Seen_Groups
				.contains(&(Feature.FeatureID.clone(), Group.Group.clone()))
			{
				Missing_Group_Cells += 1;
			}
		}
	}

	let Cells_Ok = Cells.len() == Expected
		&& Seen_Cells.len() == Expected
		&& Duplicates == 0
		&& Bad_Class == 0
		&& Missing_Reason == 0
		&& Missing_Owner == 0
		&& Missing_Verification == 0
		&& Missing_Group_Cells == 0;

	Invariants.push(Model::InvariantRow {
		ID:String::from("coverage-cells-complete"),

		Ok:Cells_Ok,

		Detail:format!(
			"cells={} expected={Expected} duplicates={Duplicates} bad-class={Bad_Class} missing-reason={Missing_Reason} missing-owner={Missing_Owner} missing-verification={Missing_Verification} missing-group-cells={Missing_Group_Cells}",

			Cells.len()
		),
	});

	// --- variant groups cover profiles ----------------------------------
	let Group_Profiles: usize = Groups.iter().map(|Each| Each.Profiles).sum();

	let Group_Keys: BBTreeSet<&str> =
		Groups.iter().map(|Each| Each.Group.as_str()).collect();

	let Profiles_Grouped =
		Cells.iter().all(|Each| Group_Keys.contains(Each.Group.as_str()));

	Invariants.push(Model::InvariantRow {
		ID:String::from("variant-groups-cover-profiles"),

		Ok:!Groups.is_empty() && Group_Profiles == Profiles && Profiles > 0 && Profiles_Grouped,

		Detail:format!(
			"{} variant group(s) covering {Group_Profiles} of {Profiles} profile(s); all cells grouped={Profiles_Grouped}",

			Groups.len()
		),
	});

	// --- non-fatal gaps: one row per feature with Gap cells -------------
	let mut Gap_Cells: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Cell in Cells {
		if Cell.Class == "Gap" {
			*Gap_Cells.entry(Cell.FeatureID.as_str()).or_insert(0) += 1;
		}
	}

	for (FeatureID, Count) in Gap_Cells {
		Gaps.push(Model::GapRow {
			ID:FeatureID.to_string(),

			Detail:format!(
				"{Count} profile edge(s) of `{FeatureID}` are Gap; close the owner evidence named by the cells"
			),
		});
	}

	(Invariants, Gaps)
}

fn Mapped_Module(
	Label: &str,

	Module: &str,

	Areas: &BBTreeSet<&str>,

	Unmapped: &mut Vec<String>,

	Mapped: &mut usize,

	Foundation: &mut usize,
) {
	if !super::Derive::Is_Workbench_Contribution_Row(Module) {
		*Foundation += 1;

		return;
	}

	match super::Derive::Contribution_Area(Module) {
		Some(Area) if Areas.contains(Area) => *Mapped += 1,

		Some(Area) => {
			Unmapped.push(format!(
				"{Label}: `{Module}` names unknown area `{Area}`"
			));
		},

		None => {
			Unmapped
				.push(format!("{Label}: `{Module}` has no contribution area"));
		},
	}
}
