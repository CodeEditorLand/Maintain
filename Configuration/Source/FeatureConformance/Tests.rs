//! # FeatureConformance::Tests: pure conformance classification and ratchet tests
//!
//! ## Contract
//!
//! - `Fixture`: a synthetic 96-profile FeatureCore fact set (8 flavors x 6
//!   bases x 2 plans) with six representative features (Route, Reactor,
//!   Default-host, DevLog, OptIn, BuildOnly) and two capabilities, built in
//!   memory without reading the repository.
//! - Tests cover: flavor classification for all eight shapes and unknown
//!   inputs; a green matrix with explicit omission policies; baseline
//!   roundtrip/digest/no-regression; dropped-feature and lost-availability
//!   detection; unclassified omission failure; Reactor parity drop;
//!   declared-unavailable failure; orphan Cargo feature and missing hook
//!   findings; deterministic JSON/report; fork scan findings.
//!
//! ## Limits
//!
//! - Synthetic facts only; the repository-level derivation is covered by the
//!   `FeatureConformance` integration test target. The fork-scan test uses a
//!   unique OS temp directory and removes it.

use bbtree::unsync::BBTreeMap;

use super::{
	Baseline,
	Compute,
	Contract,
	Facts,
	Flavor,
	Fork,
	Model::{Flavor as FlavorEnum, Matrix, Plan},
	Render,
};

fn Feature(
	ID: &str,

	Owner: &str,

	Domain: &str,

	Strategy: &str,

	Policy: &str,

	TestHooks: &[&str],
) -> Facts::Feature {
	Facts::Feature {
		ID: ID.to_string(),

		Owner: Owner.to_string(),

		Domain: Domain.to_string(),

		Strategy: Strategy.to_string(),

		Requires: Vec::new(),

		Policy: Policy.to_string(),

		TestHooks: TestHooks.iter().map(|Each| (*Each).to_string()).collect(),
	}
}

fn Features() -> Vec<Facts::Feature> {
	vec![
		Feature(
			"RouteWindow",
			"Mountain",
			"Route",
			"rust-native-host-boundary",
			"Route",
			&["feature-gate-honesty", "route-profile-parity"],
		),
		Feature(
			"ReactorTerminal",
			"Mountain",
			"Reactor",
			"rust-native-host-boundary",
			"Reactor",
			&["reactor-terminal"],
		),
		Feature(
			"ExtensionHostCocoon",
			"Mountain",
			"ExtensionHost",
			"rust-native-host-boundary",
			"Default",
			&["extension-host-cocoon"],
		),
		Feature(
			"DevLog",
			"Mountain",
			"DevLog",
			"upstream-typescript-shim",
			"DevLog",
			&["dev-log"],
		),
		Feature(
			"Telemetry",
			"Mountain",
			"Telemetry",
			"upstream-typescript-shim",
			"OptIn",
			&["telemetry"],
		),
		Feature(
			"BuildGate",
			"Mountain",
			"Reactor",
			"rust-native-performance",
			"BuildOnly",
			&["build-gate"],
		),
	]
}

fn Capabilities() -> Vec<Facts::Capability> {
	vec![
		Facts::Capability {
			ID: String::from("Tier.IPC"),

			Name: String::from("IPC"),

			Default: String::from("Mountain"),

			Values: vec![String::from("Mountain"), String::from("Tauri")],

			Strategy: String::from("rust-native-host-boundary"),

			TestHooks: vec![String::from("ipc-tier")],
		},
		Facts::Capability {
			ID: String::from("Tier.SchemeAssets"),

			Name: String::from("SchemeAssets"),

			Default: String::from("FileSystem"),

			Values: vec![String::from("FileSystem"), String::from("Embedded")],

			Strategy: String::from("upstream-typescript-shim"),

			TestHooks: vec![String::from("scheme-assets-tier")],
		},
	]
}

/// (Base prefix, Shell, Workbench, ExtensionHost) for each of the eight
/// conformance flavors.
fn Shapes() -> [(&'static str, &'static str, &'static str, &'static str); 8] {
	[
		("tauri", "Tauri", "Static", "CocoonNode"),
		("electron", "Electron", "Desktop", "ServerNode"),
		("rest-node", "Node", "Server", "ServerNode"),
		("rest-browser", "Browser", "Bundled", "GroveWASM"),
		("headless", "Node", "None", "CocoonNode"),
		("embedded", "Tauri", "Embedded", "CocoonNode"),
		("minimal", "Tauri", "Static", "None"),
		("grove", "Tauri", "Static", "GroveWASM"),
	]
}

fn Feature_State(
	Row: &Facts::Feature,

	Shell: &str,

	Workbench: &str,

	ExtensionHost: &str,

	Reactor: bool,
) -> (bool, bool, String, String) {
	let Enabled = match Row.ID.as_str() {
		"RouteWindow" => Shell == "Tauri",

		"ReactorTerminal" | "BuildGate" => Reactor,

		"ExtensionHostCocoon" => {
			Shell == "Tauri"
				&& matches!(Workbench, "Static" | "Bundled" | "Embedded")
				&& ExtensionHost == "CocoonNode"
		},

		"DevLog" => true,

		"Telemetry" => false,

		_ => false,
	};

	let Reachable = if Row.ID == "Telemetry" { true } else { Enabled };

	let Availability = if Enabled {
		match Row.ID.as_str() {
			"ReactorTerminal" => String::from("Reactor"),

			_ => Compute::Strategy_Availability(&Row.Strategy),
		}
	} else {
		String::from("Unavailable")
	};

	let Reason = if Enabled {
		String::from("enabled")
	} else if Reachable {
		String::from("available opt-in; not selected by this profile")
	} else {
		String::from("not available for this profile/flavor")
	};

	(Enabled, Reachable, Availability, Reason)
}

fn Snapshots(
	Features: &[Facts::Feature],

	Capabilities: &[Facts::Capability],
) -> Vec<Facts::Snapshot> {
	let mut Out: Vec<Facts::Snapshot> = Vec::new();

	for (Prefix, Shell, Workbench, ExtensionHost) in Shapes() {
		for Index in 1..=6 {
			let Base = format!("{Prefix}-{Index}");

			for Reactor in [false, true] {
				let Name = if Reactor {
					format!("{Base}-reactor")
				} else {
					Base.clone()
				};

				let mut Rows: Vec<Facts::SnapshotFeature> = Vec::new();

				let mut Hooks: Vec<Facts::Hook> = Vec::new();

				let mut Cargo: Vec<String> = Vec::new();

				for Row in Features {
					let (Enabled, Reachable, Availability, Reason) =
						Feature_State(
							Row,
							Shell,
							Workbench,
							ExtensionHost,
							Reactor,
						);

					if Enabled {
						Cargo.push(Row.ID.clone());

						Hooks.push(Facts::Hook {
							Feature: Row.ID.clone(),
							Family: Row.TestHooks.join(","),
							Availability: Availability.clone(),
						});
					}

					Rows.push(Facts::SnapshotFeature {
						ID: Row.ID.clone(),
						Owner: Row.Owner.clone(),
						Enabled,
						Reachable,
						Strategy: Row.Strategy.clone(),
						Availability,
						Reason,
					});
				}

				let mut Tiers: BBTreeMap<String, String> = BBTreeMap::new();

				for Capability in Capabilities {
					Tiers.insert(
						Capability.Name.clone(),
						Capability.Default.clone(),
					);
				}

				Out.push(Facts::Snapshot {
					Profile: Name,
					Base: Base.clone(),
					Shell: Shell.to_string(),
					Workbench: Workbench.to_string(),
					ExtensionHost: ExtensionHost.to_string(),
					Transport: String::new(),
					Reactor,
					CargoProfile: String::from("dev"),
					CargoFeatures: Cargo,
					Capabilities: Tiers,
					Features: Rows,
					Hooks,
				});
			}
		}
	}

	Out
}

fn Fixture() -> Facts::FeatureConformanceFactsRow {
	let Features = Features();

	let Capabilities = Capabilities();

	Facts::FeatureConformanceFactsRow {
		Snapshots: Snapshots(&Features, &Capabilities),

		Features,

		Capabilities,

		Baseline: None,

		ForkFindings: Vec::new(),
	}
}

fn Accepted(Facts: &mut Facts::FeatureConformanceFactsRow) -> Matrix {
	let First = Compute::Fn(Facts).expect("first derive");

	let Ratchet = Baseline::Build(&First).expect("baseline build");

	let Projection = Render::Baseline_Projection(&Ratchet);

	assert!(
		Projection.contains("pub static Cells"),
		"the typed baseline projection renders a cell table"
	);

	assert_eq!(
		Projection,
		Render::Baseline_Projection(&Ratchet),
		"the typed baseline projection is deterministic"
	);

	Facts.Baseline = Some(Ratchet);

	Compute::Fn(Facts).expect("accepted derive")
}

fn Failed_Invariants(Matrix: &Matrix) -> Vec<String> {
	Matrix
		.Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| Each.ID.clone())
		.collect()
}

fn Codes(Matrix: &Matrix) -> Vec<String> {
	Matrix
		.Findings
		.iter()
		.filter(|Each| Each.Severity == "Error")
		.map(|Each| Each.Code.clone())
		.collect()
}

#[test]
fn Flavor_Classifies_All_Eight_Shapes_And_Rejects_Unknown() {
	for (Expected, Shell, Workbench, ExtensionHost) in [
		(FlavorEnum::Tauri, "Tauri", "Static", "CocoonNode"),
		(FlavorEnum::Electron, "Electron", "Desktop", "ServerNode"),
		(FlavorEnum::RestNode, "Node", "Server", "ServerNode"),
		(FlavorEnum::RestBrowser, "Browser", "Bundled", "GroveWASM"),
		(FlavorEnum::Headless, "Node", "None", "CocoonNode"),
		(FlavorEnum::Embedded, "Tauri", "Embedded", "CocoonNode"),
		(FlavorEnum::Minimal, "Tauri", "Static", "None"),
		(FlavorEnum::GroveWASMWorker, "Tauri", "Static", "GroveWASM"),
		(FlavorEnum::GroveWASMWorker, "Tauri", "Static", "WebWorker"),
		(FlavorEnum::Tauri, "Tauri", "Server", "ServerNode"),
		(FlavorEnum::Tauri, "Tauri", "RemoteWeb", "ServerNode"),
	] {
		assert_eq!(
			Flavor::Classify(Shell, Workbench, ExtensionHost),
			Ok(Expected),
			"{Shell}/{Workbench}/{ExtensionHost}"
		);
	}

	assert!(Flavor::Classify("Unknown", "Static", "CocoonNode").is_err());

	assert!(Flavor::Classify("Tauri", "Static", "UnknownHost").is_err());

	assert_eq!(
		Flavor::Parse("GroveWASMWorker"),
		Ok(FlavorEnum::GroveWASMWorker)
	);

	assert!(Flavor::Parse("Grove").is_err());
}

#[test]
fn Fixture_Derives_Green_Matrix_With_Explicit_Omissions() {
	let Facts = Fixture();

	let Matrix = Compute::Fn(&Facts).expect("derive");

	assert_eq!(
		Failed_Invariants(&Matrix),
		vec![String::from("Baseline")],
		"only the missing baseline fails: {:?}",
		Matrix.Invariants
	);

	let Plans = Plan::All().len();

	let Flavors = FlavorEnum::All().len();

	assert_eq!(Matrix.Counts.Profiles, Facts.Snapshots.len());

	assert_eq!(Matrix.Counts.Features, Facts.Features.len());

	assert_eq!(Matrix.Counts.Capabilities, Facts.Capabilities.len());

	assert_eq!(
		Matrix.Counts.Cells,
		(Facts.Features.len() + Facts.Capabilities.len()) * Plans * Flavors
	);

	assert_eq!(
		Matrix.Counts.Assignments,
		Facts.Snapshots.len()
			* (Facts.Features.len() + Facts.Capabilities.len())
	);

	assert_eq!(Matrix.Counts.Unclassified, 0);

	assert_eq!(Matrix.Counts.Errors, 0);

	let Legacy =
		Matrix.Profiles.iter().filter(|Each| Each.Plan == Plan::Legacy).count();

	let Reactor = Matrix
		.Profiles
		.iter()
		.filter(|Each| Each.Plan == Plan::Reactor)
		.count();

	assert_eq!(Legacy, Reactor, "both plans cover every profile");

	assert_eq!(Legacy + Reactor, Facts.Snapshots.len());

	for Flavor in FlavorEnum::All() {
		for Plan in Plan::All() {
			assert_eq!(
				Matrix
					.Profiles
					.iter()
					.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
					.count(),
				6,
				"{} / {}",
				Plan.Label(),
				Flavor.Label()
			);
		}
	}

	// Every unavailable cell carries exactly one accepted omission policy.
	let mut Unavailable = 0usize;

	for Row in &Matrix.Features {
		for Cell in &Row.Cells {
			let Found = Matrix
				.Omissions
				.iter()
				.filter(|Each| {
					Each.Kind == "Feature"
						&& Each.ID == Row.Key
						&& Each.Plan == Cell.Plan
						&& Each.Flavor == Cell.Flavor
				})
				.count();

			if Cell.Available == 0 {
				Unavailable += 1;

				assert_eq!(
					Found,
					1,
					"{} {}/{}",
					Row.Key,
					Cell.Plan.Label(),
					Cell.Flavor.Label()
				);

				assert!(
					Contract::Accepted_Omissions
						.contains(&Cell.Policy.as_str())
				);
			} else {
				assert_eq!(Found, 0);
			}
		}
	}

	for Row in &Matrix.Capabilities {
		for Cell in &Row.Cells {
			assert_eq!(Cell.Available, Cell.Profiles);

			assert_eq!(Cell.Selection, Contract::Selection_Default);
		}
	}

	assert_eq!(Matrix.Counts.Omissions, Unavailable);

	let Omission = |ID: &str, Plan: Plan, Flavor: FlavorEnum| -> String {
		Matrix
			.Omissions
			.iter()
			.find(|Each| {
				Each.ID == ID && Each.Plan == Plan && Each.Flavor == Flavor
			})
			.map(|Each| Each.Policy.clone())
			.expect("omission row")
	};

	// RouteWindow: only Tauri profiles carry the window route.
	assert_eq!(
		Omission("RouteWindow", Plan::Legacy, FlavorEnum::Electron),
		Contract::Omission_NotApplicable
	);

	assert!(
		!Matrix.Omissions.iter().any(|Each| {
			Each.ID == "RouteWindow"
				&& Each.Plan == Plan::Reactor
				&& Each.Flavor == FlavorEnum::Tauri
		}),
		"available cell has no omission row"
	);

	// ReactorTerminal: Reactor-only in the Legacy plan.
	assert_eq!(
		Omission("ReactorTerminal", Plan::Legacy, FlavorEnum::Tauri),
		Contract::Omission_ReactorOnly
	);

	assert_eq!(
		Omission("ReactorTerminal", Plan::Legacy, FlavorEnum::Minimal),
		Contract::Omission_ReactorOnly
	);

	// ExtensionHostCocoon: only Tauri and Embedded carry CocoonNode.
	assert!(!Matrix.Omissions.iter().any(|Each| {
		Each.ID == "ExtensionHostCocoon"
			&& Each.Plan == Plan::Legacy
			&& Each.Flavor == FlavorEnum::Tauri
	}));

	assert_eq!(
		Omission("ExtensionHostCocoon", Plan::Legacy, FlavorEnum::Minimal),
		Contract::Omission_NotApplicable
	);

	assert!(!Matrix.Omissions.iter().any(|Each| {
		Each.ID == "ExtensionHostCocoon"
			&& Each.Plan == Plan::Reactor
			&& Each.Flavor == FlavorEnum::Embedded
	}));

	assert_eq!(
		Omission(
			"ExtensionHostCocoon",
			Plan::Reactor,
			FlavorEnum::GroveWASMWorker
		),
		Contract::Omission_NotApplicable
	);

	// Telemetry: reachable opt-in everywhere, selected nowhere.
	for Plan in Plan::All() {
		for Flavor in FlavorEnum::All() {
			assert_eq!(
				Omission("Telemetry", Plan, Flavor),
				Contract::Omission_OptInRequired
			);
		}
	}

	// BuildGate: build-only gate compiled only by Reactor profiles.
	assert_eq!(
		Omission("BuildGate", Plan::Legacy, FlavorEnum::Tauri),
		Contract::Omission_ReactorOnly
	);

	// DevLog: enabled everywhere in the fixture, so no omission row exists.
	assert!(!Matrix.Omissions.iter().any(|Each| Each.ID == "DevLog"));

	// Parity statuses.
	let Parity = |ID: &str, Flavor: FlavorEnum| -> String {
		Matrix
			.Parity
			.iter()
			.find(|Each| Each.ID == ID && Each.Flavor == Flavor)
			.map(|Each| Each.Status.clone())
			.expect("parity row")
	};

	assert_eq!(Parity("RouteWindow", FlavorEnum::Tauri), Contract::Parity_Both);

	assert_eq!(
		Parity("RouteWindow", FlavorEnum::Electron),
		Contract::Parity_NotApplicable
	);

	assert_eq!(
		Parity("ReactorTerminal", FlavorEnum::Tauri),
		Contract::Parity_ReactorOnly
	);

	assert_eq!(Parity("Telemetry", FlavorEnum::Tauri), Contract::Parity_OptIn);

	assert_eq!(
		Parity("BuildGate", FlavorEnum::Tauri),
		Contract::Parity_ReactorOnly
	);

	assert_eq!(
		Parity("ExtensionHostCocoon", FlavorEnum::Embedded),
		Contract::Parity_Both
	);

	// Selection: Reactor profiles keep default-policy features on; opt-in
	// features never report Default.
	assert_eq!(
		Cell(&Matrix, "RouteWindow", Plan::Legacy, FlavorEnum::Tauri).Selection,
		Contract::Selection_Default
	);

	assert_eq!(
		Cell(&Matrix, "RouteWindow", Plan::Legacy, FlavorEnum::Tauri)
			.Availability,
		"Native"
	);

	assert_eq!(
		Cell(&Matrix, "RouteWindow", Plan::Legacy, FlavorEnum::Tauri).Strategy,
		"rust-native-host-boundary"
	);

	assert_eq!(
		Cell(&Matrix, "ReactorTerminal", Plan::Reactor, FlavorEnum::Tauri)
			.Availability,
		"Reactor"
	);

	assert_eq!(
		Cell(&Matrix, "ReactorTerminal", Plan::Reactor, FlavorEnum::Tauri)
			.Selection,
		Contract::Selection_Default
	);

	assert_eq!(
		Cell(&Matrix, "DevLog", Plan::Reactor, FlavorEnum::Electron)
			.Availability,
		"UpstreamShim"
	);

	assert_eq!(
		Cell(&Matrix, "BuildGate", Plan::Reactor, FlavorEnum::Tauri).Selection,
		Contract::Selection_OptIn
	);

	assert_eq!(
		Cell(&Matrix, "Telemetry", Plan::Reactor, FlavorEnum::Tauri).Selection,
		Contract::Selection_Unavailable
	);
}

fn Cell<'Matrix>(
	Matrix: &'Matrix Matrix,

	ID: &str,

	Plan: Plan,

	Flavor: FlavorEnum,
) -> &'Matrix super::Model::CellRow {
	Matrix
		.Features
		.iter()
		.find(|Each| Each.Key == ID)
		.expect("feature row")
		.Cells
		.iter()
		.find(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
		.expect("cell")
}

/// Decode the compact baseline projection back into owned baseline rows.
fn Decode_Baseline_Projection(
	Text: &str,
) -> Vec<(String, String, Plan, FlavorEnum, String, String, String)> {
	let Between = |Start: &str, End: &str| -> String {
		let From = Text.find(Start).expect("start marker") + Start.len();

		let Rest = &Text[From..];

		let To = Rest.find(End).expect("end marker");

		Rest[..To].to_string()
	};

	let Strings: Vec<String> = Between("const STRINGS: &[&str] = &[", "];")
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| {
			serde_json::from_str::<String>(Line.trim_end_matches(','))
				.expect("pool string")
		})
		.collect();

	let Column = |Name: &str| -> Vec<usize> {
		let Marker = format!("const {Name}: &[");

		let From = Text.find(&Marker).expect("column marker") + Marker.len();

		let Rest = &Text[From..];

		let Body =
			Rest.split_once("= &[").map(|(_, Each)| Each).expect("column body");

		let To = Body.find("];").expect("column end");

		Body[..To]
			.split(|Character: char| !Character.is_ascii_digit())
			.filter(|Part| !Part.is_empty())
			.map(|Part| Part.parse::<usize>().expect("column index"))
			.collect()
	};

	let Kind = Column("KIND");

	let ID = Column("ID");

	let Availability = Column("AVAILABILITY");

	let Strategy = Column("STRATEGY");

	let Selection = Column("SELECTION");

	let Plan_Column = Column("PLAN");

	let Flavor_Column = Column("FLAVOR");

	let Plans = Plan::All();

	let Flavors = FlavorEnum::All();

	Kind.iter()
		.enumerate()
		.map(|(Index, Kind)| {
			(
				Strings[*Kind].clone(),
				Strings[ID[Index]].clone(),
				Plans[Plan_Column[Index]],
				Flavors[Flavor_Column[Index]],
				Strings[Availability[Index]].clone(),
				Strings[Strategy[Index]].clone(),
				Strings[Selection[Index]].clone(),
			)
		})
		.collect()
}

#[test]
fn Accepted_Baseline_Makes_The_Matrix_Green_And_Roundtrips() {
	let mut Facts = Fixture();

	let Matrix = Accepted(&mut Facts);

	assert!(Matrix.Ok(), "invariants failed: {:?}", Matrix.Invariants);

	assert_eq!(Matrix.Counts.Regressions, 0);

	assert_eq!(Matrix.Counts.Errors, 0);

	let Baseline = Facts.Baseline.as_ref().expect("baseline");

	let Expected = Baseline::Digest_Of(Baseline).expect("digest");

	assert_eq!(Baseline.Digest, Expected);

	assert_eq!(Baseline.Schema, "land.feature-conformance-baseline/1");

	// Every matrix cell has a baseline row.
	let Rows = (Matrix.Features.len() + Matrix.Capabilities.len()) * 16;

	assert_eq!(Baseline.Cells.len(), Rows);

	// The compact typed projection rows roundtrip to the same owned baseline.
	let Projected_Rows: Vec<(&str, &str, Plan, FlavorEnum, &str, &str, &str)> =
		Baseline
			.Cells
			.iter()
			.map(|Each| {
				(
					Each.Kind.as_str(),
					Each.ID.as_str(),
					Each.Plan,
					Each.Flavor,
					Each.Availability.as_str(),
					Each.Strategy.as_str(),
					Each.Selection.as_str(),
				)
			})
			.collect();

	assert_eq!(
		Baseline::From_Rows(
			&Baseline.Schema,
			&Baseline.Domain,
			&Baseline.Version,
			&Baseline.Digest,
			&Projected_Rows,
		),
		*Baseline
	);

	let Projection = Render::Baseline_Projection(Baseline);

	assert!(Projection.contains("pub const Present: bool = true;"));

	assert!(Projection.contains(&format!(
		"pub const Digest: &str = \"{}\";",
		Baseline.Digest
	)));

	assert!(Projection.contains("const STRINGS: &[&str] = &["));

	assert!(Projection.contains("const fn Build_Cells()"));

	assert!(Projection.contains(
		"pub static Cells: &[(&str, &str, Plan, Flavor, &str, &str, &str)] = &Build_Cells();"
	));

	assert!(!Projection.contains("\n\t\tPlan::"));

	assert_eq!(Projection.matches("\t\"Capability\",\n").count(), 1);

	assert_eq!(
		Decode_Baseline_Projection(&Projection),
		Baseline
			.Cells
			.iter()
			.map(|Each| {
				(
					Each.Kind.clone(),
					Each.ID.clone(),
					Each.Plan,
					Each.Flavor,
					Each.Availability.clone(),
					Each.Strategy.clone(),
					Each.Selection.clone(),
				)
			})
			.collect::<Vec<_>>()
	);

	// Deterministic typed view and report.
	let Second = Compute::Fn(&Facts).expect("recompute");

	assert_eq!(Matrix.Digest, Second.Digest);

	assert_eq!(Matrix, Second);

	let Report = Render::Report(&Matrix);

	assert!(Report.contains("# Feature conformance matrix"));

	assert!(Report.contains("Omission policy"));

	assert!(Report.contains("Parity"));
}

#[test]
fn Baseline_Detects_Dropped_Feature_And_Availability_Loss() {
	let mut Facts = Fixture();

	assert!(Accepted(&mut Facts).Ok());

	// 1. Drop DevLog from the registry and every snapshot.
	let mut Dropped = Facts.clone();

	Dropped.Features.retain(|Each| Each.ID != "DevLog");

	for Snapshot in &mut Dropped.Snapshots {
		Snapshot.Features.retain(|Each| Each.ID != "DevLog");

		Snapshot.Hooks.retain(|Each| Each.Feature != "DevLog");
	}

	let Matrix = Compute::Fn(&Dropped).expect("derive dropped");

	let Dropped_Rows: Vec<&super::Model::RegressionRow> = Matrix
		.Regressions
		.iter()
		.filter(|Each| {
			Each.ID == "DevLog" && Each.Status == Contract::Regression_Dropped
		})
		.collect();

	assert_eq!(
		Dropped_Rows.len(),
		Plan::All().len() * FlavorEnum::All().len(),
		"one dropped row per plan x flavor"
	);

	assert!(!Matrix.Ok());

	assert!(Failed_Invariants(&Matrix).contains(&String::from("Baseline")));

	assert!(Codes(&Matrix).iter().any(|Each| Each == "regression-dropped"));

	// 2. Lose RouteWindow availability in the Legacy Tauri cell.
	let mut Lost = Facts.clone();

	for Snapshot in &mut Lost.Snapshots {
		// Only the Tauri flavor (Static workbench + CocoonNode host); the
		// other Tauri-shell shapes (Embedded, Minimal, GroveWASMWorker) are
		// different flavors and must keep their RouteWindow cells.
		if !Snapshot.Reactor
			&& Snapshot.Shell == "Tauri"
			&& Snapshot.Workbench == "Static"
			&& Snapshot.ExtensionHost == "CocoonNode"
		{
			for Row in &mut Snapshot.Features {
				if Row.ID == "RouteWindow" {
					Row.Enabled = false;

					Row.Reachable = false;

					Row.Availability = String::from("Unavailable");
				}
			}

			Snapshot.Hooks.retain(|Each| Each.Feature != "RouteWindow");
		}
	}

	let Matrix = Compute::Fn(&Lost).expect("derive lost");

	let Lost_Rows: Vec<&super::Model::RegressionRow> = Matrix
		.Regressions
		.iter()
		.filter(|Each| {
			Each.ID == "RouteWindow" && Each.Status == Contract::Regression_Lost
		})
		.collect();

	assert_eq!(Lost_Rows.len(), 1);

	assert_eq!(Lost_Rows[0].Plan, Plan::Legacy);

	assert_eq!(Lost_Rows[0].Flavor, FlavorEnum::Tauri);

	assert!(!Matrix.Ok());

	assert!(Codes(&Matrix).iter().any(|Each| Each == "regression-lost"));
}

#[test]
fn Unclassified_Omission_Fails_And_Is_Reported() {
	let mut Facts = Fixture();

	let mut Row = Features().into_iter().next().expect("feature");

	Row.ID = String::from("MysteryFeature");

	Row.Policy = String::from("Mystery");

	let Owner = Row.Owner.clone();

	Facts.Features.push(Row);

	for Snapshot in &mut Facts.Snapshots {
		Snapshot.Features.push(Facts::SnapshotFeature {
			ID: String::from("MysteryFeature"),
			Owner: Owner.clone(),
			Enabled: false,
			Reachable: false,
			Strategy: String::from("upstream-typescript-shim"),
			Availability: String::from("Unavailable"),
			Reason: String::from("not available for this profile/flavor"),
		});
	}

	let Matrix = Compute::Fn(&Facts).expect("derive");

	let Failed = Failed_Invariants(&Matrix);

	assert!(Failed.contains(&String::from("Omissions")), "{Failed:?}");

	assert!(Failed.contains(&String::from("Parity")), "{Failed:?}");

	assert_eq!(Matrix.Counts.Unclassified, 16);

	assert!(Codes(&Matrix).iter().any(|Each| Each == "unclassified-omission"));

	assert!(
		Matrix
			.Omissions
			.iter()
			.any(|Each| Each.Policy == Contract::Omission_Unclassified)
	);
}

#[test]
fn Reactor_Parity_Drop_Fails() {
	let mut Facts = Fixture();

	let _ = Accepted(&mut Facts);

	// DevLog stays on in Legacy but is dropped from every Reactor profile
	// although its policy says it is composed by the profile.
	for Snapshot in &mut Facts.Snapshots {
		if Snapshot.Reactor {
			for Row in &mut Snapshot.Features {
				if Row.ID == "DevLog" {
					Row.Enabled = false;

					Row.Reachable = false;

					Row.Availability = String::from("Unavailable");
				}
			}

			Snapshot.Hooks.retain(|Each| Each.Feature != "DevLog");
		}
	}

	let Matrix = Compute::Fn(&Facts).expect("derive");

	assert!(
		Matrix
			.Features
			.iter()
			.find(|Each| Each.Key == "DevLog")
			.expect("row")
			.Cells
			.iter()
			.filter(|Each| Each.Plan == Plan::Reactor)
			.all(|Each| Each.Available == 0)
	);

	let Parity: Vec<&super::Model::ParityRow> =
		Matrix.Parity.iter().filter(|Each| Each.ID == "DevLog").collect();

	assert_eq!(
		Parity.len(),
		FlavorEnum::All().len(),
		"one parity row per flavor"
	);

	assert!(
		Parity
			.iter()
			.all(|Each| Each.Status == Contract::Parity_ReactorDropped)
	);

	let Failed = Failed_Invariants(&Matrix);

	assert!(Failed.contains(&String::from("Parity")), "{Failed:?}");

	assert!(Failed.contains(&String::from("Baseline")), "{Failed:?}");

	assert!(Codes(&Matrix).iter().any(|Each| Each == "parity-reactor-dropped"));

	assert!(Codes(&Matrix).iter().any(|Each| Each == "regression-lost"));
}

#[test]
fn Declared_Unavailable_Default_Feature_Fails() {
	let Facts = Fixture();

	// ExtensionHostCocoon is a Default-policy feature: reachable in the Legacy
	// Tauri profiles, but this mutation makes no Legacy Tauri profile select
	// it. A reachable Default-policy feature selected by zero profiles is a
	// behavior-loss error (DeclaredUnavailable), not an accepted opt-in.
	let mut Broken = Facts.clone();

	for Snapshot in &mut Broken.Snapshots {
		if !Snapshot.Reactor
			&& Snapshot.Shell == "Tauri"
			&& Snapshot.Workbench == "Static"
			&& Snapshot.ExtensionHost == "CocoonNode"
		{
			for Row in &mut Snapshot.Features {
				if Row.ID == "ExtensionHostCocoon" {
					Row.Enabled = false;

					Row.Reachable = true;

					Row.Availability = String::from("Unavailable");

					Row.Reason = String::from(
						"available opt-in; not selected by this profile",
					);
				}
			}

			Snapshot.Hooks.retain(|Each| Each.Feature != "ExtensionHostCocoon");
		}
	}

	let Matrix = Compute::Fn(&Broken).expect("derive");

	assert_eq!(
		Matrix
			.Omissions
			.iter()
			.find(|Each| {
				Each.ID == "ExtensionHostCocoon"
					&& Each.Plan == Plan::Legacy
					&& Each.Flavor == FlavorEnum::Tauri
			})
			.expect("omission")
			.Policy,
		Contract::Omission_DeclaredUnavailable
	);

	let Failed = Failed_Invariants(&Matrix);

	assert!(Failed.contains(&String::from("Omissions")), "{Failed:?}");

	assert!(Codes(&Matrix).iter().any(|Each| Each == "declared-unavailable"));
}

#[test]
fn Orphan_Cargo_Feature_Missing_Hook_And_Bad_Capability_Fail() {
	let mut Facts = Fixture();

	Facts.Snapshots[0].CargoFeatures.push(String::from("MysteryCargo"));

	Facts.Snapshots[1].Hooks.clear();

	Facts.Snapshots[2]
		.Capabilities
		.insert(String::from("IPC"), String::from("Bogus"));

	let Matrix = Compute::Fn(&Facts).expect("derive");

	let Codes = Codes(&Matrix);

	assert!(
		Codes.iter().any(|Each| Each == "orphan-cargo-feature"),
		"{Codes:?}"
	);

	assert!(
		Codes.iter().any(|Each| Each == "conformance-hook-missing"),
		"{Codes:?}"
	);

	assert!(
		Codes.iter().any(|Each| Each == "invalid-capability-value"),
		"{Codes:?}"
	);

	let Failed = Failed_Invariants(&Matrix);

	assert!(Failed.contains(&String::from("Fork")), "{Failed:?}");

	assert!(Failed.contains(&String::from("Hooks")), "{Failed:?}");

	assert!(Failed.contains(&String::from("Capabilities")), "{Failed:?}");

	assert!(!Matrix.Ok());
}

#[test]
fn Fork_Scan_Reports_Parallel_Registry_And_Skips_Canonical_And_Scanner() {
	let Temp = std::env::temp_dir()
		.join(format!("land-feature-conformance-fork-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let Source = Temp.join("Element/Maintain/Configuration/Source/Forked");

	std::fs::create_dir_all(&Source).expect("temp source");

	std::fs::create_dir_all(Temp.join("Element/Mountain/Configuration/Source"))
		.expect("temp mountain source");

	std::fs::write(
		Source.join("Table.rs"),

		"pub const ROWS:&[FeatureRow] = &[FeatureRow::New(\"Forked\", \"Mountain\", \"X\")];\n",
	)
	.expect("temp file");

	let Findings = Fork::Registry_Forks(&Temp).expect("fork scan");

	assert!(
		Findings.iter().any(|Each| {
			Each.Code == "fork-feature-registry"
				&& Each.Subject.contains("Forked/Table.rs")
		}),
		"{Findings:?}"
	);

	// The canonical FeatureCore directory and the scanner's own directory are
	// exempt from the fork scan.
	std::fs::create_dir_all(Temp.join("Element/Maintain/FeatureCore/Source"))
		.expect("canonical dir");

	std::fs::write(
		Temp.join("Element/Maintain/FeatureCore/Source/Registry.rs"),
		"pub const FEATURES:&[FeatureRow] = &[FeatureRow::New(\"X\")];\n",
	)
	.expect("canonical file");

	std::fs::create_dir_all(
		Temp.join("Element/Maintain/Configuration/Source/FeatureConformance"),
	)
	.expect("scanner dir");

	std::fs::write(
		Temp.join(
			"Element/Maintain/Configuration/Source/FeatureConformance/Fork.rs",
		),
		"let Signature = \"FeatureRow::New(\";\n",
	)
	.expect("scanner file");

	let Findings = Fork::Registry_Forks(&Temp).expect("fork scan");

	// One finding per signature: the constructor call and the const slice.
	assert_eq!(Findings.len(), 2, "{Findings:?}");

	assert!(
		Findings.iter().all(|Each| Each.Subject.contains("Forked/Table.rs"))
	);

	assert!(
		Findings.iter().any(|Each| Each.Message.contains("FeatureRow::New("))
	);

	assert!(
		Findings.iter().any(|Each| Each.Message.contains(":&[FeatureRow]"))
	);

	assert!(!Findings.iter().any(|Each| Each.Subject.contains("FeatureCore")));

	assert!(
		!Findings
			.iter()
			.any(|Each| Each.Subject.contains("FeatureConformance"))
	);

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn Model_Closed_Axis_Tables_Match_Labels_Parse_And_Order() {
	assert_eq!(Plan::All(), [Plan::Legacy, Plan::Reactor]);

	assert_eq!(
		Plan::All().iter().map(|Each| Each.Label()).collect::<Vec<_>>(),
		vec!["Legacy", "Reactor"]
	);

	let Flavors: Vec<&str> = FlavorEnum::All()
		.iter()
		.map(|Each| Each.Label())
		.collect();

	assert_eq!(
		Flavors,
		vec![
			"Tauri",
			"Electron",
			"RestNode",
			"RestBrowser",
			"Headless",
			"Embedded",
			"Minimal",
			"GroveWASMWorker",
		]
	);

	assert_eq!(
		FlavorEnum::Parse("GroveWASMWorker"),
		Some(FlavorEnum::GroveWASMWorker)
	);

	assert_eq!(FlavorEnum::Parse("Grove"), None);
}
