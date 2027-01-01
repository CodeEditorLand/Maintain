//! # FeatureCoverage::Derive: derive the feature taxonomy and per-profile coverage cells
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Model::Matrix, String>`: derives the feature taxonomy
//!   and coverage cells from the typed owners only:
//!   `Store::Upstream::{FeatureArea, ContributionMeta, ContributionExtension,
//!   ContributionWorkbenchModule, ContributionView,
//!   ContributionConfigurationKey, VSCodeAPI, VSCodeDTSSurface}`,
//!   `Store::Contract::{Command, Channel, Service}`, `Store::Inventory::{Menu,
//!   Keybinding}`, `Store::Derived::{Surface, Protocol, MainThreadProtocol,
//!   Container}`, `FeatureCore::Derive::Fn` + `FeatureCore::ProfileSurfaces::
//!   Matrix_Of` + `FeatureCore::ServicePlan::Rows`, `Rest::Exclude::BuiltIn::
//!   Entries`, `Common::Disable::Policy::{Witness, Retained}` and
//!   `Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const`.
//! - The feature taxonomy is one row per upstream `FeatureArea` fact; the
//!   coverage cells are one row per `(FeatureID, generated profile)` with the
//!   variant-group key of the profile. No hand feature list, no hand variant
//!   list and no hand cell class exists here.
//! - Classification reads the typed policy and resolution rows:
//!   - `Disabled`: `Rest::Exclude::BuiltIn::Entries` (Proprietary/Blocked/
//!     TestOnly), the test-only extension deny policy, a
//!     `Common::Disable::Policy::Witness` capability/contribution in the area,
//!     a `FeatureCore::ServicePlan` `Disabled` host, or a capability resolved
//!     to an explicit `Disabled` value in the profile. The reason is mandatory.
//!   - `NativeGlue`: a product pin staged by `Rest::Extension::Builtin`, or a
//!     capability resolved to a Rust host or external service with its
//!     `ProfileSurfaces` owner.
//!   - `Stock`: a capability resolved to the stock host, a workbench area
//!     reachable in the upstream module graph, a built-in extension in the
//!     contribution fact, a relayed VSCodeAPI namespace or a stock product
//!     feature.
//!   - `Gap`: no typed coverage evidence; the cell names the owner that must
//!     close it (`Rest` product rows, `Sky` missing workbench modules,
//!     `Maintain` VSCodeAPI members without an effective provider).
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.FeatureCoverage`, version `feature-coverage/1`); `Artifacts`
//!   emits the canonical certificate and `Render::Publish` publishes the
//!   `FeatureArea`/`FeatureCoverage` derived rows.
//! - `MUST` fail loudly when the store, any required fact, any required derived
//!   row kind or `FeatureCore` is absent; an absent projection is never treated
//!   as an empty consistent taxonomy.
//!
//! ## Limits
//!
//! - Does not write files; the engine's `Emit` writes artifacts and
//!   `Render::Publish` writes the derived rows.
//! - Reads generated artifacts only through the canonical owners; no second
//!   profile, capability, policy or extension table is built here.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::FeatureCoverage::{Contract, Model};

/// Input of the domain: the Land root.
#[derive(Clone, Debug)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The effective surface provider of one surface row.
#[derive(Clone, Debug)]
struct Effective_Provider {
	Provider: String,

	RowKind: String,

	Tile: String,

	Reason: String,
}

/// The feature-level classification shared by every profile cell.
#[derive(Clone, Debug)]
struct Global_Class {
	Class: Model::CoverageClass,

	Owner: &'static str,

	Reason: String,

	Evidence: String,

	Verification: &'static str,
}

fn Static_Verification() -> &'static str {
	Common::Surface::State::Verification::Enum::Static.As_Str()
}

fn No_Verification() -> &'static str {
	Common::Surface::State::Verification::Enum::None.As_Str()
}

fn Decision_Key(Decision: &Rest::Exclude::BuiltIn::Decision) -> &'static str {
	match Decision {
		Rest::Exclude::BuiltIn::Decision::TestOnly => "TestOnly",

		Rest::Exclude::BuiltIn::Decision::Blocked { .. } => "Blocked",

		Rest::Exclude::BuiltIn::Decision::Proprietary => "Proprietary",
	}
}

/// The workbench contribution area of a module path (`vs/` optional).
pub(super) fn Contribution_Area(Module: &str) -> Option<&str> {
	let Normal = Module.strip_prefix("vs/").unwrap_or(Module);

	let Rest = Normal.strip_prefix("workbench/contrib/")?;

	Rest.split('/').next().filter(|Each| !Each.is_empty())
}

pub(super) fn Is_Workbench_Contribution_Row(Module: &str) -> bool {
	let Normal = Module.strip_prefix("vs/").unwrap_or(Module);

	Normal.starts_with("workbench/contrib/")
}

/// The withheld built-in policy row matching one extension directory or id.
fn Exclusion_For(
	Directory: &str,

	Extension: &str,
) -> Option<&'static Rest::Exclude::BuiltIn::Entry> {
	for Entry in Rest::Exclude::BuiltIn::Entries {
		if Entry.Directory == Directory {
			return Some(Entry);
		}
	}

	let Last = Extension.rsplit('.').next().unwrap_or(Extension);

	if Last.is_empty() {
		return None;
	}

	for Entry in Rest::Exclude::BuiltIn::Entries {
		let Prefix = format!("{}-", Entry.Directory);

		let Matches = Last == Entry.Directory
			|| Last.starts_with(&Prefix)
			|| Entry.Directory.starts_with(&format!("{Last}-"));

		if Matches {
			return Some(Entry);
		}
	}

	None
}

fn Is_Test_Only(Extension: &str, Directory: &str) -> bool {
	Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const.iter().any(
		|Each| {
			*Each == Directory || (!Extension.is_empty() && *Each == Extension)
		},
	)
}

/// The canonical capability name among the candidates (case-insensitive).
fn Match_Capability(
	Candidates: &[&str],

	Names: &BBTreeSet<String>,
) -> Option<String> {
	for Candidate in Candidates {
		if Candidate.is_empty() {
			continue;
		}

		for Name in Names.iter() {
			if Name.eq_ignore_ascii_case(Candidate) {
				return Some(Name.clone());
			}
		}
	}

	None
}

fn Text_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> String {
	Row.Column_Text(Name)
}

fn Effective_Providers(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> BBTreeMap<String, Effective_Provider> {
	let mut Map: BBTreeMap<String, Effective_Provider> = BBTreeMap::new();

	for Row in Rows {
		let Surface = Text_Column(Row, "Surface");

		if Surface.is_empty() {
			continue;
		}

		let RowKind = Text_Column(Row, "RowKind");

		let Provider = Text_Column(Row, "Provider");

		let Tile = Text_Column(Row, "Tile");

		let mut Reason = Text_Column(Row, "Reason");

		if Reason.is_empty() {
			Reason = Text_Column(Row, "State");
		}

		match RowKind.as_str() {
			"Generated" | "Override" => {
				Map.insert(
					Surface,
					Effective_Provider { Provider, RowKind, Tile, Reason },
				);
			},

			"Native" => {
				let Provider = match Provider.is_empty() {
					true => String::from("Native"),

					false => Provider,
				};

				Map.insert(
					Surface,
					Effective_Provider { Provider, RowKind, Tile, Reason },
				);
			},

			_ => {},
		}
	}

	Map
}

/// Derive the feature taxonomy and per-profile coverage view from `Root`.
///
/// # Errors
///
/// Returns a message when the knowledge store, a required fact, a required
/// derived row kind or the canonical `FeatureCore` is absent or cannot be read.
pub fn Fn(Root: &Path) -> Result<Model::Matrix, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		return Err(format!(
			"Target/Knowledge.redb is absent at {}; run `Rest Inspect Fact` and `Maintain Build` first",
			Store_Path.display()
		));
	}

	let Areas = Store::Upstream::FeatureArea::Read(&Store_Path)
		.map_err(|Why| format!("upstream FeatureArea rows: {Why}"))?;

	if Areas.is_empty() {
		return Err(String::from(
			"upstream FeatureArea rows are absent from Target/Knowledge.redb; run `Rest Inspect Fact`",
		));
	}

	let Meta_Rows = Store::Upstream::ContributionMeta::Read(&Store_Path)
		.map_err(|Why| format!("upstream ContributionMeta rows: {Why}"))?;

	let Some(Meta) = Meta_Rows.first().cloned() else {
		return Err(String::from(
			"upstream ContributionMeta row is absent from Target/Knowledge.redb; run `Rest Inspect Fact`",
		));
	};

	let Extensions = Store::Upstream::ContributionExtension::Read(&Store_Path)
		.map_err(|Why| format!("upstream ContributionExtension rows: {Why}"))?;

	let Modules =
		Store::Upstream::ContributionWorkbenchModule::Read(&Store_Path)
			.map_err(|Why| {
				format!("upstream ContributionWorkbenchModule rows: {Why}")
			})?;

	if Modules.is_empty() {
		return Err(String::from(
			"upstream ContributionWorkbenchModule rows are absent from Target/Knowledge.redb; run `Rest Inspect Fact`",
		));
	}

	let Views = Store::Upstream::ContributionView::Read(&Store_Path)
		.map_err(|Why| format!("upstream ContributionView rows: {Why}"))?;

	let Configuration_Keys =
		Store::Upstream::ContributionConfigurationKey::Read(&Store_Path)
			.map_err(|Why| {
				format!("upstream ContributionConfigurationKey rows: {Why}")
			})?;

	let Dts_Surfaces = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
		.map_err(|Why| format!("upstream VSCodeDTSSurface rows: {Why}"))?;

	if Dts_Surfaces.is_empty() {
		return Err(String::from(
			"upstream VSCodeDTSSurface rows are absent from Target/Knowledge.redb; run `Rest Inspect Fact`",
		));
	}

	let Vscode_API = Store::Upstream::VSCodeAPI::Read(&Store_Path)
		.map_err(|Why| format!("upstream VSCodeAPI rows: {Why}"))?;

	let Commands = Store::Contract::Command::Read(&Store_Path)
		.map_err(|Why| format!("contract Command rows: {Why}"))?;

	let Menus = Store::Inventory::Menu::Read(&Store_Path)
		.map_err(|Why| format!("inventory Menu rows: {Why}"))?;

	let Keybindings = Store::Inventory::Keybinding::Read(&Store_Path)
		.map_err(|Why| format!("inventory Keybinding rows: {Why}"))?;

	let Derived = Store::Derived::Read::Snapshot::Fn(&Store_Path)
		.map_err(|Why| format!("derived rows: {Why}"))?;

	let Surface_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::Surface)
		.map_err(|Why| format!("derived Surface rows: {Why}"))?;

	if Surface_Rows.is_empty() {
		return Err(String::from(
			"derived Surface rows are absent from Target/Knowledge.redb; run `Maintain Codegen Transport`",
		));
	}

	let Protocol_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::Protocol)
		.map_err(|Why| format!("derived Protocol rows: {Why}"))?;

	if Protocol_Rows.is_empty() {
		return Err(String::from(
			"derived Protocol rows are absent from Target/Knowledge.redb; run `Maintain Codegen Protocol`",
		));
	}

	let MainThread_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol)
		.map_err(|Why| format!("derived MainThreadProtocol rows: {Why}"))?;

	if MainThread_Rows.is_empty() {
		return Err(String::from(
			"derived MainThreadProtocol rows are absent from Target/Knowledge.redb; run `Maintain Codegen MainThreadProtocol`",
		));
	}

	let Container_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::Container)
		.map_err(|Why| format!("derived Container rows: {Why}"))?;

	if Container_Rows.is_empty() {
		return Err(String::from(
			"derived Container (SurfaceDescriptor) rows are absent from Target/Knowledge.redb; run `Maintain Codegen Transport`",
		));
	}

	let Core = crate::FeatureCore::Derive::Fn(Root)
		.map_err(|Why| format!("FeatureCore derive: {Why}"))?;

	let Profiles = crate::FeatureCore::ProfileSurfaces::Matrix_Of(&Core, Root)
		.map_err(|Why| format!("FeatureCore profile surfaces: {Why}"))?;

	let Service_Plan = crate::FeatureCore::ServicePlan::Rows(&Core);

	let mut Host_By_Capability: BBTreeMap<String, (String, String)> =
		BBTreeMap::new();

	for Row in &Service_Plan {
		Host_By_Capability.insert(
			Row.Service.clone(),
			(Row.Host.to_string(), Row.Owner.to_string()),
		);
	}

	let Capability_Names: BBTreeSet<String> =
		Core.Capabilities.iter().map(|Each| Each.Name.clone()).collect();

	// --- variant groups and profiles ------------------------------------
	let mut Groups: Vec<Model::VariantGroupRow> = Profiles
		.Variants
		.iter()
		.map(|Row| {
			Model::VariantGroupRow {
				Group: Model::Group_Key(
					&Row.Variant,
					&Row.Shell,
					&Row.Workbench,
					&Row.Preset,
				),

				Variant: Row.Variant.clone(),

				Shell: Row.Shell.clone(),

				Workbench: Row.Workbench.clone(),

				Preset: Row.Preset.clone(),

				Profiles: Row.Profiles,
			}
		})
		.collect();

	Groups.sort_by(|Left, Right| Left.Group.cmp(&Right.Group));

	let mut Profile_List: Vec<
		&crate::FeatureCore::ProfileSurfaces::ProfileRow,
	> = Profiles.Profiles.iter().collect();

	Profile_List.sort_by(|Left, Right| Left.Profile.cmp(&Right.Profile));

	if Profile_List.is_empty() {
		return Err(String::from("FeatureCore resolved no generated profile"));
	}

	// --- area statistics and effective providers ------------------------
	let mut Area_Stats: BBTreeMap<String, (usize, Vec<String>)> =
		BBTreeMap::new();

	for Module in &Modules {
		let Some(Area) = Contribution_Area(&Module.Module) else {
			continue;
		};

		let Entry = Area_Stats.entry(Area.to_string()).or_default();

		Entry.0 += 1;

		for Side in &Module.ReachableIn {
			if !Entry.1.contains(Side) {
				Entry.1.push(Side.clone());
			}
		}
	}

	for (_, Sides) in Area_Stats.iter_mut() {
		Sides.1.sort();
	}

	let Effective = Effective_Providers(&Surface_Rows);

	let Witnesses = Common::Disable::Policy::Witness;

	let mut Features: Vec<Model::FeatureRow> = Vec::with_capacity(Areas.len());

	let mut Globals: Vec<Global_Class> = Vec::with_capacity(Areas.len());

	let mut Area_IDs: BBTreeSet<String> = BBTreeSet::new();

	for Area in &Areas {
		let Kind = Area.Kind.as_str();

		let Area_Name = Area.Name.as_str();

		let Suffix = Area.ID.rsplit(':').next().unwrap_or("");

		let Witness_Capability: Option<&'static str> =
			Witnesses.iter().find_map(|Witness| {
				if Contribution_Area(Witness.Module) != Some(Area_Name) {
					return None;
				}

				match Witness.Subject {
					Common::Disable::Policy::WitnessSubject::Capability(
						Name,
					)
					| Common::Disable::Policy::WitnessSubject::Contribution(
						Name,
					) => Some(Name),
				}
			});

		let Exclusion: Option<&'static Rest::Exclude::BuiltIn::Entry> =
			match Kind {
				"BuiltInExtension" => Exclusion_For(Area_Name, &Area.Extension),

				"ProductFeature" => {
					let Names: Vec<&str> = Area
						.Extension
						.split(',')
						.map(str::trim)
						.filter(|Each| !Each.is_empty())
						.collect();

					Names.iter().find_map(|Each| Exclusion_For("", Each))
				},

				_ => None,
			};

		let Policy_Capability: &str = match Kind {
			"WorkbenchArea" => Witness_Capability.unwrap_or(""),

			"BuiltInExtension" | "ProductFeature" => {
				Exclusion.map(|Each| Each.Capability).unwrap_or("")
			},

			_ => "",
		};

		let Capability = match Match_Capability(
			&[Area_Name, Suffix, Policy_Capability],
			&Capability_Names,
		) {
			Some(Name) => Name,

			None => Policy_Capability.to_string(),
		};

		let Host_Disabled = Host_By_Capability
			.get(&Capability)
			.map(|Each| {
				Each.0.as_str() == ::FeatureCore::Service::Host_Disabled
			})
			.unwrap_or(false);

		let Global: Global_Class = if let Some(Entry) = Exclusion {
			Global_Class {
				Class: Model::CoverageClass::Disabled,

				Owner: "None",

				Reason: format!(
					"{}: {} (Rest::Exclude::BuiltIn `{}`)",
					Decision_Key(&Entry.Decision),
					Entry.Reason,
					Entry.Directory
				),

				Evidence: format!(
					"Rest::Exclude::BuiltIn::Entries directory={} capability={} decision={}",
					Entry.Directory,
					Entry.Capability,
					Decision_Key(&Entry.Decision)
				),

				Verification: No_Verification(),
			}
		} else if Kind == "WorkbenchArea" && Witness_Capability.is_some() {
			let Module = Witnesses
				.iter()
				.find(|Each| Contribution_Area(Each.Module) == Some(Area_Name))
				.map(|Each| Each.Module)
				.unwrap_or("");

			Global_Class {
				Class: Model::CoverageClass::Disabled,

				Owner: "None",

				Reason: format!(
					"Common::Disable::Policy Witness disables capability {} at `{Module}`",
					Policy_Capability
				),

				Evidence: format!(
					"Common::Disable::Policy::Witness module=`{Module}` subject={}",
					Policy_Capability
				),

				Verification: No_Verification(),
			}
		} else if Kind == "BuiltInExtension"
			&& Is_Test_Only(&Area.Extension, Area_Name)
		{
			Global_Class {
				Class: Model::CoverageClass::Disabled,

				Owner: "None",

				Reason: String::from(
					"TestOnly: withheld from the product inventory until the Test switch admits it (Common::Probe::ExtensionScan::Deny::TestOnlyExtensions)",
				),

				Evidence: format!(
					"Common::Probe::ExtensionScan::Deny::TestOnlyExtensions directory={Area_Name}"
				),

				Verification: No_Verification(),
			}
		} else if Host_Disabled {
			Global_Class {
				Class: Model::CoverageClass::Disabled,

				Owner: "None",

				Reason: format!(
					"FeatureCore::ServicePlan host=Disabled for capability {Capability}"
				),

				Evidence: format!(
					"FeatureCore::ServicePlan::Rows service={Capability} host=Disabled"
				),

				Verification: No_Verification(),
			}
		} else {
			match Kind {
				"WorkbenchArea" => {
					let (Module_Count, Sides) = Area_Stats
						.get(Area_Name)
						.cloned()
						.unwrap_or((0, Vec::new()));

					if Module_Count > 0 {
						Global_Class {
							Class: Model::CoverageClass::Stock,

							Owner: "Sky",

							Reason: format!(
								"stock workbench area reachable in the upstream workbench module graph ({Module_Count} module(s), sides={})",
								Sides.join("|")
							),

							Evidence: format!(
								"Upstream.FeatureArea + Upstream.ContributionWorkbenchModule under vs/workbench/contrib/{Area_Name}/"
							),

							Verification: Static_Verification(),
						}
					} else {
						Global_Class {
							Class: Model::CoverageClass::Gap,

							Owner: "Sky",

							Reason: String::from(
								"workbench area has no reachable module row in Upstream.ContributionWorkbenchModule",
							),

							Evidence: format!(
								"Upstream.FeatureArea {}",
								Area.ID
							),

							Verification: No_Verification(),
						}
					}
				},

				"BuiltInExtension" => {
					match Extensions.iter().find(|Each| {
						Each.Directory == Area_Name || Each.ID == Area.Extension
					}) {
						Some(Extension) => {
							Global_Class {
								Class: Model::CoverageClass::Stock,

								Owner: "Cocoon",

								Reason: format!(
									"built-in extension {} contributes through the stock extension host",
									Extension.ID
								),

								Evidence: format!(
									"Upstream.ContributionExtension {} (directory {})",
									Extension.ID, Extension.Directory
								),

								Verification: Static_Verification(),
							}
						},

						None => {
							Global_Class {
								Class: Model::CoverageClass::Gap,

								Owner: "Rest",

								Reason: match Meta
									.SkippedDirectories
									.iter()
									.any(|Each| Each == Area_Name)
								{
									true => {
										String::from(
											"scanned extension directory has no readable package.json manifest",
										)
									},

									false => {
										String::from(
											"built-in extension has no Upstream.ContributionExtension row",
										)
									},
								},

								Evidence: format!(
									"Upstream.FeatureArea {} + Upstream.ContributionMeta scanned={}",
									Area.ID, Meta.Scanned
								),

								Verification: No_Verification(),
							}
						},
					}
				},

				"ProductFeature" => {
					let Pin = Area.ID.starts_with("product:pin:");

					if Pin {
						Global_Class {
							Class: Model::CoverageClass::NativeGlue,

							Owner: "Rest",

							Reason: format!(
								"product.json builtInExtensions pin {} staged and SHA-256 verified by Rest Extension Builtin",
								Area.Extension
							),

							Evidence: format!(
								"Upstream.FeatureArea {} + Rest::Extension::Builtin::Pin",
								Area.ID
							),

							Verification: Static_Verification(),
						}
					} else {
						Global_Class {
							Class: Model::CoverageClass::Gap,

							Owner: "Rest",

							Reason: format!(
								"product feature {} has no typed coverage row producer",
								Area.Name
							),

							Evidence: format!(
								"Upstream.FeatureArea {} ({})",
								Area.ID, Area.Evidence
							),

							Verification: No_Verification(),
						}
					}
				},

				"ApiNamespace" => {
					let Prefix = format!("{}.", Area.Name);

					let mut Native = 0usize;

					let mut Relay = 0usize;

					let mut Discard = 0usize;

					let mut Gap_Count = 0usize;

					let mut Total = 0usize;

					let mut First_Gap = String::new();

					for Api in &Vscode_API {
						if !Api.Key.starts_with(&Prefix) {
							continue;
						}

						Total += 1;

						let Surface = format!(
							"VSCodeAPI/{}",
							Api.Key.replacen('.', "/", 1)
						);

						let Provider = Effective
							.get(&Surface)
							.map(|Each| Each.Provider.as_str())
							.unwrap_or("Absent");

						match Provider {
							"Native" => Native += 1,

							"Relay" => Relay += 1,

							"Discard" => Discard += 1,

							_ => {
								Gap_Count += 1;

								if First_Gap.is_empty() {
									First_Gap = format!("vscode.{}", Api.Key);
								}
							},
						}
					}

					let Evidence = format!(
						"Upstream.VSCodeAPI namespace={} members={Total} native={Native} relay={Relay} discard={Discard} gap={Gap_Count}; Derived.Surface effective providers",
						Area.Name
					);

					if Total == 0 {
						Global_Class {
							Class: Model::CoverageClass::Gap,

							Owner: "Maintain",

							Reason: format!(
								"vscode.{} namespace has no VSCodeAPI fact member",
								Area.Name
							),

							Evidence,

							Verification: No_Verification(),
						}
					} else if Gap_Count > 0 {
						Global_Class {
							Class: Model::CoverageClass::Gap,

							Owner: "Maintain",

							Reason: format!(
								"{Gap_Count} of {Total} vscode.{} member(s) resolve no effective provider (first: {First_Gap})",
								Area.Name
							),

							Evidence,

							Verification: No_Verification(),
						}
					} else if Native > 0 {
						Global_Class {
							Class: Model::CoverageClass::NativeGlue,

							Owner: "Mountain",

							Reason: format!(
								"{Native} of {Total} vscode.{} member(s) bind native host tiles",
								Area.Name
							),

							Evidence,

							Verification: Static_Verification(),
						}
					} else if Discard > 0 {
						Global_Class {
							Class: Model::CoverageClass::Disabled,

							Owner: "None",

							Reason: format!(
								"{Discard} of {Total} vscode.{} member(s) are typed Discard decisions",
								Area.Name
							),

							Evidence,

							Verification: No_Verification(),
						}
					} else {
						Global_Class {
							Class: Model::CoverageClass::Stock,

							Owner: "Cocoon",

							Reason: format!(
								"all {Total} vscode.{} member(s) relay to the stock renderer",
								Area.Name
							),

							Evidence,

							Verification: Static_Verification(),
						}
					}
				},

				_ => {
					Global_Class {
						Class: Model::CoverageClass::Gap,

						Owner: "Maintain",

						Reason: format!(
							"feature area kind `{Kind}` has no classification rule"
						),

						Evidence: format!("Upstream.FeatureArea {}", Area.ID),

						Verification: No_Verification(),
					}
				},
			}
		};

		Area_IDs.insert(Area.ID.clone());

		Features.push(Model::FeatureRow {
			FeatureID: Area.ID.clone(),

			Kind: Area.Kind.clone(),

			Name: Area.Name.clone(),

			Capability: Capability.clone(),

			OwnerClass: Global.Class.Key().to_string(),

			DisabledReason: match Global.Class {
				Model::CoverageClass::Disabled => Global.Reason.clone(),

				_ => String::new(),
			},

			Evidence: Global.Evidence.clone(),

			Provenance: format!("{}@{}", Area.Provenance, Contract::DomainID),

			ReachableIn: Area.ReachableIn.clone(),
		});

		Globals.push(Global);
	}

	// --- per-profile coverage cells -------------------------------------
	let mut Cells: Vec<Model::CoverageCellRow> =
		Vec::with_capacity(Features.len() * Profile_List.len());

	for (Feature, Global) in Features.iter().zip(Globals.iter()) {
		for Profile_Row in &Profile_List {
			let (Class, Owner, Reason, Verification, Evidence) = match Global
				.Class
			{
				Model::CoverageClass::Disabled => {
					(
						Model::CoverageClass::Disabled,
						Global.Owner,
						Global.Reason.clone(),
						Global.Verification,
						Global.Evidence.clone(),
					)
				},

				_ if !Feature.Capability.is_empty() => {
					match Profile_Row
						.Capabilities
						.iter()
						.find(|Each| Each.Name == Feature.Capability)
					{
						Some(Resolution) => {
							let Evidence = format!(
								"FeatureCore.ProfileSurfaces profile={} capability={}={} host={} owner={}",
								Profile_Row.Profile,
								Resolution.Name,
								Resolution.Value,
								Resolution.Host,
								Resolution.Owner
							);

							if Resolution.Value == "Disabled"
								&& Resolution.ExplicitDisabled
							{
								(
									Model::CoverageClass::Disabled,
									"None",
									format!(
										"capability {} resolves Disabled in profile {}",
										Resolution.Name, Profile_Row.Profile
									),
									No_Verification(),
									Evidence,
								)
							} else if !Resolution.Valid {
								(
									Model::CoverageClass::Gap,
									"Maintain",
									format!(
										"capability {}={} is outside the declared values in profile {}",
										Resolution.Name,
										Resolution.Value,
										Profile_Row.Profile
									),
									No_Verification(),
									Evidence,
								)
							} else if Resolution.Host
								== ::FeatureCore::Service::Host_Rust
								|| Resolution.Host
									== ::FeatureCore::Service::Host_External
							{
								(
									Model::CoverageClass::NativeGlue,
									Resolution.Owner,
									format!(
										"capability {}={} host={} owner={} in profile {}",
										Resolution.Name,
										Resolution.Value,
										Resolution.Host,
										Resolution.Owner,
										Profile_Row.Profile
									),
									Static_Verification(),
									Evidence,
								)
							} else if Resolution.Host
								== ::FeatureCore::Service::Host_Stock
							{
								(
									Model::CoverageClass::Stock,
									Resolution.Owner,
									format!(
										"capability {}={} host={} owner={} in profile {}",
										Resolution.Name,
										Resolution.Value,
										Resolution.Host,
										Resolution.Owner,
										Profile_Row.Profile
									),
									Static_Verification(),
									Evidence,
								)
							} else if Resolution.Host
								== ::FeatureCore::Service::Host_Disabled
							{
								(
									Model::CoverageClass::Disabled,
									"None",
									format!(
										"capability {} resolves host=Disabled in profile {}",
										Resolution.Name, Profile_Row.Profile
									),
									No_Verification(),
									Evidence,
								)
							} else {
								(
									Model::CoverageClass::Gap,
									"Maintain",
									format!(
										"capability {}={} has no classified host `{}` in profile {}",
										Resolution.Name,
										Resolution.Value,
										Resolution.Host,
										Profile_Row.Profile
									),
									No_Verification(),
									Evidence,
								)
							}
						},

						None => {
							(
								Global.Class,
								Global.Owner,
								Global.Reason.clone(),
								Global.Verification,
								Global.Evidence.clone(),
							)
						},
					}
				},

				_ => {
					(
						Global.Class,
						Global.Owner,
						Global.Reason.clone(),
						Global.Verification,
						Global.Evidence.clone(),
					)
				},
			};

			Cells.push(Model::CoverageCellRow {
				FeatureID: Feature.FeatureID.clone(),

				FeatureKind: Feature.Kind.clone(),

				Variant: Profile_Row.Profile.clone(),

				Group: Model::Group_Key(
					&Profile_Row.Variant,
					&Profile_Row.Shell,
					&Profile_Row.Workbench,
					&Profile_Row.Preset,
				),

				Class: Class.Key().to_string(),

				Owner: Owner.to_string(),

				Capability: Feature.Capability.clone(),

				Reason,

				Verification: Verification.to_string(),

				Evidence,
			});
		}
	}

	// Feature-level class aggregate over the profile cells.
	let mut Classes: BBTreeMap<String, BBTreeMap<String, usize>> =
		BBTreeMap::new();

	for Cell in &Cells {
		*Classes
			.entry(Cell.FeatureID.clone())
			.or_default()
			.entry(Cell.Class.clone())
			.or_insert(0) += 1;
	}

	for Feature in Features.iter_mut() {
		let Counts =
			Classes.get(&Feature.FeatureID).cloned().unwrap_or_default();

		let Count = |Name: &str| Counts.get(Name).copied().unwrap_or(0);

		Feature.OwnerClass = if Count("Gap") > 0 {
			String::from("Gap")
		} else if Count("Stock") == 0
			&& Count("NativeGlue") == 0
			&& Count("Disabled") > 0
		{
			String::from("Disabled")
		} else if Count("NativeGlue") > 0 {
			String::from("NativeGlue")
		} else {
			String::from("Stock")
		};
	}

	// --- invariants, gaps and counts ------------------------------------
	let (Invariants, Gaps) = super::Validate::Fn(
		&Features,
		&Cells,
		&Areas,
		&Meta,
		&Extensions,
		&Modules,
		&Dts_Surfaces,
		&Vscode_API,
		&Commands,
		&Menus,
		&Keybindings,
		&Views,
		&Configuration_Keys,
		&Groups,
		Profile_List.len(),
	);

	let Count_Cells =
		|Name: &str| Cells.iter().filter(|Each| Each.Class == Name).count();

	let Counts = Model::CountsRow {
		Features: Features.len(),

		WorkbenchAreas: Features
			.iter()
			.filter(|Each| Each.Kind == "WorkbenchArea")
			.count(),

		BuiltInExtensions: Features
			.iter()
			.filter(|Each| Each.Kind == "BuiltInExtension")
			.count(),

		ProductFeatures: Features
			.iter()
			.filter(|Each| Each.Kind == "ProductFeature")
			.count(),

		ApiNamespaces: Features
			.iter()
			.filter(|Each| Each.Kind == "ApiNamespace")
			.count(),

		Profiles: Profile_List.len(),

		VariantGroups: Groups.len(),

		Cells: Cells.len(),

		StockCells: Count_Cells("Stock"),

		NativeGlueCells: Count_Cells("NativeGlue"),

		DisabledCells: Count_Cells("Disabled"),

		GapCells: Count_Cells("Gap"),
	};

	let mut Matrix = Model::Matrix {
		Schema: Contract::Schema.to_string(),

		Version: Contract::Version.to_string(),

		Domain: Contract::DomainID.to_string(),

		Features,

		Cells,

		Groups,

		Invariants,

		Gaps,

		Counts,

		Digest: String::new(),
	};

	Matrix.Digest = super::Render::Digest_Of(&Matrix)?;

	Ok(Matrix)
}

/// The domain adapter for the shared `Hosted::Derivation` engine.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Model::Matrix;

	const ID: &'static str = Contract::DomainID;

	const VERSION: &'static str = Contract::Version;

	fn Fingerprint(
		Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		use Hosted::Derivation::Incremental::Part;

		let mut Parts: Vec<Part> = Vec::new();

		Parts.push(Part::Text(Contract::DomainID));

		Parts.push(Part::Text(Contract::Version));

		for Relative in Contract::FingerprintFiles {
			Parts.push(Part::Labeled(
				*Relative,
				Contract::Join(&Input.Root, Relative),
			));
		}

		for Relative in Contract::FingerprintDirectories {
			let Files = crate::FeatureCore::Contract::Directory_Files(
				&Input.Root,
				Relative,
			)
			.map_err(|Cause| Hosted::Derivation::Error::Fn(Self::ID, Cause))?;

			Parts.push(Part::Text(Relative));

			for Rel in Files {
				let At = Contract::Join(&Input.Root, &Rel);

				Parts.push(Part::Labeled(Rel, At));
			}
		}

		let Store_Path = Contract::Join(
			&Input.Root,
			Common::Profile::Layout::Build::StoreFile::Const,
		);

		let Store_Snapshot = Store::Foundation::Family::Snapshot::Fn(
			&Store_Path,
		)
		.map_err(|Cause| {
			Hosted::Derivation::Error::Fn(
				Self::ID,
				format!("store snapshot: {Cause}"),
			)
		})?;

		for Family in Contract::Upstream_Families {
			let Digest = Store_Snapshot.Digest(Family).map_err(|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("store table {Family}: {Cause}"),
				)
			})?;

			Parts.push(Part::Text(Family));

			Parts.push(Part::Text(&Digest));
		}

		let Derived = Store::Derived::Read::Snapshot::Fn(&Store_Path).map_err(
			|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("derived snapshot: {Cause}"),
				)
			},
		)?;

		for (Kind, Name) in [
			(Store::Derived::Kind::DerivedKindEnum::Surface, "Surface"),
			(Store::Derived::Kind::DerivedKindEnum::Protocol, "Protocol"),
			(
				Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
				"MainThreadProtocol",
			),
			(Store::Derived::Kind::DerivedKindEnum::Container, "Container"),
		] {
			let Rows = Derived.Read(Kind).map_err(|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("derived {Name} rows: {Cause}"),
				)
			})?;

			let mut Encoded: Vec<(String, Vec<u8>)> =
				Vec::with_capacity(Rows.len());

			for Row in &Rows {
				let Bytes =
					Store::Derived::Codec::Encode(Row).map_err(|Cause| {
						Hosted::Derivation::Error::Fn(
							Self::ID,
							format!("derived {Name} row encode: {Cause}"),
						)
					})?;

				Encoded.push((format!("derived/{Name}/{}", Row.Key), Bytes));
			}

			Parts.push(Part::Text(Name));

			Parts.push(Part::Text(&Hosted::Digest::Rows::Fn(&Encoded)));
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Hosted::Derivation::Context,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		let Matrix = Fn(&Input.Root)
			.map_err(|Cause| Hosted::Derivation::Error::Fn(Self::ID, Cause))?;

		for Each in &Matrix.Gaps {
			Context.Finding(
				Hosted::Derivation::Severity::Note,
				"feature-coverage-gap",
				Each.Detail.as_str(),
				Some(Each.ID.as_str()),
			);
		}

		Ok(Matrix)
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		super::Render::Stamp(Input, Output, Certificate);
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		let Dir = Contract::Join(&Input.Root, Contract::ArtifactDirectory);

		let mut Out: Vec<Hosted::Derivation::Artifact> = Vec::new();

		if let Ok(Text) = super::Render::Certificate_JSON(&Input.Root, Output) {
			Out.push(Hosted::Derivation::Artifact {
				Path: Dir.join("Certificate.json"),

				Text,
			});
		}

		Out
	}
}
