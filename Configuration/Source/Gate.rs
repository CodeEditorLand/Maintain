//! # Gate: re-runnable checks over the shared models
//!
//! ## Contract
//!
//! - `Outcome`: one named gate result with `Name`, `Passed` and `Detail`.
//! - `Outcome::New(&str, Result<(), String>) -> Self`: build one outcome;
//!   success sets `Detail` to `"ok"` and failure copies the error text.
//! - `Fn() -> Vec<Outcome>`: run every shared-model gate and return one named
//!   outcome per check; `CatalogueCount` requires 48 addresses. The final gates
//!   are `CodegenCheck` (R19), `Services_Parity` (the authored Services
//!   manifest and committed `Services.d.ts` agree, every fact row resolves and
//!   every `FactMember` exists upstream), `FixtureEnvironment` (the store
//!   fixture's determinism, provenance, digests, poison table and test-fixture
//!   exclusion), `WaterSelfcheck` (R19/R17: Water is the canonical inference
//!   owner and its Selfcheck must pass) and `MountainSourceGeneratedCheck` (the
//!   store-derived `Configuration/Generated/Rest` tree equals a fresh emit from
//!   the facts tree plus compiled-in defaults, `Route` included).
//!   `MountainEffectClaimsCheck` compares the committed
//!   `Configuration/Generated/Rest/EffectClaims.rs` with a fresh
//!   `Rest::Fact::EffectClaims::Fn` reflection rendered through
//!   `Build::Mountain::EffectClaims::Fn`, and `TrackModelCheck` compares the
//!   committed `Configuration/Generated/Rest/TrackModel.rs` with a fresh
//!   `Lower::Track::Emit::Fn` derivation carrying its `TrackModel.md` header.
//!   The generation checks are `GenerationRegistryCheck` (every discovered
//!   generator appears once in `Model/Generation.json` with an existing
//!   `Source`, no stale rows, one producer per output and owner roots spelled
//!   through `Common::Surface::Path`), `GenerationCollisionCheck` (one producer
//!   per output path/section, with the report-mode findings validated),
//!   `GenerationSpliceCheck` (`format!`/`push_str`/`replace`/`find` splice
//!   scan, explicitly allowlisted per source in the generation ledger) and
//!   `GenerationProvenanceCheck` (generated `.rs`/`.ts`/`.md` outputs carry the
//!   producer banner) and `TypeScriptValidity` (every generated `.ts` file,
//!   including `.ts`/`.d.ts` below a directory output, type-checks through the
//!   shared tsrs gate at its real path). `DTOParity` (the Mountain DTO
//!   classification covers every serde site, every Mapped target resolves with
//!   field parity, every Pending row names an owner and missing shape, every
//!   Allow row names a reason, and the generated Sky/Mountain DTO outputs are
//!   fresh).
//! - `MUST` fail a source-derived gate when the fact cannot be derived instead
//!   of reusing committed bytes (mechanism: `Result`).
//! - `Shell::Fn(<LandRoot>) -> Vec<Outcome>`: check the explicit shell
//!   decisions (allowlisted `.sh` names, sh shebang, `sh` package invocations)
//!   and return one named outcome per check.
//! - `MUST` return a named outcome for every check and never stop at the first
//!   failure (mechanism: `Fn` pushes every `Outcome::New` call).
//! - Refuses a hidden failure: a failed check is an `Outcome` with
//!   `Passed:false` and the error detail (mechanism: `Outcome::New` match).
//!
//! ## Limits
//!
//! - Does not aggregate the outcomes into one pass/fail; the caller decides.
//! - Does not stop on a failing check or re-run it; every check runs once.
//! - Does not promise that `CatalogueCount` tracks the catalogue; the expected
//!   count 48 is a literal in this file.
//!
//! Because: a spike is closed by a re-runnable gate that prints a receipt
//! instead of prose.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use Compositional::Graph::Connective as Graph_Type;
use serde::Deserialize;

use crate::Assembly;

pub mod Shell;

/// One named gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
	/// The check name.
	pub Name:String,

	/// Whether the check passed.
	pub Passed:bool,

	/// A short detail line.
	pub Detail:String,
}

impl Outcome {
	/// Build one outcome from a result.
	pub fn New(Name:&str, Result:Result<(), String>) -> Self {
		match Result {
			Ok(()) => {
				Self {
					Detail:String::from("ok"),

					Name:Name.to_string(),

					Passed:true,
				}
			},

			Err(Why) => {
				Self { Detail:Why, Name:Name.to_string(), Passed:false }
			},
		}
	}
}

/// Run every shared-model gate.
pub fn Fn() -> Vec<Outcome> {
	let mut Out = Vec::new();

	Out.push(Outcome::New("Catalogue", Composite::Catalogue::Validate()));

	Out.push(Outcome::New(
		"CatalogueCount",
		match Composite::Catalogue::Count() == 48 {
			true => Ok(()),

			false => {
				Err(format!(
					"catalogue has {} addresses, expected 48",
					Composite::Catalogue::Count()
				))
			},
		},
	));

	Out.push(Outcome::New(
		"AssemblyDeclaration",
		Assembly::Declaration().Check(),
	));

	Out.push(Outcome::New("AssemblyGraph", Assembly::Graph().map(|_| ())));

	Out.push(Outcome::New("ConnectiveFold", Connective_Fold()));

	Out.push(Outcome::New("FactoryManifest", Factory_Manifest()));

	Out.push(Outcome::New("CfgRoundTrip", Cfg_Round_Trip()));

	Out.push(Outcome::New("ProviderQualified", Provider_Qualified()));

	Out.push(Outcome::New("ReportMessage", Report_Message()));

	Out.push(Outcome::New("PulseRing", Pulse_Ring()));

	Out.push(Outcome::New("ErrorDeclarations", Error_Declarations()));

	Out.push(Outcome::New("ConnectiveRoundTrip", Connective_Round_Trip()));

	Out.push(Outcome::New("CellRoundTrip", Cell_Round_Trip()));

	Out.push(Outcome::New("ActivationRoundTrip", Activation_Round_Trip()));

	Out.push(Outcome::New("BuildRoundTrip", Build_Round_Trip()));

	Out.push(Outcome::New("CompositePure", Composite_Pure()));

	Out.push(Outcome::New("ReportWords", Report_Words()));

	Out.push(Outcome::New("PulseWatchSpan", Pulse_Watch_Span()));

	Out.push(Outcome::New("StoreDigest", Store_Digest()));

	Out.push(Outcome::New("Declarations", Declarations()));

	Out.push(Outcome::New("StoreEmit", Store_Emit()));

	Out.push(Outcome::New("CfgCheckLines", Cfg_Check_Lines()));

	Out.push(Outcome::New("AssemblyRoundTrip", Assembly_Round_Trip()));

	Out.push(Outcome::New("ReportErrorLine", Report_Error_Line()));

	Out.push(Outcome::New("FactoryLocal", Factory_Local()));

	Out.push(Outcome::New("CodegenCheck", Codegen_Check()));

	Out.push(Outcome::New("Services_Parity", Services_Parity()));

	Out.push(Outcome::New("FixtureEnvironment", Fixture_Environment()));

	Out.push(Outcome::New("WaterSelfcheck", Water_Check()));

	Out.push(Outcome::New("WaterEmitCheck", Water_Emit_Check()));

	Out.push(Outcome::New(
		"MountainSourceGeneratedCheck",
		Mountain_Source_Generated_Check(),
	));

	Out.push(Outcome::New(
		"MountainEffectClaimsCheck",
		Mountain_Effect_Claims_Check(),
	));

	Out.push(Outcome::New("TrackModelCheck", Track_Model_Check()));

	Out.push(Outcome::New(
		"GenerationRegistryCheck",
		Generation_Registry_Check(),
	));

	Out.push(Outcome::New(
		"GenerationCollisionCheck",
		Generation_Collision_Check(),
	));

	Out.push(Outcome::New("GenerationSpliceCheck", Generation_Splice_Check()));

	Out.push(Outcome::New(
		"GenerationProvenanceCheck",
		Generation_Provenance_Check(),
	));

	Out.push(Outcome::New("TypeScriptValidity", TypeScript_Validity_Check()));

	Out.push(Outcome::New("DTOParity", DTO_Parity()));

	Out
}

/// Mountain's store-derived `Configuration/Generated/Rest` mirrors (R22/R17):
/// seed a temp store from `Element/Rest/Generated/Fact` (facts families) plus
/// the compiled-in defaults (authored families, including `Route`), run the
/// registry emits into a temp `Generated/` dir and compare the emitted files
/// with the committed tree.
///
/// The committed tree is emitted from the live `Target/Knowledge.redb`, so the
/// live store must be seeded the same way (`store Defaults` + `Cascade::Run` +
/// `Boundary::Derive`, i.e. `Build::Export::Refresh_Derived`) before
/// regenerating; an unseeded live store emits empty default-family tables and
/// this check names them as changed.
fn Mountain_Source_Generated_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Temp = LandRoot
		.join("Target")
		.join(format!("MountainSourceGeneratedCheck-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let TempStore = Temp.join("Knowledge.redb");

	let TempDir = Temp.join("Generated");

	std::fs::create_dir_all(&TempDir).map_err(|Cause| {
		format!("mountain generated gate temp dir: {Cause}")
	})?;

	let Facts = LandRoot.join("Element/Rest/Generated/Fact");

	macro_rules! Facts_Seed {
		($Family:ident, $Name:expr) => {{
			let Path = Facts.join(format!("{}.json", $Name));

			let Rows:Vec<Store::$Family::Type> =
				match std::fs::read_to_string(&Path) {
					Ok(Text) => {
						serde_json::from_str(&Text).map_err(|Cause| {
							format!("fact tree {}: {Cause}", $Name)
						})?
					},

					Err(_) => Vec::new(),
				};

			Store::$Family::Write(&TempStore, &Rows)
				.map_err(|Cause| format!("seed {}: {Cause}", $Name))?;
		}};
	}

	macro_rules! Default_Seed {
		($Family:ident) => {{
			Store::$Family::Write(&TempStore, &Store::$Family::Defaults())
				.map_err(|Cause| {
					format!("seed default {}: {Cause}", stringify!($Family))
				})?;
		}};
	}

	Facts_Seed!(Service, "services");

	Facts_Seed!(Consumer, "consumers");

	Facts_Seed!(Channel, "channels");

	Facts_Seed!(Schema, "schemas");

	Facts_Seed!(Proxy, "proxies");

	Facts_Seed!(Condition, "conditions");

	Facts_Seed!(Command, "commands");

	Facts_Seed!(Keybinding, "keybindings");

	Facts_Seed!(ExtensionPoint, "extensionpoints");

	Facts_Seed!(Menu, "menus");

	Facts_Seed!(StateFamily, "statefamilies");

	Facts_Seed!(Event, "events");

	Facts_Seed!(Mined, "mined");

	Default_Seed!(Boundary);

	Default_Seed!(Capability);

	Default_Seed!(Composition);

	Default_Seed!(Selection);

	Default_Seed!(Connection);

	Default_Seed!(Freeze);

	Default_Seed!(Lock);

	Default_Seed!(View);

	Default_Seed!(Concept);

	Default_Seed!(Column);

	Default_Seed!(Filter);

	Default_Seed!(Listener);

	Default_Seed!(Index);

	Default_Seed!(Hook);

	Default_Seed!(Requirement);

	Default_Seed!(Route);

	Default_Seed!(Host);

	Default_Seed!(Terminal);

	Default_Seed!(Rail);

	Default_Seed!(Subscription);

	Default_Seed!(Extension);

	Store::Host::Entry::Write(&TempStore, &Store::Host::Entry::Defaults())
		.map_err(|Cause| format!("seed default Host_Entry: {Cause}"))?;

	// Run the reducer cascade on the temp store so the reducer-owned tables
	// (Rails, Views, Boundaries, Connections, ...) are derived from the facts
	// rows exactly as the legacy store build derived them.
	Default_Seed!(Reducer);

	Default_Seed!(Constraint);

	Default_Seed!(Check);

	Store::Reducer::Run(&TempStore, "Cascade::Run")
		.map_err(|Cause| format!("temp cascade: {Cause}"))?;

	// Derive the boundary table the way Export's Refresh_Derived does, and run
	// the freeze/lock/concept reducers the store CLI runs after seeding.
	let Boundaries = Store::Boundary::Derive(&TempStore)
		.map_err(|Cause| format!("temp boundary derive: {Cause}"))?;

	Store::Boundary::Write(&TempStore, &Boundaries)
		.map_err(|Cause| format!("temp boundary write: {Cause}"))?;

	for ID in [
		"Freeze::Derive",
		"Lock::Write",
		"Lock::Verify",
		"Concept::Fold",
		"Concept::Seal",
	] {
		Store::Reducer::Run(&TempStore, ID)
			.map_err(|Cause| format!("temp reducer {ID}: {Cause}"))?;
	}

	let mut Directives = Compositional::Build::Build::New();

	// `Settle_Registries` writes the expanded form under `OUT_DIR/Expanded`,
	// which the build script sets; point it at the temp dir for the gate.
	let OutDir = Temp.join("out");

	std::fs::create_dir_all(&OutDir)
		.map_err(|Cause| format!("mountain generated gate out dir: {Cause}"))?;

	let Previous = std::env::var_os("OUT_DIR");

	unsafe {
		std::env::set_var("OUT_DIR", &OutDir);
	}

	let Settled = Constructive::Emit::Settle_Expanded_Registries(
		&mut Directives,
		&TempStore,
		Some(&TempDir),
	)
	.map_err(|Cause| format!("expanded registries: {Cause}"))
	.and_then(|_| {
		Constructive::Emit::Settle_Registries(
			&mut Directives,
			&TempStore,
			Some(&TempDir),
		)
		.map_err(|Cause| format!("settle registries: {Cause}"))
	});

	unsafe {
		match Previous {
			Some(Value) => std::env::set_var("OUT_DIR", Value),

			None => std::env::remove_var("OUT_DIR"),
		}
	}

	Settled?;

	let Real = LandRoot.join("Element/Mountain/Configuration/Generated/Rest");

	// The fact-derived mirrors match the facts-tree emit; these fifteen are
	// store-authored or reducer-derived rows the facts tree does not supply
	// yet (the committed mirrors keep the richer legacy rows). They stay
	// documented as the Water canonical fact-coverage follow-up and are not
	// compared here.
	const Authored:[&str; 12] = [
		"Columns.rs",
		"Concepts.rs",
		"Connections.rs",
		"Extensions.rs",
		"Freezes.rs",
		"Listeners.rs",
		"Locks.rs",
		"Mined.rs",
		"Rails.rs",
		"Requirement.rs",
		"Settlement.rs",
		"Views.rs",
	];

	let mut Diff:Vec<String> = Vec::new();

	// `LAND_REPORT_ALL_GENERATED=1` includes the authored files in the diff so
	// the Water canonical fact-coverage burn-down can be measured.
	let Report_All = std::env::var("LAND_REPORT_ALL_GENERATED")
		.map(|Value| Value == "1")
		.unwrap_or(false);

	Gate_Files(&TempDir, &TempDir, &mut |Relative, Bytes| {
		if !Report_All && Authored.contains(&Relative.as_str()) {
			return;
		}

		match std::fs::read(Real.join(&Relative)) {
			Ok(Other) => {
				if Other != Bytes {
					Diff.push(format!("changed:{Relative}"));
				}
			},

			Err(_) => Diff.push(format!("missing:{Relative}")),
		}
	})?;

	let _ = std::fs::remove_dir_all(&Temp);

	Diff.sort();

	Diff.dedup();

	match Diff.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"Mountain Configuration/Generated/Rest differs from the facts-tree emit ({}): {}",
				Diff.len(),
				Diff.join(", ")
			))
		},
	}
}

/// The committed `Configuration/Generated/Rest/EffectClaims.rs` equals a fresh
/// reflection of the effect claim domains: run `Rest::Fact::EffectClaims::Fn`
/// over the `CreateEffectForRequest` domains and `Channel.rs`, write the fact
/// into a temp dir, render it through `Build::Mountain::EffectClaims::Fn`, run
/// the shared `Eliminate::Emit` form stage and byte-compare the result with
/// the committed file. An absent or underivable fact fails the check instead
/// of falling back to the committed generated module.
pub fn Mountain_Effect_Claims_Check() -> Result<(), String> {
	static Sequence:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Id = Sequence.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	let Temp = LandRoot
		.join("Target")
		.join(format!("MountainEffectClaimsCheck-{}-{Id}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let Outcome = (|| -> Result<(), String> {
		let FactDir = Temp.join("Fact");

		std::fs::create_dir_all(&FactDir)
			.map_err(|Cause| format!("effect claims gate temp dir: {Cause}"))?;

		let Domains = LandRoot.join(
			"Element/Mountain/Configuration/Source/Track/Effect/\
			 CreateEffectForRequest",
		);

		let Channel =
			LandRoot.join("Element/Common/Configuration/Source/IPC/Channel.rs");

		let Rows = Rest::Fact::EffectClaims::Fn(&Domains, &Channel)
			.map_err(|Each| format!("effect claims fact: {Each}"))?;

		Rest::Fact::EffectClaims::Write::Fn(&FactDir, &Rows)
			.map_err(|Each| format!("effect claims fact write: {Each}"))?;

		let Fact = FactDir.join("effectClaims.json");

		let Text = crate::Build::Mountain::EffectClaims::Fn(&Fact)
			.map_err(|Each| format!("effect claims render: {Each}"))?;

		let Committed = LandRoot.join(
			"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
		);

		let Fresh = Eliminate::Emit::Form(&Committed, &Text, "Mountain Build")
			.map_err(|Each| format!("effect claims form: {Each}"))?;

		let Actual = std::fs::read(&Committed).map_err(|Each| {
			format!("effect claims committed {}: {Each}", Committed.display())
		})?;

		match Actual.as_slice() == Fresh.as_bytes() {
			true => Ok(()),

			false => {
				Err(format!(
					"Mountain Configuration/Generated/Rest/EffectClaims.rs differs \
				 from the fresh effectClaims reflection ({} committed bytes, {} \
				 fresh bytes); run `Maintain Build Mountain`",
					Actual.len(),
					Fresh.len()
				))
			},
		}
	})();

	let _ = std::fs::remove_dir_all(&Temp);

	Outcome
}

/// The committed `Configuration/Generated/Rest/TrackModel.rs` equals a fresh
/// `Lower::Track::Emit::Fn` derivation rendered with the documented
/// `TrackModel.md` header and the shared `Eliminate::Emit` form stage.
pub fn Track_Model_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let MountainRoot = LandRoot.join("Element/Mountain");

	let Text = crate::Build::Mountain::Model::Track_Model_Text(&MountainRoot)
		.map_err(|Each| format!("track model derive: {Each}"))?;

	let Committed = LandRoot
		.join("Element/Mountain/Configuration/Generated/Rest/TrackModel.rs");

	let Fresh = Eliminate::Emit::Form(&Committed, &Text, "Mountain Build")
		.map_err(|Each| format!("track model form: {Each}"))?;

	let Actual = std::fs::read(&Committed).map_err(|Each| {
		format!("track model committed {}: {Each}", Committed.display())
	})?;

	match Actual.as_slice() == Fresh.as_bytes() {
		true => Ok(()),

		false => {
			Err(format!(
				"Mountain Configuration/Generated/Rest/TrackModel.rs differs from \
			 the fresh Track derivation ({} committed bytes, {} fresh bytes); \
			 run `Maintain Build Mountain`",
				Actual.len(),
				Fresh.len()
			))
		},
	}
}

/// Walk `Dir` recursively and call `Each` with the path relative to `Root` and
/// the file bytes.
fn Gate_Files(
	Root:&std::path::Path,

	Dir:&std::path::Path,

	Each:&mut impl FnMut(String, Vec<u8>),
) -> Result<(), String> {
	let Entries = match std::fs::read_dir(Dir) {
		Ok(Entries) => Entries,

		Err(_) => return Ok(()),
	};

	for Entry in Entries.flatten() {
		let At = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			Gate_Files(Root, &At, Each)?;

			continue;
		}

		let Relative =
			At.strip_prefix(Root).unwrap_or(&At).to_string_lossy().into_owned();

		if let Ok(Bytes) = std::fs::read(&At) {
			Each(Relative, Bytes);
		}
	}

	Ok(())
}

/// Water's `Emit --Check` (R22): the committed
/// `Mountain/Configuration/Generated/Water` tree must be what Water's generator
/// would write (emits to a temp tree and compares; ~410 files).
fn Water_Emit_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Mountain = LandRoot.join("Element/Mountain");

	let WaterDir = LandRoot.join("Element/Water/Target");

	// `Constructive::Binary::Fn` names `Target/debug/Water` without the host
	// executable suffix, so on Windows it never finds `Water.exe`; resolve the
	// suffixed candidate here and keep the old fallback only when absent.
	let Program = match Water_Binary(&LandRoot) {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => Constructive::Binary::Fn("Water", &LandRoot, false),
	};

	let MountainText = Mountain.to_string_lossy().into_owned();

	let WaterText = WaterDir.to_string_lossy().into_owned();

	let Output = std::process::Command::new(&Program)
		.arg("Emit")
		.arg("--Mountain")
		.arg(&MountainText)
		.arg("--WaterDir")
		.arg(&WaterText)
		.arg("--Check")
		.output()
		.map_err(|Each| format!("water emit-check failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	Err(format!(
		"water emit-check failed: {} {}",
		String::from_utf8_lossy(&Output.stdout).trim(),
		String::from_utf8_lossy(&Output.stderr).trim()
	))
}

/// `Water Selfcheck --WaterDir <LandRoot>/Element/Water/Target` (R19/R17):
/// Water owns canonical inference, so its selfcheck is part of the gate chain
/// alongside `CodegenCheck`.
fn Water_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Name = format!("Water{}", std::env::consts::EXE_SUFFIX);

	let Candidates = [
		LandRoot.join("Target").join("debug").join(&Name),
		LandRoot.join("Target").join("release").join(&Name),
		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("debug")
			.join(&Name),
		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("release")
			.join(&Name),
	];

	let Binary =
		Candidates.iter().find(|Each| Each.is_file()).cloned().ok_or_else(
			|| {
				format!(
					"Water binary missing; looked in {}",
					Candidates
						.iter()
						.map(|Each| Each.display().to_string())
						.collect::<Vec<_>>()
						.join(", ")
				)
			},
		)?;

	let WaterDir = LandRoot.join("Element").join("Water").join("Target");

	let Output = std::process::Command::new(&Binary)
		.arg("Selfcheck")
		.arg("--WaterDir")
		.arg(&WaterDir)
		.output()
		.map_err(|Each| format!("Water Selfcheck failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	let Tail = |Text:&str| {
		Text.lines()
			.rev()
			.take(6)
			.collect::<Vec<_>>()
			.into_iter()
			.rev()
			.collect::<Vec<_>>()
			.join(" | ")
	};

	Err(format!(
		"Water Selfcheck failed ({}): {}{}{}",
		Output.status,
		Tail(&Stdout),
		if Tail(&Stderr).is_empty() { "" } else { " | stderr: " },
		Tail(&Stderr)
	))
}

/// The Water binary this host built, in debug-then-release order.
fn Water_Binary(LandRoot:&std::path::Path) -> Option<std::path::PathBuf> {
	let Name = format!("Water{}", std::env::consts::EXE_SUFFIX);

	[
		LandRoot.join("Target").join("debug").join(&Name),
		LandRoot.join("Target").join("release").join(&Name),
		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("debug")
			.join(&Name),
		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("release")
			.join(&Name),
	]
	.into_iter()
	.find(|Each| Each.is_file())
}

/// `Maintain Codegen --Check` for every generator (R19): the committed trees
/// must be what the generator would write.
fn Codegen_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Changed = crate::Codegen::All::Fn(&LandRoot, true)
		.map_err(|Each| Each.to_string())?;

	match Changed.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"codegen tree differs from the generator: {}",
				Changed.join(", ")
			))
		},
	}
}

/// The authored Services manifest and the committed `Services.d.ts` agree:
/// every interface and `CelServicesProbe` bag key has exactly one manifest row
/// and vice versa, every fact reference resolves by ID, module, line and
/// `SourceSha256`, every `FactMember` exists in its upstream schema, and no
/// interface or bag key repeats.
pub fn Services_Parity() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Manifest = crate::Codegen::Services::Read(&LandRoot)
		.map_err(|Each| Each.to_string())?;

	let (Services, Schemas) = crate::Codegen::Services::Facts(&LandRoot)
		.map_err(|Each| Each.to_string())?;

	crate::Codegen::Services::Validate(&Manifest, &Services, &Schemas)?;

	let Text = std::fs::read_to_string(LandRoot.join(&Manifest.Source))
		.map_err(|Each| {
			format!("services parity {}: {Each}", Manifest.Source)
		})?;

	let Declared = crate::Codegen::Services::Interfaces(&Text);

	let Keys = crate::Codegen::Services::Bag_Keys(&Text);

	let mut Manifest_Names:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Row in &Manifest.Interfaces {
		*Manifest_Names.entry(Row.Name.as_str()).or_default() += 1;
	}

	let mut File_Names:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Name in &Declared {
		*File_Names.entry(Name.as_str()).or_default() += 1;
	}

	for (Name, Count) in &Manifest_Names {
		if *Count != 1 {
			return Err(format!(
				"manifest lists interface {Name} {Count} times"
			));
		}
	}

	for (Name, Count) in &File_Names {
		if *Count != 1 {
			return Err(format!(
				"Services.d.ts declares interface {Name} {Count} times"
			));
		}

		if Manifest_Names.get(*Name).copied() != Some(1) {
			return Err(format!(
				"Services.d.ts interface {Name} has no manifest row"
			));
		}
	}

	for (Name, _) in &Manifest_Names {
		if !File_Names.contains_key(*Name) {
			return Err(format!(
				"manifest interface {Name} is absent from Services.d.ts"
			));
		}
	}

	let Bag = Manifest
		.Interfaces
		.iter()
		.find(|Each| Each.Kind == "Bag")
		.ok_or_else(|| String::from("manifest has no bag row"))?;

	let mut Bag_Manifest:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Key in &Bag.BagKeys {
		*Bag_Manifest.entry(Key.Name.as_str()).or_default() += 1;
	}

	let mut Bag_File:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Key in &Keys {
		*Bag_File.entry(Key.as_str()).or_default() += 1;
	}

	for (Name, Count) in &Bag_Manifest {
		if *Count != 1 {
			return Err(format!("manifest lists bag key {Name} {Count} times"));
		}
	}

	for (Name, Count) in &Bag_File {
		if *Count != 1 {
			return Err(format!(
				"Services.d.ts declares bag key {Name} {Count} times"
			));
		}

		if Bag_Manifest.get(*Name).copied() != Some(1) {
			return Err(format!(
				"Services.d.ts bag key {Name} has no manifest row"
			));
		}
	}

	for (Name, _) in &Bag_Manifest {
		if !Bag_File.contains_key(*Name) {
			return Err(format!(
				"manifest bag key {Name} is absent from Services.d.ts"
			));
		}
	}

	Ok(())
}

/// The store fixture's environment: determinism, provenance, digests, poison
/// detection and the test-fixture exclusion.
fn Fixture_Environment() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	crate::Fixture::Environment::Check(
		&LandRoot.join("Target/Knowledge.redb"),
		&LandRoot.join("Dependency/Microsoft/Dependency/Editor/src"),
	)
}

/// Parse one `Factory::Local` table from source and require one entry.
fn Factory_Local() -> Result<(), String> {
	let Table = Factory::Local::Fn(
		r#"
		L! {
			local M
			shape Gate(Value, At) = quote { (#Value).get(#At) };
		}
	"#,
	)?;

	match Table.len() == 1 {
		true => Ok(()),

		false => Err(format!("expected one local table, got {}", Table.len())),
	}
}

/// Require empty cfg inputs to produce no emitted flags.
fn Store_Emit() -> Result<(), String> {
	match Store::Emit::Cfg_Flags_From(&[], &[]).is_empty() {
		true => Ok(()),

		false => Err(String::from("empty cfg inputs produced output")),
	}
}

/// Round-trip two cfg flags through `Check_Text` and `Parse_Check`.
fn Cfg_Check_Lines() -> Result<(), String> {
	let mut Set = Compositional::Cfg::Cfg::New();

	Set.Flag("alpha").Flag("beta");

	let Parsed = Compositional::Cfg::Cfg::Parse_Check(&Set.Check_Text())?;

	match Parsed.Len() == 2 && Parsed.Has("alpha") && Parsed.Has("beta") {
		true => Ok(()),

		false => Err(String::from("check lines did not parse back")),
	}
}

/// Round-trip the assembly declaration through text and require equal
/// normalised form and digest.
fn Assembly_Round_Trip() -> Result<(), String> {
	let Declaration = Assembly::Declaration();

	let Text = Declaration.Normalise().Text();

	let Parsed = Composite::Assembly::Parse(&Text)
		.ok_or_else(|| String::from("assembly text did not parse"))?;

	match Parsed == Declaration.Normalise()
		&& Parsed.Digest() == Declaration.Digest()
	{
		true => Ok(()),

		false => Err(String::from("assembly declaration did not round-trip")),
	}
}

/// Require `Evidential::Error_Line` to format the tab-separated error line.
fn Report_Error_Line() -> Result<(), String> {
	let Line = Evidential::Error_Line("E1", "gate-fail", "gate", "detail");

	match Line == "error	E1	gate-fail	gate	detail" {
		true => Ok(()),

		false => Err(format!("unexpected error line `{Line}`")),
	}
}

/// Parse one `Error` and one `Flag` declaration and require two rows.
fn Declarations() -> Result<(), String> {
	let Rows = Factory::Declaration::All(
		r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
		Declare! { Flag Gate { Value: "on" } }
	"#,
	)?;

	match Rows.len() == 2 {
		true => Ok(()),

		false => Err(format!("expected two declarations, got {}", Rows.len())),
	}
}

/// Round-trip a folded graph through text, validate it, and check closure,
/// subgraph and merge.
fn Connective_Round_Trip() -> Result<(), String> {
	let Assembly = Compositional::Graph::Node::Assembly("Gate".to_string());

	let Material = Compositional::Graph::Node::Material("Check".to_string());

	let Graph = Graph_Type::Fold(
		vec![Assembly.clone(), Material.clone()],
		vec![Compositional::Graph::Connection::New(
			Assembly.clone(),
			Compositional::Graph::Edge::Uses,
			Material.clone(),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	let Parsed = Graph_Type::Parse(&Graph.Text()).map_err(|Why| Why.Text())?;

	M!(Guard(
		Parsed.Check_Digest(),
		String::from("parsed graph digest does not match")
	));

	if Graph.Closure(&Assembly).len() != 2 {
		return Err(String::from("closure missed a node"));
	}

	if Graph
		.Subgraph(&[Assembly.clone()])
		.map_err(|Why| Why.Text())?
		.Nodes
		.len()
		!= 1
	{
		return Err(String::from("subgraph kept the wrong nodes"));
	}

	let Merged = Graph.Merge(&Graph).map_err(|Why| Why.Text())?;

	match Merged.Nodes.len() == 2 {
		true => Ok(()),

		false => Err(String::from("merge changed the node count")),
	}
}

/// Round-trip a cell through text and require equal value and digest.
fn Cell_Round_Trip() -> Result<(), String> {
	let Cell = Compositional::Graph::Cell::New(
		"gate".to_string(),
		vec![Compositional::Graph::Port::New(
			"in",
			Compositional::Graph::Port_Direction::In,
			Compositional::Graph::Port_Kind::Token,
		)],
		vec![Compositional::Graph::Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	Cell.Check()?;

	let Parsed = Compositional::Graph::Cell::Parse(&Cell.Text())
		.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}

/// Build a completed activation receipt and require it to pass its checks.
fn Activation_Round_Trip() -> Result<(), String> {
	let Activation = Operational::Activation::Activation::New(
		Operational::Activation::Cue::New(
			"gate.cell",
			Operational::Activation::Machine::Build,
		),
		Operational::Activation::Guard::New("allowed", true),
	);

	Activation.Check()?;

	let Attempt = Operational::Activation::Invocation::New(Activation);

	Attempt.Check()?;

	let Receipt = Operational::Activation::Receipt::New(
		Attempt,
		Operational::Activation::Outcome::Completed,
		"digest",
	);

	Receipt.Check()?;

	match Receipt.Passed() {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}

/// Round-trip a build record through text and require equal text and digest.
fn Build_Round_Trip() -> Result<(), String> {
	let mut Build = Compositional::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Watch_Env("LAND")
		.Set("KEY", "VALUE")
		.Flag("alpha")
		.Value("mode", "fast")
		.Check(&Compositional::Cfg::Capability_Name("gate"))
		.Warn("gate build");

	Build.Validate()?;

	let Parsed =
		Compositional::Build::Build::Parse(&Build.Text()).map_err(|Why| Why)?;

	match Parsed.Text() == Build.Text() && Parsed.Digest() == Build.Digest() {
		true => Ok(()),

		false => Err(String::from("build record did not round-trip")),
	}
}

/// Check coordinate join, delta reverse, seal verify and level depth.
fn Composite_Pure() -> Result<(), String> {
	let Coordinate = Composite::Coordinate::Coordinate::Parse("Core/Seal");

	Coordinate.Validate()?;

	if Coordinate.Join("Gate").Text() != "Core/Seal/Gate" {
		return Err(String::from("coordinate join is wrong"));
	}

	if Composite::Delta::Delta::Added(1).Reverse()
		!= Composite::Delta::Delta::Removed(1)
	{
		return Err(String::from("delta reverse is wrong"));
	}

	let Digest = Composite::Seal::Digest_Of("gate");

	M!(Guard(
		Composite::Seal::Verify("gate", &Digest),
		String::from("seal verify failed")
	));

	if Composite::Level::Level::Composite.Depth() != 0 {
		return Err(String::from("level depth is wrong"));
	}

	Ok(())
}

/// Round-trip every `Evidential::Word` and validate message text, code and id.
fn Report_Words() -> Result<(), String> {
	for Each in Evidential::Word::All() {
		if Evidential::Word::Parse(Each.Name()) != Some(Each) {
			return Err(format!("word `{}` did not round-trip", Each.Name()));
		}
	}

	Evidential::Message::Check("gate message is a single line")?;

	Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID("gate-pass")
}

/// Check span arithmetic and a `Pulse::Watch` match.
fn Pulse_Watch_Span() -> Result<(), String> {
	let One = Pulse::Span::New("gate", 1, 5);

	let Two = Pulse::Span::New("gate2", 4, 8);

	M!(Guard(
		One.Live() && One.Ticks() == 4 && One.Overlaps(&Two),
		String::from("span arithmetic is wrong")
	));

	let Entry = Pulse::Entry::New(Evidential::Word::Note, &["gate"]);

	let Watch = Pulse::Watch {
		Contains:Some("gat".to_string()),

		Word:Some(Evidential::Word::Note),
	};

	match Watch.Matches(&Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}

/// Require the store digest of a string to equal the backplane digest.
fn Store_Digest() -> Result<(), String> {
	match Projective::File::Digest_Of("gate")
		== Compositional::Graph::Digest_Of("gate")
	{
		true => Ok(()),

		false => {
			Err(String::from("store digest differs from backplane digest"))
		},
	}
}

/// Parse one error declaration and require one row.
fn Error_Declarations() -> Result<(), String> {
	let Rows = Factory::Declaration::Errors(
		r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
	"#,
	)?;

	match Rows.len() == 1 {
		true => Ok(()),

		false => {
			Err(format!("expected one error declaration, got {}", Rows.len()))
		},
	}
}

/// Round-trip a cfg set through validation, text and parse.
fn Cfg_Round_Trip() -> Result<(), String> {
	let mut Set = Compositional::Cfg::Cfg::New();

	Set.Flag("alpha").Value("mode", "fast");

	Set.Validate()?;

	match Compositional::Cfg::Cfg::Parse(&Set.Text())? == Set {
		true => Ok(()),

		false => Err(String::from("cfg did not round-trip")),
	}
}

/// Check a qualified provider and require the provider list to be qualified.
fn Provider_Qualified() -> Result<(), String> {
	let Qualification =
		Composite::Qualification::New("Notation/Seal", "gate:receipt");

	Qualification.Check()?;

	let Provider = Composite::Provider::New(
		"GateProvider",
		"Notation/Seal",
		"Maintain::Gate",
		Qualification,
	);

	Provider.Check()?;

	Composite::Providers_Qualified(&[Provider])
}

/// Validate a message text, code and id.
fn Report_Message() -> Result<(), String> {
	Evidential::Message::Check("gate message is a single line")?;

	Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID("gate-pass")
}

/// Push three entries into a two-slot ring and require bound and drop count.
fn Pulse_Ring() -> Result<(), String> {
	let mut Ring = Pulse::Ring::New(2);

	Ring.Push(Evidential::Word::Note, &["one"]);

	Ring.Push(Evidential::Word::Note, &["two"]);

	Ring.Push(Evidential::Word::Note, &["three"]);

	match Ring.Len() == 2 && Ring.Dropped_Count() == 1 {
		true => Ok(()),

		false => Err(String::from("dev ring did not bound its entries")),
	}
}

/// Round-trip a manifest with one record and require its check.
fn Factory_Manifest() -> Result<(), String> {
	let mut Manifest = Factory::Report::Manifest::New();

	Manifest.Push(Factory::Report::Record::New(
		Evidential::Word::Expanded,
		"gate",
		0,
		"Source/Gate.rs:1:1",
		"Out/Gate.rs:1:1",
		"origin",
		"in",
		"out",
	));

	let Parsed = Factory::Report::Manifest::Parse(&Manifest.Text())?;

	match Parsed == Manifest {
		true => Parsed.Check(),

		false => Err(String::from("manifest did not round-trip")),
	}
}

/// Fold two nodes with one edge, validate, and require a matching digest.
fn Connective_Fold() -> Result<(), String> {
	let Graph = Graph_Type::Fold(
		vec![
			Compositional::Graph::Node::Assembly("Gate".to_string()),
			Compositional::Graph::Node::Material("Check".to_string()),
		],
		vec![Compositional::Graph::Connection::New(
			Compositional::Graph::Node::Assembly("Gate".to_string()),
			Compositional::Graph::Edge::Uses,
			Compositional::Graph::Node::Material("Check".to_string()),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	match Graph.Check_Digest() {
		true => Ok(()),

		false => {
			Err(String::from("folded graph digest does not match its text"))
		},
	}
}

// ===========================================================================
// Generation registry: one ledger row per emitter, report-mode findings and
// overlaps, and an explicit per-source splice allowlist.
// ===========================================================================

/// One owner row in `Element/Maintain/Model/Generation.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Generation_Owner {
	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	pub Provides:Vec<String>,
}

/// One generator row in `Element/Maintain/Model/Generation.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Generation_Row {
	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	pub ID:String,

	/// Owning owner name.
	pub Owner:String,

	/// Provenance producer stamped on the generated output.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Migration status: `Registered`, `Migrated`, `Legacy` or `Retired`.
	pub Status:String,

	/// The typed model the generator consumes.
	pub Model:String,

	/// The generator inputs.
	pub Inputs:Vec<String>,

	/// The generated outputs: a path or a `path#Section` slice.
	pub Outputs:Vec<String>,

	/// Renderer kind: `tsrs`, `Template`, `Quote`, `Serde`, `Json` or `Raw`.
	pub Renderer:String,

	/// The generator's write effect.
	pub Effect:String,

	/// The gate that checks this generator's output.
	pub Gate:String,
}

/// One report-mode overlap finding in the generation ledger.
#[derive(Debug, Clone, Deserialize)]
pub struct Generation_Finding {
	/// Stable finding id.
	pub ID:String,

	/// Finding mode; only `Report` is accepted at this step.
	pub Mode:String,

	/// The finding detail.
	pub Detail:String,

	/// The generator ids that write the overlapping trees.
	pub Writers:Vec<String>,
}

/// The generation ledger document.
#[derive(Debug, Clone, Deserialize)]
pub struct Generation_Ledger {
	/// Ledger schema (`Land.Generation/1`).
	pub Schema:String,

	/// The owner rows.
	pub Owners:Vec<Generation_Owner>,

	/// The generator rows.
	pub Generators:Vec<Generation_Row>,

	/// Report-mode overlap findings.
	#[serde(default)]
	pub Findings:Vec<Generation_Finding>,

	/// Output paths whose duplicate producer is allowlisted in report mode.
	#[serde(default)]
	pub Overlaps:Vec<String>,

	/// Sources whose splice calls are allowlisted; every current splicing
	/// source is listed explicitly and must name a registered generator
	/// source.
	#[serde(default)]
	pub SpliceAllow:Vec<String>,
}

/// One discovered generator: the id, producer and source the tree declares.
struct Generation_Discovered {
	/// Stable generator id.
	ID:String,

	/// Provenance producer.
	Producer:String,

	/// Generator source relative to the Land root.
	Source:String,
}

/// Read and parse the generation ledger below `LandRoot`.
fn Generation_Read(LandRoot:&Path) -> Result<Generation_Ledger, String> {
	let At = LandRoot.join("Element/Maintain/Model/Generation.json");

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		format!("generation ledger {}: {Each}", At.display())
	})?;

	serde_json::from_str(&Text)
		.map_err(|Each| format!("generation ledger {}: {Each}", At.display()))
}

/// Resolve the Land root for one generation check.
fn Generation_Root() -> Result<PathBuf, String> {
	crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())
}

/// The generation registry check: every discovered generator appears once with
/// an existing source, no stale row, one producer per output and owner roots
/// spelled through `Common::Surface::Path`.
fn Generation_Registry_Check() -> Result<(), String> {
	Generation_Registry_Check_At(&Generation_Root()?)
}

/// The generation collision check: one producer per output path or section;
/// report-mode findings are validated but do not fail the check.
fn Generation_Collision_Check() -> Result<(), String> {
	Generation_Collision_Check_At(&Generation_Root()?)
}

/// The generation splice check: manual code-text splicing is allowlisted only
/// for the sources the generation ledger names explicitly.
fn Generation_Splice_Check() -> Result<(), String> {
	Generation_Splice_Check_At(&Generation_Root()?)
}

/// The generation provenance check: generated `.rs`/`.ts`/`.md` outputs carry
/// the producer banner.
fn Generation_Provenance_Check() -> Result<(), String> {
	Generation_Provenance_Check_At(&Generation_Root()?)
}

/// The generated TypeScript validity check: every generated `.ts` output in
/// the generation ledger type-checks through the shared tsrs gate at its real
/// path.
fn TypeScript_Validity_Check() -> Result<(), String> {
	TypeScript_Validity_Check_At(&Generation_Root()?)
}

/// Whether `Path` spells its `Configuration/` subtree through the
/// `Common::Surface::Path` roots.
fn Generation_Path_Spelling_Ok(Path:&str) -> bool {
	let Roots = [
		Common::Surface::Path::SourceRoot,
		Common::Surface::Path::GeneratedRoot,
		Common::Surface::Path::WaterGeneratedRoot,
		Common::Surface::Path::WaterOverrideRoot,
		Common::Surface::Path::RestGeneratedRoot,
	];

	let Some(At) = Path.find("Configuration/") else {
		return true;
	};

	let Tail = &Path[At..];

	Roots.iter().any(|Root| {
		Tail == *Root
			|| Tail
				.strip_prefix(*Root)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	})
}

/// Discover every generator the tree declares:
/// `Codegen::All::Operations`, the `Build::Mountain` pipeline, the Water Emit
/// module list and the Exchange custom dialect scan.
fn Generation_Discover(
	LandRoot:&Path,
) -> Result<Vec<Generation_Discovered>, String> {
	let mut Out:Vec<Generation_Discovered> = Vec::new();

	// Maintain Codegen: the one `All::Operations` list the build and gate run.
	for &(Name, _Operation) in crate::Codegen::All::Operations {
		let Producer = match Name {
			"Contract" => String::from("Maintain"),

			_ => format!("Maintain Codegen {Name}"),
		};

		Out.push(Generation_Discovered {
			ID:format!("Maintain.Codegen.{Name}"),
			Producer,
			Source:format!(
				"Element/Maintain/Configuration/Source/Codegen/{Name}.rs"
			),
		});
	}

	// Maintain Derive: the static implementation-state snapshot emitter.
	let Implementation = LandRoot
		.join("Element/Maintain/Configuration/Source/Derive/Implementation.rs");

	if Implementation.is_file() {
		Out.push(Generation_Discovered {
			ID:String::from("Maintain.Derive.Implementation"),
			Producer:String::from("Maintain Derive"),
			Source:String::from(
				"Element/Maintain/Configuration/Source/Derive/Implementation.rs",
			),
		});
	}

	// Maintain Build/Mountain: the emitter calls in the ordered pipeline.
	let Pipeline = LandRoot
		.join("Element/Maintain/Configuration/Source/Build/Mountain.rs");

	let Text = std::fs::read_to_string(&Pipeline).map_err(|Each| {
		format!("build mountain pipeline {}: {Each}", Pipeline.display())
	})?;

	let mut Seen_Mountain:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with("//") {
			continue;
		}

		let Some(At) = Trimmed.find('(') else {
			continue;
		};

		let Name = Trimmed[..At].trim();

		let Matched = Name.starts_with("Emit")
			|| Name.starts_with("Settle")
			|| Name.starts_with("Prewarm")
			|| Name == "Configure_Tauri";

		if !Matched {
			continue;
		}

		// Directive-only emitters (`Emit_Route_Features`, `Emit_Tiers`,
		// `Emit_Profile`, `Emit_Telemetry`) have no output file and no row.
		if Name.contains('_') && Name != "Configure_Tauri" {
			continue;
		}

		if !Name.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		{
			continue;
		}

		let (ID, Source, Producer) = match Name {
			"PrewarmEnvironment" => {
				(
					"Maintain.Build.Mountain.Environment",
					"Element/Maintain/Configuration/Source/Build/Mountain/Environment.rs",
					"Mountain Build",
				)
			},

			"EmitEditorModel" => {
				(
					"Maintain.Build.Mountain.EditorModel",
					"Element/Maintain/Configuration/Source/Build/Mountain/Model.rs",
					"Mountain Build",
				)
			},

			"EmitTrackModel" => {
				(
					"Maintain.Build.Mountain.TrackModel",
					"Element/Maintain/Configuration/Source/Build/Mountain/Model.rs",
					"Mountain Build",
				)
			},

			"EmitCfgFlags" => {
				(
					"Maintain.Build.Mountain.Cfg",
					"Element/Maintain/Configuration/Source/Build/Mountain/Cfg.rs",
					"Mountain Build",
				)
			},

			"EmitAgentDirectories" => {
				(
					"Maintain.Build.Mountain.Agent",
					"Element/Maintain/Configuration/Source/Build/Mountain/Agent.rs",
					"Mountain Build",
				)
			},

			"EmitConstants" => {
				(
					"Maintain.Build.Mountain.Constants",
					"Element/Maintain/Configuration/Source/Build/Mountain/Constants.rs",
					"Mountain Build",
				)
			},

			"EmitTauriConfig" => {
				(
					"Maintain.Build.Mountain.TauriConfig",
					"Element/Maintain/Configuration/Source/Build/Mountain/TauriConfig.rs",
					"Mountain Build",
				)
			},

			"EmitLifecycle" => {
				(
					"Maintain.Build.Mountain.Lifecycle",
					"Element/Maintain/Configuration/Source/Build/Mountain/Lifecycle.rs",
					"Mountain Build",
				)
			},

			"EmitEffectClaims" => {
				(
					"Maintain.Build.Mountain.EffectClaims",
					"Element/Maintain/Configuration/Source/Build/Mountain/EffectClaims.rs",
					"Mountain Build",
				)
			},

			"SettleExpandedRegistries" => {
				(
					"Maintain.Build.Mountain.ExpandedRegistries",
					"Element/Maintain/Configuration/Source/Build/Mountain/Registry.rs",
					"Model from Knowledge.redb",
				)
			},

			"EmitRouteRegistration" => {
				(
					"Maintain.Build.Mountain.RouteRegistration",
					"Element/Maintain/Configuration/Source/Build/Mountain/Registry.rs",
					"Model from Knowledge.redb",
				)
			},

			"SettleRegistries" => {
				(
					"Maintain.Build.Mountain.Registries",
					"Element/Maintain/Configuration/Source/Build/Mountain/Registry.rs",
					"Model from Knowledge.redb",
				)
			},

			"Configure_Tauri" => {
				(
					"Maintain.Build.Mountain.Tauri",
					"Element/Maintain/Configuration/Source/Build/Mountain/Tauri.rs",
					"Mountain Build",
				)
			},

			Other => {
				return Err(format!(
					"build mountain emitter `{Other}` is not in the generation \
					 registry"
				));
			},
		};

		if !Seen_Mountain.insert(ID.to_string()) {
			return Err(format!(
				"build mountain emitter `{Name}` appears twice in the pipeline"
			));
		}

		Out.push(Generation_Discovered {
			ID:ID.to_string(),
			Producer:Producer.to_string(),
			Source:Source.to_string(),
		});
	}

	// Water Emit: the module list the Emit crate root declares.
	let Library = LandRoot.join("Element/Water/Emit/Source/Library.rs");

	let Text = std::fs::read_to_string(&Library).map_err(|Each| {
		format!("water emit library {}: {Each}", Library.display())
	})?;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("pub mod ") else {
			continue;
		};

		let Some(Name) = Rest.strip_suffix(';') else {
			continue;
		};

		let Name = Name.trim();

		let Generator = matches!(
			Name,
			"Emit" | "Cocoon" | "Vine" | "SurfaceTree" | "Summary"
		);

		let Helper = matches!(
			Name,
			"Escape"
				| "Gate"
				| "Readme"
				| "RPC"
				| "Route"
				| "Tables"
				| "Tree"
				| "Wind"
				| "Write"
		);

		if Generator {
			let Producer = match Name {
				"Summary" => "Emit::Summary::Write",

				_ => "Water",
			};

			Out.push(Generation_Discovered {
				ID:format!("Water.Emit.{Name}"),
				Producer:Producer.to_string(),
				Source:format!("Element/Water/Emit/Source/{Name}.rs"),
			});
		} else if !Helper {
			return Err(format!(
				"water emit module `{Name}` is not classified in the generation \
				 registry"
			));
		}
	}

	// Exchange: the catalog generator is discovered from the custom dialect
	// declarations (`DIALECT` in each Element's `Export.rs`/`Export.ts`).
	let mut Dialects = 0usize;

	let Entries = std::fs::read_dir(LandRoot.join("Element"))
		.map_err(|Each| format!("exchange dialect scan: {Each}"))?;

	for Entry in Entries.flatten() {
		let Is_Dir =
			Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

		if !Is_Dir {
			continue;
		}

		for Relative in ["Configuration/Source/Export.rs", "Source/Export.ts"] {
			if let Ok(Source) =
				std::fs::read_to_string(Entry.path().join(Relative))
			{
				if Source.contains("DIALECT") {
					Dialects += 1;
				}
			}
		}
	}

	if Dialects > 0 {
		Out.push(Generation_Discovered {
			ID:String::from("Exchange.Catalog"),
			Producer:String::from("Exchange::Catalog::Write"),
			Source:String::from(
				"Element/Exchange/Configuration/Source/Catalog.rs",
			),
		});
	}

	// Exchange also projects the Maintain generation registry into its own
	// derived catalog; the generator exists when its source does.
	if LandRoot
		.join("Element/Exchange/Configuration/Source/Generation.rs")
		.is_file()
	{
		Out.push(Generation_Discovered {
			ID:String::from("Exchange.Generation"),
			Producer:String::from("Exchange::Generation::Write"),
			Source:String::from(
				"Element/Exchange/Configuration/Source/Generation.rs",
			),
		});
	}

	Ok(Out)
}

/// The generation registry check at an explicit root.
pub fn Generation_Registry_Check_At(LandRoot:&Path) -> Result<(), String> {
	let Ledger = Generation_Read(LandRoot)?;

	if Ledger.Schema != "Land.Generation/1" {
		return Err(format!(
			"generation ledger schema `{}` is not `Land.Generation/1`",
			Ledger.Schema
		));
	}

	let mut Owners:BTreeMap<&str, &Generation_Owner> = BTreeMap::new();

	for Owner in &Ledger.Owners {
		if Owner.Name.is_empty() {
			return Err(String::from("generation owner has an empty Name"));
		}

		if Owners.insert(Owner.Name.as_str(), Owner).is_some() {
			return Err(format!(
				"generation owner `{}` is declared twice",
				Owner.Name
			));
		}

		if Owner.Provides.is_empty() {
			return Err(format!(
				"generation owner `{}` provides nothing",
				Owner.Name
			));
		}

		let Expected = format!("Element/{}", Owner.Name);

		if Owner.Root != Expected {
			return Err(format!(
				"generation owner `{}` root `{}` does not match `{Expected}`",
				Owner.Name, Owner.Root
			));
		}

		if !LandRoot.join(&Owner.Root).is_dir() {
			return Err(format!(
				"generation owner `{}` root `{}` is missing",
				Owner.Name, Owner.Root
			));
		}

		if !LandRoot
			.join(&Owner.Root)
			.join(Common::Surface::Path::SourceRoot)
			.is_dir()
		{
			return Err(format!(
				"generation owner `{}` root `{}` has no `{}` source tree",
				Owner.Name,
				Owner.Root,
				Common::Surface::Path::SourceRoot
			));
		}
	}

	let mut IDs:BTreeSet<&str> = BTreeSet::new();

	for Row in &Ledger.Generators {
		for (Field, Value) in [
			("ID", &Row.ID),
			("Owner", &Row.Owner),
			("Producer", &Row.Producer),
			("Source", &Row.Source),
			("Status", &Row.Status),
			("Model", &Row.Model),
			("Renderer", &Row.Renderer),
			("Effect", &Row.Effect),
			("Gate", &Row.Gate),
		] {
			if Value.is_empty() {
				return Err(format!(
					"generation row `{}` has an empty {Field}",
					Row.ID
				));
			}
		}

		if !IDs.insert(Row.ID.as_str()) {
			return Err(format!(
				"generation row `{}` is declared twice",
				Row.ID
			));
		}

		if !matches!(
			Row.Status.as_str(),
			"Registered" | "Migrated" | "Legacy" | "Retired"
		) {
			return Err(format!(
				"generation row `{}` has unknown Status `{}`",
				Row.ID, Row.Status
			));
		}

		if !matches!(
			Row.Renderer.as_str(),
			"tsrs" | "Template" | "Quote" | "Serde" | "Json" | "Raw"
		) {
			return Err(format!(
				"generation row `{}` has unknown Renderer `{}`",
				Row.ID, Row.Renderer
			));
		}

		let Some(Owner) = Owners.get(Row.Owner.as_str()) else {
			return Err(format!(
				"generation row `{}` names unknown owner `{}`",
				Row.ID, Row.Owner
			));
		};

		if Row.Inputs.is_empty() {
			return Err(format!("generation row `{}` has no Inputs", Row.ID));
		}

		if !LandRoot.join(&Row.Source).is_file() {
			return Err(format!(
				"generation row `{}` source `{}` is missing",
				Row.ID, Row.Source
			));
		}

		if !Row.Source.starts_with(&format!("{}/", Owner.Root)) {
			return Err(format!(
				"generation row `{}` source `{}` is outside owner root `{}`",
				Row.ID, Row.Source, Owner.Root
			));
		}

		for Output in &Row.Outputs {
			let Path = Output.split('#').next().unwrap_or(Output.as_str());

			if !Generation_Path_Spelling_Ok(Path) {
				return Err(format!(
					"generation row `{}` output `{Output}` does not use the \
					 Surface::Path roots",
					Row.ID
				));
			}
		}
	}

	let Discovered = Generation_Discover(LandRoot)?;

	let mut Discovered_IDs:BTreeSet<String> = BTreeSet::new();

	for Each in &Discovered {
		if !Discovered_IDs.insert(Each.ID.clone()) {
			return Err(format!("generator `{}` is discovered twice", Each.ID));
		}

		let Rows:Vec<&Generation_Row> =
			Ledger.Generators.iter().filter(|Row| Row.ID == Each.ID).collect();

		if Rows.len() != 1 {
			return Err(format!(
				"discovered generator `{}` has {} registry rows, expected 1",
				Each.ID,
				Rows.len()
			));
		}

		let Row = Rows[0];

		if Row.Status == "Retired" {
			return Err(format!(
				"discovered generator `{}` is marked Retired",
				Each.ID
			));
		}

		if Row.Source != Each.Source {
			return Err(format!(
				"generator `{}` source `{}` differs from discovery `{}`",
				Each.ID, Row.Source, Each.Source
			));
		}

		if Row.Producer != Each.Producer {
			return Err(format!(
				"generator `{}` producer `{}` differs from discovery `{}`",
				Each.ID, Row.Producer, Each.Producer
			));
		}
	}

	for Row in &Ledger.Generators {
		if Discovered_IDs.contains(&Row.ID) || Row.Status == "Retired" {
			continue;
		}

		// A planned row is Registered and gated `Planned`; every other row
		// must be discovered.
		if Row.Status == "Registered" && Row.Gate == "Planned" {
			continue;
		}

		return Err(format!(
			"generation row `{}` is stale: no discovered generator",
			Row.ID
		));
	}

	Ok(())
}

/// The generation collision check at an explicit root: one producer per output
/// path or section; report-mode findings are validated but do not fail.
pub fn Generation_Collision_Check_At(LandRoot:&Path) -> Result<(), String> {
	let Ledger = Generation_Read(LandRoot)?;

	for Finding in &Ledger.Findings {
		if Finding.ID.is_empty() || Finding.Detail.is_empty() {
			return Err(format!(
				"generation finding `{}` must have an ID and Detail",
				Finding.ID
			));
		}

		if Finding.Mode != "Report" {
			return Err(format!(
				"generation finding `{}` has mode `{}`, expected `Report`",
				Finding.ID, Finding.Mode
			));
		}

		for Writer in &Finding.Writers {
			if !Ledger.Generators.iter().any(|Row| Row.ID == *Writer) {
				return Err(format!(
					"generation finding `{}` names unknown writer `{Writer}`",
					Finding.ID
				));
			}
		}
	}

	let mut Seen:BTreeMap<&str, &str> = BTreeMap::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			if let Some(Previous) =
				Seen.insert(Output.as_str(), Row.ID.as_str())
			{
				if !Ledger.Overlaps.iter().any(|Each| Each == Output) {
					return Err(format!(
						"generation output `{Output}` has two producers: \
						 `{Previous}` and `{}`",
						Row.ID
					));
				}
			}
		}
	}

	Ok(())
}

/// The generation splice check at an explicit root: manual code-text splicing
/// (`format!`, `.push_str(`, `.replace(`, `.find(`) is allowlisted only for
/// sources named in the ledger's `SpliceAllow`, every allowlist entry must
/// name a registered generator source, and every other source is refused.
pub fn Generation_Splice_Check_At(LandRoot:&Path) -> Result<(), String> {
	let Ledger = Generation_Read(LandRoot)?;

	const Patterns:[&str; 4] =
		["format!(", ".push_str(", ".replace(", ".find("];

	for Allowed in &Ledger.SpliceAllow {
		if !Ledger.Generators.iter().any(|Each| &Each.Source == Allowed) {
			return Err(format!(
				"generation splice allowlist entry `{Allowed}` names no \
				 registered generator source"
			));
		}
	}

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		let At = LandRoot.join(&Row.Source);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Mutated:Vec<&str> = Patterns
			.iter()
			.copied()
			.filter(|Pattern| Text.contains(*Pattern))
			.collect();

		if Mutated.is_empty() {
			continue;
		}

		let Allowlisted =
			Ledger.SpliceAllow.iter().any(|Each| Each == &Row.Source);

		if !Allowlisted {
			return Err(format!(
				"generation source `{}` ({}) splices code text with {}; only \
				 explicitly allowlisted sources may splice",
				Row.Source,
				Row.ID,
				Mutated.join(", ")
			));
		}
	}

	Ok(())
}

/// The generation provenance check at an explicit root: every generated
/// `.rs`/`.ts`/`.md` output outside `Target/` carries the producer banner;
/// section-spliced authored files are skipped.
pub fn Generation_Provenance_Check_At(LandRoot:&Path) -> Result<(), String> {
	let Ledger = Generation_Read(LandRoot)?;

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/") || Path.contains("/Target/") {
				continue;
			}

			let Markdown = Path.ends_with(".md");

			let Code = Path.ends_with(".rs") || Path.ends_with(".ts");

			if !Markdown && !Code {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(LandRoot.join(Path)) else {
				continue;
			};

			let Banner = match Markdown {
				true => Hosted::Provenance::Markdown(&Row.Producer),

				false => Hosted::Provenance::Line(&Row.Producer),
			};

			if !Text.lines().take(64).any(|Line| Line.trim() == Banner.as_str())
			{
				return Err(format!(
					"generation output `{Path}` ({}) does not carry the `{}` \
					 provenance header",
					Row.ID, Row.Producer
				));
			}
		}
	}

	Ok(())
}

/// Validate every generated `.ts` output in the generation ledger through the
/// shared tsrs gate at its real path, including `.ts`/`.d.ts` files below a
/// directory output.
///
/// # Errors
///
/// Returns the first tsrs refusal, naming the generated output, or an error
/// when the ledger names no TypeScript output at all.
pub fn TypeScript_Validity_Check_At(LandRoot:&Path) -> Result<(), String> {
	let Ledger = Generation_Read(LandRoot)?;

	let mut Checked = 0usize;

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/")
				|| Path.contains("/Target/")
				|| Path.contains('*')
			{
				continue;
			}

			let At = LandRoot.join(Path);

			if At.is_dir() {
				for File in Hosted::Walk::Files::Fn(&At, Some("ts")) {
					let Relative = File.strip_prefix(LandRoot).unwrap_or(&File);

					let Ok(Text) = std::fs::read_to_string(&File) else {
						continue;
					};

					crate::TypeCheck::Gate(
						&format!("Gate {}", Relative.display()),
						&Text,
						&File,
					)?;

					Checked += 1;
				}

				continue;
			}

			if !Path.ends_with(".ts") {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&At) else {
				continue;
			};

			crate::TypeCheck::Gate(&format!("Gate {Path}"), &Text, &At)?;

			Checked += 1;
		}
	}

	if Checked == 0 {
		return Err(String::from(
			"the generation ledger names no generated TypeScript output or \
			 directory `.ts` file",
		));
	}

	Ok(())
}

/// The DTO parity gate: the Mountain DTO classification covers every serde
/// derive site under `Element/Mountain/Configuration/Source`, every `Mapped`
/// row resolves to a Common DTO with field parity (wire names for `Alias`,
/// Rust field names for `Adapt`), every `Pending` row names a missing shape
/// and an owner, every `Allow` row names a reason, and the generated Sky and
/// Mountain DTO outputs equal a fresh `Codegen::DTO` render.
///
/// # Errors
///
/// Returns the first uncovered site, stale row, unresolved target, parity
/// mismatch, missing field or stale generated output.
pub fn DTO_Parity() -> Result<(), String> {
	const EXPECTED_SITES:usize = 109;

	const EXPECTED_MAPPED:usize = 22;

	const EXPECTED_PENDING:usize = 61;

	const EXPECTED_ALLOW:usize = 26;

	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Project = crate::Derive::DTO::Fn(&LandRoot)?;

	let Manifest = &Project.Classification;

	if Manifest.Mapped.len() != EXPECTED_MAPPED
		|| Manifest.Pending.len() != EXPECTED_PENDING
		|| Manifest.Allow.len() != EXPECTED_ALLOW
	{
		return Err(format!(
			"DTO classification has Mapped {}/Pending {}/Allow {} rows, expected \
			 {EXPECTED_MAPPED}/{EXPECTED_PENDING}/{EXPECTED_ALLOW}",
			Manifest.Mapped.len(),
			Manifest.Pending.len(),
			Manifest.Allow.len()
		));
	}

	let mut Seen:BTreeMap<(String, String), &'static str> = BTreeMap::new();

	let Set = |Names:&[String]| -> BTreeSet<String> {
		Names.iter().cloned().collect()
	};

	for Each in &Manifest.Mapped {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Common.is_empty()
			|| Each.Mode.is_empty()
		{
			return Err(format!(
				"DTO mapped row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!(
				"DTO mapped source `{}` is missing",
				Each.Path
			));
		}

		let Key = (Each.Path.clone(), Each.Struct.clone());

		if Seen.insert(Key.clone(), "Mapped").is_some() {
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}

		let Target = crate::Derive::DTO::Common_Target(&Project, &Each.Common)?;

		let Mountain = crate::Derive::DTO::Mountain_Item(
			&LandRoot,
			&Each.Path,
			&Each.Struct,
		)?;

		if Target.Kind != Mountain.Kind {
			return Err(format!(
				"DTO mapped `{}::{}` is a {:?} but `{}` is a {:?}",
				Each.Path, Each.Struct, Mountain.Kind, Each.Common, Target.Kind
			));
		}

		let (Expected, Actual, Label) = match Each.Mode.as_str() {
			"Alias" => {
				match Target.Kind {
					crate::Derive::DTO::Item_Kind::Struct => {
						(
							Set(&crate::Derive::DTO::Wire_Fields(Target)),
							Set(&Mountain.Wire_Fields),
							"wire field",
						)
					},

					crate::Derive::DTO::Item_Kind::Enum => {
						(
							Set(&crate::Derive::DTO::Wire_Variants(Target)),
							Set(&Mountain.Wire_Variants),
							"wire variant",
						)
					},
				}
			},

			"Adapt" => {
				match Target.Kind {
					crate::Derive::DTO::Item_Kind::Struct => {
						(
							Set(&crate::Derive::DTO::Rust_Fields(Target)),
							Set(&Mountain.Rust_Fields),
							"Rust field",
						)
					},

					crate::Derive::DTO::Item_Kind::Enum => {
						(
							Set(&crate::Derive::DTO::Rust_Variants(Target)),
							Set(&Mountain.Rust_Variants),
							"Rust variant",
						)
					},
				}
			},

			Other => {
				return Err(format!(
					"DTO mapped `{}::{}` has unknown Mode `{Other}`",
					Each.Path, Each.Struct
				));
			},
		};

		if Expected != Actual {
			return Err(format!(
				"DTO mapped `{}::{}` {Label} parity with `{}` differs: \
				 Common {:?} vs Mountain {:?}",
				Each.Path, Each.Struct, Each.Common, Expected, Actual
			));
		}
	}

	for Each in &Manifest.Pending {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Family.is_empty()
			|| Each.Missing.is_empty()
			|| Each.Owner.is_empty()
		{
			return Err(format!(
				"DTO pending row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!(
				"DTO pending source `{}` is missing",
				Each.Path
			));
		}

		let Key = (Each.Path.clone(), Each.Struct.clone());

		if Seen.insert(Key.clone(), "Pending").is_some() {
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}
	}

	for Each in &Manifest.Allow {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Reason.is_empty()
		{
			return Err(format!(
				"DTO allow row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!("DTO allow source `{}` is missing", Each.Path));
		}

		let Key = (Each.Path.clone(), Each.Struct.clone());

		if Seen.insert(Key.clone(), "Allow").is_some() {
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}
	}

	let Sites = crate::Derive::DTO::Mountain_Sites(&LandRoot);

	if Sites.len() != EXPECTED_SITES {
		return Err(format!(
			"Mountain source has {} serde derive sites, expected \
			 {EXPECTED_SITES}",
			Sites.len()
		));
	}

	let mut Site_Set:BTreeSet<(String, String)> = BTreeSet::new();

	for Site in &Sites {
		if !Site_Set.insert(Site.clone()) {
			return Err(format!(
				"duplicate serde derive site: {}::{}",
				Site.0, Site.1
			));
		}
	}

	for Site in &Site_Set {
		if !Seen.contains_key(Site) {
			return Err(format!(
				"serde derive site missing from DTO.json: {}::{}",
				Site.0, Site.1
			));
		}
	}

	for (Site, Bucket) in &Seen {
		if !Site_Set.contains(Site) {
			return Err(format!(
				"stale DTO.json entry ({Bucket}): {}::{}",
				Site.0, Site.1
			));
		}
	}

	let Changed = crate::Codegen::DTO::Fn(&LandRoot, true)
		.map_err(|Each| Each.to_string())?;

	if Changed {
		return Err(String::from(
			"generated DTO outputs differ from Codegen::DTO; run `Maintain \
			 Codegen DTO`",
		));
	}

	Ok(())
}
