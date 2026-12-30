//! # StateAuthority: the one Rust-owned state-authority matrix derivation
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` reads the same source facts the
//!   retired `.mjs` pair read: the typed Services manifest owned by
//!   `Maintain::CodegenGenerator::Generator::Services::Record::Manifest::Fn` (bag keys
//!   and their Rest service facts, read in-process with no JSON copy), the
//!   typed `Store::Derived::Kind::Enum::MainThreadProtocol` rows in
//!   `Target/Knowledge.redb`, Sky bridge gates/channels in
//!   `Element/Sky/Source/Function/Sky/Bridge/`, `InstallSkyBridge.ts`
//!   `DOMMirrorChannels`, Wind's `SkyEvent.ts` and the authored
//!   `Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json`
//!   channel rows.
//! - `Output` is the typed `Land.StateAuthority/1` matrix: seven domain rows,
//!   summary counts, per-source SHA-256 digests, generator provenance and a
//!   canonical digest. `TypeScript(Output)` emits the typed projection
//!   `Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts`
//!   (`export const StateAuthorityMatrix = {...} as const`), consumed through
//!   `@codeeditorland/common/Generated/StateAuthority/StateAuthority.js`; no
//!   internal JSON artifact is emitted.
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.StateAuthority`, `state-authority/1`); `Check(Root)` is the
//!   read-only drift gate that derives fresh bytes and rejects a stale or
//!   missing StateAuthority.ts projection.
//! - `Rows(Output)` maps each domain to one typed `Derived::StateAuthority`
//!   redb row (Authority, UpstreamServices, Projections, Channels, DomMirrors,
//!   RemovedSymbols, Mirrors, InstallSites, per-status counts and
//!   SourceDigests). `Publish(Root)` derives and publishes them through
//!   `Store::Derived::Publish::Fn` to `Target/Knowledge.redb`;
//!   `Publish_To(StorePath, Output)` takes an explicit store path.
//! - `Publish` is the `Maintain.StateAuthority` stage: the key is the
//!   derivation input key, the generator version and the section configuration;
//!   a current `Target/Knowledge.redb#DerivedStateAuthority` section hits with
//!   `Ok(0)`. On a write-path miss the recorded section object is verified and
//!   restored through `Provenance::Digest::Restore_StageSection` (decode,
//!   replace the typed kind, re-read and re-verify the section digest) before
//!   the body runs; a miss derives and publishes, then records the section
//!   bytes through `Record_With`. Missing or corrupt objects, stale keys and a
//!   disabled cache always miss and re-derive.
//! - Generator: `cargo run -q -p Maintain -- StateAuthority`; gate: `cargo run
//!   -q -p Maintain -- StateAuthority --Check`.
//!
//! ## Limits
//!
//! - Static source inspection only; it never runs the workbench, Mountain or
//!   Cocoon. Report-only rows name duplicated caches/registries whose authority
//!   split is not yet settled by a single source fact.
//! - `Machine::Emit::<Domain>` is the only write path; `Fn` and `Check` never
//!   write artifacts.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Schema tag of the generated state-authority matrix.
pub const Schema:&str = "Land.StateAuthority/1";

/// Domain id registered with `Hosted::Derivation::Domain`.
pub const Domain_ID:&str = "Maintain.StateAuthority";

/// Bump when a semantic change alters the emitted matrix or digest.
pub const Version:&str = "state-authority/1";

/// Provenance producer named by the generated artifact.
pub const Generator:&str = "Maintain StateAuthority";

/// Exact regeneration command recorded in the artifact.
pub const Regen:&str = "cargo run -q -p Maintain -- StateAuthority";

/// Generated typed TypeScript projection consumed through
/// `@codeeditorland/common`.
pub const TS_Artifact:&str =
	"Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts";

/// Tree-relative source path of the typed Services manifest owner; the matrix
/// reads its rows in-process and hashes this source for `SourceDigests`.
const ServicesPath:&str =
	::CodegenGenerator::Generator::Services::Constants::ManifestPath::Const;

/// Store-relative label of the typed MainThreadProtocol derived rows read from
/// `Target/Knowledge.redb`.
const MainThreadProtocolRows:&str =
	"Target/Knowledge.redb#DerivedMainThreadProtocol";

const BridgeDirectory:&str = "Element/Sky/Source/Function/Sky/Bridge";

const SkyBridgePath:&str =
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts";

const SkyEventPath:&str = "Element/Wind/Source/IPC/SkyEvent.ts";

/// Authored SkyBridgeAdapters policy that owns the adapter family channel rows
/// (`<Family>Adapter.<Key>Channel` resolves through these rows).
const SkyBridgePolicyPath:&str =
	"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json";

/// Repository-relative inputs the matrix reads, fingerprints and hashes into
/// `SourceDigests`.
pub const Inputs:&[&str] = &[
	ServicesPath,
	SkyBridgePath,
	SkyEventPath,
	SkyBridgePolicyPath,
	"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallDiagnostics.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallTasksAndDecorations.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallInlineCompletions.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts",
];

/// Input of the state-authority derivation: the Land root.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root:std::path::PathBuf,
}

impl Input {
	pub fn New(Root:impl Into<std::path::PathBuf>) -> Self {
		Input { Root:Root.into() }
	}
}

/// Upstream VS Code service fact carried by the typed Services manifest.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct ServiceUpstream {
	pub Table:String,

	pub ID:String,

	pub Symbol:String,

	pub Module:String,

	pub Line:u64,

	pub SourceSHA256:String,
}

/// One `__CEL_SERVICES__` bag key and its upstream service fact.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct ServiceFact {
	pub BagKey:String,

	pub Present:bool,

	pub Upstream:Option<ServiceUpstream>,
}

/// One derived Sky gate constant (`const <Symbol> = <Expression>;`).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct GateFact {
	pub Symbol:String,

	pub Expression:Option<String>,

	pub Present:bool,

	pub NativeRPC:bool,
}

/// One Sky projection row of a state domain.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Projection {
	pub Component:String,

	pub Path:String,

	pub Role:String,

	pub Gate:GateFact,

	pub TaskOwnerPredicate:Option<String>,
}

/// Generated Cocoon MainThread ownership fact for one shape.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct CocoonOwnership {
	pub Source:String,

	pub Set:String,

	pub Methods:usize,

	pub MethodNames:Vec<String>,

	pub Present:bool,
}

/// One mirror verdict (deleted, gated, pending or report-only).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Mirror {
	pub Path:String,

	pub Symbol:String,

	pub Status:String,
}

/// One `sky://` channel and its `cel:*` DOM diagnostic mirror.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct DomMirror {
	pub Channel:String,

	pub DomEvent:Option<String>,
}

/// Authored SkyBridgeAdapters policy document shape the matrix reads.
#[derive(serde::Deserialize)]
struct AdapterPolicyFile {
	Families:BBTreeMap<String, AdapterFamilyPolicy>,
}

/// One authored SkyBridgeAdapters policy family.
#[derive(serde::Deserialize)]
struct AdapterFamilyPolicy {
	#[serde(default)]
	Channels:Vec<AdapterChannelPolicy>,
}

/// One authored SkyBridgeAdapters channel row.
#[derive(serde::Deserialize)]
struct AdapterChannelPolicy {
	Key:String,

	#[serde(default)]
	Channel:Option<String>,

	#[serde(default)]
	SkyEvent:Option<String>,
}

/// Typed view of the authored SkyBridgeAdapters policy channel rows.
#[derive(Clone, Debug, Default)]
struct AdapterPolicy {
	Families:BBTreeSet<String>,

	Channels:BBTreeMap<(String, String), String>,
}

/// One removed symbol checked absent from the status-bar installer.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct RemovedSymbol {
	pub Symbol:String,

	pub Absent:bool,
}

/// One wildcard language-provider install site and its gate state.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct InstallSite {
	pub Path:String,

	pub Symbol:String,

	pub NativeGatePresent:bool,
}

/// One domain row of the state-authority matrix.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct DomainRow {
	pub Domain:String,

	pub Authority:String,

	pub Services:Vec<ServiceFact>,

	pub CocoonOwnership:Option<CocoonOwnership>,

	pub Projections:Vec<Projection>,

	pub Channels:Vec<String>,

	pub DomMirrors:Vec<DomMirror>,

	pub RemovedSymbols:Vec<RemovedSymbol>,

	pub Mirrors:Vec<Mirror>,

	pub InstallSites:Vec<InstallSite>,
}

/// Source paths the matrix is derived from.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct DerivedFrom {
	pub UpstreamServices:String,

	pub CocoonOwnershipPolicy:String,

	pub SkyBridgeDirectory:String,
}

/// Row counts of the matrix.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Summary {
	pub Domains:usize,

	pub Deleted:usize,

	pub Gated:usize,

	pub Pending:usize,

	pub ReportOnly:usize,

	pub UpstreamLanguageMethods:usize,

	pub UpstreamDiagnosticsMethods:usize,

	pub UpstreamDecorationMethods:usize,
}

/// Typed output of the state-authority derivation.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Output {
	pub Schema:String,

	pub Domain:String,

	pub Version:String,

	pub GeneratedBy:String,

	pub Regen:String,

	pub DerivedFrom:DerivedFrom,

	pub Summary:Summary,

	pub SourceDigests:BBTreeMap<String, String>,

	pub Domains:Vec<DomainRow>,

	pub Digest:String,
}

/// Read one repository-relative source, retrying transient Windows locks.
fn Read(Root:&std::path::Path, Relative:&str) -> Result<String, String> {
	let At = Root.join(Relative);

	for Attempt in 0..5 {
		match std::fs::read_to_string(&At) {
			Ok(Text) => return Ok(Text),

			Err(Cause) => {
				if matches!(Cause.raw_os_error(), Some(32) | Some(33))
					&& Attempt < 4
				{
					std::thread::sleep(std::time::Duration::from_millis(100));

					continue;
				}

				return Err(format!(
					"state-authority: {}: {Cause}",
					At.display()
				));
			},
		}
	}

	Err(format!("state-authority: source stayed locked {}", At.display()))
}

/// Lowercase SHA-256 hex digest of text.
fn Sha256(Text:&str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }

/// Derive `const <Symbol> = <Expression>;` from one source, or None.
fn DeriveConstant(Source:&str, Symbol:&str) -> Option<String> {
	let Marker = format!("const {Symbol}");

	let Start = Source.find(&Marker)?;

	let After = &Source[Start + Marker.len()..];

	let Eq = After.find('=')?;

	let Rest = &After[Eq + 1..];

	let End = Rest.find(';')?;

	Some(Rest[..End].trim().to_string())
}

/// Read one identifier (`[A-Za-z0-9_]`) starting at `At`.
fn IdentifierAt(Text:&str, At:usize) -> String {
	let Bytes = Text.as_bytes();

	let mut End = At;

	while End < Bytes.len() {
		let Byte = Bytes[End];

		if Byte.is_ascii_alphanumeric() || Byte == b'_' {
			End += 1;
		} else {
			break;
		}
	}

	Text[At..End].to_string()
}

/// Parse the authored SkyBridgeAdapters policy into its family names and
/// channel rows (`(family, key) -> SkyEvent.<Name>` or channel string).
fn ParseAdapterPolicy(Source:&str) -> Result<AdapterPolicy, String> {
	let File:AdapterPolicyFile =
		serde_json::from_str(Source).map_err(|Cause| {
			format!(
				"state-authority: SkyBridgeAdapters policy invalid: {Cause}"
			)
		})?;

	let mut Out = AdapterPolicy::default();

	for (Family, Spec) in File.Families {
		Out.Families.insert(Family.clone());

		for Row in Spec.Channels {
			let Token = match Row.SkyEvent.as_deref() {
				Some(Event) if !Event.is_empty() => format!("SkyEvent.{Event}"),

				_ => {
					match Row.Channel.as_deref() {
						Some(Channel) if !Channel.is_empty() => {
							Channel.to_string()
						},

						_ => continue,
					}
				},
			};

			Out.Channels.insert((Family.clone(), Row.Key), Token);
		}
	}

	Ok(Out)
}

/// Resolve a generated `<Family>Adapter.<Key>Channel` property reference to
/// the policy channel row's token.
fn ResolveAdapterChannel(
	Reference:&str,
	AdapterChannels:&BBTreeMap<(String, String), String>,
) -> Option<String> {
	let (Adapter, Property) = Reference.split_once('.')?;

	let Family = Adapter.strip_prefix("Sky")?.strip_suffix("Adapter")?;

	let Key = Property.strip_suffix("Channel")?;

	if Family.is_empty() || Key.is_empty() {
		return None;
	}

	AdapterChannels.get(&(Family.to_string(), Key.to_string())).cloned()
}

/// Scan every `Register(...)` / `GatedRegister(...)` call as
/// `(raw token, normalized channel, handler)`.
///
/// Literal channels and `SkyEvent.<Name>` tokens stay as written. A generated
/// adapter channel property (`Sky<Family>Adapter.<Key>Channel`) resolves
/// through the authored SkyBridgeAdapters policy channel rows to its
/// `SkyEvent.<Name>` token (or channel string when the row has no SkyEvent);
/// an adapter channel property absent from the policy is refused.
fn ScanRegistrations(
	Source:&str,
	AdapterChannels:&BBTreeMap<(String, String), String>,
) -> Result<Vec<(String, String, String)>, String> {
	let mut Out = Vec::new();

	let mut Index = 0usize;

	while let Some(Relative) = Source[Index..].find("Register(") {
		let mut Pos = Index + Relative + "Register(".len();

		while Pos < Source.len() && Source.as_bytes()[Pos].is_ascii_whitespace()
		{
			Pos += 1;
		}

		let Rest = &Source[Pos..];

		let (Token, Length) = if Rest.starts_with('"') {
			let Some(End) = Rest[1..].find('"') else {
				break;
			};

			(Rest[1..1 + End].to_string(), End + 2)
		} else if Rest.starts_with("SkyEvent.") {
			let Name = IdentifierAt(Rest, "SkyEvent.".len());

			(format!("SkyEvent.{Name}"), "SkyEvent.".len() + Name.len())
		} else {
			let Receiver = IdentifierAt(Source, Pos);

			let After = Pos + Receiver.len();

			let Property = if Receiver.starts_with("Sky")
				&& Receiver.ends_with("Adapter")
				&& Source.as_bytes().get(After) == Some(&b'.')
			{
				IdentifierAt(Source, After + 1)
			} else {
				String::new()
			};

			if Property.ends_with("Channel") {
				let Reference = format!("{Receiver}.{Property}");

				match ResolveAdapterChannel(&Reference, AdapterChannels) {
					Some(Resolved) => {
						(Resolved, Receiver.len() + 1 + Property.len())
					},

					None => {
						return Err(format!(
							"state-authority: unresolved generated adapter channel reference {Reference}"
						));
					},
				}
			} else {
				Index = (Pos + 1).min(Source.len());

				continue;
			}
		};

		let mut Tail = Pos + Length;

		while Tail < Source.len()
			&& Source.as_bytes()[Tail].is_ascii_whitespace()
		{
			Tail += 1;
		}

		let Handler = if Tail < Source.len() && Source.as_bytes()[Tail] == b','
		{
			Tail += 1;

			while Tail < Source.len()
				&& Source.as_bytes()[Tail].is_ascii_whitespace()
			{
				Tail += 1;
			}

			IdentifierAt(Source, Tail)
		} else {
			String::new()
		};

		Out.push((Token, String::new(), Handler));

		Index = Tail.max(Pos + 1).min(Source.len());
	}

	Ok(Out)
}

/// Normalize raw channel tokens (`"sky://x"` or `SkyEvent.Name`) to channel
/// strings using Wind's generated SkyEvent table.
fn NormalizeChannels(
	Raw:Vec<(String, String, String)>,
	EventByChannel:&BBTreeMap<String, String>,
) -> Vec<(String, String, String)> {
	Raw.into_iter()
		.map(|(Token, _, Handler)| {
			let Channel = if let Some(Name) = Token.strip_prefix("SkyEvent.") {
				EventByChannel
					.iter()
					.find(|(_, EventName)| EventName.as_str() == Name)
					.map(|(Channel, _)| Channel.clone())
					.unwrap_or_else(|| Token.clone())
			} else {
				Token.clone()
			};

			(Token, Channel, Handler)
		})
		.collect()
}

/// Whether `Source` registers `Channel` with `Handler`.
fn HasRegistration(
	Registrations:&[(String, String, String)],
	Channel:&str,
	Handler:&str,
) -> bool {
	Registrations
		.iter()
		.any(|(_, Found, Name)| Found == Channel && Name == Handler)
}

/// Derive channel tokens in source order.
fn DeriveChannels(Registrations:&[(String, String, String)]) -> Vec<String> {
	Registrations.iter().map(|(Token, ..)| Token.clone()).collect()
}

/// Derive the `SkyEvent.Name -> sky://...` map from Wind's generated table.
fn ParseEventNames(Source:&str) -> BBTreeMap<String, String> {
	let mut Out = BBTreeMap::new();

	for Line in Source.lines() {
		let Trim = Line.trim();

		let Some((Name, Value)) = Trim.split_once(": \"sky://") else {
			continue;
		};

		if !Name.chars().all(|Ch| Ch.is_ascii_alphanumeric() || Ch == '_') {
			continue;
		}

		let Value =
			Value.trim_end().trim_end_matches(',').trim_end_matches('"');

		Out.insert(format!("sky://{Value}"), Name.to_string());
	}

	Out
}

/// Derive the `DOMMirrorChannels` `SkyEvent.Name -> "cel:*"` table.
fn DeriveDomMirrorTable(Source:&str) -> Vec<(String, String)> {
	let Some(Start) = Source.find("const DOMMirrorChannels") else {
		return Vec::new();
	};

	let Some(Open) = Source[Start..].find('{').map(|At| Start + At) else {
		return Vec::new();
	};

	let Some(Close) = Source[Open..].find("};").map(|At| Open + At) else {
		return Vec::new();
	};

	let Block = &Source[Open..Close];

	let mut Out = Vec::new();

	let mut Index = 0usize;

	while let Some(Relative) = Block[Index..].find("[SkyEvent.") {
		let NameStart = Index + Relative + "[SkyEvent.".len();

		let Name = IdentifierAt(Block, NameStart);

		let AfterName = NameStart + Name.len();

		let Some(Colon) = Block[AfterName..].find(':').map(|At| AfterName + At)
		else {
			break;
		};

		let Rest = Block[Colon + 1..].trim_start();

		let Some(Rest) = Rest.strip_prefix('"') else {
			Index = Colon + 1;

			continue;
		};

		let Some(End) = Rest.find('"') else {
			break;
		};

		Out.push((Name, Rest[..End].to_string()));

		Index = Colon + 1 + (Block[Colon + 1..].len() - Rest.len()) + End + 1;
	}

	Out
}

/// Resolve one channel token to its `cel:*` DOM mirror, if any.
fn DomMirrorFor(
	Channel:&str,
	EventByChannel:&BBTreeMap<String, String>,
	Mirrors:&[(String, String)],
) -> Option<String> {
	let Name = Channel
		.strip_prefix("SkyEvent.")
		.map(str::to_string)
		.or_else(|| EventByChannel.get(Channel).cloned())?;

	Mirrors.iter().find(|(Key, _)| Key == &Name).map(|(_, Value)| Value.clone())
}

fn DomMirrorsFor(
	Channels:&[String],
	EventByChannel:&BBTreeMap<String, String>,
	Mirrors:&[(String, String)],
) -> Vec<DomMirror> {
	Channels
		.iter()
		.map(|Channel| {
			DomMirror {
				Channel:Channel.clone(),

				DomEvent:DomMirrorFor(Channel, EventByChannel, Mirrors),
			}
		})
		.collect()
}

/// Derive upstream service facts for the named `__CEL_SERVICES__` bag keys.
fn ServiceFacts(Services:&ServicesManifest, Keys:&[&str]) -> Vec<ServiceFact> {
	let Bag = Services.Interfaces.iter().find(|Row| Row.Kind == "Bag");

	Keys.iter()
		.map(|Key| {
			let Entry = Bag.and_then(|Row| {
				Row.BagKeys.iter().find(|Each| Each.Name.as_str() == *Key)
			});

			let Upstream =
				Entry.and_then(|Row| Row.Fact.as_ref()).map(|Fact| {
					ServiceUpstream {
						Table:Fact.Table.clone(),

						ID:Fact.ID.clone(),

						Symbol:Fact.Symbol.clone(),

						Module:Fact.Module.clone(),

						Line:Fact.Line.map(u64::from).unwrap_or(0),

						SourceSHA256:Fact.SourceSHA256.clone(),
					}
				});

			ServiceFact {
				BagKey:(*Key).to_string(),

				Present:Entry.is_some(),

				Upstream,
			}
		})
		.collect()
}

/// Derive the StockRenderer method list of one shape from the typed
/// `Store::Derived::MainThreadProtocol` rows.
fn StockMethods(Rows:&[Store::Derived::Row::Type], Shape:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Row in Rows {
		if Text(Row, "Shape").as_deref() != Some(Shape) {
			continue;
		}

		if Text(Row, "Owner").as_deref() != Some("StockRenderer") {
			continue;
		}

		let Some(Method) = Text(Row, "Method") else {
			continue;
		};

		let Method = Method.trim_start_matches('$').to_string();

		if !Out.contains(&Method) {
			Out.push(Method);
		}
	}

	Out
}

fn Text(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::Enum::Text(Value) => Some(Value.clone()),

			_ => None,
		}
	})
}

/// Append the typed MainThreadProtocol rows to a derivation fingerprint.
fn Fingerprint_Rows(
	Fingerprint:&mut Hosted::Derivation::Fingerprint,
	Rows:&[Store::Derived::Row::Type],
) {
	Fingerprint.Text(MainThreadProtocolRows);

	Fingerprint.Usize(Rows.len());

	for Row in Rows {
		Fingerprint.Text(&Row.Key);

		Fingerprint.Text(&Row.Provenance);

		Fingerprint.Text(&Row.Source_Digest);

		for Column in &Row.Values {
			Fingerprint.Text(&Column.Name);

			match &Column.Value {
				Store::Derived::Value::Enum::Text(Value) => {
					Fingerprint.Text("Text");

					Fingerprint.Text(Value);
				},

				Store::Derived::Value::Enum::Flag(Value) => {
					Fingerprint.Text("Flag");

					Fingerprint.Bool(*Value);
				},

				Store::Derived::Value::Enum::Unsigned(Value) => {
					Fingerprint.Text("Unsigned");

					Fingerprint.U64(*Value);
				},

				Store::Derived::Value::Enum::TextList(Values) => {
					Fingerprint.Text("TextList");

					Fingerprint.Usize(Values.len());

					for Value in Values {
						Fingerprint.Text(Value);
					}
				},
			}
		}
	}
}

/// Build the Cocoon ownership fact for one generated shape.
fn CocoonFact(
	Shape:&str,
	SetName:&str,
	Methods:Vec<String>,
) -> CocoonOwnership {
	CocoonOwnership {
		Source:MainThreadProtocolRows.to_string(),

		Set:SetName.to_string(),

		Methods:Methods.len(),

		MethodNames:Methods.clone(),

		Present:!Methods.is_empty(),
	}
}

/// Whether a gate expression is a generated native-RPC ownership consequence.
fn NativeRPCGate(Expression:Option<&str>) -> bool {
	matches!(Expression, Some("IsNativeExtensionHostRPC()") | Some("true"))
		|| Expression
			.map(|Value| {
				Value.ends_with(".NativeExtensionHostOwns()")
					|| Value.ends_with(".StockOwnsExtHost")
			})
			.unwrap_or(false)
}

/// Build a gate fact from one source constant.
fn GateFactOf(Source:&str, Symbol:&str) -> GateFact {
	let Expression = DeriveConstant(Source, Symbol);

	GateFact {
		Symbol:Symbol.to_string(),

		Present:Expression.is_some(),

		NativeRPC:NativeRPCGate(Expression.as_deref()),

		Expression,
	}
}

/// Build a gate fact from a generated adapter ownership call
/// (`Sky<Family>Adapter.NativeExtensionHostOwns()`) used directly in `Source`.
fn AdapterGateFactOf(Source:&str, Families:&BBTreeSet<String>) -> GateFact {
	let Expression = Families.iter().find_map(|Family| {
		let Candidate = format!("Sky{Family}Adapter.NativeExtensionHostOwns()");

		Source.contains(&Candidate).then_some(Candidate)
	});

	let Symbol = Expression
		.as_deref()
		.map(|Value| Value.trim_end_matches("()").to_string())
		.unwrap_or_else(|| String::from("NativeExtensionHostOwns"));

	let Present = Expression.is_some();

	GateFact {
		Symbol,

		NativeRPC:NativeRPCGate(Expression.as_deref()),

		Expression,

		Present,
	}
}

fn Mirror(Path:&str, Symbol:&str, Status:&str) -> Mirror {
	Mirror {
		Path:Path.to_string(),

		Symbol:Symbol.to_string(),

		Status:Status.to_string(),
	}
}

/// Derive the state-authority matrix from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when a required fact or file is
/// missing, unparsable or carries no StockRenderer ownership methods.
pub fn Fn(Root:&std::path::Path) -> Result<Output, String> {
	let MainThread_Rows = Store::Derived::Read::Fn(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		Store::Derived::Kind::Enum::MainThreadProtocol,
	)
	.map_err(|Why| {
		format!(
			"state-authority: MainThreadProtocol derived rows not read: {Why}"
		)
	})?;

	if MainThread_Rows.is_empty() {
		return Err(
			"state-authority: no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first"
				.to_string(),
		);
	}

	let SkyBridge = Read(Root, SkyBridgePath)?;

	let SkyEventSource = Read(Root, SkyEventPath)?;

	let SkyBridgePolicy = Read(Root, SkyBridgePolicyPath)?;

	let AdapterPolicy = ParseAdapterPolicy(&SkyBridgePolicy)?;

	let Statusbar =
		Read(Root, &format!("{BridgeDirectory}/InstallStatusbar.ts"))?;

	let Diagnostics =
		Read(Root, &format!("{BridgeDirectory}/InstallDiagnostics.ts"))?;

	let Decorations = Read(
		Root,
		&format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"),
	)?;

	let Terminal = Read(
		Root,
		&format!("{BridgeDirectory}/InstallProgressTerminalWorkSpace.ts"),
	)?;

	let LanguageFeatures =
		Read(Root, &format!("{BridgeDirectory}/InstallLanguageFeatures.ts"))?;

	let InlineCompletions =
		Read(Root, &format!("{BridgeDirectory}/InstallInlineCompletions.ts"))?;

	let Services = ::CodegenGenerator::Generator::Services::Record::Manifest::Fn();

	let EventByChannel = ParseEventNames(&SkyEventSource);

	let DomMirrors = DeriveDomMirrorTable(&SkyBridge);

	let StatusbarRegistrations = NormalizeChannels(
		ScanRegistrations(&Statusbar, &AdapterPolicy.Channels)?,
		&EventByChannel,
	);

	let DiagnosticsRegistrations = NormalizeChannels(
		ScanRegistrations(&Diagnostics, &AdapterPolicy.Channels)?,
		&EventByChannel,
	);

	let StatusbarChannels = DeriveChannels(&StatusbarRegistrations);

	let DiagnosticsChannels = DeriveChannels(&DiagnosticsRegistrations);

	let StatusbarEntryChannels = [
		"sky://statusbar/update",
		"sky://statusbar/set-entry",
		"sky://statusbar/dispose",
		"sky://statusbar/dispose-entry",
	];

	let StatusbarNoOp = StatusbarEntryChannels.iter().all(|Channel| {
		HasRegistration(&StatusbarRegistrations, Channel, "IgnoreOwnedEntry")
	});

	let RemovedSymbols = [
		"StatusbarAccessors",
		"StatusbarGate",
		"ApplyEntry",
		"BuildEntry",
		"NormalizeColor",
		"AlignmentToNumber",
		"SetOrUpdateEntry =",
	]
	.iter()
	.map(|Symbol| {
		RemovedSymbol {
			Symbol:(*Symbol).to_string(),

			Absent:!Statusbar.contains(*Symbol),
		}
	})
	.collect::<Vec<RemovedSymbol>>();

	let LanguageMethods =
		StockMethods(&MainThread_Rows, "MainThreadLanguageFeaturesShape");

	let DiagnosticsMethods =
		StockMethods(&MainThread_Rows, "MainThreadDiagnosticsShape");

	let DecorationMethods =
		StockMethods(&MainThread_Rows, "MainThreadDecorationsShape");

	if LanguageMethods.is_empty()
		|| DiagnosticsMethods.is_empty()
		|| DecorationMethods.is_empty()
	{
		return Err(format!(
			"state-authority: {MainThreadProtocolRows} has no StockRenderer rows for a required shape"
		));
	}

	let DiagnosticGate =
		GateFactOf(&Diagnostics, "NativeExtensionHostOwnsDiagnostics");

	let DiagnosticTaskOwner =
		DeriveConstant(&Diagnostics, "IsMountainTaskOwner");

	let StatusbarGate = GateFact {
		Symbol:"IgnoreOwnedEntry".to_string(),

		Expression:Some("no-op".to_string()),

		Present:StatusbarNoOp,

		NativeRPC:true,
	};

	let LanguageGate = GateFactOf(
		&LanguageFeatures,
		"NativeExtensionHostOwnsLanguageFeatures",
	);

	let InlineGate = GateFactOf(
		&InlineCompletions,
		"NativeExtensionHostOwnsInlineCompletions",
	);

	let TerminalGate = AdapterGateFactOf(&Terminal, &AdapterPolicy.Families);

	let TerminalGateSymbol = TerminalGate.Symbol.clone();

	let mut Domains:Vec<DomainRow> = Vec::new();

	Domains.push(DomainRow {
		Domain:"statusbar.entries".to_string(),

		Authority:"stock-renderer:MainThreadStatusBar (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Statusbar"]),

		CocoonOwnership:None,

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallStatusbar.ts"),

			Role:"message-only IStatusbarService projection plus no-op entry handlers for the cel:statusbar:* DOM diagnostic relay".to_string(),

			Gate:StatusbarGate,

			TaskOwnerPredicate:None,
		}],

		Channels:StatusbarChannels.clone(),

		DomMirrors:DomMirrorsFor(&StatusbarChannels, &EventByChannel, &DomMirrors),

		RemovedSymbols,

		Mirrors:vec![
			Mirror(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "StatusbarAccessors map", "deleted"),

			Mirror(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "StatusbarGate readiness gate", "deleted"),

			Mirror(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "BuildEntry/NormalizeColor/AlignmentToNumber/ApplyEntry/DisposeEntry", "deleted"),

			Mirror(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "SetOrUpdateEntry entry write", "deleted (explicit no-op)"),
		],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"diagnostics.markers".to_string(),

		Authority:"stock-renderer:MainThreadDiagnostics for ext-host owners (native RPC); Mountain-native task owners ($) retained".to_string(),

		Services:ServiceFacts(&Services, &["Markers"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadDiagnosticsShape",

			"StockRendererDiagnosticsMethods",

			DiagnosticsMethods.clone(),
		)),

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallDiagnostics.ts"),

			Role:"Mountain-origin IMarkerService projection; ext-host-shaped owners skipped under native RPC; $-prefixed task owners still mirrored".to_string(),

			Gate:DiagnosticGate,

			TaskOwnerPredicate:DiagnosticTaskOwner,
		}],

		Channels:DiagnosticsChannels.clone(),

		DomMirrors:DomMirrorsFor(&DiagnosticsChannels, &EventByChannel, &DomMirrors),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror(&format!("{BridgeDirectory}/InstallDiagnostics.ts"), "Markers.changeOne mirror for ext-host owners", "disabled when NativeExtensionHostOwnsDiagnostics and owner is not $-prefixed")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"decorations.providers".to_string(),

		Authority:"stock-renderer:MainThreadDecorations (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Decorations"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadDecorationsShape",

			"StockRendererDecorationsMethods",

			DecorationMethods.clone(),
		)),

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"),

			Role:"task/decoration/output DOM relays; IDecorationsService provider registration skipped under native RPC".to_string(),

			Gate:GateFactOf(&Decorations, "NativeExtensionHostOwnsDecorations"),

			TaskOwnerPredicate:None,
		}],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror(&format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"), "IDecorationsService.registerDecorationsProvider provider", "gated by NativeExtensionHostOwnsDecorations (yielded by earlier Sky lane)")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"language.providers".to_string(),

		Authority:"stock-renderer:MainThreadLanguageFeatures (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["LanguageFeatures"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadLanguageFeaturesShape",

			"StockRendererLanguageMethods",

			LanguageMethods.clone(),
		)),

		Projections:vec![
			Projection {
				Component:"Sky".to_string(),

				Path:format!("{BridgeDirectory}/InstallLanguageFeatures.ts"),

				Role:"wildcard Monaco language-feature providers; native gate yields to stock MainThreadLanguageFeatures (non-native fallback only)".to_string(),

				Gate:LanguageGate,

				TaskOwnerPredicate:None,
			},

			Projection {
				Component:"Sky".to_string(),

				Path:format!("{BridgeDirectory}/InstallInlineCompletions.ts"),

				Role:"wildcard inline-completions provider; native gate yields to stock MainThreadLanguageFeatures (non-native fallback only)".to_string(),

				Gate:InlineGate,

				TaskOwnerPredicate:None,
			},
		],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![
			Mirror(&format!("{BridgeDirectory}/InstallLanguageFeatures.ts"), "wildcard ILanguageFeaturesService provider registrations", "gated by NativeExtensionHostOwnsLanguageFeatures (stock MainThreadLanguageFeatures owns native RPC)"),

			Mirror(&format!("{BridgeDirectory}/InstallInlineCompletions.ts"), "wildcard inline-completions provider registration", "gated by NativeExtensionHostOwnsInlineCompletions (stock MainThreadLanguageFeatures owns native RPC)"),
		],

		InstallSites:vec![
			InstallSite {
				Path:format!("{BridgeDirectory}/InstallLanguageFeatures.ts"),

				Symbol:"InstallLanguageFeatures".to_string(),

				NativeGatePresent:LanguageFeatures.contains("IsNativeExtensionHostRPC")

					|| LanguageFeatures.contains("NativeExtensionHostOwns()"),
			},

			InstallSite {
				Path:format!("{BridgeDirectory}/InstallInlineCompletions.ts"),

				Symbol:"InstallInlineCompletions".to_string(),

				NativeGatePresent:InlineCompletions.contains("IsNativeExtensionHostRPC")

					|| InlineCompletions.contains("NativeExtensionHostOwns()"),
			},
		],
	});

	Domains.push(DomainRow {
		Domain:"terminal.state".to_string(),

		Authority:"stock-renderer:MainThreadTerminalService (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Terminal"]),

		CocoonOwnership:None,

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallProgressTerminalWorkSpace.ts"),

			Role:"DOM terminal relays; ext-host terminal ownership yielded to stock terminal bridge".to_string(),

			Gate:TerminalGate,

			TaskOwnerPredicate:None,
		}],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror(&format!("{BridgeDirectory}/InstallProgressTerminalWorkSpace.ts"), "ext-host terminal state mirror", &format!("gated by {TerminalGateSymbol}() (yielded by earlier Sky lane)"))],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"configuration.caches".to_string(),

		Authority:"stock-renderer:ConfigurationService read model plus Mountain configuration store for process-side consumers".to_string(),

		Services:ServiceFacts(&Services, &["Configuration"]),

		CocoonOwnership:None,

		Projections:Vec::new(),

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror("Element/Mountain/Configuration", "Mountain configuration cache/store", "report-only: no Sky gate; ownership split is by consumer (renderer read model vs process host)")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"extension.registries".to_string(),

		Authority:"cocoon:Context.ExtensionRegistry for extension contributions; stock renderer ExtensionService/ExtensionGalleryService read model; Mountain registry for native command dispatch".to_string(),

		Services:ServiceFacts(&Services, &["Extension"]),

		CocoonOwnership:None,

		Projections:Vec::new(),

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![
			Mirror("Element/Cocoon", "Context.ExtensionRegistry", "report-only: authoritative for ext-host contributions; Mountain and renderer registries are read models"),

			Mirror("Element/Mountain", "extension registry/cache", "report-only: native command dispatch projection"),
		],

		InstallSites:Vec::new(),
	});

	let mut Paths:Vec<String> =
		Inputs.iter().map(|Path| (*Path).to_string()).collect();

	Paths.sort();

	Paths.dedup();

	let mut SourceDigests = BBTreeMap::new();

	for Path in &Paths {
		SourceDigests.insert(Path.clone(), Sha256(&Read(Root, Path)?));
	}

	// The typed MainThreadProtocol rows are derived knowledge, not a file: the
	// producer's content digest of its facts and typed policy is the source
	// digest for that input.
	if let Some(First) = MainThread_Rows.first() {
		SourceDigests.insert(
			MainThreadProtocolRows.to_string(),
			First.Source_Digest.clone(),
		);
	}

	let AllMirrors:Vec<&Mirror> =
		Domains.iter().flat_map(|Row| Row.Mirrors.iter()).collect();

	let Summary = Summary {
		Domains:Domains.len(),

		Deleted:AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("deleted"))
			.count(),

		Gated:AllMirrors
			.iter()
			.filter(|Row| {
				Row.Status.starts_with("gated")
					|| Row.Status.starts_with("disabled")
					|| Row.Status.starts_with("unreachable")
			})
			.count(),

		Pending:AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("pending"))
			.count(),

		ReportOnly:AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("report-only"))
			.count(),

		UpstreamLanguageMethods:LanguageMethods.len(),

		UpstreamDiagnosticsMethods:DiagnosticsMethods.len(),

		UpstreamDecorationMethods:DecorationMethods.len(),
	};

	let mut Output = Output {
		Schema:Schema.to_string(),

		Domain:Domain_ID.to_string(),

		Version:Version.to_string(),

		GeneratedBy:Generator.to_string(),

		Regen:Regen.to_string(),

		DerivedFrom:DerivedFrom {
			UpstreamServices:ServicesPath.to_string(),

			CocoonOwnershipPolicy:MainThreadProtocolRows.to_string(),

			SkyBridgeDirectory:BridgeDirectory.to_string(),
		},

		Summary,

		SourceDigests,

		Domains,

		Digest:String::new(),
	};

	let Bytes = serde_json::to_vec(&Output)
		.map_err(|Cause| format!("state-authority: digest encode: {Cause}"))?;

	Output.Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	Ok(Output)
}

/// Render the typed TypeScript projection consumed by Sky's static test.
pub fn TypeScript(Output:&Output) -> String {
	let mut Text = Hosted::Provenance::Emit::Generator::New(
		Generator, Version, Domain_ID, Regen,
	)
	.Code_Preamble(Some(Output.Digest.as_str()), &[]);

	Text.push_str("export const StateAuthorityMatrix = ");

	Text.push_str(
		&serde_json::to_string_pretty(Output)
			.unwrap_or_else(|_| String::from("{}")),
	);

	Text.push_str(" as const;\n\n");

	Text.push_str(
		"export type StateAuthorityMatrixShape =\n\ttypeof StateAuthorityMatrix;\n",
	);

	Text
}

/// Build the generated artifact under `Input.Root`.
pub fn Artifacts(
	Input:&Input,

	Output:&Output,
) -> Vec<Hosted::Derivation::Artifact> {
	vec![Hosted::Derivation::Artifact::New(
		Input.Root.join(TS_Artifact),
		TypeScript(Output),
	)]
}

/// One typed column for a derived StateAuthority row.
fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

/// Build the typed `Derived::StateAuthority` rows for the redb store.
pub fn Rows(Output:&Output) -> Vec<Store::Derived::Row::Type> {
	let SourceDigests:Vec<String> = Output
		.SourceDigests
		.iter()
		.map(|(Path, Digest)| format!("{Path}={Digest}"))
		.collect();

	Output
		.Domains
		.iter()
		.map(|Each| {
			let Mirrors:Vec<&Mirror> = Each.Mirrors.iter().collect();

			let Count = |Prefix:&str| -> u64 {
				Mirrors
					.iter()
					.filter(|Row| Row.Status.starts_with(Prefix))
					.count() as u64
			};

			let Gated = Mirrors
				.iter()
				.filter(|Row| {
					Row.Status.starts_with("gated")
						|| Row.Status.starts_with("disabled")
						|| Row.Status.starts_with("unreachable")
				})
				.count() as u64;

			let Values = vec![
				Column(
					"Authority",
					Store::Derived::Value::Enum::Text(Each.Authority.clone()),
				),
				Column(
					"UpstreamServices",
					Store::Derived::Value::Enum::TextList(
						Each.Services
							.iter()
							.filter_map(|Service| {
								Service.Upstream.as_ref().map(|Upstream| {
									format!(
										"{}={}",
										Service.BagKey, Upstream.Symbol
									)
								})
							})
							.collect(),
					),
				),
				Column(
					"Projections",
					Store::Derived::Value::Enum::TextList(
						Each.Projections
							.iter()
							.map(|Projection| {
								format!(
									"{}:{}:{}={}:{}",
									Projection.Component,
									Projection.Path,
									Projection.Gate.Symbol,
									Projection
										.Gate
										.Expression
										.clone()
										.unwrap_or_default(),
									Projection.Gate.Present
								)
							})
							.collect(),
					),
				),
				Column(
					"Channels",
					Store::Derived::Value::Enum::TextList(
						Each.Channels.clone(),
					),
				),
				Column(
					"DomMirrors",
					Store::Derived::Value::Enum::TextList(
						Each.DomMirrors
							.iter()
							.filter_map(|Mirror| {
								Mirror.DomEvent.as_ref().map(|Event| {
									format!("{}={Event}", Mirror.Channel)
								})
							})
							.collect(),
					),
				),
				Column(
					"RemovedSymbols",
					Store::Derived::Value::Enum::TextList(
						Each.RemovedSymbols
							.iter()
							.map(|Symbol| Symbol.Symbol.clone())
							.collect(),
					),
				),
				Column(
					"Mirrors",
					Store::Derived::Value::Enum::TextList(
						Each.Mirrors
							.iter()
							.map(|Mirror| {
								format!("{}={}", Mirror.Symbol, Mirror.Status)
							})
							.collect(),
					),
				),
				Column(
					"InstallSites",
					Store::Derived::Value::Enum::TextList(
						Each.InstallSites
							.iter()
							.map(|Site| {
								format!(
									"{}:{}:{}",
									Site.Symbol,
									Site.Path,
									Site.NativeGatePresent
								)
							})
							.collect(),
					),
				),
				Column(
					"Deleted",
					Store::Derived::Value::Enum::Unsigned(Count("deleted")),
				),
				Column("Gated", Store::Derived::Value::Enum::Unsigned(Gated)),
				Column(
					"Pending",
					Store::Derived::Value::Enum::Unsigned(Count("pending")),
				),
				Column(
					"ReportOnly",
					Store::Derived::Value::Enum::Unsigned(Count("report-only")),
				),
				Column(
					"SourceDigests",
					Store::Derived::Value::Enum::TextList(
						SourceDigests.clone(),
					),
				),
			];

			Store::Derived::Row::Type {
				Kind:Store::Derived::Kind::Enum::StateAuthority,

				Key:Each.Domain.clone(),

				Values,

				Provenance:format!("{Generator}@{Version}"),

				Source_Digest:Output.Digest.clone(),
			}
		})
		.collect()
}

/// Publish typed StateAuthority rows to an explicit store path.
pub fn Publish_To(
	StorePath:&std::path::Path,

	Output:&Output,
) -> Result<usize, String> {
	let Rows = Rows(Output);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Derive and publish the typed StateAuthority rows to `Target/Knowledge.redb`.
pub fn Publish(Root:&std::path::Path) -> Result<usize, String> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Input_Digest = Hosted::Derivation::Machine::New()
				.Key_Of::<Domain>(&Input::New(Root))
				.ok()
				.map(|Key| Key.0);

			let Identity = Input_Digest.as_deref().map(|Input| {
				Hosted::Stage::Cache::Identity::New(
					"maintain-state-authority",
					"publish",
					&format!("{}@{}@{}", Domain_ID, Version, Generator),
				)
				.With_Input(Input)
				.With_Configuration(
					&::Generator::Provenance::Digest::Configuration_Digest(&[
						("stage", "maintain-state-authority-publish"),
						(
							"section",
							"Target/Knowledge.redb#DerivedStateAuthority",
						),
					]),
				)
			});

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Decision = match &Identity {
				Some(Identity) => {
					Hosted::Stage::Cache::Probe_Restore_With(
						&Manager,
						Root,
						Identity,
						|Outputs| {
							::Generator::Provenance::Digest::Declared_Outputs_Current(
							Root, Outputs,
						)
						},
						|Output, Bytes| {
							::Generator::Provenance::Digest::Restore_Stage_Section(
							Root, Output, Bytes,
						)
						},
					)
				},

				None => {
					Hosted::Stage::Cache::Probe::Miss {
						Cache:Hosted::Stage::Cache_Status::Uncached,

						Why:Hosted::Stage::Why_Rebuilt::Uncacheable,
					}
				},
			};

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(0),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Input_Digest,
					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Output = match Fn(Root) {
				Ok(Output) => Output,

				Err(Why) => {
					return (
						Err(Why),
						Cache,
						Hosted::Stage::Why_Rebuilt::Unknown,
						Input_Digest,
						None,
					);
				},
			};

			let Outcome = Publish_To(
				&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
				&Output,
			);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				if let Some(Identity) = &Identity {
					let Outputs =
						::Generator::Provenance::Digest::Declared_Outputs(
							Root,
							&["Target/Knowledge.redb#DerivedStateAuthority"],
						);

					let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

					let Marker = Hosted::Stage::Cache::Marker::New(
						"Maintain.StateAuthority",
						Identity,
						&Digest,
						Outputs,
					);

					let _ = Hosted::Stage::Cache::Record_With(
						&Manager,
						Root,
						Identity,
						&Marker,
						|Output| {
							::Generator::Provenance::Digest::Read_Stage_Section(
								Root, Output,
							)
						},
					);

					Output_Digest = Some(Digest);
				}
			}

			(Outcome, Cache, Why, Input_Digest, Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Rows) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Rows > 0);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.StateAuthority",
		"Element/Maintain/Configuration/Source/StateAuthority.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// The state-authority derivation domain.
pub struct Domain;

impl Domain {
	/// Stable domain id (inherent mirror of the trait constant).
	pub const ID:&'static str = Domain_ID;

	/// Semantic version (inherent mirror of the trait constant).
	pub const VERSION:&'static str = Version;
}

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = Domain_ID;

	const VERSION:&'static str = Version;

	fn Fingerprint(
		Input:&Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		let mut Fingerprint = Hosted::Derivation::Fingerprint::New();

		Fingerprint.Text(Self::ID);

		Fingerprint.Text(Self::VERSION);

		Fingerprint.Text(Generator);

		for &Relative in Inputs {
			Fingerprint.Text(Relative);

			Fingerprint.Path(&Input.Root.join(Relative))?;
		}

		let MainThread_Rows = Store::Derived::Read::Fn(
			&Input.Root.join(Common::Profile::Layout::Build::StoreFile::Const),
			Store::Derived::Kind::Enum::MainThreadProtocol,
		)
		.map_err(|Why| Hosted::Derivation::Error::Input(Self::ID, Why))?;

		if MainThread_Rows.is_empty() {
			return Err(Hosted::Derivation::Error::Input(
				Self::ID,

				"no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first"
					.to_string(),
			));
		}

		Fingerprint_Rows(&mut Fingerprint, &MainThread_Rows);

		Ok(Fingerprint)
	}

	fn Derive(
		Input:&Self::Input,

		_Context:&Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		Fn(&Input.Root)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(
		Input:&Self::Input,

		Output:&Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		Artifacts(Input, Output)
	}
}

/// Check that the committed StateAuthority.ts projection is fresh and valid.
///
/// # Errors
///
/// Returns the drift findings naming the derivation error or stale/missing
/// artifact with the exact regeneration command.
pub fn Check(Root:&std::path::Path) -> Result<(), String> {
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Check_Inner(Root));

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	::Generator::Stage::Record(
		"Maintain.StateAuthority.Check",
		"Element/Maintain/Configuration/Source/StateAuthority.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Check_Inner(Root:&std::path::Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	let Producer = Hosted::Provenance::Emit::Generator::New(
		Generator, Version, Domain_ID, Regen,
	);

	Hosted::Derivation::Drift::Verify(
		&Hosted::Derivation::Drift::Declaration::New(Root, &Producer)
			.With_Label("state-authority artifact")
			.With_Outputs(Artifacts(&Input::New(Root), &Outcome.Value))
			.With_Scopes(&[
				"Element/Common/TypeScript/Generated/StateAuthority",
			])
			.With_Findings(&Outcome.Findings),
	)
	.Into_Result()
}

#[cfg(test)]
mod Test {
	use super::*;

	struct Temp {
		Root:std::path::PathBuf,
	}

	impl Temp {
		fn Create(Label:&str) -> Self {
			static NEXT:std::sync::atomic::AtomicUsize =
				std::sync::atomic::AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-state-authority-cache-{Label}-{}-{}",
				std::process::id(),
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(Root.join("Target"))
				.expect("create temporary root");

			Temp { Root }
		}

		fn Write(&self, Relative:&str, Text:&str) {
			let At = self.Root.join(Relative);

			if let Some(Parent) = At.parent() {
				std::fs::create_dir_all(Parent)
					.expect("create fixture directory");
			}

			std::fs::write(&At, Text).expect("write fixture");
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	fn Row() -> Store::Derived::Row::Type {
		Store::Derived::Row::Type {
			Kind:Store::Derived::Kind::Enum::StateAuthority,

			Key:String::from("Authority"),

			Values:vec![Store::Derived::Column::Type {
				Name:String::from("Authority"),

				Value:Store::Derived::Value::Enum::Text(String::from(
					"Fixture",
				)),
			}],

			Provenance:String::from("test@1"),

			Source_Digest:String::new(),
		}
	}

	#[test]
	fn PublishRestoresSectionFromVerifiedObjectAndReDerivesOnCorruptObject() {
		let Temp = Temp::Create("restore");

		for &Relative in Inputs {
			Temp.Write(Relative, "// fixture input\n");
		}

		let Root = &Temp.Root;

		let Store_Path =
			Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		Store::Lifecycle::Event::Write(&Store_Path, &[]).expect("create store");

		Store::Derived::Replace::Fn(
			&Store_Path,
			Store::Derived::Kind::Enum::StateAuthority,
			&[Row()],
		)
		.expect("seed rows");

		let Input = Hosted::Derivation::Machine::New()
			.Key_Of::<Domain>(&super::Input::New(Root))
			.expect("input key");

		let Identity = Hosted::Stage::Cache::Identity::New(
			"maintain-state-authority",
			"publish",
			&format!("{}@{}@{}", Domain_ID, Version, Generator),
		)
		.With_Input(&Input.0)
		.With_Configuration(
			&::Generator::Provenance::Digest::Configuration_Digest(&[
				("stage", "maintain-state-authority-publish"),
				("section", "Target/Knowledge.redb#DerivedStateAuthority"),
			]),
		);

		let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
			Root,
			&["Target/Knowledge.redb#DerivedStateAuthority"],
		);

		let Marker = Hosted::Stage::Cache::Marker::New(
			"Maintain.StateAuthority",
			&Identity,
			&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
			Outputs,
		);

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		assert!(Hosted::Stage::Cache::Record_With(
			&Manager,
			Root,
			&Identity,
			&Marker,
			|Output| {
				::Generator::Provenance::Digest::Read_Stage_Section(
					Root, Output,
				)
			},
		));

		let Object = Hosted::Stage::Cache::Object_Path(
			&Manager,
			&Marker.Outputs[0].Digest,
		)
		.expect("section object path");

		assert!(Object.is_file());

		// Clearing the section: Publish verifies and restores the recorded
		// object, then reports the hit with Ok(0).
		Store::Derived::Replace::Fn(
			&Store_Path,
			Store::Derived::Kind::Enum::StateAuthority,
			&[],
		)
		.expect("clear rows");

		assert_eq!(Publish(Root).expect("restored publish"), 0);

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store_Path,
				Store::Derived::Kind::Enum::StateAuthority,
			)
			.expect("restored rows"),
			vec![Row()]
		);

		// A corrupt object refuses the restore; the synthetic root then fails
		// the derivation instead of reporting current.
		std::fs::write(&Object, b"poisoned").expect("corrupt section object");

		Store::Derived::Replace::Fn(
			&Store_Path,
			Store::Derived::Kind::Enum::StateAuthority,
			&[],
		)
		.expect("clear rows again");

		assert!(Publish(Root).is_err());
	}

	#[test]
	fn ScanRegistrationsResolvesAdapterChannelPropertyThroughPolicy() {
		let Policy = ParseAdapterPolicy(
			r#"{"Families":{"Diagnostics":{"Channels":[{"Key":"Changed","Channel":"sky://diagnostics/changed","SkyEvent":"DiagnosticsChanged","RoundTrip":false}]}}}"#,
		)
		.expect("policy parses");

		let Source = r#"await Register(SkyDiagnosticsAdapter.ChangedChannel, Handler);
await Register("sky://literal/channel", Handler);
await Register(SkyEvent.StatusBarUpdate, Handler);"#;

		let Registrations =
			ScanRegistrations(Source, &Policy.Channels).expect("registrations");

		let Tokens:Vec<&str> =
			Registrations.iter().map(|(Token, ..)| Token.as_str()).collect();

		assert_eq!(
			Tokens,
			vec![
				"SkyEvent.DiagnosticsChanged",
				"sky://literal/channel",
				"SkyEvent.StatusBarUpdate",
			]
		);
	}

	#[test]
	fn ScanRegistrationsRefusesUnresolvedAdapterChannelProperty() {
		let Policy = ParseAdapterPolicy(
			r#"{"Families":{"Diagnostics":{"Channels":[{"Key":"Changed","SkyEvent":"DiagnosticsChanged"}]}}}"#,
		)
		.expect("policy parses");

		let Error = ScanRegistrations(
			"await Register(SkyDiagnosticsAdapter.MissingChannel, Handler);",
			&Policy.Channels,
		)
		.expect_err("unresolved adapter channel must be refused");

		assert!(Error.contains("SkyDiagnosticsAdapter.MissingChannel"));
	}

	#[test]
	fn ScanRegistrationsSkipsPlainIdentifiers() {
		let Policy = AdapterPolicy::default();

		let Registrations = ScanRegistrations(
			"await Register(ChangedChannel, Handler);\nawait Register(Other.ChangedChannel, Handler);",

			&Policy.Channels,
		)
		.expect("plain identifiers are not adapter channel properties");

		assert!(Registrations.is_empty());
	}

	#[test]
	fn ParseAdapterPolicyRejectsMalformedOrFamilylessDocuments() {
		assert!(ParseAdapterPolicy("not json").is_err());

		assert!(ParseAdapterPolicy("{}").is_err());
	}

	#[test]
	fn ParseAdapterPolicyMapsSkyEventAndLiteralChannelRows() {
		let Policy = ParseAdapterPolicy(
			r#"{"Families":{"LanguageFeatures":{"Channels":[{"Key":"CancelRequest","Channel":"language:cancelRequest"}]},"Diagnostics":{"Channels":[{"Key":"Changed","Channel":"sky://diagnostics/changed","SkyEvent":"DiagnosticsChanged"}]}}}"#,
		)
		.expect("policy parses");

		assert_eq!(
			ResolveAdapterChannel(
				"SkyDiagnosticsAdapter.ChangedChannel",
				&Policy.Channels
			)
			.as_deref(),
			Some("SkyEvent.DiagnosticsChanged")
		);

		assert_eq!(
			ResolveAdapterChannel(
				"SkyLanguageFeaturesAdapter.CancelRequestChannel",
				&Policy.Channels
			)
			.as_deref(),
			Some("language:cancelRequest")
		);

		assert_eq!(
			ResolveAdapterChannel(
				"SkyDiagnosticsAdapter.Changed",
				&Policy.Channels
			),
			None
		);
	}

	#[test]
	fn DomMirrorsForResolvesDiagnosticsChangedRelay() {
		let EventByChannel = ParseEventNames(
			"export default ({\n\tDiagnosticsChanged: \"sky://diagnostics/changed\",\n});",
		);

		let Mirrors = DeriveDomMirrorTable(
			"const DOMMirrorChannels: Readonly<Record<string, string>> = {\n\t[SkyEvent.DiagnosticsChanged]: \"cel:diagnostics:changed\",\n};",
		);

		let DomMirrors = DomMirrorsFor(
			&[String::from("SkyEvent.DiagnosticsChanged")],
			&EventByChannel,
			&Mirrors,
		);

		assert_eq!(
			DomMirrors,
			vec![DomMirror {
				Channel:String::from("SkyEvent.DiagnosticsChanged"),

				DomEvent:Some(String::from("cel:diagnostics:changed")),
			}]
		);
	}

	#[test]
	fn GateFactOfDerivesConstAndRefusesMissingSymbol() {
		let Source = "const NativeExtensionHostOwnsDiagnostics =\n\t\tSkyDiagnosticsAdapter.NativeExtensionHostOwns();\n";

		let Gate = GateFactOf(Source, "NativeExtensionHostOwnsDiagnostics");

		assert_eq!(
			Gate.Expression.as_deref(),
			Some("SkyDiagnosticsAdapter.NativeExtensionHostOwns()")
		);

		assert!(Gate.Present);

		assert!(Gate.NativeRPC);

		let Missing = GateFactOf(Source, "NativeTerminalStockOwnsExtHost");

		assert_eq!(Missing.Expression, None);

		assert!(!Missing.Present);

		assert!(!Missing.NativeRPC);
	}

	#[test]
	fn AdapterGateFactOfDerivesTerminalOwnershipExpressionFromSource() {
		let Policy = ParseAdapterPolicy(
			r#"{"Families":{"Diagnostics":{"Channels":[]},"Terminal":{"Shape":"MainThreadTerminalServiceShape"}}}"#,
		)
		.expect("policy parses");

		let Source =
			"if (SkyTerminalAdapter.NativeExtensionHostOwns()) return;\n";

		let Gate = AdapterGateFactOf(Source, &Policy.Families);

		assert_eq!(
			Gate.Expression.as_deref(),
			Some("SkyTerminalAdapter.NativeExtensionHostOwns()")
		);

		assert_eq!(Gate.Symbol, "SkyTerminalAdapter.NativeExtensionHostOwns");

		assert!(Gate.Present);

		assert!(Gate.NativeRPC);

		let Missing = AdapterGateFactOf("const Other = 1;\n", &Policy.Families);

		assert_eq!(Missing.Expression, None);

		assert!(!Missing.Present);

		assert!(!Missing.NativeRPC);
	}

	#[test]
	fn RealSkyBridgeSourcesResolveAdapterChannelAndTerminalGate() {
		let Root =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

		let Policy = ParseAdapterPolicy(
			&Read(&Root, SkyBridgePolicyPath).expect("policy"),
		)
		.expect("policy parses");

		let Diagnostics =
			Read(&Root, &format!("{BridgeDirectory}/InstallDiagnostics.ts"))
				.expect("diagnostics installer");

		let Registrations = ScanRegistrations(&Diagnostics, &Policy.Channels)
			.expect("diagnostics registrations");

		let Channels = DeriveChannels(&Registrations);

		assert_eq!(Channels, vec![String::from("SkyEvent.DiagnosticsChanged")]);

		let Gate =
			GateFactOf(&Diagnostics, "NativeExtensionHostOwnsDiagnostics");

		assert_eq!(
			Gate.Expression.as_deref(),
			Some("SkyDiagnosticsAdapter.NativeExtensionHostOwns()")
		);

		assert!(Gate.Present);

		let Bridge = Read(&Root, SkyBridgePath).expect("sky bridge");

		let EventByChannel = ParseEventNames(
			&Read(&Root, SkyEventPath).expect("sky event table"),
		);

		let Mirrors = DeriveDomMirrorTable(&Bridge);

		let DomMirrors = DomMirrorsFor(&Channels, &EventByChannel, &Mirrors);

		assert!(DomMirrors.contains(&DomMirror {
			Channel:String::from("SkyEvent.DiagnosticsChanged"),

			DomEvent:Some(String::from("cel:diagnostics:changed")),
		}));

		let Terminal = Read(
			&Root,
			&format!("{BridgeDirectory}/InstallProgressTerminalWorkSpace.ts"),
		)
		.expect("terminal installer");

		let TerminalGate = AdapterGateFactOf(&Terminal, &Policy.Families);

		assert_eq!(
			TerminalGate.Expression.as_deref(),
			Some("SkyTerminalAdapter.NativeExtensionHostOwns()")
		);

		assert!(TerminalGate.Present);

		assert!(TerminalGate.NativeRPC);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::CodegenGenerator::Generator::Services::Record::Manifest::Struct as ServicesManifest;
