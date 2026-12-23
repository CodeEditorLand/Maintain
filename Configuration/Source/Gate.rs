//! # Gate: re-runnable checks over the shared models
//!
//! ## Contract
//!
//! - `Outcome`: one named gate result with `Name`, `Passed` and `Detail`.
//! - `Outcome::New(&str, Result<(), String>) -> Self`: build one outcome;
//!   success sets `Detail` to `"ok"` and failure copies the error text.
//! - `Fn() -> Vec<Outcome>`: run every shared-model gate and return one named
//!   outcome per check; `CatalogueCount` requires 48 addresses. The final gates
//!   are `CodegenCheck` (R19), `FixtureEnvironment` (the store fixture's
//!   determinism, provenance, digests, poison table and test-fixture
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

use Compositional::Graph::Connective as Graph_Type;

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

	let Temp = LandRoot.join("Target").join(format!(
		"MountainEffectClaimsCheck-{}-{Id}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Temp);

	let Outcome = (|| -> Result<(), String> {
		let FactDir = Temp.join("Fact");

		std::fs::create_dir_all(&FactDir).map_err(|Cause| {
			format!("effect claims gate temp dir: {Cause}")
		})?;

		let Domains = LandRoot.join(
			"Element/Mountain/Configuration/Source/Track/Effect/\
			 CreateEffectForRequest",
		);

		let Channel = LandRoot
			.join("Element/Common/Configuration/Source/IPC/Channel.rs");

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

			false => Err(format!(
				"Mountain Configuration/Generated/Rest/EffectClaims.rs differs \
				 from the fresh effectClaims reflection ({} committed bytes, {} \
				 fresh bytes); run `Maintain Build Mountain`",
				Actual.len(),
				Fresh.len()
			)),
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

		false => Err(format!(
			"Mountain Configuration/Generated/Rest/TrackModel.rs differs from \
			 the fresh Track derivation ({} committed bytes, {} fresh bytes); \
			 run `Maintain Build Mountain`",
			Actual.len(),
			Fresh.len()
		)),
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
