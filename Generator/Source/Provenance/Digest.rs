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
//!   one ledger input/output. `Inputs(Root, Declared)` returns the same input
//!   rows for a declared list in declaration order. Inputs are `File`,
//!   `Directory`, `Glob`, `Missing` or `Symbolic`; outputs are `File`,
//!   `Directory`, `Section`, `Missing` and carry their `CheckedIn`/`BuildOnly`
//!   policy.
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
//! - `Section_Bytes(Root, Path, Snapshot)` is the canonical bytes encoder for
//!   `Target/Knowledge.redb#<Section>` selectors (derived row text, typed
//!   family-table JSON rows, upstream facts and build-plan rows); the section
//!   digest hashes exactly those bytes. `Read_Stage_Section(Root, Output)`
//!   returns the canonical bytes for a recorded section output row, and
//!   `Restore_Stage_Section(Root, Output, Bytes)` restores one
//!   `Target/Knowledge.redb#Derived<Kind>` output from verified cache bytes by
//!   decoding the canonical rows, requiring an exact re-encode round-trip,
//!   replacing the typed kind through `Store::Derived::Replace` and re-reading
//!   the section digest; any mismatch refuses the restore so the stage
//!   re-derives. Other section selectors stay local-verified.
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

use bbtree::unsync::BBTreeMap;

/// SHA-256 and byte length of one file.
pub fn File(Path: &Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::File(Path)
}

/// Digest one directory tree.
pub fn Directory(Dir: &Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::Directory(Dir)
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root: &Path, Pattern: &str) -> Result<(String, u64), String> {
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
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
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
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh_With(
		Certificate,
		Root,
		Resolve_Certificate_Row_With(Certificate, Root, Snapshot),
	)
}

/// The owning generator's digest resolver for certificate rows that are not
/// canonical tree digests: KnowledgeDCE's `Glob` rows are composite JSON
/// digests resolved from the KnowledgeDCE ingest map, and
/// `Target/Knowledge.redb#<Section>` rows resolve through `Section_Digest`
/// (store tables, contribution tables and derived sections); every other row
/// returns `None` so the canonical `Hosted::Digest::Tree` verifier handles it.
///
/// Shared by `Fresh_Certificate`,
/// `Hosted::Derivation::Drift::Declaration::Verify_With::Fn` and
/// `Hosted::Derivation::Drift::Certificate::Verify_Certificate_With::Fn` so
/// gates and the provenance manifest use one resolver.
pub fn Resolve_Certificate_Row(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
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
	Certificate: &Hosted::Derivation::Certificate,

	Root: &'a Path,

	Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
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
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
) -> Option<BBTreeMap<String, String>> {
	match Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
		&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	{
		true => crate::KnowledgeDCE::Digest::Digests_Only(Root).ok(),

		false => None,
	}
}

fn Certificate_Uses_Derived(
	Certificate: &Hosted::Derivation::Certificate,
) -> bool {
	Certificate
		.Inputs
		.iter()
		.chain(Certificate.Outputs.iter())
		.any(|Row| Derived_Section_Path(&Row.Path))
}

fn Resolve_Certificate_Digest(
	Row: &Hosted::Certificate::DigestRow,

	Digests: &Option<BBTreeMap<String, String>>,

	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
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
pub fn Derived_Section_Path(Path: &str) -> bool {
	Clean(Path).starts_with("Target/Knowledge.redb#Derived")
}

/// Open one derived read snapshot when the store file exists; `None` when it
/// is absent or cannot be opened so callers keep the per-kind error path.
pub fn Open_Derived_Snapshot(
	Root: &Path,
) -> Option<Store::Derived::Read::Snapshot::ReadSnapshotType> {
	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	match Store.is_file() {
		true => Store::Derived::Read::Snapshot::Fn(&Store).ok(),

		false => None,
	}
}

/// Canonical bytes of a `Target/Knowledge.redb#<Section>` selector whose
/// owning reader defines a stable section encoding: the protocol fact, the
/// contribution fact, the Tauri configuration fact, the VS Code schema fact,
/// every typed `Store` family table named by a `<Family>.<Table>` selector,
/// the Editor row of the derivation plan table and the contribution graph's
/// typed store tables. `None` when the selector names no such section.
///
/// The canonical bytes are both what `Section_Digest` hashes and the
/// content-addressed object payload the stage cache stores for a section
/// output; `Read_Stage_Section` and `Restore_Stage_Section` share this one
/// encoder.
pub fn Section_Bytes(
	Root: &Path,

	Path: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Option<Result<Vec<u8>, String>> {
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
				let Selected: Vec<&Store::Build::Plan::Type> =
					Rows.iter().filter(|Each| Each.ID.as_str() == ID).collect();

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

		_ => {
			match Family_Table(&Store, Section) {
				Some(Bytes) => Bytes,

				None => {
					let Tables =
						match crate::ContributionGraph::Facts::Store_Rows(Root)
						{
							Ok(Tables) => Tables,

							Err(Why) => return Some(Err(Why)),
						};

					let Some((_, Bytes)) =
						Tables.into_iter().find(|(Name, _)| *Name == Section)
					else {
						return None;
					};

					return Some(Ok(Bytes));
				},
			}
		},
	};

	Some(Bytes)
}

/// Canonical digest of a `Target/Knowledge.redb#<Section>` input row whose
/// owning reader defines a stable section digest: the protocol fact, the
/// contribution fact, the Tauri configuration fact, the VS Code schema fact,
/// every typed `Store` family table named by a `<Family>.<Table>` selector,
/// the Editor row of the derivation plan table and the contribution graph's
/// typed store tables. Every other row falls through to the canonical
/// `Hosted::Digest::Tree` verifier.
fn Section_Digest(
	Root: &Path,

	Path: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Option<Result<(String, u64), String>> {
	Section_Bytes(Root, Path, Snapshot).map(|Bytes| {
		Bytes.map(|Bytes| {
			(Hosted::Digest::Bytes::Fn(&Bytes), Bytes.len() as u64)
		})
	})
}

/// Canonical bytes of one typed `Store` family table named by its
/// `Target/Knowledge.redb#<Family>.<Table>` ledger selector: the JSON row
/// array its typed `Store::<Family>::<Table>::Read` reader returns, the
/// same canonical row encoding `ContributionGraph::Facts::Store_Rows` uses
/// for the contribution tables. `None` when the selector names no typed
/// family table resolved here.
fn Family_Table(
	Store: &Path,

	Section: &str,
) -> Option<Result<Vec<u8>, String>> {
	let Bytes = match Section {
		"Build.Freeze" => JSON_Rows(Store::Build::Freeze::Read(Store)),

		"Build.Lock" => JSON_Rows(Store::Build::Lock::Read(Store)),

		"Build.Plan" => JSON_Rows(Store::Build::Plan::Read(Store)),

		"Contract.Capability" => {
			JSON_Rows(Store::Contract::Capability::Read(Store))
		},

		"Contract.Channel" => JSON_Rows(Store::Contract::Channel::Read(Store)),

		"Contract.Command" => JSON_Rows(Store::Contract::Command::Read(Store)),

		"Contract.Composition" => {
			JSON_Rows(Store::Contract::Composition::Read(Store))
		},

		"Contract.Condition" => {
			JSON_Rows(Store::Contract::Condition::Read(Store))
		},

		"Contract.Proxy" => JSON_Rows(Store::Contract::Proxy::Read(Store)),

		"Contract.Route" => JSON_Rows(Store::Contract::Route::Read(Store)),

		"Contract.Schema" => JSON_Rows(Store::Contract::Schema::Read(Store)),

		"Contract.Selection" => {
			JSON_Rows(Store::Contract::Selection::Read(Store))
		},

		"Contract.Service" => JSON_Rows(Store::Contract::Service::Read(Store)),

		"Flow.Connection" => JSON_Rows(Store::Flow::Connection::Read(Store)),

		"Flow.Hook" => JSON_Rows(Store::Flow::Hook::Read(Store)),

		"Flow.Rail" => JSON_Rows(Store::Flow::Rail::Read(Store)),

		"Interface.Boundary" => {
			JSON_Rows(Store::Interface::Boundary::Read(Store))
		},

		"Interface.Extension" => {
			JSON_Rows(Store::Interface::Extension::Read(Store))
		},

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

		"Inventory.Surface" => {
			JSON_Rows(Store::Inventory::Surface::Read(Store))
		},

		"Knowledge.Concept" => {
			JSON_Rows(Store::Knowledge::Concept::Read(Store))
		},

		"Knowledge.Mined" => JSON_Rows(Store::Knowledge::Mined::Read(Store)),

		"Lifecycle.Event" => JSON_Rows(Store::Lifecycle::Event::Read(Store)),

		"Lifecycle.StateFamily" => {
			JSON_Rows(Store::Lifecycle::StateFamily::Read(Store))
		},

		"Lifecycle.Terminal" => {
			JSON_Rows(Store::Lifecycle::Terminal::Read(Store))
		},

		"Projection.Column" => {
			JSON_Rows(Store::Projection::Column::Read(Store))
		},

		"Projection.Consumer" => {
			JSON_Rows(Store::Projection::Consumer::Read(Store))
		},

		"Projection.Filter" => {
			JSON_Rows(Store::Projection::Filter::Read(Store))
		},

		"Projection.Index" => JSON_Rows(Store::Projection::Index::Read(Store)),

		"Projection.Listener" => {
			JSON_Rows(Store::Projection::Listener::Read(Store))
		},

		"Projection.Requirement" => {
			JSON_Rows(Store::Projection::Requirement::Read(Store))
		},

		"Projection.Subscription" => {
			JSON_Rows(Store::Projection::Subscription::Read(Store))
		},

		"Projection.View" => JSON_Rows(Store::Projection::View::Read(Store)),

		"Upstream.Constant" => {
			JSON_Rows(Store::Upstream::Constant::Read(Store))
		},

		"Upstream.EffectClaim" => {
			JSON_Rows(Store::Upstream::EffectClaim::Read(Store))
		},

		"Upstream.FactScan" => {
			JSON_Rows(Store::Upstream::FactScan::Read(Store))
		},

		"Upstream.FactSnapshot" => {
			JSON_Rows(Store::Upstream::FactSnapshot::Read(Store))
		},

		"Upstream.LifecyclePhase" => {
			JSON_Rows(Store::Upstream::LifecyclePhase::Read(Store))
		},

		"Upstream.PromptLocation" => {
			JSON_Rows(Store::Upstream::PromptLocation::Read(Store))
		},

		"Upstream.VSCodeAPI" => {
			JSON_Rows(Store::Upstream::VSCodeAPI::Read(Store))
		},

		"Upstream.VSCodeDTS" => {
			JSON_Rows(Store::Upstream::VSCodeDTS::Read(Store))
		},

		"Upstream.VSCodeDTSSurface" => {
			JSON_Rows(Store::Upstream::VSCodeDTSSurface::Read(Store))
		},

		_ => return None,
	};

	Some(Bytes)
}

/// Canonical JSON bytes of one typed store row list.
fn JSON_Rows<T: serde::Serialize>(
	Rows: Result<Vec<T>, String>,
) -> Result<Vec<u8>, String> {
	Rows.and_then(|Rows| {
		serde_json::to_vec(&Rows).map_err(|Why| Why.to_string())
	})
}

/// Deterministic text encoding of one derived row for a stable section digest.
fn Encode_Derived_Row(Row: &Store::Derived::Row::DerivedRowType) -> String {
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
			Store::Derived::Value::DerivedValueEnum::Text(Text) => {
				Out.push_str(Text)
			},

			Store::Derived::Value::DerivedValueEnum::Flag(Flag) => {
				Out.push_str(if *Flag { "true" } else { "false" })
			},

			Store::Derived::Value::DerivedValueEnum::Unsigned(Number) => {
				Out.push_str(&Number.to_string())
			},

			Store::Derived::Value::DerivedValueEnum::TextList(Items) => {
				Out.push_str(&Items.join("\u{1f}"))
			},
		}
	}

	Out
}

fn Symbolic(Path: &str) -> super::Model::Digest_Row::ModelDigest_RowRow {
	super::Model::Digest_Row::ModelDigest_RowRow {
		Path: Path.to_string(),

		Kind: String::from("Symbolic"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

fn Missing(Path: &str) -> super::Model::Digest_Row::ModelDigest_RowRow {
	super::Model::Digest_Row::ModelDigest_RowRow {
		Path: Path.to_string(),

		Kind: String::from("Missing"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

fn Pathish(Text: &str) -> bool { Text.contains('/') || Text.contains('.') }

pub fn Clean(Declared: &str) -> &str {
	let Trimmed = Declared.trim();

	match Trimmed.find(" (") {
		Some(At) => Trimmed[..At].trim(),

		None => Trimmed,
	}
}

/// Classify and digest one declared input.
pub fn Input(
	Root: &Path,

	Declared: &str,
) -> super::Model::Digest_Row::ModelDigest_RowRow {
	Input_With(Root, Declared, None)
}

/// Classify and digest every declared input in declaration order.
pub fn Inputs(
	Root: &Path,

	Declared: &[&str],
) -> Vec<super::Model::Digest_Row::ModelDigest_RowRow> {
	Declared.iter().map(|Each| Input(Root, *Each)).collect()
}

/// Classify and digest one declared input, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Input_With(
	Root: &Path,

	Declared: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> super::Model::Digest_Row::ModelDigest_RowRow {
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
			return super::Model::Digest_Row::ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	let Full = Root.join(Path);

	if Full.is_file() {
		if let Ok((SHA, Bytes)) = File(&Full) {
			return super::Model::Digest_Row::ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Ok((SHA, Bytes)) = Directory(&Full) {
			return super::Model::Digest_Row::ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("Directory"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Has_Glob {
		if let Ok((SHA, Bytes)) = Glob(Root, Path) {
			return super::Model::Digest_Row::ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("Glob"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	match Pathish(Path) {
		true => Missing(Path),

		false => Symbolic(Path),
	}
}

/// Classify and digest one declared output.
pub fn Output(
	Root: &Path,

	Declared: &str,
) -> super::Model::Digest_Row::ModelDigest_RowRow {
	Output_With(Root, Declared, None)
}

/// Classify and digest one declared output, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Output_With(
	Root: &Path,

	Declared: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> super::Model::Digest_Row::ModelDigest_RowRow {
	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match super::Contract::Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) = if Section && Path == "Target/Knowledge.redb" {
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

	super::Model::Digest_Row::ModelDigest_RowRow {
		Path: Declared.to_string(),

		Kind: Kind.to_string(),

		SHA256: SHA,

		Bytes,

		Policy: Policy.to_string(),
	}
}

/// One run's memoized provenance digest session.
///
/// A session computes each declared input, output, section, file, directory,
/// glob and certificate row digest at most once, so the manifest build,
/// certificate freshness check and manifest comparison of one provenance
/// operation share one walk of the tree and one read of each derived section.
/// A session is scoped to one read-only operation over one `Store::Derived`
/// snapshot: its own maps persist nothing, so a changed byte is always
/// observed by the next session. File digests delegate to the persistent
/// metadata-validated `Hosted::Derivation::Incremental::File_Digest_With`
/// owner rooted at the shared scan-cache family directory when the shared
/// cache is enabled (the stamp validates every reuse), and the session binds
/// the shared `Hosted::Scan` persistent cache so directory manifests and
/// parsed metadata reuse across runs. Mutex-backed maps keep the session
/// `Sync` for the bounded parallel manifest and check pools.
pub struct Session<'a> {
	Root: &'a Path,

	Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Persistent: Option<Hosted::Derivation::Incremental::Policy>,

	Inputs: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<
			String,
			super::Model::Digest_Row::ModelDigest_RowRow,
		>,
	>,

	Outputs: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<
			String,
			super::Model::Digest_Row::ModelDigest_RowRow,
		>,
	>,

	Files: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<String, Option<(String, u64)>>,
	>,

	Directories: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<String, Option<(String, u64)>>,
	>,

	Globs: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<String, Option<(String, u64)>>,
	>,

	Sections: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<
			String,
			Option<Result<(String, u64), String>>,
		>,
	>,

	Certificate_Rows: std::sync::Mutex<
		bbtree::unsync::BBTreeMap<
			String,
			Option<Result<(String, u64), String>>,
		>,
	>,

	Knowledge_DCE: std::sync::OnceLock<Option<BBTreeMap<String, String>>>,
}

fn Lock<T>(Value: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(|Each| Each.into_inner())
}

fn Certificate_Row_Path(Row: &Hosted::Certificate::DigestRow) -> &str {
	if Row.Kind == "Section" {
		Row.Path
			.split_once('#')
			.map(|(Path, _)| Path)
			.unwrap_or(Row.Path.as_str())
	} else {
		Row.Path.as_str()
	}
}

impl<'a> Session<'a> {
	/// Start one session over `Root` and one derived read snapshot.
	pub fn New(
		Root: &'a Path,

		Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
	) -> Self {
		Hosted::Scan::Cache::Bind(Root);

		let Persistent = match Hosted::Cache::Enabled::Fn() {
			true => {
				Some(Hosted::Derivation::Incremental::Policy::With_Root(
					Hosted::Cache::Layout::Resolve(
						Root,
						Hosted::Cache::Layout::Kind::Scan,
					),
				))
			},

			false => None,
		};

		Session {
			Root,

			Snapshot,

			Persistent,

			Inputs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Outputs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Files: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Directories: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Globs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Sections: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Certificate_Rows: std::sync::Mutex::new(
				bbtree::unsync::BBTreeMap::new(),
			),

			Knowledge_DCE: std::sync::OnceLock::new(),
		}
	}

	/// The root this session reads.
	pub fn Root(&self) -> &Path { self.Root }

	fn File_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Files).get(&Key) {
			return Found.clone();
		}

		let Value = match &self.Persistent {
			Some(Policy) => {
				Hosted::Derivation::Incremental::File_Digest_With(Policy, Full)
					.ok()
			},

			None => {
				match File(Full) {
					Ok((SHA, Bytes)) => Some((SHA, Bytes)),

					Err(_) => None,
				}
			},
		};

		Lock(&self.Files).insert(Key, Value.clone());

		Value
	}

	fn Directory_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Directories).get(&Key) {
			return Found.clone();
		}

		let Value = match Directory(Full) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Directories).insert(Key, Value.clone());

		Value
	}

	fn Glob_Digest(&self, Pattern: &str) -> Option<(String, u64)> {
		if let Some(Found) = Lock(&self.Globs).get(Pattern) {
			return Found.clone();
		}

		let Value = match Glob(self.Root, Pattern) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Globs).insert(Pattern.to_string(), Value.clone());

		Value
	}

	fn Section_Digest(
		&self,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		if let Some(Found) = Lock(&self.Sections).get(Selector) {
			return Found.clone();
		}

		let Value = Section_Digest(self.Root, Selector, self.Snapshot);

		Lock(&self.Sections).insert(Selector.to_string(), Value.clone());

		Value
	}

	/// Classify and digest one declared input, memoized for this session.
	pub fn Input(
		&self,

		Declared: &str,
	) -> super::Model::Digest_Row::ModelDigest_RowRow {
		let Path = Clean(Declared).to_string();

		if let Some(Found) = Lock(&self.Inputs).get(&Path) {
			return Found.clone();
		}

		let Row = self.Compute_Input(&Path);

		Lock(&self.Inputs).insert(Path, Row.clone());

		Row
	}

	fn Compute_Input(
		&self,

		Path: &str,
	) -> super::Model::Digest_Row::ModelDigest_RowRow {
		let Has_Glob = Path.contains('*') || Path.contains('?');

		if Path.is_empty()
			|| (!Pathish(Path) && !Has_Glob)
			|| (Path.contains(' ') && !Path.contains('/'))
		{
			return Symbolic(Path);
		}

		if Path.starts_with("Target/Knowledge.redb#") {
			if let Some(Ok((SHA, Bytes))) = self.Section_Digest(Path) {
				return super::Model::Digest_Row::ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("File"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		let Full = self.Root.join(Path);

		if Full.is_file() {
			if let Some((SHA, Bytes)) = self.File_Digest(&Full) {
				return super::Model::Digest_Row::ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("File"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		if Full.is_dir() {
			if let Some((SHA, Bytes)) = self.Directory_Digest(&Full) {
				return super::Model::Digest_Row::ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("Directory"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		if Has_Glob {
			if let Some((SHA, Bytes)) = self.Glob_Digest(Path) {
				return super::Model::Digest_Row::ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("Glob"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		match Pathish(Path) {
			true => Missing(Path),

			false => Symbolic(Path),
		}
	}

	/// Classify and digest one declared output, memoized for this session.
	pub fn Output(
		&self,

		Declared: &str,
	) -> super::Model::Digest_Row::ModelDigest_RowRow {
		if let Some(Found) = Lock(&self.Outputs).get(Declared) {
			return Found.clone();
		}

		let Row = self.Compute_Output(Declared);

		Lock(&self.Outputs).insert(Declared.to_string(), Row.clone());

		Row
	}

	fn Compute_Output(
		&self,

		Declared: &str,
	) -> super::Model::Digest_Row::ModelDigest_RowRow {
		let (Path, Section) = match Declared.split_once('#') {
			Some((Path, _)) => (Path, true),

			None => (Declared, false),
		};

		let Policy = match super::Contract::Is_Build_Only(Path) {
			true => "BuildOnly",

			false => "CheckedIn",
		};

		let Full = self.Root.join(Path);

		let (Kind, SHA, Bytes) = if Section && Path == "Target/Knowledge.redb" {
			match self.Section_Digest(Declared) {
				Some(Ok((SHA, Bytes))) => ("Section", SHA, Bytes),

				_ => ("Missing", String::new(), 0),
			}
		} else if Full.is_file() {
			match self.File_Digest(&Full) {
				Some((SHA, Bytes)) => {
					(
						match Section {
							true => "Section",

							false => "File",
						},
						SHA,
						Bytes,
					)
				},

				None => ("Missing", String::new(), 0),
			}
		} else if Full.is_dir() {
			match self.Directory_Digest(&Full) {
				Some((SHA, Bytes)) => ("Directory", SHA, Bytes),

				None => ("Missing", String::new(), 0),
			}
		} else {
			("Missing", String::new(), 0)
		};

		super::Model::Digest_Row::ModelDigest_RowRow {
			Path: Declared.to_string(),

			Kind: Kind.to_string(),

			SHA256: SHA,

			Bytes,

			Policy: Policy.to_string(),
		}
	}

	fn Knowledge_DCE_Digests(&self) -> Option<&BBTreeMap<String, String>> {
		self.Knowledge_DCE
			.get_or_init(|| {
				crate::KnowledgeDCE::Digest::Digests_Only(self.Root).ok()
			})
			.as_ref()
	}

	fn Certificate_Uses_Knowledge_DCE(
		Certificate: &Hosted::Derivation::Certificate,
	) -> bool {
		Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
			&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	}

	/// The owning generator's digest resolver for one certificate row,
	/// memoized for this session. `None` falls through to
	/// `Hosted::Certificate`'s canonical verifier so missing, empty-glob and
	/// unreadable findings keep their exact codes and messages.
	pub fn Certificate_Row(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> Option<Result<(String, u64), String>> {
		let DCE = Self::Certificate_Uses_Knowledge_DCE(Certificate);

		let Key = format!(
			"{}\u{1f}{}\u{1f}{}",
			if DCE { "dce" } else { "canonical" },
			Row.Kind,
			Row.Path
		);

		if let Some(Found) = Lock(&self.Certificate_Rows).get(&Key) {
			return Found.clone();
		}

		let Value = self.Compute_Certificate_Row(DCE, Row);

		Lock(&self.Certificate_Rows).insert(Key, Value.clone());

		Value
	}

	fn Compute_Certificate_Row(
		&self,

		DCE: bool,

		Row: &Hosted::Certificate::DigestRow,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "Glob" {
			if DCE {
				return self
					.Knowledge_DCE_Digests()?
					.get(&Row.Path)
					.map(|SHA| Ok((SHA.clone(), 0)));
			}

			return match self.Glob_Digest(&Row.Path) {
				Some((SHA, Bytes)) if !SHA.is_empty() => Some(Ok((SHA, Bytes))),

				_ => None,
			};
		}

		if Row.Kind == "File" || Row.Kind == "Section" {
			if let Some(Value) = self.Section_Digest(&Row.Path) {
				return Some(Value);
			}

			if Row.Kind == "File" {
				let Full = self.Root.join(&Row.Path);

				if Full.is_file() {
					return self.File_Digest(&Full).map(Ok);
				}
			}

			return None;
		}

		if Row.Kind == "Directory" {
			let Full = self.Root.join(&Row.Path);

			if Full.is_dir() {
				return self.Directory_Digest(&Full).map(Ok);
			}

			return None;
		}

		None
	}

	fn Certificate_Row_State(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> (&'static str, String, u64) {
		if let Some(Custom) = self.Certificate_Row(Certificate, Row) {
			return match Custom {
				Ok((SHA, Bytes)) => ("Current", SHA, Bytes),

				Err(Why) => {
					(
						"Unreadable",
						Hosted::Stage::Digest_Parts(&[
							"land.provenance-certificate-error/1",
							Why.as_str(),
						]),
						0,
					)
				},
			};
		}

		match Row.Kind.as_str() {
			"File" | "Section" => {
				let Full = self.Root.join(Certificate_Row_Path(Row));

				match std::fs::metadata(&Full) {
					Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
						("Missing", String::new(), 0)
					},

					_ => {
						match self.File_Digest(&Full) {
							Some((SHA, Bytes)) => ("Current", SHA, Bytes),

							None => {
								let Lossy = Full.to_string_lossy();

								(
									"Unreadable",
									Hosted::Stage::Digest_Parts(&[
										"land.provenance-certificate-error/1",
										Lossy.as_ref(),
									]),
									0,
								)
							},
						}
					},
				}
			},

			"Directory" => {
				let Full = self.Root.join(&Row.Path);

				if !Full.is_dir() {
					return ("Missing", String::new(), 0);
				}

				match self.Directory_Digest(&Full) {
					Some((SHA, Bytes)) => ("Current", SHA, Bytes),

					None => {
						let Lossy = Full.to_string_lossy();

						(
							"Unreadable",
							Hosted::Stage::Digest_Parts(&[
								"land.provenance-certificate-error/1",
								Lossy.as_ref(),
							]),
							0,
						)
					},
				}
			},

			"Glob" => {
				match self.Glob_Digest(&Row.Path) {
					Some((SHA, _)) if SHA.is_empty() => {
						("Empty", String::new(), 0)
					},

					Some((SHA, Bytes)) => ("Current", SHA, Bytes),

					None => {
						(
							"Unreadable",
							Hosted::Stage::Digest_Parts(&[
								"land.provenance-certificate-error/1",
								Row.Path.as_str(),
							]),
							0,
						)
					},
				}
			},

			_ => ("Recorded", Row.SHA256.clone(), Row.Bytes),
		}
	}

	/// Merkle root over the current state of one certificate input or output
	/// section: each leaf records the certificate row identity plus the
	/// session's current digest (or its deterministic missing/unreadable
	/// state), so an unchanged section keeps its exact root and a changed
	/// byte, path, kind, policy or read state changes it.
	pub fn Certificate_Section_Root(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Rows: &[Hosted::Certificate::DigestRow],
	) -> String {
		let Current: Vec<super::Model::Digest_Row::ModelDigest_RowRow> = Rows
			.iter()
			.map(|Row| {
				let (State, SHA, Bytes) =
					self.Certificate_Row_State(Certificate, Row);

				super::Model::Digest_Row::ModelDigest_RowRow {
					Path: Row.Path.clone(),

					Kind: format!("{}\u{1f}{State}", Row.Kind),

					SHA256: SHA,

					Bytes,

					Policy: Row.Policy.clone(),
				}
			})
			.collect();

		super::Merkle::Root(&Current)
	}
}

/// `Fresh_Certificate_With` over one shared digest session: rows the session
/// resolves (files, directories, non-empty globs, derived sections and the
/// KnowledgeDCE composite globs) are served from its memo; every other row
/// falls through to `Hosted::Certificate::Fresh_With`'s canonical verifier,
/// preserving exact problem codes and details.
pub fn Fresh_Certificate_Session(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Session: &Session<'_>,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh_With(Certificate, Root, |Row, _| {
		Session.Certificate_Row(Certificate, Row)
	})
}

/// SHA-256 over the declared input rows in declaration order, including
/// symbolic declarations (which carry no digest but still identify the
/// generator's input contract).
///
/// This is the input identity a stage cache records for a generator or
/// derivation whose inputs are declared in the typed registry ledger.
pub fn Declared_Inputs_Digest(Root: &Path, Declared: &[&str]) -> String {
	let Snapshot = match Declared.iter().any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let Parts: Vec<String> = Declared
		.iter()
		.map(|Each| {
			let Row = Input_With(Root, Each, Snapshot.as_ref());

			format!("{}\t{}\t{}\t{}", Row.Path, Row.Kind, Row.SHA256, Row.Bytes)
		})
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// The recorded stage outputs of a declared output list: one `Output` row per
/// declared output in declaration order. A missing declared output is kept
/// with an empty digest so a partial or absent regeneration is recorded as
/// missing and the next probe returns `Output_Missing` instead of omitting
/// the declaration.
pub fn Declared_Outputs(
	Root: &Path,

	Declared: &[&str],
) -> Vec<Hosted::Stage::Cache::Output> {
	let Snapshot = match Declared.iter().any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	Declared
		.iter()
		.map(|Each| {
			let Row = Output_With(Root, Each, Snapshot.as_ref());

			Hosted::Stage::Cache::Output {
				At: (*Each).to_string(),

				Digest: match Row.Kind.as_str() {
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
	Root: &Path,

	Outputs: &[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Snapshot =
		match Outputs.iter().any(|Each| Derived_Section_Path(&Each.At)) {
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

/// Canonical section bytes for one recorded stage output row when the row
/// names a `Target/Knowledge.redb#<Section>` selector; `None` for file,
/// file-section, directory and virtual rows.
pub fn Read_Stage_Section(
	Root: &Path,

	Output: &Hosted::Stage::Cache::Output,
) -> Option<Vec<u8>> {
	if !Output.At.starts_with("Target/Knowledge.redb#") {
		return None;
	}

	Section_Bytes(Root, &Output.At, None).and_then(Result::ok)
}

/// Restore one recorded `Target/Knowledge.redb#Derived<Kind>` section output
/// from verified canonical section bytes.
///
/// Decodes the canonical row text back into typed `Store::Derived::Row` rows,
/// requires the decoded rows to re-encode to exactly `Bytes` (so an ambiguous
/// or lossy text encoding is refused instead of reused), replaces the whole
/// kind through `Store::Derived::Replace`, and re-reads the section digest to
/// require equality with `Output.Digest`. Any failure returns `false` so the
/// stage misses and re-derives. Other section selectors (family tables,
/// upstream facts and build-plan selectors) have no typed restore hook here
/// and stay local-verified.
pub fn Restore_Stage_Section(
	Root: &Path,

	Output: &Hosted::Stage::Cache::Output,

	Bytes: &[u8],
) -> bool {
	if Hosted::Digest::Bytes::Fn(Bytes) != Output.Digest {
		return false;
	}

	let Some(Section) = Output.At.strip_prefix("Target/Knowledge.redb#") else {
		return false;
	};

	let Some(Name) = Section.strip_prefix("Derived") else {
		return false;
	};

	if let Some(Ok(Current)) = Section_Bytes(Root, &Output.At, None) {
		if Hosted::Digest::Bytes::Fn(&Current) == Output.Digest {
			return false;
		}
	}

	let Some(Kind) = Store::Derived::Kind::All()
		.into_iter()
		.find(|Kind| Kind.Name() == Name)
	else {
		return false;
	};

	let Some(Rows) = Decode_Derived_Rows(Kind, Bytes) else {
		return false;
	};

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store.parent() {
		if std::fs::create_dir_all(Parent).is_err() {
			return false;
		}
	}

	if Store::Derived::Replace::Fn(&Store, Kind, &Rows).is_err() {
		return false;
	}

	match Section_Bytes(Root, &Output.At, None) {
		Some(Ok(Current)) => {
			Hosted::Digest::Bytes::Fn(&Current) == Output.Digest
		},

		_ => false,
	}
}

/// Decode canonical `Encode_Derived_Row` lines back into typed rows for one
/// kind; requires the decoded rows to re-encode to exactly `Bytes`.
fn Decode_Derived_Rows(
	Kind: Store::Derived::Kind::DerivedKindEnum,

	Bytes: &[u8],
) -> Option<Vec<Store::Derived::Row::DerivedRowType>> {
	if Bytes.is_empty() {
		return Some(Vec::new());
	}

	let Text = std::str::from_utf8(Bytes).ok()?;

	let Body = Text.strip_suffix('\n')?;

	let Schema = Store::Derived::Schema::For::Fn(Kind);

	let mut Rows: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Line in Body.split('\n') {
		let Fields: Vec<&str> = Line.split('\t').collect();

		if Fields.len() < 4 || Fields[0] != Kind.Name() {
			return None;
		}

		let mut Values: Vec<Store::Derived::Column::DerivedColumn> = Vec::new();

		for Field in &Fields[4..] {
			let (Name, Raw) = Field.split_once('=')?;

			let Declared = Schema.Find(Name)?;

			if Declared.Shapes.len() != 1 {
				return None;
			}

			let Value = match Declared.Shapes[0] {
				Store::Derived::Schema::Shape::SchemaShapeEnum::Text => {
					Store::Derived::Value::DerivedValueEnum::Text(
						Raw.to_string(),
					)
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::Flag => {
					Store::Derived::Value::DerivedValueEnum::Flag(match Raw {
						"true" => true,

						"false" => false,

						_ => return None,
					})
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::Unsigned => {
					Store::Derived::Value::DerivedValueEnum::Unsigned(
						Raw.parse().ok()?,
					)
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::TextList => {
					Store::Derived::Value::DerivedValueEnum::TextList(match Raw
						.is_empty()
					{
						true => Vec::new(),

						false => {
							Raw.split('\u{1f}').map(String::from).collect()
						},
					})
				},
			};

			Values.push(Store::Derived::Column::DerivedColumn {
				Name: Name.to_string(),

				Value,
			});
		}

		let Row = Store::Derived::Row::DerivedRowType {
			Kind,

			Key: Fields[1].to_string(),

			Values,

			Provenance: Fields[2].to_string(),

			Source_Digest: Fields[3].to_string(),
		};

		Row.Validate().ok()?;

		Schema.Validate(&Row).ok()?;

		Rows.push(Row);
	}

	let mut Encoded = String::new();

	for Row in &Rows {
		Encoded.push_str(&Encode_Derived_Row(Row));

		Encoded.push('\n');
	}

	(Encoded.as_bytes() == Bytes).then_some(Rows)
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
pub fn Configuration_Digest(Configuration: &[(&str, &str)]) -> String {
	let mut Parts: Vec<String> = Configuration
		.iter()
		.map(|(Name, Value)| format!("{Name}={Value}"))
		.collect();

	let mut Environment: Vec<(String, String)> =
		Hosted::Environment::Read::Variables_OS()
			.into_iter()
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

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Whether an environment variable only selects where cached artifacts live,
/// whether caching is enabled, or cache tuning, and therefore never changes
/// the bytes a stage produces.
fn Cache_Location(Name: &str) -> bool {
	const FIXED: &[&str] = &[
		"LAND_SHARED_CACHE",
		"LAND_DERIVER_CACHE",
		"LAND_DERIVER_CACHE_DIR",
		"LAND_REACTOR_BUILD",
		"LAND_FACT_CACHE",
		"LAND_FACT_CACHE_DIR",
		"LAND_FACT_SCAN_THREADS",
	];

	// The family directory overrides and limits prefixes are owned by
	// `Hosted::Cache::Layout`, so a new cache family can never drift out of the
	// configuration-digest exclusion list.
	let Layout_Prefixes = Hosted::Cache::Layout::All()
		.iter()
		.flat_map(|Kind| [Kind.Limits_Prefix(), Kind.Override_Env()])
		.flatten();

	FIXED.iter().copied().chain(Layout_Prefixes).any(|Prefix| {
		Name == Prefix
			|| Name
				.strip_prefix(Prefix)
				.is_some_and(|Rest| Rest.starts_with('_'))
	})
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
		static NEXT: std::sync::atomic::AtomicUsize =
			std::sync::atomic::AtomicUsize::new(0);

		let Temp = TestSupport::Scratch::Temp::Fn(
			"land-provenance-section",
			&format!(
				"{Label}-{}",
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			),
		);

		std::fs::create_dir_all(Temp.Root.join("Target"))
			.expect("create temporary root");

		Temp
	}

	fn Row(
		Key: &str,

		Authority: &str,

		Channels: Vec<&str>,

		Deleted: u64,
	) -> Store::Derived::Row::DerivedRowType {
		Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

			Key: Key.to_string(),

			Values: vec![
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Authority"),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Authority.to_string(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Channels"),

					Value: Store::Derived::Value::DerivedValueEnum::TextList(
						Channels.into_iter().map(String::from).collect(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: String::from("Deleted"),

					Value: Store::Derived::Value::DerivedValueEnum::Unsigned(
						Deleted,
					),
				},
			],

			Provenance: String::from("test@1"),

			Source_Digest: String::new(),
		}
	}

	#[test]
	fn SectionBytesRoundTripRestoresDerivedKindAndRejectsInvalidBytes() {
		let Temp = Temp("restore");

		let Root = &Temp.Root;

		let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Rows = vec![
			Row("Authority", "Fixture", vec!["alpha", "beta"], 7),
			Row("Second", "Other", Vec::new(), 0),
		];

		Store::Derived::Replace::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			&Rows,
		)
		.expect("seed state authority rows");

		let At = "Target/Knowledge.redb#DerivedStateAuthority";

		let Bytes = Section_Bytes(Root, At, None)
			.expect("section selector")
			.expect("section bytes");

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Output = Hosted::Stage::Cache::Output {
			At: At.to_string(),

			Digest: Digest.clone(),
		};

		assert_eq!(
			Read_Stage_Section(Root, &Output).as_deref(),
			Some(Bytes.as_slice())
		);

		// Clearing the kind changes the section; restore brings back the exact
		// canonical bytes and typed rows.
		Store::Derived::Replace::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			&[],
		)
		.expect("clear state authority rows");

		assert_ne!(
			Section_Bytes(Root, At, None)
				.expect("cleared selector")
				.expect("cleared bytes"),
			Bytes
		);

		assert!(Restore_Stage_Section(Root, &Output, &Bytes));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			)
			.expect("restored rows"),
			Rows
		);

		assert_eq!(
			Read_Stage_Section(Root, &Output).as_deref(),
			Some(Bytes.as_slice())
		);

		// A digest mismatch never touches the store.
		let Mutated =
			b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Tampered\n"
				.to_vec();

		assert!(!Restore_Stage_Section(Root, &Output, &Mutated));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			)
			.expect("rows unchanged"),
			Rows
		);

		// Bytes that hash to their own digest but fail the typed decode or
		// re-encode round-trip are refused and leave the store unchanged.
		let Invalid =
			b"StateAuthority\tAuthority\tprovenance\t\tUndeclared=Value\n"
				.to_vec();

		let Invalid_Output = Hosted::Stage::Cache::Output {
			At: At.to_string(),

			Digest: Hosted::Digest::Bytes::Fn(&Invalid),
		};

		assert!(!Restore_Stage_Section(Root, &Invalid_Output, &Invalid));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			)
			.expect("rows still unchanged"),
			Rows
		);

		// Non-derived selectors and unknown kinds have no typed restore hook.
		let Family = Hosted::Stage::Cache::Output {
			At: String::from("Target/Knowledge.redb#Contract.Command"),

			Digest: Digest.clone(),
		};

		assert!(!Restore_Stage_Section(Root, &Family, &Bytes));

		let Unknown = Hosted::Stage::Cache::Output {
			At: String::from("Target/Knowledge.redb#DerivedNoSuchKind"),

			Digest: Digest.clone(),
		};

		assert!(!Restore_Stage_Section(Root, &Unknown, &Bytes));

		let File_Section = Hosted::Stage::Cache::Output {
			At: String::from("Element/Other.ts#Section"),

			Digest: Digest.clone(),
		};

		assert!(Read_Stage_Section(Root, &File_Section).is_none());

		// A fresh worktree root without a store is created and published on
		// restore, then re-read to the same section digest.
		let Fresh = Temp("fresh");

		assert!(Restore_Stage_Section(&Fresh.Root, &Output, &Bytes));

		assert_eq!(
			Section_Bytes(&Fresh.Root, At, None)
				.expect("fresh selector")
				.expect("fresh bytes"),
			Bytes
		);
	}

	#[test]
	fn DecodeRefusesAmbiguousMultiShapeColumnsAndNonCanonicalText() {
		// FeatureGraph declares Reactor with both Text and Flag shapes; its
		// canonical text is ambiguous and must be refused rather than guessed.
		let Row = Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::FeatureGraph,

			Key: String::from("Node"),

			Values: vec![Store::Derived::Column::DerivedColumn {
				Name: String::from("Reactor"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("true"),
				),
			}],

			Provenance: String::from("test@1"),

			Source_Digest: String::new(),
		};

		let Text = format!("{}\n", Encode_Derived_Row(&Row));

		assert!(
			Decode_Derived_Rows(
				Store::Derived::Kind::DerivedKindEnum::FeatureGraph,
				Text.as_bytes(),
			)
			.is_none()
		);

		// A value containing a tab splits into an undeclared column and fails
		// the exact re-encode round-trip.
		let Tabbed = Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

			Key: String::from("Authority"),

			Values: vec![Store::Derived::Column::DerivedColumn {
				Name: String::from("Authority"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("alpha\tNotAColumn=1"),
				),
			}],

			Provenance: String::from("test@1"),

			Source_Digest: String::new(),
		};

		let Text = format!("{}\n", Encode_Derived_Row(&Tabbed));

		assert!(
			Decode_Derived_Rows(
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
				Text.as_bytes(),
			)
			.is_none()
		);

		// Non-canonical text (wrong kind label, missing trailing newline) is
		// refused too.
		assert!(
			Decode_Derived_Rows(
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
				b"Other\tAuthority\ttest@1\t\tAuthority=x\n",
			)
			.is_none()
		);

		assert!(
			Decode_Derived_Rows(
				Store::Derived::Kind::DerivedKindEnum::StateAuthority,
				b"StateAuthority\tAuthority\ttest@1\t\tAuthority=x",
			)
			.is_none()
		);
	}

	#[test]
	fn SessionFreshnessMatchesCanonicalFreshnessForUnchangedChangedAndRemovedRows()
	 {
		let Temp = Temp("session-fresh");

		let Root = &Temp.Root;

		std::fs::create_dir_all(Root.join("Inputs/Tree"))
			.expect("create input tree");

		std::fs::write(Root.join("Inputs/One.txt"), "one\n")
			.expect("write one");

		std::fs::write(Root.join("Inputs/Tree/Two.txt"), "two\n")
			.expect("write two");

		std::fs::write(Root.join("Outputs.txt"), "out\n")
			.expect("write output");

		let Inputs = vec![
			Hosted::Certificate::DigestRow::From_File(Root, "Inputs/One.txt")
				.expect("file row"),
			Hosted::Certificate::DigestRow::From_Directory(Root, "Inputs/Tree")
				.expect("directory row"),
			Hosted::Certificate::DigestRow::From_Glob(Root, "Inputs/*.txt")
				.expect("glob row"),
		];

		let Outputs = vec![
			Hosted::Certificate::DigestRow::From_File(Root, "Outputs.txt")
				.expect("output row")
				.With_Policy("CheckedIn"),
		];

		let Certificate = Hosted::Derivation::Certificate {
			Schema: Hosted::Certificate::Schema.to_string(),

			Machine: Hosted::Derivation::MachineVersion.to_string(),

			Domain: String::from("Maintain.Test"),

			Generator: String::from("Maintain Test"),

			Version: String::from("test/1"),

			Input: Hosted::Derivation::Key(String::new()),

			Key: Hosted::Derivation::Key(String::new()),

			Dependencies: Vec::new(),

			Stages: Vec::new(),

			Inputs: Inputs.clone(),

			Outputs: Outputs.clone(),

			Findings: Vec::new(),

			Invariants: Vec::new(),

			Regen: String::new(),

			Policy: String::new(),

			Metadata: Default::default(),
		};

		let Check = |Session: &Session<'_>| {
			let Canonical = Fresh_Certificate(&Certificate, Root);

			let Sessioned =
				Fresh_Certificate_Session(&Certificate, Root, Session);

			assert_eq!(Sessioned, Canonical);

			Canonical
		};

		let Live = Session::New(Root, None);

		assert!(Check(&Live).is_empty());

		// A repeated check in one session and a fresh session both agree with
		// the canonical full verifier.
		assert!(Check(&Live).is_empty());

		assert!(Check(&Session::New(Root, None)).is_empty());

		// Changed file content inside the directory subtree.
		std::fs::write(Root.join("Inputs/Tree/Two.txt"), "changed\n")
			.expect("change two");

		let Changed = Check(&Session::New(Root, None));

		assert!(Changed.iter().any(|Each| Each.Code == "StaleInput"));

		// Removed directory subtree member.
		std::fs::remove_file(Root.join("Inputs/Tree/Two.txt"))
			.expect("remove two");

		let Removed = Check(&Session::New(Root, None));

		assert!(Removed.iter().any(|Each| Each.Code == "StaleInput"));

		// Changed output file.
		std::fs::write(Root.join("Outputs.txt"), "drifted\n")
			.expect("change output");

		let Drifted = Check(&Session::New(Root, None));

		assert!(Drifted.iter().any(|Each| Each.Code == "DriftedOutput"));
	}

	#[test]
	fn SessionRowsMatchCanonicalInputAndOutputRows() {
		let Temp = Temp("session-rows");

		let Root = &Temp.Root;

		std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

		std::fs::write(Root.join("Tree/One.txt"), "one\n").expect("write one");

		std::fs::write(Root.join("File.txt"), "file\n").expect("write file");

		std::fs::write(Root.join("Output.txt"), "out\n").expect("write output");

		let Session = Session::New(Root, None);

		for Declared in ["File.txt", "Tree", "Missing.txt", "SymbolicName"] {
			assert_eq!(
				Session.Input(Declared),
				Input_With(Root, Declared, None)
			);
		}

		for Declared in ["Output.txt", "Tree", "Missing.txt"] {
			assert_eq!(
				Session.Output(Declared),
				Output_With(Root, Declared, None)
			);
		}

		assert_eq!(Session.Input("File.txt"), Session.Input("File.txt"));
	}

	#[test]
	fn CacheLocationExcludesEveryLayoutFamilyPrefixAndOverride() {
		for Kind in Hosted::Cache::Layout::All() {
			for Prefix in [Kind.Limits_Prefix(), Kind.Override_Env()]
				.into_iter()
				.flatten()
			{
				assert!(Cache_Location(Prefix), "prefix {Prefix}");

				assert!(
					Cache_Location(&format!("{Prefix}_MAX_ENTRIES")),
					"knob {Prefix}_MAX_ENTRIES"
				);
			}
		}

		assert!(Cache_Location("LAND_SCAN_CACHE"));

		assert!(Cache_Location("LAND_MOUNTAIN_SCRIPT_CACHE"));

		assert!(Cache_Location("LAND_REACTOR_BUILD_CACHE"));

		assert!(Cache_Location("LAND_DERIVER_CACHE_DIR"));

		assert!(!Cache_Location("LAND_SOMETHING_ELSE"));
	}

	#[test]
	fn InputsPreservesDeclaredOrderAndMatchesInputRows() {
		let Temp = Temp("inputs-rows");

		let Root = &Temp.Root;

		std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

		std::fs::write(Root.join("Tree/One.txt"), "one\n").expect("write one");

		std::fs::write(Root.join("File.txt"), "file\n").expect("write file");

		let Declared = ["File.txt", "Tree", "Missing.txt", "SymbolicName"];

		let Rows = Inputs(Root, &Declared);

		assert_eq!(Rows.len(), Declared.len());

		assert!(Inputs(Root, &[]).is_empty());

		let Repeated = Inputs(Root, &["File.txt", "Tree", "File.txt"]);

		assert_eq!(Repeated.len(), 3);

		assert_eq!(Repeated[0], Repeated[2]);

		assert_eq!(Repeated[1], Input(Root, "Tree"));

		for (Row, Each) in Rows.iter().zip(Declared.iter()) {
			assert_eq!(*Row, Input(Root, *Each));
		}

		assert_eq!(
			Rows.iter().map(|Each| Each.Path.as_str()).collect::<Vec<&str>>(),
			vec!["File.txt", "Tree", "Missing.txt", "SymbolicName"]
		);

		let Parts: Vec<String> = Rows
			.iter()
			.map(|Each| {
				format!(
					"{}\t{}\t{}\t{}",
					Each.Path, Each.Kind, Each.SHA256, Each.Bytes
				)
			})
			.collect();

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		assert_eq!(
			Declared_Inputs_Digest(Root, &Declared),
			Hosted::Stage::Digest_Parts(&Refs)
		);
	}
}
