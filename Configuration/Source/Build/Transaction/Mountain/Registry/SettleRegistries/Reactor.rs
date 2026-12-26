//! # Build::Transaction::Mountain::Registry::SettleRegistries::Reactor: content-addressed memoization for registry settlement
//!
//! ## Contract
//!
//! - `Run(Stage, Knowledge, Generated, Outputs, Directives, Execute)`: with
//!   `LAND_REACTOR_BUILD=1`, computes a content key over the stage name, the
//!   `Knowledge.redb` fingerprint (size, mtime, first and last 64 KiB), the
//!   generator source fingerprint (every `Substrate/*/Source` tree, the
//!   Mountain build composition and the workspace manifests) and the output
//!   layout. On a key match whose outputs exist with the recorded SHA-256
//!   digests, skips `Execute` and replays the recorded Cargo directives.
//!   Missing or differing outputs are repaired from the content-addressed blobs
//!   recorded for that key; when a blob is missing or corrupt, or the record is
//!   missing, malformed or unwritable, falls back to the unchanged `Execute`
//!   path.
//! - `MUST` leave the default (env unset) path byte-identical: `Run` calls
//!   `Execute` directly without reading or writing the cache.
//! - `MUST` never fail a build because cache I/O failed: a miss runs the
//!   existing emitter and the cache write is best effort.
//! - Cache location: `LAND_REACTOR_REGISTRY_CACHE` when set (absolute or
//!   relative to the workspace root), else
//!   `<workspace>/Target/build-reactor/registry-cache`. A stage record is
//!   `<stage>.rec`; output bytes live under `blobs/<sha256>`.
//! - Only `rerun-if-changed` and `warning` directives added by the wrapped
//!   stage are recorded and replayed; a stage that adds any other directive
//!   kind is not cached.
//! - `MUST` serialize cache reads, repairs, captures and collection per cache
//!   directory with `<dir>/.land-registry-cache.lock`. The lock is acquired
//!   around cache work only, never around `Execute`; contention waits a bounded
//!   time (`LAND_REACTOR_REGISTRY_LOCK_MS`, default 2000 ms) and then falls
//!   back to the unchanged `Execute` path without recording. A lock older than
//!   `LAND_REACTOR_REGISTRY_LOCK_STALE_MS` (default 300000 ms) is treated as
//!   left by a crashed process and may be stolen.
//! - After recording a miss, collection deletes every blob no remaining record
//!   references, removes leftover temporary files and evicts records that are
//!   older than `LAND_REACTOR_REGISTRY_CACHE_MAX_AGE_SECS` (default 30 days),
//!   exceed `LAND_REACTOR_REGISTRY_CACHE_MAX_RECORDS` (default 64), or push
//!   referenced blobs above `LAND_REACTOR_REGISTRY_CACHE_MAX_BYTES` (default
//!   512 MiB). A value of `0` disables the corresponding cap; the just-recorded
//!   stage is never evicted by collection.
//! - `Run_With_Flagged` appends an optional extra input fingerprint to the key;
//!   Model stages use it for generator and source inputs outside the registry
//!   source set. The default-off path still calls `Execute` directly.
//!
//! ## Limits
//!
//! - Registry settlement reads only `Knowledge.redb`; generated Rest facts are
//!   not inputs. The store is fingerprinted by metadata plus head/tail samples
//!   (redb's transaction header lives in the head), not by hashing all ~357 MB
//!   on every run; any changed sample, size or mtime is a miss.
//! - Registry outputs are `.rs` files whose Eliminate form is independent of
//!   the output path, so a blob recorded for `Generated/<Name>` or
//!   `OUT_DIR/Expanded/<Name>` replays byte-identically at a new `OUT_DIR`
//!   (feature-set change).
//! - Per-table parallel render/fold lives in
//!   `Constructive::Registry::Fixpoint`; this wrapper memoizes whole stages and
//!   does not split that loop.
//! - Collection never deletes a blob referenced by a parseable record in the
//!   same cache directory; a blob referenced only by a corrupt or evicted
//!   record is removed and the next miss simply re-emits it. Deleting the cache
//!   directory is always safe (the next run is a miss).
//! - The lock is advisory and relies on `create_new` plus mtime-based stale
//!   detection; a process paused longer than the stale threshold can lose its
//!   lock, so cache writes stay best effort and records remain atomic.
//!
//! Because: re-rendering and re-folding every registry from the 357 MB store
//! dominates a build-script rerun whose inputs did not change, while the final
//! bytes are a pure function of those inputs.

/// Record and key format version. Bump when the key or record semantics change.
const FORMAT:&str = "land-registry-cache/1";

/// Header line of every stage record.
const HEADER:&str = "# land-registry-cache record v1\n";

/// Bytes sampled from each end of the store for its fingerprint.
const SAMPLE:u64 = 64 * 1024;

/// Cache directory under the workspace when no override is set.
const DEFAULT_DIR:&str = "Target/build-reactor/registry-cache";

/// Lock file inside the cache directory, held only around cache work.
const LOCK_FILE:&str = ".land-registry-cache.lock";

/// Default bounded wait for the cache lock before falling back to a miss.
const DEFAULT_LOCK_WAIT_MS:u64 = 2_000;

/// Default age after which a lock left by a crashed process may be stolen.
const DEFAULT_LOCK_STALE_MS:u64 = 300_000;

/// Default maximum number of stage records kept (`0` disables the cap).
const DEFAULT_MAX_RECORDS:usize = 64;

/// Default age after which a stage record is evicted (`0` disables the cap).
const DEFAULT_MAX_AGE_SECS:u64 = 30 * 24 * 60 * 60;

/// Default maximum total size of referenced blobs (`0` disables the cap).
const DEFAULT_MAX_BYTES:u64 = 512 * 1024 * 1024;

/// Bounded lock wait and cache-growth limits for one cache context.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
	/// Longest wait for the cache lock before a miss is taken.
	pub(crate) Lock_Wait:std::time::Duration,

	/// Age after which an existing lock file may be stolen.
	pub(crate) Lock_Stale:std::time::Duration,

	/// Maximum number of stage records kept; `0` means unbounded.
	pub(crate) Max_Records:usize,

	/// Maximum record age; `None` means no age eviction.
	pub(crate) Max_Age:Option<std::time::Duration>,

	/// Maximum total size of referenced blobs; `None` means unbounded.
	pub(crate) Max_Bytes:Option<u64>,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			Lock_Wait:std::time::Duration::from_millis(DEFAULT_LOCK_WAIT_MS),

			Lock_Stale:std::time::Duration::from_millis(DEFAULT_LOCK_STALE_MS),

			Max_Records:DEFAULT_MAX_RECORDS,

			Max_Age:Some(std::time::Duration::from_secs(DEFAULT_MAX_AGE_SECS)),

			Max_Bytes:Some(DEFAULT_MAX_BYTES),
		}
	}
}

impl Limits {
	/// Read the cache knobs from the environment; malformed values keep the
	/// default and zero disables the record/age/size caps.
	fn From_Env() -> Self {
		let mut Out = Self::default();

		if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_LOCK_MS") {
			Out.Lock_Wait = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_LOCK_STALE_MS") {
			Out.Lock_Stale = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_RECORDS")
		{
			Out.Max_Records = Value as usize;
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_AGE_SECS")
		{
			Out.Max_Age =
				(Value > 0).then(|| std::time::Duration::from_secs(Value));
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REGISTRY_CACHE_MAX_BYTES") {
			Out.Max_Bytes = (Value > 0).then_some(Value);
		}

		Out
	}
}

/// Parse one unsigned environment knob; unset or malformed is `None`.
fn Env_U64(Name:&str) -> Option<u64> {
	std::env::var(Name).ok()?.trim().parse::<u64>().ok()
}

/// Where one recorded output lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
	/// `Generated/<Name>`: templates, expanded-only tables and routes.
	Generated,

	/// `OUT_DIR/Expanded/<Name>`: settled expanded forms.
	Expanded,
}

/// One output slot: where it goes and its file name.
pub(crate) type Slot = (Place, &'static str);

/// One recorded output: slot plus the final bytes' size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Output {
	Place:Place,

	Name:String,

	Size:u64,

	Digest:String,
}

/// One stage record: the key, answer, directives and outputs it produced.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Record {
	Key:String,

	Result:usize,

	Rerun:Vec<String>,

	Warnings:Vec<String>,

	Outputs:Vec<Output>,
}

/// Where the cache and the stage's output directories are.
#[derive(Clone)]
pub(crate) struct Context {
	pub(crate) Dir:PathBuf,

	pub(crate) Workspace:PathBuf,

	pub(crate) Generated:PathBuf,

	pub(crate) Expanded:PathBuf,

	/// Lock wait and collection limits for this context.
	pub(crate) Limits:Limits,
}

impl Context {
	/// Resolve the cache and output directories from the environment and the
	/// current directory; `None` when `OUT_DIR` is unset.
	pub(crate) fn Of(Generated:&Path) -> Option<Self> {
		let Cwd = std::env::current_dir().ok()?;

		let Workspace = Workspace_Root(&Cwd).unwrap_or(Cwd);

		let Dir = match std::env::var("LAND_REACTOR_REGISTRY_CACHE") {
			Ok(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => Workspace.join(DEFAULT_DIR),
		};

		let Expanded =
			PathBuf::from(std::env::var_os("OUT_DIR")?).join("Expanded");

		Some(Self {
			Dir,
			Workspace,
			Generated:Generated.to_path_buf(),
			Expanded,
			Limits:Limits::From_Env(),
		})
	}
}

/// Whether the reactor build cache is enabled for this process.
pub(crate) fn Enabled() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}

/// Print one cache decision to stderr when the reactor build is enabled.
fn Trace(Stage:&str, What:&str) {
	if Enabled() {
		eprintln!("[land-reactor-build] registry-cache {Stage}: {What}");
	}
}

/// The outputs of `SettleExpandedRegistries`: every expanded-only table in
/// `Generated()`.
pub(crate) fn Expanded_Outputs() -> Vec<Slot> {
	Constructive::Emit::Settle::Expanded_Table::Expanded_Registries()
		.into_iter()
		.map(|(File, _)| (Place::Generated, File))
		.collect()
}

/// The outputs of `EmitRouteRegistration`: `Routes.rs` in `Generated()`.
pub(crate) fn Route_Outputs() -> Vec<Slot> {
	vec![(Place::Generated, "Routes.rs")]
}

/// The outputs of `SettleRegistries`: every settled template plus
/// `Settlement.rs` in `Generated()`, then the same names expanded under
/// `OUT_DIR/Expanded`.
pub(crate) fn Settle_Outputs() -> Vec<Slot> {
	let mut Names:Vec<&'static str> =
		Constructive::Emit::Settle::Table::Registries()
			.into_iter()
			.map(|(File, ..)| File)
			.collect();

	Names.push("Settlement.rs");

	let mut Out:Vec<Slot> =
		Names.iter().map(|Name| (Place::Generated, *Name)).collect();

	Out.extend(Names.iter().map(|Name| (Place::Expanded, *Name)));

	Out
}

/// Memoize one registry settlement stage.
///
/// `Outputs` lists every file `Execute` is expected to write; `Execute` is the
/// unchanged emitter and returns its count (`0` for `EmitRouteRegistration`).
///
/// # Errors
///
/// Returns `Execute`'s error unchanged; cache failures never produce an error.
pub(crate) fn Run(
	Stage:&str,

	Knowledge:&Path,

	Generated:&Path,

	Outputs:&[Slot],

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	if !Enabled() {
		return Execute(Directives);
	}

	let Some(Context) = Context::Of(Generated) else {
		return Execute(Directives);
	};

	Run_With(&Context, Stage, Knowledge, Outputs, Directives, Execute)
}

/// `Run` with an explicit cache context; the testable core without env reads.
fn Run_With(
	Context:&Context,

	Stage:&str,

	Knowledge:&Path,

	Outputs:&[Slot],

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	Run_With_Flagged(
		Context,
		Stage,
		Knowledge,
		Outputs,
		"",
		Directives,
		|Directives| Execute(Directives).map(|Answer| (Answer, true)),
	)
}

/// `Run_With` with an extra key fingerprint and a `cacheable` flag on the
/// answer. A stage that took a non-emitting fallback returns `false` and is
/// never recorded, so a later hit cannot skip its warning path.
pub(crate) fn Run_With_Flagged(
	Context:&Context,

	Stage:&str,

	Knowledge:&Path,

	Outputs:&[Slot],

	Extra:&str,

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<(usize, bool), String>,
) -> Result<usize, String> {
	let Slots:Vec<(Place, String)> = Outputs
		.iter()
		.map(|(Place, Name)| (*Place, (*Name).to_string()))
		.collect();

	let Some(Key) =
		Key_Of_Extra(Stage, Knowledge, &Context.Workspace, &Slots, Extra)
	else {
		return Execute(Directives).map(|(Answer, _)| Answer);
	};

	// The lock is held only around cache reads, repairs and captures; a stage
	// that misses runs `Execute` without blocking other build processes.
	{
		let Some(_Lock) = Acquire(Context) else {
			Trace(Stage, "lock busy (miss)");

			return Execute(Directives).map(|(Answer, _)| Answer);
		};

		if let Some(Record) = Read_Record(Context, Stage) {
			if Record.Key == Key {
				if let Some((Answer, Repaired)) =
					Try_Hit(Context, &Record, &Slots, Directives)
				{
					if Repaired == 0 {
						Trace(Stage, "hit");
					} else {
						Trace(
							Stage,
							&format!("hit (repaired {Repaired} output(s))"),
						);
					}

					return Ok(Answer);
				}
			}
		}
	}

	let Before = Directives.clone();

	let (Answer, Cacheable) = Execute(Directives)?;

	if !Cacheable {
		Trace(Stage, "miss (not cacheable)");

		return Ok(Answer);
	}

	match Delta_Of(&Before, Directives) {
		Some(Delta) => {
			let Some(_Lock) = Acquire(Context) else {
				Trace(Stage, "miss (lock busy; not recorded)");

				return Ok(Answer);
			};

			if Capture(Context, Stage, &Key, &Slots, Answer, &Delta) {
				Collect(Context, Stage);

				Trace(Stage, "miss (recorded)");
			} else {
				Trace(Stage, "miss (not recorded)");
			}
		},

		None => Trace(Stage, "miss (uncacheable directives)"),
	}

	Ok(Answer)
}

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
fn Workspace_Root(Start:&Path) -> Option<PathBuf> {
	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Text) = std::fs::read_to_string(Dir.join("Cargo.toml")) {
			if Text.lines().any(|Line| Line.trim() == "[workspace]") {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}

/// Fingerprint of the generator sources, cached per process for one workspace.
fn Source_Tag(Workspace:&Path) -> String {
	static Cached:OnceLock<(PathBuf, String)> = OnceLock::new();

	let Known = Cached.get_or_init(|| {
		(Workspace.to_path_buf(), Source_Fingerprint(Workspace))
	});

	if Known.0 == Workspace {
		Known.1.clone()
	} else {
		Source_Fingerprint(Workspace)
	}
}

/// SHA-256 over every generator source tree, the Mountain build composition
/// and the manifests that pin dependency versions.
fn Source_Fingerprint(Workspace:&Path) -> String {
	let mut Material = Vec::new();

	let Substrate = Workspace.join("Substrate");

	let mut Crates:Vec<String> = Vec::new();

	if let Ok(Entries) = std::fs::read_dir(&Substrate) {
		for Entry in Entries.flatten() {
			if Entry.path().is_dir() {
				if let Some(Name) = Entry.file_name().to_str() {
					Crates.push(Name.to_string());
				}
			}
		}
	}

	Crates.sort();

	for Crate in &Crates {
		let Root = Substrate.join(Crate).join("Source");

		let mut Files = Vec::new();

		Collect_Sources(&Root, &Root, &mut Files);

		Files.sort();

		Hash_Tree(&mut Material, Crate, &Root, &Files);
	}

	let Root = Workspace.join(
		"Element/Maintain/Configuration/Source/Build/Transaction/Mountain",
	);

	let mut Files = Vec::new();

	Collect_Sources(&Root, &Root, &mut Files);

	Files.sort();

	Hash_Tree(&mut Material, "Maintain::Mountain", &Root, &Files);

	if let Ok(Bytes) = std::fs::read(Workspace.join(
		"Element/Maintain/Configuration/Source/Build/Transaction/Mountain.rs",
	)) {
		Material.extend_from_slice(b"Maintain::Mountain::Root\0");

		Material
			.extend_from_slice(Hosted::Digest::Bytes::Fn(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	for Rel in ["Cargo.toml", "Cargo.lock", "Element/Maintain/Cargo.toml"] {
		let At = Workspace.join(Rel);

		if let Ok(Bytes) = std::fs::read(&At) {
			Material.extend_from_slice(b"manifest\0");

			Material.extend_from_slice(Rel.as_bytes());

			Material.push(0);

			Material.extend_from_slice(
				Hosted::Digest::Bytes::Fn(&Bytes).as_bytes(),
			);

			Material.push(b'\n');
		}
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// Mix one source tree's sorted file digests into `Material`.
fn Hash_Tree(Material:&mut Vec<u8>, Label:&str, Root:&Path, Files:&[String]) {
	for Rel in Files {
		let Ok(Bytes) = std::fs::read(Root.join(Rel)) else {
			continue;
		};

		Material.extend_from_slice(Label.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material
			.extend_from_slice(Hosted::Digest::Bytes::Fn(&Bytes).as_bytes());

		Material.push(b'\n');
	}
}

/// SHA-256 over extra generator inputs: every non-test `.rs` file under each
/// workspace-relative `Trees` entry and each workspace-relative `Files` entry.
/// Used by Model stages whose inputs live outside the registry source set.
pub(crate) fn Extra_Fingerprint(
	Workspace:&Path,

	Trees:&[&str],

	Files:&[&str],
) -> String {
	let mut Material = Vec::new();

	for Tree in Trees {
		let Root = Workspace.join(Tree);

		Material.extend_from_slice(b"tree\0");

		Material.extend_from_slice(Tree.as_bytes());

		Material.push(0);

		let mut Found = Vec::new();

		Collect_Sources(&Root, &Root, &mut Found);

		Found.sort();

		Hash_Tree(&mut Material, Tree, &Root, &Found);
	}

	for Rel in Files {
		Material.extend_from_slice(b"file\0");

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		if let Ok(Bytes) = std::fs::read(Workspace.join(Rel)) {
			Material.extend_from_slice(
				Hosted::Digest::Bytes::Fn(&Bytes).as_bytes(),
			);

			Material.push(b'\n');
		}
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
fn Collect_Sources(Root:&Path, Dir:&Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Collect_Sources(Root, &Path, Out);
		} else if Name.ends_with(".rs") {
			if let Ok(Rel) = Path.strip_prefix(Root) {
				Out.push(Rel.to_string_lossy().replace('\\', "/"));
			}
		}
	}
}

/// Fingerprint of the store: size, mtime and the first/last 64 KiB.
fn Store_Fingerprint(Knowledge:&Path) -> Option<String> {
	let Meta = std::fs::metadata(Knowledge).ok()?;

	let Len = Meta.len();

	let Mtime = Meta
		.modified()
		.ok()?
		.duration_since(std::time::UNIX_EPOCH)
		.ok()?
		.as_nanos();

	let mut File = std::fs::File::open(Knowledge).ok()?;

	let Take = SAMPLE.min(Len) as usize;

	let mut Head = vec![0u8; Take];

	Read_Full(&mut File, &mut Head)?;

	let mut Tail = Vec::new();

	if Len > SAMPLE {
		Tail.resize(Take, 0);

		File.seek(std::io::SeekFrom::Start(Len - SAMPLE)).ok()?;

		Read_Full(&mut File, &mut Tail)?;
	}

	let mut Material = Vec::with_capacity(64 + Head.len() + Tail.len());

	Material.extend_from_slice(b"land-registry-store/1\0");

	Material.extend_from_slice(&Len.to_be_bytes());

	Material.extend_from_slice(&Mtime.to_be_bytes());

	Material.extend_from_slice(&Head);

	Material.extend_from_slice(&Tail);

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// Fill `Buf` from `File`, failing on a short read.
fn Read_Full(File:&mut std::fs::File, Buf:&mut [u8]) -> Option<()> {
	let mut Offset = 0usize;

	while Offset < Buf.len() {
		let Read = std::io::Read::read(File, &mut Buf[Offset..]).ok()?;

		if Read == 0 {
			return None;
		}

		Offset += Read;
	}

	Some(())
}

/// The stage key: format, stage, store fingerprint, source fingerprint and the
/// ordered output slots.
fn Key_Of(
	Stage:&str,

	Knowledge:&Path,

	Workspace:&Path,

	Slots:&[(Place, String)],
) -> Option<String> {
	Key_Of_Extra(Stage, Knowledge, Workspace, Slots, "")
}

/// `Key_Of` plus an optional extra input fingerprint; an empty `Extra` leaves
/// registry keys byte-identical to the original format.
fn Key_Of_Extra(
	Stage:&str,

	Knowledge:&Path,

	Workspace:&Path,

	Slots:&[(Place, String)],

	Extra:&str,
) -> Option<String> {
	let Store = Store_Fingerprint(Knowledge)?;

	let Sources = Source_Tag(Workspace);

	let mut Material = Vec::new();

	Material.extend_from_slice(FORMAT.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Stage.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Store.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Sources.as_bytes());

	Material.push(0);

	if !Extra.is_empty() {
		Material.extend_from_slice(b"extra\0");

		Material.extend_from_slice(Extra.as_bytes());

		Material.push(0);
	}

	for (Place, Name) in Slots {
		Material.push(match Place {
			Place::Generated => b'G',

			Place::Expanded => b'E',
		});

		Material.extend_from_slice(Name.as_bytes());

		Material.push(0);
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// The record file of one stage inside the cache directory.
fn Record_Path(Context:&Context, Stage:&str) -> PathBuf {
	Context.Dir.join(format!("{Stage}.rec"))
}

/// Read and parse one stage record; missing or malformed reads as `None`.
fn Read_Record(Context:&Context, Stage:&str) -> Option<Record> {
	let Text = std::fs::read_to_string(Record_Path(Context, Stage)).ok()?;

	Parse_Record(&Text)
}

/// Render a record deterministically: header, key, result, directives, then
/// outputs in slot order.
fn Render_Record(Record:&Record) -> String {
	let mut Text = String::from(HEADER);

	Text.push_str("key\t");

	Text.push_str(&Record.Key);

	Text.push('\n');

	let _ = writeln!(Text, "result\t{}", Record.Result);

	for Each in &Record.Rerun {
		Text.push_str("rerun\t");

		Text.push_str(&Escape(Each));

		Text.push('\n');
	}

	for Each in &Record.Warnings {
		Text.push_str("warning\t");

		Text.push_str(&Escape(Each));

		Text.push('\n');
	}

	for Each in &Record.Outputs {
		let Kind = match Each.Place {
			Place::Generated => "G",

			Place::Expanded => "E",
		};

		let _ = writeln!(
			Text,
			"out\t{Kind}\t{}\t{}\t{}",
			Each.Name, Each.Size, Each.Digest
		);
	}

	Text
}

/// Parse a record; any unknown, duplicate or malformed row rejects the record
/// (a miss), never a partial hit.
fn Parse_Record(Text:&str) -> Option<Record> {
	let mut Key:Option<String> = None;

	let mut Result:Option<usize> = None;

	let mut Rerun = Vec::new();

	let mut Warnings = Vec::new();

	let mut Outputs:Vec<Output> = Vec::new();

	for Line in Text.lines() {
		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let mut Parts = Line.split('\t');

		match Parts.next()? {
			"key" => {
				let Value = Parts.next()?;

				if Parts.next().is_some() || !Is_Digest(Value) || Key.is_some()
				{
					return None;
				}

				Key = Some(Value.to_string());
			},

			"result" => {
				let Value = Parts.next()?;

				if Parts.next().is_some() || Result.is_some() {
					return None;
				}

				Result = Some(Value.parse::<usize>().ok()?);
			},

			"rerun" => {
				let Value = Parts.next()?;

				if Parts.next().is_some() {
					return None;
				}

				Rerun.push(Unescape(Value)?);
			},

			"warning" => {
				let Value = Parts.next()?;

				if Parts.next().is_some() {
					return None;
				}

				Warnings.push(Unescape(Value)?);
			},

			"out" => {
				let Kind = Parts.next()?;

				let Name = Parts.next()?;

				let Size = Parts.next()?.parse::<u64>().ok()?;

				let Digest = Parts.next()?;

				if Parts.next().is_some()
					|| !Valid_Name(Name)
					|| !Is_Digest(Digest)
				{
					return None;
				}

				let Place = match Kind {
					"G" => Place::Generated,

					"E" => Place::Expanded,

					_ => return None,
				};

				if Outputs
					.iter()
					.any(|Each| Each.Place == Place && Each.Name == Name)
				{
					return None;
				}

				Outputs.push(Output {
					Place,
					Name:Name.to_string(),
					Size,
					Digest:Digest.to_string(),
				});
			},

			_ => return None,
		}
	}

	let Key = Key?;

	let Result = Result?;

	if Outputs.is_empty() {
		return None;
	}

	Some(Record { Key, Result, Rerun, Warnings, Outputs })
}

/// Write a stage record atomically; identical bytes are left untouched and
/// every failure is ignored (the next run is a miss).
fn Write_Record(Context:&Context, Stage:&str, Record:&Record) {
	let At = Record_Path(Context, Stage);

	let Text = Render_Record(Record);

	if std::fs::read_to_string(&At).ok().as_deref() == Some(Text.as_str()) {
		return;
	}

	let _ = Write_Atomic(&At, Text.as_bytes());
}

/// Write `Bytes` to a sibling temporary file and rename it over `At`.
fn Write_Atomic(At:&Path, Bytes:&[u8]) -> std::io::Result<()> {
	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	let Name = At.file_name().and_then(|Each| Each.to_str()).unwrap_or("file");

	let Temp = At.with_file_name(format!(
		".{Name}.land-registry-tmp-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	std::fs::write(&Temp, Bytes)?;

	match std::fs::rename(&Temp, At) {
		Ok(()) => Ok(()),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// The held cache lock; removes its file on drop only while it still carries
/// this acquisition's token, so a lock stolen after the stale threshold is
/// never removed by its original owner.
struct Lock {
	At:PathBuf,

	Token:String,
}

impl Drop for Lock {
	fn drop(&mut self) {
		if std::fs::read_to_string(&self.At).ok().as_deref()
			== Some(self.Token.as_str())
		{
			let _ = std::fs::remove_file(&self.At);
		}
	}
}

/// Acquire the per-directory cache lock, waiting at most
/// `Context.Limits.Lock_Wait`. Returns `None` on contention or when the cache
/// directory cannot be written; callers then fall back to a miss.
fn Acquire(Context:&Context) -> Option<Lock> {
	std::fs::create_dir_all(&Context.Dir).ok()?;

	let At = Context.Dir.join(LOCK_FILE);

	let Deadline = std::time::Instant::now() + Context.Limits.Lock_Wait;

	loop {
		match std::fs::OpenOptions::new().write(true).create_new(true).open(&At)
		{
			Ok(mut File) => {
				let Token = format!(
					"{}\t{}\n",
					std::process::id(),
					NEXT.fetch_add(1, Ordering::Relaxed)
				);

				if std::io::Write::write_all(&mut File, Token.as_bytes())
					.is_err()
				{
					let _ = std::fs::remove_file(&At);

					return None;
				}

				return Some(Lock { At, Token });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				let Stale = std::fs::metadata(&At)
					.ok()
					.and_then(|Meta| Meta.modified().ok())
					.and_then(|Time| Time.elapsed().ok())
					.map(|Age| Age >= Context.Limits.Lock_Stale)
					.unwrap_or(false);

				if Stale {
					let _ = std::fs::remove_file(&At);

					continue;
				}

				if std::time::Instant::now() >= Deadline {
					return None;
				}

				std::thread::sleep(std::time::Duration::from_millis(20));
			},

			Err(_) => return None,
		}
	}
}

/// One parseable stage record seen by collection.
struct Live {
	Stage:String,

	Path:PathBuf,

	Modified:std::time::SystemTime,

	Outputs:Vec<Output>,
}

/// Every blob digest referenced by the given records.
fn Referenced(Records:&[Live]) -> std::collections::BTreeSet<String> {
	let mut Out = std::collections::BTreeSet::new();

	for Each in Records {
		for Output in &Each.Outputs {
			Out.insert(Output.Digest.clone());
		}
	}

	Out
}

/// Remove the `Count` oldest records other than `Keep`, deleting their files.
fn Evict_Oldest(Records:&mut Vec<Live>, Count:usize, Keep:&str) {
	for _ in 0..Count {
		let Some(Index) = Records
			.iter()
			.enumerate()
			.filter(|(_, Each)| Each.Stage != Keep)
			.min_by(|(_, A), (_, B)| {
				A.Modified.cmp(&B.Modified).then_with(|| A.Stage.cmp(&B.Stage))
			})
			.map(|(Index, _)| Index)
		else {
			break;
		};

		let Victim = Records.remove(Index);

		let _ = std::fs::remove_file(&Victim.Path);
	}
}

/// Enforce the record count/age/size limits and delete every blob no remaining
/// record references. Must be called with the cache lock held; failures are
/// ignored because a cache that cannot be collected is still correct.
fn Collect(Context:&Context, Keep:&str) {
	let Limits = Context.Limits;

	let Dir = &Context.Dir;

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	let mut Records:Vec<Live> = Vec::new();

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		let Some(Stage) = Name.strip_suffix(".rec") else {
			continue;
		};

		if Stage.is_empty() {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Some(Record) = Parse_Record(&Text) else {
			continue;
		};

		let Modified = Entry
			.metadata()
			.and_then(|Meta| Meta.modified())
			.unwrap_or(std::time::SystemTime::UNIX_EPOCH);

		Records.push(Live {
			Stage:Stage.to_string(),
			Path,
			Modified,
			Outputs:Record.Outputs,
		});
	}

	if let Some(Max_Age) = Limits.Max_Age {
		let Now = std::time::SystemTime::now();

		Records.retain(|Each| {
			let Old = Now
				.duration_since(Each.Modified)
				.map(|Age| Age >= Max_Age)
				.unwrap_or(false);

			if Old && Each.Stage != Keep {
				let _ = std::fs::remove_file(&Each.Path);

				false
			} else {
				true
			}
		});
	}

	if Limits.Max_Records > 0 && Records.len() > Limits.Max_Records {
		let Excess = Records.len() - Limits.Max_Records;

		Evict_Oldest(&mut Records, Excess, Keep);
	}

	if let Some(Max_Bytes) = Limits.Max_Bytes {
		loop {
			let Total:u64 = Referenced(&Records)
				.into_iter()
				.filter_map(|Digest| {
					std::fs::metadata(Dir.join("blobs").join(Digest))
						.ok()
						.map(|Meta| Meta.len())
				})
				.sum();

			if Total <= Max_Bytes {
				break;
			}

			let Before = Records.len();

			Evict_Oldest(&mut Records, 1, Keep);

			if Records.len() == Before {
				break;
			}
		}
	}

	let Referenced = Referenced(&Records);

	if let Ok(Entries) = std::fs::read_dir(Dir.join("blobs")) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			let Orphan = Is_Digest(&Name) && !Referenced.contains(&*Name);

			let Temp =
				Name.starts_with('.') && Name.contains(".land-registry-tmp-");

			if Orphan || Temp {
				let _ = std::fs::remove_file(Entry.path());
			}
		}
	}

	if let Ok(Entries) = std::fs::read_dir(Dir) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if Name.starts_with('.') && Name.contains(".land-registry-tmp-") {
				let _ = std::fs::remove_file(Entry.path());
			}
		}
	}
}

/// Resolve one output slot under the stage's output directories.
fn Destination(Context:&Context, Place:Place, Name:&str) -> Option<PathBuf> {
	if !Valid_Name(Name) {
		return None;
	}

	Some(match Place {
		Place::Generated => Context.Generated.join(Name),

		Place::Expanded => Context.Expanded.join(Name),
	})
}

/// Whether `At` has exactly the recorded size and SHA-256.
fn Matches(At:&Path, Expected:&Output) -> bool {
	let Ok(Meta) = std::fs::metadata(At) else {
		return false;
	};

	if Meta.len() != Expected.Size {
		return false;
	}

	let Ok(Bytes) = std::fs::read(At) else {
		return false;
	};

	Hosted::Digest::Bytes::Fn(&Bytes) == Expected.Digest
}

/// Whether the blob at `At` has exactly `Size` and `Digest`.
fn Blob_Matches(At:&Path, Size:u64, Digest:&str) -> bool {
	let Ok(Meta) = std::fs::metadata(At) else {
		return false;
	};

	if Meta.len() != Size {
		return false;
	}

	let Ok(Bytes) = std::fs::read(At) else {
		return false;
	};

	Hosted::Digest::Bytes::Fn(&Bytes) == Digest
}

/// Try to satisfy the stage from a record: verify every output, repair missing
/// or differing ones from verified blobs, then replay the recorded directives.
/// Returns `(answer, repaired_count)`; `None` means fall back to `Execute`.
fn Try_Hit(
	Context:&Context,

	Record:&Record,

	Slots:&[(Place, String)],

	Directives:&mut Build,
) -> Option<(usize, usize)> {
	if Record.Outputs.len() != Slots.len() {
		return None;
	}

	for (Each, (Place, Name)) in Record.Outputs.iter().zip(Slots) {
		if Each.Place != *Place || Each.Name != *Name {
			return None;
		}
	}

	let mut Repair:Vec<(PathBuf, Vec<u8>)> = Vec::new();

	for Each in &Record.Outputs {
		let At = Destination(Context, Each.Place, &Each.Name)?;

		if Matches(&At, Each) {
			continue;
		}

		let Blob = Context.Dir.join("blobs").join(&Each.Digest);

		let Bytes = std::fs::read(&Blob).ok()?;

		if Bytes.len() as u64 != Each.Size
			|| Hosted::Digest::Bytes::Fn(&Bytes) != Each.Digest
		{
			return None;
		}

		Repair.push((At, Bytes));
	}

	let Repaired = Repair.len();

	for (At, Bytes) in &Repair {
		Write_Atomic(At, Bytes).ok()?;
	}

	for Each in &Record.Rerun {
		Directives.Watch(Each);
	}

	for Each in &Record.Warnings {
		Directives.Warn(Each);
	}

	Some((Record.Result, Repaired))
}

/// Directives one stage added: only `rerun-if-changed` and `warning` are
/// cacheable; any other change refuses the record.
struct Delta {
	Rerun:Vec<String>,

	Warnings:Vec<String>,
}

/// Compute what `After` added to `Before`; `None` when a non-replayable
/// directive kind changed.
fn Delta_Of(Before:&Build, After:&Build) -> Option<Delta> {
	if Before.Env_Watch != After.Env_Watch
		|| Before.Env != After.Env
		|| Before.Cfg != After.Cfg
		|| Before.Check != After.Check
	{
		return None;
	}

	let Rerun = After
		.Rerun
		.iter()
		.filter(|Each| !Before.Rerun.contains(Each))
		.cloned()
		.collect();

	let Warnings = After
		.Warning
		.iter()
		.filter(|Each| !Before.Warning.contains(Each))
		.cloned()
		.collect();

	Some(Delta { Rerun, Warnings })
}

/// Record a successful miss: store every output as a content-addressed blob
/// and write the stage record. Returns `false` when an output cannot be read
/// (no record is written; the next run is a miss).
fn Capture(
	Context:&Context,

	Stage:&str,

	Key:&str,

	Slots:&[(Place, String)],

	Answer:usize,

	Delta:&Delta,
) -> bool {
	let mut Outputs = Vec::with_capacity(Slots.len());

	for (Place, Name) in Slots {
		let Some(At) = Destination(Context, *Place, Name) else {
			return false;
		};

		let Ok(Bytes) = std::fs::read(&At) else {
			return false;
		};

		let Size = Bytes.len() as u64;

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Blob = Context.Dir.join("blobs").join(&Digest);

		if !Blob_Matches(&Blob, Size, &Digest) {
			let _ = Write_Atomic(&Blob, &Bytes);
		}

		Outputs.push(Output { Place:*Place, Name:Name.clone(), Size, Digest });
	}

	let Record = Record {
		Key:Key.to_string(),

		Result:Answer,

		Rerun:Delta.Rerun.clone(),

		Warnings:Delta.Warnings.clone(),

		Outputs,
	};

	Write_Record(Context, Stage, &Record);

	true
}

/// Escape a directive string onto one record line.
fn Escape(Value:&str) -> String {
	let mut Out = String::with_capacity(Value.len());

	for Ch in Value.chars() {
		match Ch {
			'\\' => Out.push_str("\\\\"),

			'\t' => Out.push_str("\\t"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			Other => Out.push(Other),
		}
	}

	Out
}

/// Reverse `Escape`; an unknown escape rejects the record.
fn Unescape(Value:&str) -> Option<String> {
	let mut Out = String::with_capacity(Value.len());

	let mut Chars = Value.chars();

	while let Some(Ch) = Chars.next() {
		if Ch != '\\' {
			Out.push(Ch);

			continue;
		}

		match Chars.next()? {
			'\\' => Out.push('\\'),

			't' => Out.push('\t'),

			'n' => Out.push('\n'),

			'r' => Out.push('\r'),

			_ => return None,
		}
	}

	Some(Out)
}

/// Whether `Name` is a single safe file name (no traversal or separators).
fn Valid_Name(Name:&str) -> bool {
	if Name.is_empty() || Name == "." || Name == ".." {
		return false;
	}

	!Name.chars().any(|Each| {
		matches!(Each, '/' | '\\' | ':' | '\t' | '\n' | '\r' | '\0')
	})
}

/// A 64-character lower-case hex SHA-256.
fn Is_Digest(Value:&str) -> bool {
	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

/// Distinguishes sibling temporary files written by one process.
static NEXT:AtomicU64 = AtomicU64::new(0);

use std::{
	fmt::Write as _,
	io::Seek as _,
	path::{Path, PathBuf},
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use Compositional::Build::Build::Struct as Build;

#[cfg(test)]
mod Tests {
	include!("Reactor/Tests.rs");
}
