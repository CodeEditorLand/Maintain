//! # Provenance::Digest: deterministic SHA-256 of files, trees, globs and declared rows
//!
//! ## Contract
//!
//! - `File(Path) -> (SHA256, Bytes)`: SHA-256 of the raw file bytes.
//! - `Directory(Dir) -> (SHA256, Bytes)`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every file below `Dir`;
//!   `Bytes` is the total file-byte count.
//! - `Glob(Root, Pattern) -> (SHA256, Bytes)`: the same canonical rows over
//!   every file matching `Pattern`, relative to `Root`; empty when nothing
//!   matches.
//! - `Input(Root, Declared)` / `Output(Root, Declared)`: classify and digest
//!   one ledger input/output. Inputs are `File`, `Directory`, `Glob`, `Missing`
//!   or `Symbolic`; outputs are `File`, `Directory`, `Section`, `Missing` and
//!   carry their `CheckedIn`/`BuildOnly` policy.
//! - `Input_With` / `Output_With` and `Fresh_Certificate_With` /
//!   `Resolve_Certificate_Row_With` accept one caller-owned
//!   `Store::Derived::Read::Snapshot` so an operation verifies every derived
//!   section through one read transaction; `Declared_Inputs_Digest`,
//!   `Declared_Outputs`, `Declared_Outputs_Current`, `Fresh_Certificate` and
//!   `Resolve_Certificate_Row` open one snapshot per call when a derived
//!   section is named.
//! - `Declared_Outputs(Root, Declared)` records one `Output` row per declared
//!   output in declaration order; a missing declared output carries an empty
//!   digest so a partial or absent regeneration is recorded as missing instead
//!   of being omitted. `Declared_Outputs_Current` returns `Missing` when the
//!   recorded list is empty or any recorded output is missing.
//! - `Clean(Declared)`: the canonical declared-input path: trimmed, with a
//!   trailing ` (annotation)` description removed. Both `Input` (which records
//!   the cleaned path in the manifest) and `Provenance::Check` (which compares
//!   declared inputs with recorded rows) use this one function so ledger
//!   annotations stay metadata and never become part of the input identity.
//! - `MUST NOT` invent a digest for a symbolic input.
//!
//! ## Limits
//!
//! - The tree/glob/file digest algorithms are owned by `Hosted::Digest::Tree`;
//!   this module only classifies ledger declarations and delegates. Walks
//!   regular files only: symbolic links are skipped, build/cache directories
//!   (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`, `dist`, `out`)
//!   are pruned, and rows are sorted by forward-slashed relative path.

use std::path::Path;

/// SHA-256 and byte length of one file.
pub fn File(Path:&Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::File(Path)
}

/// Digest one directory tree.
pub fn Directory(Dir:&Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::Directory(Dir)
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root:&Path, Pattern:&str) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::Glob(Root, Pattern)
}

/// Freshness verification for one certificate with the owning generator's
/// digest convention applied to rows that are not canonical tree digests.
///
/// KnowledgeDCE's two `Glob` rows are composite JSON digests over selected
/// fact tables and profile files, not the canonical tree row stream; they are
/// resolved from the KnowledgeDCE ingest map so existing certificate bytes
/// and keys stay unchanged. Every other row and domain uses
/// `Hosted::Certificate::Fresh` directly.
pub fn Fresh_Certificate(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,
) -> Vec<Hosted::Certificate::Problem> {
	let Snapshot = match Certificate_Uses_Derived(Certificate) {
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	Fresh_Certificate_With(Certificate, Root, Snapshot.as_ref())
}

/// Freshness verification with one caller-owned derived read snapshot shared
/// by every certificate row resolved in the operation.
pub fn Fresh_Certificate_With(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh_With(
		Certificate,
		Root,
		Resolve_Certificate_Row_With(Certificate, Root, Snapshot),
	)
}

/// The owning generator's digest resolver for certificate rows that are not
/// canonical tree digests: KnowledgeDCE's `Glob` rows are composite JSON
/// digests resolved from the KnowledgeDCE ingest map; every other row returns
/// `None` so the canonical `Hosted::Digest::Tree` verifier handles it.
///
/// Shared by `Fresh_Certificate` and `Hosted::Derivation::Drift::
/// Verify_Certificate_With` so gates and the provenance manifest use one
/// resolver.
pub fn Resolve_Certificate_Row(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,
) -> impl Fn(
	&Hosted::Certificate::DigestRow,

	&Path,
) -> Option<Result<(String, u64), String>>
+ Sync
+ 'static {
	let Snapshot = match Certificate_Uses_Derived(Certificate) {
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let Digests = Certificate_Digests(Certificate, Root);

	let Root = Root.to_path_buf();

	move |Row, _| {
		Resolve_Certificate_Digest(Row, &Digests, &Root, Snapshot.as_ref())
	}
}

/// The owning generator's digest resolver over a caller-owned derived read
/// snapshot shared by every row resolved in the operation.
pub fn Resolve_Certificate_Row_With<'a>(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&'a Path,

	Snapshot:Option<&'a Store::Derived::Read::Snapshot::Type>,
) -> impl Fn(
	&Hosted::Certificate::DigestRow,

	&Path,
) -> Option<Result<(String, u64), String>>
 + Sync
 + 'a {
	let Digests = Certificate_Digests(Certificate, Root);

	move |Row, _| Resolve_Certificate_Digest(Row, &Digests, Root, Snapshot)
}

fn Certificate_Digests(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,
) -> Option<std::collections::BTreeMap<String, String>> {
	match Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
		&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	{
		true => crate::KnowledgeDCE::Digest::Digests_Only(Root).ok(),

		false => None,
	}
}

fn Certificate_Uses_Derived(
	Certificate:&Hosted::Derivation::Certificate,
) -> bool {
	Certificate
		.Inputs
		.iter()
		.chain(Certificate.Outputs.iter())
		.any(|Row| Derived_Section_Path(&Row.Path))
}

fn Resolve_Certificate_Digest(
	Row:&Hosted::Certificate::DigestRow,

	Digests:&Option<std::collections::BTreeMap<String, String>>,

	Root:&Path,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Option<Result<(String, u64), String>> {
	if Row.Kind == "Glob" {
		return Digests
			.as_ref()?
			.get(&Row.Path)
			.map(|SHA| Ok((SHA.clone(), 0)));
	}

	if Row.Kind == "File" || Row.Kind == "Section" {
		if let Some(Value) = Section_Digest(Root, &Row.Path, Snapshot) {
			return Some(Value);
		}
	}

	None
}

/// Whether a declared path names a `Target/Knowledge.redb#Derived<Kind>`
/// section.
pub fn Derived_Section_Path(Path:&str) -> bool {
	Clean(Path).starts_with("Target/Knowledge.redb#Derived")
}

/// Open one derived read snapshot when the store file exists; `None` when it
/// is absent or cannot be opened so callers keep the per-kind error path.
pub fn Open_Derived_Snapshot(
	Root:&Path,
) -> Option<Store::Derived::Read::Snapshot::Type> {
	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	match Store.is_file() {
		true => Store::Derived::Read::Snapshot::Fn(&Store).ok(),

		false => None,
	}
}

/// Canonical digest of a `Target/Knowledge.redb#<Section>` input row whose
/// owning reader defines a stable section digest: the protocol fact, the
/// contribution fact, the Tauri configuration fact, the VS Code schema fact,
/// every typed `Store` family table named by a `<Family>.<Table>` selector,
/// the Editor row of the derivation plan table and the contribution graph's
/// typed store tables. Every other row falls through to the canonical
/// `Hosted::Digest::Tree` verifier.
fn Section_Digest(
	Root:&Path,

	Path:&str,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Option<Result<(String, u64), String>> {
	let Section = Path.strip_prefix("Target/Knowledge.redb#")?;

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Bytes = match Section {
		"Upstream.VSCodeProtocol" => {
			Store::Upstream::VSCodeProtocol::Canonical_Text(&Store)
				.map(String::into_bytes)
		},

		"Upstream.Contribution" => {
			Store::Upstream::Contribution::Value(&Store).and_then(|Value| {
				serde_json::to_vec(&Value).map_err(|Why| Why.to_string())
			})
		},

		"Upstream.TauriConfig" => {
			Store::Upstream::TauriConfig::Read(&Store).and_then(|Rows| {
				serde_json::to_vec(&Rows).map_err(|Why| Why.to_string())
			})
		},

		"Upstream.VSCodeSchema" => {
			Store::Upstream::VSCodeSchema::Read(&Store).and_then(|Fact| {
				serde_json::to_vec(&Fact).map_err(|Why| Why.to_string())
			})
		},

		_ if Section.starts_with("Build.Plan.") => {
			let ID = &Section["Build.Plan.".len()..];

			if ID.is_empty() {
				return None;
			}

			Store::Build::Plan::Read(&Store).and_then(|Rows| {
				let Selected:Vec<&Store::Build::Plan::Type> = Rows
					.iter()
					.filter(|Each| Each.ID.as_str() == ID)
					.collect();

				serde_json::to_vec(&Selected).map_err(|Why| Why.to_string())
			})
		},

		_ if Section.starts_with("Derived") => {
			let Name = &Section["Derived".len()..];

			let Some(Kind) = Store::Derived::Kind::All()
				.into_iter()
				.find(|Kind| Kind.Name() == Name)
			else {
				return None;
			};

			let Rows = match Snapshot {
				Some(Snapshot) => Snapshot.Read(Kind),

				None => Store::Derived::Read::Fn(&Store, Kind),
			};

			let Rows = match Rows {
				Ok(Rows) => Rows,

				Err(Why) => return Some(Err(Why)),
			};

			let mut Text = String::new();

			for Row in &Rows {
				Text.push_str(&Encode_Derived_Row(Row));

				Text.push('\n');
			}

			Ok(Text.into_bytes())
		},

		_ => match Family_Table(&Store, Section) {
			Some(Bytes) => Bytes,

			None => {
				let Tables =
					match crate::ContributionGraph::Facts::Store_Rows(Root) {
						Ok(Tables) => Tables,

						Err(Why) => return Some(Err(Why)),
					};

				let Some((_, Bytes)) =
					Tables.into_iter().find(|(Name, _)| *Name == Section)
				else {
					return None;
				};

				return Some(Ok((
					Hosted::Digest::Bytes::Fn(&Bytes),
					Bytes.len() as u64,
				)));
			},
		},
	};

	Some(Bytes.map(|Bytes| {
		(Hosted::Digest::Bytes::Fn(&Bytes), Bytes.len() as u64)
	}))
}

/// Canonical bytes of one typed `Store` family table named by its
/// `Target/Knowledge.redb#<Family>.<Table>` ledger selector: the JSON row
/// array its typed `Store::<Family>::<Table>::Read` reader returns, the
/// same canonical row encoding `ContributionGraph::Facts::Store_Rows` uses
/// for the contribution tables. `None` when the selector names no typed
/// family table resolved here.
fn Family_Table(Store:&Path, Section:&str) -> Option<Result<Vec<u8>, String>> {
	let Bytes = match Section {
		"Build.Freeze" => JSON_Rows(Store::Build::Freeze::Read(Store)),

		"Build.Lock" => JSON_Rows(Store::Build::Lock::Read(Store)),

		"Build.Plan" => JSON_Rows(Store::Build::Plan::Read(Store)),

		"Contract.Capability" => JSON_Rows(Store::Contract::Capability::Read(Store)),

		"Contract.Channel" => JSON_Rows(Store::Contract::Channel::Read(Store)),

		"Contract.Command" => JSON_Rows(Store::Contract::Command::Read(Store)),

		"Contract.Composition" => {
			JSON_Rows(Store::Contract::Composition::Read(Store))
		},

		"Contract.Condition" => JSON_Rows(Store::Contract::Condition::Read(Store)),

		"Contract.Proxy" => JSON_Rows(Store::Contract::Proxy::Read(Store)),

		"Contract.Route" => JSON_Rows(Store::Contract::Route::Read(Store)),

		"Contract.Schema" => JSON_Rows(Store::Contract::Schema::Read(Store)),

		"Contract.Selection" => JSON_Rows(Store::Contract::Selection::Read(Store)),

		"Contract.Service" => JSON_Rows(Store::Contract::Service::Read(Store)),

		"Flow.Connection" => JSON_Rows(Store::Flow::Connection::Read(Store)),

		"Flow.Hook" => JSON_Rows(Store::Flow::Hook::Read(Store)),

		"Flow.Rail" => JSON_Rows(Store::Flow::Rail::Read(Store)),

		"Interface.Boundary" => JSON_Rows(Store::Interface::Boundary::Read(Store)),

		"Interface.Extension" => JSON_Rows(Store::Interface::Extension::Read(Store)),

		"Interface.ExtensionPoint" => {
			JSON_Rows(Store::Interface::ExtensionPoint::Read(Store))
		},

		"Interface.Host" => JSON_Rows(Store::Interface::Host::Read(Store)),

		"Interface.Host.Declaration.Entry" => {
			JSON_Rows(Store::Interface::Host::Declaration::Entry::Read(Store))
		},

		"Inventory.Keybinding" => {
			JSON_Rows(Store::Inventory::Keybinding::Read(Store))
		},

		"Inventory.Menu" => JSON_Rows(Store::Inventory::Menu::Read(Store)),

		"Inventory.Surface" => JSON_Rows(Store::Inventory::Surface::Read(Store)),

		"Knowledge.Concept" => JSON_Rows(Store::Knowledge::Concept::Read(Store)),

		"Knowledge.Mined" => JSON_Rows(Store::Knowledge::Mined::Read(Store)),

		"Lifecycle.Event" => JSON_Rows(Store::Lifecycle::Event::Read(Store)),

		"Lifecycle.StateFamily" => {
			JSON_Rows(Store::Lifecycle::StateFamily::Read(Store))
		},

		"Lifecycle.Terminal" => JSON_Rows(Store::Lifecycle::Terminal::Read(Store)),

		"Projection.Column" => JSON_Rows(Store::Projection::Column::Read(Store)),

		"Projection.Consumer" => JSON_Rows(Store::Projection::Consumer::Read(Store)),

		"Projection.Filter" => JSON_Rows(Store::Projection::Filter::Read(Store)),

		"Projection.Index" => JSON_Rows(Store::Projection::Index::Read(Store)),

		"Projection.Listener" => JSON_Rows(Store::Projection::Listener::Read(Store)),

		"Projection.Requirement" => {
			JSON_Rows(Store::Projection::Requirement::Read(Store))
		},

		"Projection.Subscription" => {
			JSON_Rows(Store::Projection::Subscription::Read(Store))
		},

		"Projection.View" => JSON_Rows(Store::Projection::View::Read(Store)),

		"Upstream.Constant" => JSON_Rows(Store::Upstream::Constant::Read(Store)),

		"Upstream.EffectClaim" => {
			JSON_Rows(Store::Upstream::EffectClaim::Read(Store))
		},

		"Upstream.FactScan" => JSON_Rows(Store::Upstream::FactScan::Read(Store)),

		"Upstream.FactSnapshot" => {
			JSON_Rows(Store::Upstream::FactSnapshot::Read(Store))
		},

		"Upstream.LifecyclePhase" => {
			JSON_Rows(Store::Upstream::LifecyclePhase::Read(Store))
		},

		"Upstream.PromptLocation" => {
			JSON_Rows(Store::Upstream::PromptLocation::Read(Store))
		},

		"Upstream.VSCodeAPI" => JSON_Rows(Store::Upstream::VSCodeAPI::Read(Store)),

		"Upstream.VSCodeDTS" => JSON_Rows(Store::Upstream::VSCodeDTS::Read(Store)),

		"Upstream.VSCodeDTSSurface" => {
			JSON_Rows(Store::Upstream::VSCodeDTSSurface::Read(Store))
		},

		_ => return None,
	};

	Some(Bytes)
}

/// Canonical JSON bytes of one typed store row list.
fn JSON_Rows<T:serde::Serialize>(
	Rows:Result<Vec<T>, String>
) -> Result<Vec<u8>, String> {
	Rows.and_then(|Rows| serde_json::to_vec(&Rows).map_err(|Why| Why.to_string()))
}

/// Deterministic text encoding of one derived row for a stable section digest.
fn Encode_Derived_Row(Row:&Store::Derived::Row::Type) -> String {
	let mut Out = format!(
		"{}\t{}\t{}\t{}",
		Row.Kind.Name(),
		Row.Key,
		Row.Provenance,
		Row.Source_Digest
	);

	for Column in &Row.Values {
		Out.push('\t');

		Out.push_str(&Column.Name);

		Out.push('=');

		match &Column.Value {
			Store::Derived::Value::Enum::Text(Text) => Out.push_str(Text),

			Store::Derived::Value::Enum::Flag(Flag) => {
				Out.push_str(if *Flag { "true" } else { "false" })
			},

			Store::Derived::Value::Enum::Unsigned(Number) => {
				Out.push_str(&Number.to_string())
			},

			Store::Derived::Value::Enum::TextList(Items) => {
				Out.push_str(&Items.join("\u{1f}"))
			},
		}
	}

	Out
}

fn Symbolic(Path:&str) -> super::Model::Digest_Row::Struct {
	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),

		Kind:String::from("Symbolic"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	}
}

fn Missing(Path:&str) -> super::Model::Digest_Row::Struct {
	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),

		Kind:String::from("Missing"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	}
}

fn Pathish(Text:&str) -> bool { Text.contains('/') || Text.contains('.') }

pub fn Clean(Declared:&str) -> &str {
	let Trimmed = Declared.trim();

	match Trimmed.find(" (") {
		Some(At) => Trimmed[..At].trim(),

		None => Trimmed,
	}
}

/// Classify and digest one declared input.
pub fn Input(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {
	Input_With(Root, Declared, None)
}

/// Classify and digest one declared input, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Input_With(
	Root:&Path,

	Declared:&str,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> super::Model::Digest_Row::Struct {
	let Path = Clean(Declared);

	let Has_Glob = Path.contains('*') || Path.contains('?');

	if Path.is_empty()
		|| (!Pathish(Path) && !Has_Glob)
		|| (Path.contains(' ') && !Path.contains('/'))
	{
		return Symbolic(Path);
	}

	if Path.starts_with("Target/Knowledge.redb#") {
		if let Some(Ok((SHA, Bytes))) = Section_Digest(Root, Path, Snapshot) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("File"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	let Full = Root.join(Path);

	if Full.is_file() {
		if let Ok((SHA, Bytes)) = File(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("File"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Ok((SHA, Bytes)) = Directory(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("Directory"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	if Has_Glob {
		if let Ok((SHA, Bytes)) = Glob(Root, Path) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("Glob"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	match Pathish(Path) {
		true => Missing(Path),

		false => Symbolic(Path),
	}
}

/// Classify and digest one declared output.
pub fn Output(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {
	Output_With(Root, Declared, None)
}

/// Classify and digest one declared output, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Output_With(
	Root:&Path,

	Declared:&str,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> super::Model::Digest_Row::Struct {
	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match super::Contract::Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) =
		if Section && Path == "Target/Knowledge.redb" {
			match Section_Digest(Root, Declared, Snapshot) {
				Some(Ok((SHA, Bytes))) => ("Section", SHA, Bytes),

				_ => ("Missing", String::new(), 0),
			}
		} else if Full.is_file() {
		match File(&Full) {
			Ok((SHA, Bytes)) => {
				(
					match Section {
						true => "Section",

						false => "File",
					},
					SHA,
					Bytes,
				)
			},

			Err(_) => ("Missing", String::new(), 0),
		}
	} else if Full.is_dir() {
		match Directory(&Full) {
			Ok((SHA, Bytes)) => ("Directory", SHA, Bytes),

			Err(_) => ("Missing", String::new(), 0),
		}
	} else {
		("Missing", String::new(), 0)
	};

	super::Model::Digest_Row::Struct {
		Path:Declared.to_string(),

		Kind:Kind.to_string(),

		SHA256:SHA,

		Bytes,

		Policy:Policy.to_string(),
	}
}

/// SHA-256 over the declared input rows in declaration order, including
/// symbolic declarations (which carry no digest but still identify the
/// generator's input contract).
///
/// This is the input identity a stage cache records for a generator or
/// derivation whose inputs are declared in the typed registry ledger.
pub fn Declared_Inputs_Digest(Root:&Path, Declared:&[&str]) -> String {
	let Snapshot = match Declared
		.iter()
		.any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let Parts:Vec<String> = Declared
		.iter()
		.map(|Each| {
			let Row = Input_With(Root, Each, Snapshot.as_ref());

			format!("{}\t{}\t{}\t{}", Row.Path, Row.Kind, Row.SHA256, Row.Bytes)
		})
		.collect();

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// The recorded stage outputs of a declared output list: one `Output` row per
/// declared output in declaration order. A missing declared output is kept
/// with an empty digest so a partial or absent regeneration is recorded as
/// missing and the next probe returns `Output_Missing` instead of omitting
/// the declaration.
pub fn Declared_Outputs(
	Root:&Path,

	Declared:&[&str],
) -> Vec<Hosted::Stage::Cache::Output> {
	let Snapshot = match Declared
		.iter()
		.any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	Declared
		.iter()
		.map(|Each| {
			let Row = Output_With(Root, Each, Snapshot.as_ref());

			Hosted::Stage::Cache::Output {
				At:(*Each).to_string(),

				Digest:match Row.Kind.as_str() {
					"Missing" => String::new(),

					_ => Row.SHA256,
				},
			}
		})
		.collect()
}

/// Whether every recorded declared output still exists with its recorded
/// digest; an empty recorded list is `Missing` because it proves no output.
pub fn Declared_Outputs_Current(
	Root:&Path,

	Outputs:&[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Snapshot = match Outputs.iter().any(|Each| Derived_Section_Path(&Each.At))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let mut State = Hosted::Stage::Cache::Output_State::Current;

	for Each in Outputs {
		let Row = Output_With(Root, &Each.At, Snapshot.as_ref());

		if Row.Kind == "Missing" {
			return Hosted::Stage::Cache::Output_State::Missing;
		}

		if Row.SHA256 != Each.Digest {
			State = Hosted::Stage::Cache::Output_State::Changed;
		}
	}

	State
}

/// SHA-256 of the process configuration relevant to stage outputs: the sorted
/// `LAND_*` and `LandBuild*` environment variables plus the caller's explicit
/// `(name, value)` configuration pairs.
///
/// Cache location, cache gate and cache tuning variables (`Cache_Location`)
/// are excluded: they select where cached artifacts live or how much is kept,
/// never the bytes a stage produces, so worktrees and agents that share one
/// cache with different cache paths or limits still compute the same stage
/// identity.
///
/// Only a digest is recorded; no environment value is stored or printed.
pub fn Configuration_Digest(Configuration:&[(&str, &str)]) -> String {
	let mut Parts:Vec<String> = Configuration
		.iter()
		.map(|(Name, Value)| format!("{Name}={Value}"))
		.collect();

	let mut Environment:Vec<(String, String)> = std::env::vars_os()
		.filter_map(|(Name, Value)| {
			let Name = Name.to_string_lossy().into_owned();

			((Name.starts_with("LAND_") || Name.starts_with("LandBuild"))
				&& !Cache_Location(&Name))
				.then(|| (Name, Value.to_string_lossy().into_owned()))
		})
		.collect();

	Environment.sort();

	for (Name, Value) in Environment {
		Parts.push(format!("environment:{Name}={Value}"));
	}

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Whether an environment variable only selects where cached artifacts live,
/// whether caching is enabled, or cache tuning, and therefore never changes
/// the bytes a stage produces.
fn Cache_Location(Name:&str) -> bool {
	matches!(Name, "LAND_SHARED_CACHE" | "LAND_DERIVER_CACHE")
		|| [
			"LAND_STAGE_CACHE",
			"LAND_REACTOR_REST_CACHE",
			"LAND_REACTOR_FRONTEND_CACHE",
			"LAND_REACTOR_BUNDLE_CACHE",
			"LAND_REACTOR_EMIT_CACHE",
			"LAND_REACTOR_BUILD",
			"LAND_FACT_CACHE",
			"LAND_FACT_SCAN_THREADS",
		]
		.iter()
		.any(|Prefix| {
			Name == *Prefix
				|| Name
					.strip_prefix(Prefix)
					.is_some_and(|Rest| Rest.starts_with('_'))
		})
}
