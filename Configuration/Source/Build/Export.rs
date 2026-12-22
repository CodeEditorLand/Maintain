//! # Build::Export: the export runner's functional driver
//!
//! ## Contract
//!
//! - `Context`: inputs one export handler reads (profile, store path, the two
//!   pure rows, root, Rest binary, environment, configuration, build args).
//! - `Outcome`: one handler's digest, command, gate and receipt.
//! - `Handler`: `fn(&Context) -> Result<Outcome, String>`.
//! - `Handler_For(&str) -> Option<Handler>`: resolves the eight non-retire
//!   hooks `resolve`, `derive`, `compile`, `stage`, `build`, `package`,
//!   `verify` and `settle`, or returns `None`.
//! - `Run(&[Store::Step::Type], &Context) -> (Vec<Store::Step::Type>,
//!   Result<(), String>)`: folds the plan through `Store::Procedure::Advance`
//!   in order, marking `Ran` on `Ok` and `Refused` plus a stop on `Err`.
//! - `Refresh_Derived(&Path) -> Result<(), String>`: refreshes `Cascade::Run`,
//!   `Key::Collect` and the derived boundaries when the store exists.
//! - `Refresh_Store(&Path) -> Result<(), String>`: refreshes derived tables and
//!   runs `Store::Check::Run::Fn`; refuses on any diagnostic.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - Refuses an unknown hook by name (mechanism: `match` returns `None`, then
//!   `Run` returns `Err`).
//! - Refuses an absent bundle or server tree on `package` (mechanism:
//!   `M!(Guard(...))` returns `Err`).
//! - Refuses a non-zero `Rest server` exit or an unclosed `Rest/Tree` junction
//!   on `compile`, `stage` or the web `build` (mechanism: `match` and
//!   `Result`).
//! - Refuses a store with diagnostics on `verify` (mechanism: `Result` from
//!   `Refresh_Store`).
//!
//! ## Limits
//!
//! - Does not own the plan, pure transitions or receipts; `Store::Procedure`
//!   owns them.
//! - Does not inspect the produced artefact beyond path existence and digest.
//!
//! Cohesive mechanism: `Context`, `Outcome`, `Handler`, `Handler_For` and
//! `Run` share the hook table and fold that drive `Store::Procedure`.

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Procedure::{Handler, Outcome};

/// The inputs one export handler reads: the profile, the knowledge store path,
/// the two pure rows the first two hooks digest, the Land root, the Rest
/// program, the profile environment, the loaded configuration and the build
/// arguments.
pub struct Context {

	/// The resolved profile name the plan runs for.
	pub Profile:String,

	/// The path to the knowledge store.
	pub Knowledge:PathBuf,

	/// The constraint row the `resolve` hook digests.
	pub Constraint:Store::Constraint::Type,

	/// The selection row the `derive` hook digests.
	pub Selection:Store::Selection::Type,

	/// The Land repository root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary.
	pub Rest:String,

	/// The resolved profile environment pairs.
	pub Environment:HashMap<String, String>,

	/// The loaded Land configuration.
	pub Config:crate::Configuration::Struct,

	/// Arguments passed through to the build command.
	pub BuildArgs:Vec<String>,
}

/// The `resolve` hook: digest the constraint row and name its command and
/// gate.
fn Resolve(Context:&Context) -> Result<Outcome, String> {

	let Digest = Projective::File::Digest_Of(&format!(
		"{}|{}|{}",

		Context.Constraint.Host,

		Context.Constraint.Required.join(","),

		Context.Constraint.Forbidden.join(","),
	));

	Ok(Outcome {
		Command:String::from("Constraint::From"),

		Digest,

		Gate:String::from("cargo test -p Store --test Constraint"),

		Receipt:String::new(),
	})
}

/// The `derive` hook: digest the selection row and name its command and gate.
fn Derive(Context:&Context) -> Result<Outcome, String> {

	let Digest = Projective::File::Digest_Of(&format!(
		"{}|{}",

		Context.Selection.Composition, Context.Selection.Host,
	));

	Ok(Outcome {
		Command:String::from("Selection::Derive"),

		Digest,

		Gate:String::from("cargo test -p Store --test Selection"),

		Receipt:String::new(),
	})
}

/// The `compile` hook: run `Rest server` with the profile environment, then
/// resolve the `Rest/Tree` junction against the store.
fn Compile(Context:&Context) -> Result<Outcome, String> {

	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Code = crate::Runtime::Command::Stream::Fn(
		&Context.Rest,

		&["Server"],

		&Context.Root.join("Element/Rest"),

		&Pairs,
	)
	.map_err(|Cause| format!("Rest server could not run: {Cause}"))?;

	if Code != 0 {
		return Err(format!("Rest server exited {Code}"));
	}

	let Variant = Context
		.Environment
		.get("Product")
		.map(|Value| Value.as_str())
		.unwrap_or("");

	// R17: with `Knowledge.redb` absent there is no junction to resolve; the
	// Rest server still ran, so report the step with an explicit note.
	if Absent(&Context.Knowledge) {
		println!("note: compile store absent; Rest/Tree junction not checked");

		return Ok(Outcome {
			Command:format!("{} server", Context.Rest),

			Digest:Projective::File::Digest_Of(&format!(
				"compile|store-absent|{Variant}"
			)),

			Gate:String::from("store absent (R17): junction not checked"),

			Receipt:String::new(),
		});
	}

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant };

	let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Junction::State::Closed {
		return Err(format!(
			"Rest/Tree not closed after compile: {}",

			One.Sentence()
		));
	}

	Ok(Outcome {
		Command:format!("{} server", Context.Rest),

		Digest:M!(One.Digest |> Default),

		Gate:String::from("junction Rest/Tree closed"),

		Receipt:String::new(),
	})
}

/// The `stage` hook: resolve the `Rest/Tree` junction against the store.
fn Stage(Context:&Context) -> Result<Outcome, String> {

	// R17: no store, no junction to resolve.
	if Absent(&Context.Knowledge) {
		println!("note: stage store absent; Rest/Tree junction not checked");

		return Ok(Outcome {
			Command:String::from("junction Rest/Tree"),

			Digest:Projective::File::Digest_Of("stage|store-absent"),

			Gate:String::from("store absent (R17): junction not checked"),

			Receipt:String::new(),
		});
	}

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:"" };

	let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Junction::State::Closed {
		return Err(format!(
			"Rest/Tree not closed after stage: {}",

			One.Sentence()
		));
	}

	Ok(Outcome {
		Command:String::from("junction Rest/Tree"),

		Digest:M!(One.Digest |> Default),

		Gate:String::from("Rest/Tree closed"),

		Receipt:String::new(),
	})
}

/// The `build` hook: run the legacy build through `Build::CLI::Execute`
/// with the profile environment and the build arguments, and digest the build
/// over the profile and `NODE_ENV`.
///
/// The web dispersion (`web-browser`) has no Tauri build: its product is the
/// server tree `compile`/`stage` already produced, so the hook resolves the
/// `Rest/Tree` junction instead of calling `Execute`.
fn Build(Context:&Context) -> Result<Outcome, String> {

	if Context.Profile == "web-browser" {
		let Variant = Context
			.Environment
			.get("Product")
			.map(|Value| Value.as_str())
			.unwrap_or("");

		// R17: no store, no junction to resolve.
		if Absent(&Context.Knowledge) {
			println!(
				"note: build store absent; Rest/Tree junction not checked"
			);

			return Ok(Outcome {
				Command:String::from("Rest server (web dispersion)"),

				Digest:Projective::File::Digest_Of(&format!(
					"build|web|store-absent|{Variant}"
				)),

				Gate:String::from("store absent (R17): junction not checked"),

				Receipt:String::new(),
			});
		}

		let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant };

		let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

		if One.State != Store::Junction::State::Closed {
			return Err(format!(
				"Rest/Tree not closed after compile: {}",

				One.Sentence()
			));
		}

		return Ok(Outcome {
			Command:String::from("Rest server (web dispersion)"),

			Digest:M!(One.Digest |> Default),

			Gate:String::from("Rest/Tree closed"),

			Receipt:String::new(),
		});
	}

	crate::Build::CLI::Execute(
		&Context.Profile,

		&Context.Config,

		&Context.Environment,

		&Context.BuildArgs,
	)
	.map_err(|Cause| Cause.to_string())?;

	let NodeEnv = Context
		.Environment
		.get("NODE_ENV")
		.map(|Value| Value.as_str())
		.unwrap_or("");

	Ok(Outcome {
		Command:String::from("Execute"),

		Digest:Projective::File::Digest_Of(&format!(
			"build|{}|{}",

			Context.Profile, NodeEnv
		)),

		Gate:String::from("build exit 0"),

		Receipt:String::new(),
	})
}

/// The `package` hook: digest the produced bundle - the server tree for the
/// `web-browser` profile, the host's Mountain bundle (`.app` on macOS, the
/// installer directory on Windows and Linux) otherwise - and refuse an absent
/// artefact by path.
fn Package(Context:&Context) -> Result<Outcome, String> {

	let Release = Context
		.Environment
		.get("NODE_ENV")
		.is_some_and(|Value| Value.as_str() == "production");

	let Path = match Context.Profile == "web-browser" {
		true => Context.Root.join("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			let Tier = match Release {
				true => "release",

				false => "debug",
			};

			// The bundle artefact is host-specific: macOS writes a `.app`,
			// Windows an NSIS/MSI installer directory and Linux a deb/rpm/
			// appimage directory. A macOS-only path would refuse every
			// package step on the other hosts.
			let Bundles:&[&str] = match std::env::consts::OS {
				"macos" => &["bundle/macos/Mountain.app"],

				"windows" => &["bundle/nsis", "bundle/msi"],

				_ => &["bundle/deb", "bundle/rpm", "bundle/appimage"],
			};

			// `Mountain` is a member of the Land Cargo workspace, so a
			// workspace `tauri build` writes the bundle under `Land/Target`;
			// a standalone crate build writes under `Element/Mountain/Target`.
			// Accept whichever exists.
			let Candidates:Vec<PathBuf> = Bundles
				.iter()
				.flat_map(|Relative| {
					[
						Context.Root.join(format!(
							"Element/Mountain/Target/{Tier}/{Relative}"
						)),

						Context.Root.join(format!("Target/{Tier}/{Relative}")),
					]
				})
				.collect();

			match Candidates.iter().find(|Each| Each.exists()) {
				Some(Found) => Found.clone(),

				None => Candidates
					.first()
					.cloned()
					.unwrap_or_else(|| Context.Root.join("Target")),
			}
		},
	};

	M!(Guard(Path.exists(), format!("bundle absent: {}", Path.display())));

	let Digest = Store::Publish::Digest(&Path)?;

	Ok(Outcome {
		Command:String::from("Publish::Digest"),

		Digest,

		Gate:String::from("bundle present"),

		Receipt:String::new(),
	})
}

/// Whether a store error is the redb file-lock refusal.
fn Locked(Cause:&str) -> bool { Tabular::Open::Locked(Cause) }

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded backoff.
fn Retry<T>(Op:impl Fn() -> Result<T, String>) -> Result<T, String> {

	Tabular::Open::Retry(Op)
}

/// Whether the store is absent or unseeded (no `Composition` rows yet).
///
/// An empty `Knowledge.redb` that another process created but never seeded is
/// treated like an absent store by the build: opening its reducer cascade would
/// fail with `no Active constraint row`, so the R17 store-less path applies.
pub(crate) fn Absent(Knowledge:&std::path::Path) -> bool {

	// R17: the store is legacy-only. Unless `LAND_STORE_LEGACY=1` the build
	// treats the store path as absent and uses the generated trees instead;
	// the store stays read-only/legacy.
	if !crate::Build::Fact::Legacy() {
		return true;
	}

	!Knowledge.is_file()

		|| Store::Composition::Read(Knowledge)
			.map(|Rows| Rows.is_empty())
			.unwrap_or(true)
}

/// Refresh the derived tables (`Cascade::Run`, `Key::Collect`,
/// `Boundary::Derive` and write) when the knowledge store exists; `Ok(())`
/// when the store is current.
///
/// A store locked by another process (a running `Rest Server` or the parent
/// build holding it) is retried with bounded backoff; if it stays locked the
/// refresh is skipped with a note rather than failing the verify cascade.
///
/// # Errors
///
/// Returns a message naming the refresh step when a reducer, boundary derive
/// or boundary write fails for a reason other than the store lock.
pub(crate) fn Refresh_Derived(
	Knowledge:&std::path::Path,
) -> Result<(), String> {

	if Absent(Knowledge) {
		return Ok(());
	}

	let Refresh = || -> Result<(), String> {
		Retry(|| Store::Reducer::Run(Knowledge, "Cascade::Run"))
			.map_err(|Cause| format!("verify cascade refresh: {Cause}"))?;

		Retry(|| Store::Reducer::Run(Knowledge, "Key::Collect"))
			.map_err(|Cause| format!("verify keys refresh: {Cause}"))?;

		let Boundaries = Retry(|| Store::Boundary::Derive(Knowledge))
			.map_err(|Cause| format!("verify boundary derive: {Cause}"))?;

		Retry(|| Store::Boundary::Write(Knowledge, &Boundaries))
			.map_err(|Cause| format!("verify boundary write: {Cause}"))?;

		Ok(())
	};

	match Refresh() {
		Ok(()) => Ok(()),

		Err(Cause) if Locked(&Cause) => {
			eprintln!("note: derived refresh skipped, store locked: {Cause}");

			Ok(())
		},

		Err(Cause) => Err(Cause),
	}
}

/// Refresh the derived tables through `Refresh_Derived` and run the store
/// checks; `Ok(())` on no diagnostic, else the refusal naming the count and
/// the first diagnostic's check and subject.
///
/// # Errors
///
/// Returns the refresh failure, a check failure, or a message naming the
/// diagnostic count, check and subject when the store is not clean.
pub(crate) fn Refresh_Store(Knowledge:&std::path::Path) -> Result<(), String> {

	Refresh_Derived(Knowledge)?;

	let Diagnostics = match !Absent(Knowledge) {
		true => Store::Check::Run::Fn(Knowledge)?,

		false => Vec::new(),
	};

	match Diagnostics.first() {
		Some(First) => {
			return Err(format!(
				"{} diagnostic(s) on the store: {} at {}",

				Diagnostics.len(),

				First.Check,

				First.Subject
			));
		},

		None => {},
	}

	Ok(())
}

/// The `verify` hook: refresh the derived tables and run the store checks
/// through `Refresh_Store`, reporting the zero-diagnostic outcome.
fn Verify(Context:&Context) -> Result<Outcome, String> {

	crate::Build::Procedure::Verify(&Context.Knowledge)
}

/// The `settle` hook: digest the settle over the profile and name its command
/// and gate.
fn Settle(Context:&Context) -> Result<Outcome, String> {

	Ok(crate::Build::Procedure::Settle_Outcome(
		"Export::Settle",

		&Context.Profile,
	))
}

/// Resolve one export hook to its handler, or `None` when the hook is not one
/// of the eight non-retire hooks the runner wires.
pub fn Handler_For(Hook:&str) -> Option<Handler<Context>> {

	match Hook {
		"resolve" => Some(Resolve as Handler<Context>),

		"derive" => Some(Derive as Handler<Context>),

		"compile" => Some(Compile as Handler<Context>),

		"stage" => Some(Stage as Handler<Context>),

		"build" => Some(Build as Handler<Context>),

		"package" => Some(Package as Handler<Context>),

		"verify" => Some(Verify as Handler<Context>),

		"settle" => Some(Settle as Handler<Context>),

		_ => None,
	}
}

/// Fold the export plan through `Store::Procedure::Advance`: one handler call
/// per step in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns
/// the steps folded so far and the first refusal, or `Ok(())` when every step
/// ran.
pub fn Run(
	Plan:&[Store::Step::Type],

	Context:&Context,
) -> (Vec<Store::Step::Type>, Result<(), String>) {

	crate::Build::Procedure::Run(Plan, Context, Handler_For, "export")
}
