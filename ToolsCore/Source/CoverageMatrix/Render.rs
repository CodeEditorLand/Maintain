//! # ToolsCore::CoverageMatrix::Render: render the coverage matrix document body from rows
//!
//! ## Contract
//!
//! - `Document(Root) -> Result<Rendered, String>` renders the complete document
//!   body from typed rows only: the table of contents, dual-track routing,
//!   legend, coverage summary, section 1 top-level namespaces, section 2
//!   domain-grouped primary matrix, section 3 extension-host protocol, section
//!   4 native acceleration, section 5 verification, section 6 gap register,
//!   section 7 feature/capability matrix, related documentation and every link
//!   definition.
//! - Inputs: `Store::Upstream::{VSCodeAPI, VSCodeDTSSurface, EffectClaim}`,
//!   `Store::Derived::{Surface, Protocol, MainThreadProtocol, Container,
//!   FeatureArea, FeatureCoverage, ReactorConformanceCertificate}`,
//!   `GapRegister::Derive` and the `Derived.Container` native/bridge surface
//!   rows. No hand-authored table, status, count, row or link list is trusted
//!   from the document.
//! - Status vocabulary: per-operation status maps from the effective
//!   `Derived.Surface` provider to the closed `Common::Surface::State::
//!   Implementation` enum label (`Native` -> `Native`, `Relay` -> `Stock`,
//!   `Discard` -> `Disabled`, any gap provider -> `Missing`); the legend, the
//!   summary tables and the gap register read the same closed labels.
//! - `Rendered` returns the body lines plus the operation and namespace group
//!   counts for the matrix report.
//! - `MUST` fail loudly when the store, a required fact, a required derived row
//!   kind or the gap register is absent; an absent projection is never an empty
//!   table.
//!
//! ## Limits
//!
//! - Renders the body from the `## Table of Contents` heading to the link
//!   definitions; the hand-authored preamble above the table of contents is
//!   preserved by `CoverageMatrix::Run`.
//! - Pure rendering; writes nothing.
//! - `Rendered` is the internal render output value and the local `Operation`
//!   struct is a render-time grouping accumulator; neither is a domain row or
//!   Container body.

/// Internal render output value for one matrix document: body lines plus the
/// operation and namespace-group display counts. Not a domain row or Container
/// body.
pub(super) struct Rendered {
	/// Body lines from the `## Table of Contents` heading through the link
	/// definitions, in document order.
	pub Lines: Vec<String>,

	/// The operation count of section 1.
	pub Operations: usize,

	/// The namespace group count of section 1.
	pub Groups: usize,
}

/// The body anchor: the first generated heading the preamble hands over to.
pub(super) const Toc_Heading: &str = "## Table of Contents";

pub(super) const Elements: &[&str] = &[
	"Air", "Cache", "Cocoon", "Common", "Echo", "Exchange", "Grove",
	"Maintain", "Mist", "Mountain", "Rest", "SideCar", "Sky", "Vine", "Water",
	"Wind", "Worker",
];

const Related: &[(&str, &str, &str)] = &[
	(
		"Architecture",
		"https://github.com/CodeEditorLand/Land/blob/main/Documentation/GitHub/Architecture.md",
		"Element ownership, knowledge flow and generated projections",
	),
	(
		"Manual",
		"https://github.com/CodeEditorLand/Land/blob/main/Documentation/GitHub/Manual.md",
		"Operator and contributor manual",
	),
	(
		"Land README",
		"https://github.com/CodeEditorLand/Land/blob/main/README.md",
		"Repository overview",
	),
];

const Tracks: &[(&str, &str)] = &[
	(
		"`A`",
		"`Stock-Node` - vanilla `extHost` in [`Cocoon`][Cocoon] and the stock renderer",
	),
	(
		"`B`",
		"`Rust-native` - [`Mountain`][Mountain] owns the backend enlarge path over the generated bridge",
	),
	("`S`", "`Sky-direct` - call via `__CEL_SERVICES__.*` workbench accessor"),
];

fn Clean(Text: &str) -> String {
	Text.replace('|', "/").replace(['\n', '\r'], " ").trim().to_string()
}

fn Implementation_Meaning(Label: &str) -> &'static str {
	match Label {
		"Native" => {
			"Native host-boundary provider bound by a generated adapter"
		},

		"Bridge" => "Generated bridge plumbing over a typed shared owner",

		"Stock" => {
			"Stock upstream behavior owned 1:1 by the pinned VS Code tree"
		},

		"FallbackOnly" => "Fallback path only; primary coverage is missing",

		"Disabled" => "Explicit typed disable with a reason",

		"Stub" => "Stub registration accepted with no effect",

		"Missing" => "Missing coverage evidence; listed in the gap register",

		_ => "Unknown state",
	}
}

fn Class_Meaning(Label: &str) -> &'static str {
	match Label {
		"Stock" => {
			"Stock upstream behavior; all operations of the feature resolve to stock"
		},

		"NativeGlue" => {
			"Shared native host-boundary owner (Rust host, external service or pin staging)"
		},

		"Disabled" => "Explicit typed disable with a reason",

		"Gap" => {
			"Missing coverage evidence; the cell names the owner that must close it"
		},

		_ => "Unknown class",
	}
}

fn Provider_Status(Provider: &str) -> &'static str {
	use Common::Surface::State::Implementation;

	match Provider {
		"Native" => Implementation::Enum::Native.As_Str(),

		"Relay" => Implementation::Enum::Stock.As_Str(),

		"Discard" => Implementation::Enum::Disabled.As_Str(),

		_ => Implementation::Enum::Missing.As_Str(),
	}
}

fn Effective_Providers(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> BBTreeMap<String, (String, String, String)> {
	let mut Map: BBTreeMap<String, (String, String, String)> = BBTreeMap::new();

	for Row in Rows {
		let Surface = Row.Column_Text("Surface");

		if Surface.is_empty() {
			continue;
		}

		let Kind = Row.Column_Text("RowKind");

		let Provider = Row.Column_Text("Provider");

		let Tile = Row.Column_Text("Tile");

		let Reason = match Row.Column_Text("Reason").is_empty() {
			true => Row.Column_Text("State"),

			false => Row.Column_Text("Reason"),
		};

		match Kind.as_str() {
			"Generated" | "Override" => {
				Map.insert(Surface, (Provider, Tile, Reason));
			},

			"Native" => {
				let Provider = match Provider.is_empty() {
					true => String::from("Native"),

					false => Provider,
				};

				Map.insert(Surface, (Provider, Tile, Reason));
			},

			_ => {},
		}
	}

	Map
}

/// Render the document body from the typed rows.
///
/// # Errors
///
/// Returns a message when the knowledge store, a required fact, a required
/// derived row kind or the gap register is absent or unreadable.
pub(super) fn Document(Root: &Path) -> Result<Rendered, String> {
	use Common::Surface::State::{Implementation, Verification};

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		return Err(format!(
			"Target/Knowledge.redb is absent at {}; run `Rest Inspect Fact` and `Maintain Build` first",
			Store_Path.display()
		));
	}

	let Api = Store::Upstream::VSCodeAPI::Read(&Store_Path)
		.map_err(|Why| format!("upstream VSCodeAPI rows: {Why}"))?;

	if Api.is_empty() {
		return Err(String::from(
			"upstream VSCodeAPI rows are absent from Target/Knowledge.redb; run `Rest Inspect Fact`",
		));
	}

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

	let Certificate_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate)
		.map_err(|Why| format!("derived ReactorConformanceCertificate rows: {Why}"))?;

	let Feature_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::FeatureArea)
		.map_err(|Why| format!("derived FeatureArea rows: {Why}"))?;

	let Coverage_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::FeatureCoverage)
		.map_err(|Why| format!("derived FeatureCoverage rows: {Why}"))?;

	if Feature_Rows.is_empty() || Coverage_Rows.is_empty() {
		return Err(String::from(
			"derived FeatureArea/FeatureCoverage rows are absent from Target/Knowledge.redb; run `Maintain FeatureCoverage`",
		));
	}

	let Effect_Claims = Store::Upstream::EffectClaim::Read(&Store_Path)
		.map_err(|Why| format!("upstream EffectClaim rows: {Why}"))?;

	let Gap_Rows = super::GapRegister::Derive(Root)
		.map_err(|Why| format!("gap register: {Why}"))?
		.ok_or_else(|| {
			String::from("gap register: Target/Knowledge.redb is absent")
		})?;

	let Effective = Effective_Providers(&Surface_Rows);

	// --- section 1 operations grouped by namespace ----------------------
	/// Internal render-time grouping accumulator for one API operation; not a
	/// domain row or Container body.
	struct Operation {
		Key: String,

		Surface: String,

		Provider: String,

		Status: &'static str,

		Evidence: String,
	}

	let mut Namespaces: BBTreeMap<String, Vec<Operation>> = BBTreeMap::new();

	for Row in &Api {
		let Key = Row.Key.clone();

		let Namespace =
			Key.split('.').next().map(str::to_string).unwrap_or_default();

		let Surface = format!("VSCodeAPI/{}", Key.replacen('.', "/", 1));

		let (Provider, Tile, Reason) = match Effective.get(&Surface) {
			Some((Provider, Tile, Reason)) => {
				(Provider.clone(), Tile.clone(), Reason.clone())
			},

			None => (String::from("Absent"), String::new(), String::new()),
		};

		let Status = Provider_Status(&Provider);

		let Evidence = format!(
			"Derived.Surface provider={Provider} tile={} reason={}",
			if Tile.is_empty() { "-" } else { Tile.as_str() },
			if Reason.is_empty() { "-" } else { Reason.as_str() }
		);

		Namespaces.entry(Namespace).or_default().push(Operation {
			Key,

			Surface,

			Provider,

			Status,

			Evidence,
		});
	}

	let Operations = Api.len();

	let Groups = Namespaces.len();

	let mut Out: Vec<String> = Vec::new();

	// --- table of contents ----------------------------------------------
	Out.push(String::from(Toc_Heading));

	Out.push(String::new());

	for (Index, (Label, Anchor)) in [
		("Dual-track routing", "#dual-track-routing"),
		("Legend", "#legend"),
		("Coverage summary", "#coverage-summary"),
		("Top-level namespaces", "#1-top-level-namespaces"),
		("Domain-grouped primary matrix", "#2-domain-grouped-primary-matrix"),
		("Extension-host protocol", "#3-extension-host-protocol"),
		("Native acceleration", "#4-native-acceleration"),
		("Verification", "#5-verification"),
		("Gap register", "#6-gap-register"),
		("Feature/capability matrix", "#7-featurecapability-matrix"),
		("Related Documentation", "#related-documentation"),
	]
	.iter()
	.enumerate()
	{
		Out.push(format!("{}. [{Label}]({Anchor})", Index + 1));
	}

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- dual-track routing ---------------------------------------------
	Out.push(String::new());

	Out.push(String::from("## Dual-track routing"));

	Out.push(String::new());

	Out.push(String::from("Routing follows the generated bridge: the stock"));

	Out.push(String::from(
		"extension host and workbench own upstream behavior, the",
	));

	Out.push(String::from(
		"Rust host boundary owns irreducible native actions and",
	));

	Out.push(String::from(
		"every variant selects from the same generated contract.",
	));

	Out.push(String::new());

	Out.push(String::from("```mermaid"));

	Out.push(String::from("sequenceDiagram"));

	Out.push(String::from("    participant Ext as Extension"));

	Out.push(String::from("    participant EH as Cocoon (vanilla ext host)"));

	Out.push(String::from("    participant Ct as MainContext / Relay"));

	Out.push(String::from("    participant Mt as Mountain"));

	Out.push(String::from("    participant Sk as Sky"));

	Out.push(String::from("    participant Wb as Workbench services"));

	Out.push(String::from("    Ext->>EH: vscode API call"));

	Out.push(String::from("    alt Track A - Stock-Node"));

	Out.push(String::from("        EH->>Ct: MainContext proxy call"));

	Out.push(String::from(
		"        Ct->>Mt: generated bridge envelope (Relay)",
	));

	Out.push(String::from("        Mt->>Sk: sky:// channel or Tauri event"));

	Out.push(String::from("        Sk->>Wb: mainThread handler"));

	Out.push(String::from("        Wb-->>Sk: result"));

	Out.push(String::from("        Sk-->>Mt: reverse call or response"));

	Out.push(String::from("        Mt-->>Ct: response"));

	Out.push(String::from("        Ct-->>EH: RPC result"));

	Out.push(String::from("    else Track B - Rust-native"));

	Out.push(String::from("        EH->>Mt: generic bridge envelope"));

	Out.push(String::from(
		"        Mt->>Mt: native filesystem / process / terminal / search / git",
	));

	Out.push(String::from("        Mt-->>EH: bridge response"));

	Out.push(String::from("    else Track S - Sky-direct"));

	Out.push(String::from("        Sk->>Wb: __CEL_SERVICES__ accessor"));

	Out.push(String::from("        Wb-->>Sk: result"));

	Out.push(String::from("    end"));

	Out.push(String::from("    EH-->>Ext: resolved result"));

	Out.push(String::from("```"));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- legend ---------------------------------------------------------
	Out.push(String::new());

	Out.push(String::from("## Legend"));

	Out.push(String::new());

	Out.push(String::from("| Track | Meaning |"));

	Out.push(String::from("| --- | --- |"));

	for (Track, Meaning) in Tracks {
		Out.push(format!("| {Track} | {Meaning} |"));
	}

	Out.push(String::new());

	Out.push(String::from("Combined values (`A+B`, `A+S`) mean both tracks participate in the operation."));

	Out.push(String::new());

	Out.push(String::from(
		"Status vocabulary: closed `Common::Surface::State::Implementation` values.",
	));

	Out.push(String::new());

	Out.push(String::from("| Status | Meaning |"));

	Out.push(String::from("| --- | --- |"));

	for Status in Implementation::Enum::ALL {
		let Label = Status.As_Str();

		Out.push(format!("| `{Label}` | {} |", Implementation_Meaning(Label)));
	}

	Out.push(String::new());

	Out.push(String::from("Feature coverage classes: closed `FeatureCoverage::Model::CoverageClass` values."));

	Out.push(String::new());

	Out.push(String::from("| Class | Meaning |"));

	Out.push(String::from("| --- | --- |"));

	for Class in ::FeatureCoverage::Model::CoverageClass::All() {
		let Label = Class.Key();

		Out.push(format!("| `{Label}` | {} |", Class_Meaning(Label)));
	}

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- coverage summary -----------------------------------------------
	Out.push(String::new());

	Out.push(String::from("## Coverage summary"));

	Out.push(String::new());

	Out.push(format!(
		"Counts derived from the per-operation tables in section 1 ({Operations} operations):"
	));

	Out.push(String::new());

	let mut Status_Counts: BBTreeMap<&'static str, usize> = BBTreeMap::new();

	for Rows in Namespaces.values() {
		for Operation in Rows {
			*Status_Counts.entry(Operation.Status).or_insert(0) += 1;
		}
	}

	let mut Status_Rows: Vec<Vec<String>> = Vec::new();

	for Status in Implementation::Enum::ALL {
		let Label = Status.As_Str();

		Status_Rows.push(vec![
			format!("`{Label}`"),
			Status_Counts.get(Label).copied().unwrap_or(0).to_string(),
		]);
	}

	Out.extend(super::Render(
		&[String::from("Status"), String::from("Operations")],
		&Status_Rows,
	));

	Out.push(String::new());

	let Namespace_Headers: Vec<String> = vec![
		String::from("Namespace group"),
		String::from("Operations"),
		String::from("Stock"),
		String::from("Native"),
		String::from("Disabled"),
		String::from("Missing"),
		String::from("Other"),
	];

	let mut Namespace_Rows: Vec<Vec<String>> = Vec::new();

	for (Namespace, Rows) in &Namespaces {
		let Count = |Label: &str| {
			Rows.iter().filter(|Each| Each.Status == Label).count()
		};

		let Stock = Count(Implementation::Enum::Stock.As_Str());

		let Native = Count(Implementation::Enum::Native.As_Str());

		let Disabled = Count(Implementation::Enum::Disabled.As_Str());

		let Missing = Count(Implementation::Enum::Missing.As_Str());

		let Other =
			Rows.len().saturating_sub(Stock + Native + Disabled + Missing);

		Namespace_Rows.push(vec![
			format!("`vscode.{Namespace}`"),
			Rows.len().to_string(),
			Stock.to_string(),
			Native.to_string(),
			Disabled.to_string(),
			Missing.to_string(),
			Other.to_string(),
		]);
	}

	Out.extend(super::Render(&Namespace_Headers, &Namespace_Rows));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 1: top-level namespaces --------------------------------
	Out.push(String::new());

	Out.push(String::from("## 1. Top-level namespaces"));

	for (Namespace, Rows) in &Namespaces {
		Out.push(String::new());

		Out.push(format!("### `vscode.{Namespace}`"));

		Out.push(String::new());

		let Headers: Vec<String> = vec![
			String::from("Operation"),
			String::from("Surface"),
			String::from("Provider"),
			String::from("Status"),
			String::from("Evidence"),
		];

		let Table_Rows: Vec<Vec<String>> = Rows
			.iter()
			.map(|Each| {
				vec![
					Clean(&format!("`vscode.{}`", Each.Key)),
					Clean(&format!("`{}`", Each.Surface)),
					Clean(&Each.Provider),
					Clean(Each.Status),
					Clean(&Each.Evidence),
				]
			})
			.collect();

		Out.extend(super::Render(&Headers, &Table_Rows));
	}

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 2: domain-grouped primary matrix -----------------------
	Out.push(String::new());

	Out.push(String::from("## 2. Domain-grouped primary matrix"));

	Out.push(String::new());

	Out.push(String::from(
		"Canonical `Derived.Container` surface rows grouped by surface",
	));

	Out.push(String::from(
		"domain (`Kind`); the primary track is derived from the row's",
	));

	Out.push(String::from("closed implementation state and owner plane."));

	Out.push(String::new());

	let mut Domains: BBTreeMap<String, [usize; 6]> = BBTreeMap::new();

	for Row in &Container_Rows {
		let Kind = Row.Column_Text("Kind");

		if Kind.is_empty() || Row.Column_Text("Owner").is_empty() {
			continue;
		}

		let Implementation = Row.Column_Text("Implementation");

		let Owner = Row.Column_Text("Owner");

		let Entry = Domains.entry(Kind).or_insert([0usize; 6]);

		Entry[0] += 1;

		match Implementation.as_str() {
			"Disabled" => Entry[4] += 1,

			"Missing" | "Stub" | "FallbackOnly" => Entry[5] += 1,

			"Stock" => Entry[1] += 1,

			"Native" | "Bridge" => {
				if Owner == "Sky" {
					Entry[3] += 1;
				} else {
					Entry[2] += 1;
				}
			},

			_ => Entry[5] += 1,
		}
	}

	let Domain_Headers: Vec<String> = vec![
		String::from("Domain"),
		String::from("Surfaces"),
		String::from("Primary A"),
		String::from("Primary B"),
		String::from("Primary S"),
		String::from("Disabled"),
		String::from("Missing"),
	];

	let Domain_Rows: Vec<Vec<String>> = Domains
		.iter()
		.map(|(Kind, Counts)| {
			vec![
				Clean(Kind),
				Counts[0].to_string(),
				Counts[1].to_string(),
				Counts[2].to_string(),
				Counts[3].to_string(),
				Counts[4].to_string(),
				Counts[5].to_string(),
			]
		})
		.collect();

	Out.extend(super::Render(&Domain_Headers, &Domain_Rows));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 3: extension-host protocol -----------------------------
	Out.push(String::new());

	Out.push(String::from("## 3. Extension-host protocol"));

	Out.push(String::new());

	Out.push(String::from("Counts derived from `Derived.MainThreadProtocol` and `Derived.Protocol` rows."));

	Out.push(String::new());

	let mut Owners: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Await_Count = 0usize;

	let mut Method_Count = 0usize;

	for Row in &MainThread_Rows {
		if Row.Column_Text("Method").is_empty() {
			continue;
		}

		Method_Count += 1;

		let Owner = Row.Column_Text("Owner");

		*Owners
			.entry(match Owner.is_empty() {
				true => String::from("Unknown"),

				false => Owner,
			})
			.or_insert(0) += 1;

		if Row.Column_Flag("RequiresReplyRouting").unwrap_or(false) {
			Await_Count += 1;
		}
	}

	let mut Protocol_Kinds: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Protocol_Rows {
		let Kind = Row.Column_Text("RowKind");

		if Kind.is_empty() {
			continue;
		}

		*Protocol_Kinds.entry(Kind).or_insert(0) += 1;
	}

	let Protocol_Headers: Vec<String> =
		vec![String::from("Metric"), String::from("Count")];

	let mut Protocol_Table_Rows: Vec<Vec<String>> = vec![
		vec![String::from("MainThread methods"), Method_Count.to_string()],
		vec![String::from("Reply-routing methods"), Await_Count.to_string()],
	];

	for (Owner, Count) in &Owners {
		Protocol_Table_Rows.push(vec![
			Clean(&format!("MainThread owner `{Owner}`")),
			Count.to_string(),
		]);
	}

	for (Kind, Count) in &Protocol_Kinds {
		Protocol_Table_Rows.push(vec![
			Clean(&format!("Protocol `{Kind}` rows")),
			Count.to_string(),
		]);
	}

	Out.extend(super::Render(&Protocol_Headers, &Protocol_Table_Rows));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 4: native acceleration ---------------------------------
	Out.push(String::new());

	Out.push(String::from("## 4. Native acceleration"));

	Out.push(String::new());

	Out.push(String::from(
		"Native host-boundary surface rows from `Derived.Container`",
	));

	Out.push(String::from(
		"(`Implementation` `Native` or `Bridge`, owner plane named per row).",
	));

	Out.push(String::new());

	let Native_Headers: Vec<String> = vec![
		String::from("Surface"),
		String::from("Owner"),
		String::from("Implementation"),
		String::from("Capability"),
		String::from("Family"),
		String::from("Verification"),
	];

	let Native_Rows: Vec<Vec<String>> = Container_Rows
		.iter()
		.filter(|Row| {
			!Row.Column_Text("Owner").is_empty()
				&& matches!(
					Row.Column_Text("Implementation").as_str(),
					"Native" | "Bridge"
				)
		})
		.map(|Row| {
			vec![
				Clean(&Row.Column_Text("ID")),
				Clean(&Row.Column_Text("Owner")),
				Clean(&Row.Column_Text("Implementation")),
				Clean(&Row.Column_Text("Capability")),
				Clean(&Row.Column_Text("Family")),
				Clean(&Row.Column_Text("Verification")),
			]
		})
		.collect();

	Out.extend(super::Render(&Native_Headers, &Native_Rows));

	Out.push(String::new());

	let Effect_Domains: BBTreeSet<String> = Effects(&Effect_Claims);

	let MainThread_Claims =
		Effect_Claims.iter().filter(|Each| Each.Domain == "MainThread").count();

	Out.push(format!(
		"Effect claims: {} claim(s) across {} domain(s); `MainThread` owns {MainThread_Claims} claim(s).",

		Effect_Claims.len(),

		Effect_Domains.len()
	));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 5: verification ----------------------------------------
	Out.push(String::new());

	Out.push(String::from("## 5. Verification"));

	Out.push(String::new());

	Out.push(String::from(
		"Closed `Common::Surface::State::Verification` counts over the",
	));

	Out.push(String::from("canonical `Derived.Container` surface rows."));

	Out.push(String::new());

	let mut Verified: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Container_Rows {
		if Row.Column_Text("Owner").is_empty() {
			continue;
		}

		let State = Row.Column_Text("Verification");

		let State = match State.is_empty() {
			true => Verification::Enum::None.As_Str().to_string(),

			false => State,
		};

		*Verified.entry(State).or_insert(0) += 1;
	}

	let Verify_Headers: Vec<String> =
		vec![String::from("Verification"), String::from("Surfaces")];

	let Verify_Rows: Vec<Vec<String>> = Verification::Enum::ALL
		.iter()
		.map(|State| {
			let Label = State.As_Str();

			vec![
				format!("`{Label}`"),
				Verified.get(Label).copied().unwrap_or(0).to_string(),
			]
		})
		.collect();

	Out.extend(super::Render(&Verify_Headers, &Verify_Rows));

	Out.push(String::new());

	let Certificate_Count = Certificate_Rows
		.iter()
		.filter(|Row| Row.Key.starts_with("Certificate/"))
		.count();

	Out.push(format!(
		"Reactor conformance certificates: {Certificate_Count} recorded certificate row(s)."
	));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 6: gap register ----------------------------------------
	Out.push(String::new());

	Out.push(String::from("## 6. Gap register"));

	Out.push(String::new());

	Out.push(String::from(
		"Derived from `Upstream.VSCodeAPI` + `Derived.Surface`,",
	));

	Out.push(String::from(
		"`Derived.Protocol`, `Derived.ReactorConformanceCertificate` and",
	));

	Out.push(String::from(
		"`Derived.FeatureCoverage` rows; `Disabled` rows are explicit typed",
	));

	Out.push(String::from(
		"decisions and `Missing` rows are coverage gaps with an owner.",
	));

	Out.push(String::new());

	let Gap_Headers: Vec<String> = vec![
		String::from("Status"),
		String::from("Item"),
		String::from("Detail"),
	];

	let Gap_Table_Rows: Vec<Vec<String>> =
		super::GapRegister::Render(&Gap_Rows)
			.into_iter()
			.map(|Row| Row.into_iter().map(|Cell| Clean(&Cell)).collect())
			.collect();

	Out.extend(super::Render(&Gap_Headers, &Gap_Table_Rows));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- section 7: feature/capability matrix ---------------------------
	Out.push(String::new());

	Out.push(String::from("## 7. Feature/capability matrix"));

	Out.push(String::new());

	let mut Feature_Count = 0usize;

	let mut Class_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Cell_Groups: BBTreeSet<String> = BBTreeSet::new();

	let mut Cell_Profiles: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Coverage_Rows {
		Feature_Count += 1;

		let Class = Row.Column_Text("Class");

		*Class_Counts.entry(Class).or_insert(0) += 1;

		let Group = Row.Column_Text("Group");

		if !Group.is_empty() {
			Cell_Groups.insert(Group);
		}

		Cell_Profiles.insert(Row.Column_Text("Variant"));
	}

	let Feature_Ids: BBTreeSet<String> =
		Feature_Rows.iter().map(|Row| Row.Column_Text("FeatureID")).collect();

	Out.push(format!(
		"{} feature area(s) across {} cell(s), {} profile(s) and {} variant group(s).",

		Feature_Ids.len(),

		Feature_Count,

		Cell_Profiles.len(),

		Cell_Groups.len()
	));

	Out.push(String::new());

	let Class_Headers: Vec<String> =
		vec![String::from("Class"), String::from("Cells")];

	let Class_Rows: Vec<Vec<String>> =
		::FeatureCoverage::Model::CoverageClass::All()
			.iter()
			.map(|Class| {
				let Label = Class.Key();

				vec![
					format!("`{Label}`"),
					Class_Counts.get(Label).copied().unwrap_or(0).to_string(),
				]
			})
			.collect();

	Out.extend(super::Render(&Class_Headers, &Class_Rows));

	Out.push(String::new());

	Out.push(String::from("### Feature taxonomy"));

	Out.push(String::new());

	let Feature_Headers: Vec<String> = vec![
		String::from("Feature"),
		String::from("Kind"),
		String::from("Capability"),
		String::from("Owner class"),
		String::from("Disabled reason"),
		String::from("Evidence"),
	];

	let Feature_Table_Rows: Vec<Vec<String>> = Feature_Rows
		.iter()
		.map(|Row| {
			vec![
				Clean(&format!("`{}`", Row.Column_Text("FeatureID"))),
				Clean(&Row.Column_Text("Kind")),
				Clean(&Row.Column_Text("Capability")),
				Clean(&Row.Column_Text("OwnerClass")),
				Clean(&Row.Column_Text("DisabledReason")),
				Clean(&Row.Column_Text("Evidence")),
			]
		})
		.collect();

	Out.extend(super::Render(&Feature_Headers, &Feature_Table_Rows));

	Out.push(String::new());

	Out.push(String::from("### Feature x variant group"));

	Out.push(String::new());

	let mut Matrix: BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for Row in &Coverage_Rows {
		Matrix
			.entry((Row.Column_Text("FeatureID"), Row.Column_Text("Group")))
			.or_default()
			.insert(Row.Column_Text("Class"));
	}

	let Explicit_Groups: Vec<String> = Cell_Groups.iter().cloned().collect();

	let mut Group_Headers: Vec<String> = vec![String::from("Feature")];

	for Group in &Explicit_Groups {
		Group_Headers.push(Clean(Group));
	}

	let mut Group_Rows: Vec<Vec<String>> = Vec::new();

	for Row in &Feature_Rows {
		let FeatureID = Row.Column_Text("FeatureID");

		let mut Cells_Out: Vec<String> = vec![Clean(&format!("`{FeatureID}`"))];

		for Group in &Explicit_Groups {
			let Classes = Matrix
				.get(&(FeatureID.clone(), Group.clone()))
				.cloned()
				.unwrap_or_default();

			if Classes.is_empty() {
				Cells_Out.push(String::from("-"));

				continue;
			}

			if Classes.len() == 1 {
				Cells_Out
					.push(Classes.iter().next().cloned().unwrap_or_default());

				continue;
			}

			let Ordered: Vec<String> =
				::FeatureCoverage::Model::CoverageClass::All()
					.iter()
					.map(|Each| Each.Key().to_string())
					.filter(|Each| Classes.contains(Each))
					.collect();

			Cells_Out.push(Ordered.join("/"));
		}

		Group_Rows.push(Cells_Out);
	}

	Out.extend(super::Render(&Group_Headers, &Group_Rows));

	Out.push(String::new());

	Out.push(String::from("---"));

	// --- related documentation ------------------------------------------
	Out.push(String::new());

	Out.push(String::from("## Related Documentation"));

	Out.push(String::new());

	for (Label, Target, Description) in Related {
		Out.push(format!("- [{Label}]({Target}): {Description}"));
	}

	Out.push(String::new());

	// --- link definitions -----------------------------------------------
	for Element in Elements {
		Out.push(format!(
			"[{Element}]: https://github.com/CodeEditorLand/{Element}"
		));
	}

	for (Label, Target, _) in Related {
		let Key = Label.replace(' ', "-");

		Out.push(format!("[{Key}]: {Target}"));
	}

	Ok(Rendered { Lines: Out, Operations, Groups })
}

fn Effects(Rows: &[Store::Upstream::EffectClaim::Type]) -> BBTreeSet<String> {
	Rows.iter().map(|Each| Each.Domain.clone()).collect()
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
