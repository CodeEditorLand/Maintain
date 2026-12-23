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
//! - Refuses a `package` artefact that is not a non-empty directory
//!   (mechanism: `metadata`/`read_dir` before the digest).
//! - Verifies the pre-existing distribution artefacts a configured
//!   `Configuration::Binary::{Sign,Notarize,Updater}` asks for on `package` and
//!   `verify`: the platform signature (`codesign --verify`, `signtool verify`
//!   or `gpg --verify`), the macOS notarization ticket (`xcrun stapler
//!   validate`) and the updater manifest structure (mechanism:
//!   `Verify_Distribution` returns `Err` naming the setting when the artefact
//!   cannot be verified). A setting for another host is refused naming that
//!   host rather than silently accepted; empty placeholder values are ignored
//!   so the shipped configuration still packages.
//! - A Windows signing configuration is active when either
//!   `binary.sign.windows.certificate` or `binary.sign.windows.thumbprint` is
//!   non-empty; a macOS notarization configuration is active when any of
//!   `apple_id`, `team_id`, `key_path`, `key_id` or `issuer` is non-empty.
//! - Refuses a non-zero `Rest server` exit or an unclosed `Rest/Tree` junction
//!   on `compile`, `stage` or the web `build` (mechanism: `match` and
//!   `Result`).
//! - Refuses a store with diagnostics on `verify` (mechanism: `Result` from
//!   `Refresh_Store`).
//! - Refuses `verify` when a configured distribution artefact cannot be
//!   verified on this host (mechanism: `Verify_Distribution` returns `Err`
//!   naming the setting before the store checks run).
//!
//! ## Limits
//!
//! - Does not own the plan, pure transitions or receipts; `Store::Procedure`
//!   owns them.
//! - Does not sign, notarize or publish an update: signing is `Script::Sign`,
//!   notarization is `Script::Notarize` and the updater manifest/signatures
//!   are `Script::Updater`; this hook only verifies what those scripts (or the
//!   release pipeline) already produced.
//! - Verifies only the host's own platform: a macOS signature or ticket is
//!   verified with `codesign`/`xcrun` on macOS, a Windows installer with
//!   `signtool` on Windows and a Linux package with `gpg` on Linux.
//! - Does not verify updater signatures cryptographically: it checks that the
//!   manifest exists, parses, carries a version and has a non-empty `url` and
//!   `signature` for every platform entry. `Script::Updater` performs the
//!   structural minisign key-id check before writing the manifest; Tauri
//!   verifies the signature at install time.
//! - Does not inspect the produced artefact beyond path existence, the
//!   non-empty-directory check, the distribution verification and the digest.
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
/// artefact by path, a non-directory or empty artefact, and a configured
/// distribution artefact that cannot be verified on this host.
fn Package(Context:&Context) -> Result<Outcome, String> {
	let Path = Bundle_Path(Context);

	Verify_Distribution(Context, &Path)?;

	M!(Guard(Path.exists(), format!("bundle absent: {}", Path.display())));

	let Metadata = std::fs::metadata(&Path).map_err(|Cause| {
		format!("bundle unreadable: {}: {Cause}", Path.display())
	})?;

	if !Metadata.is_dir() {
		return Err(format!(
			"bundle is not a directory: {}",
			Path.display()
		));
	}

	let Entries = std::fs::read_dir(&Path).map_err(|Cause| {
		format!("bundle unreadable: {}: {Cause}", Path.display())
	})?;

	if Entries.count() == 0 {
		return Err(format!("bundle directory is empty: {}", Path.display()));
	}

	let Digest = Store::Publish::Digest(&Path)?;

	Ok(Outcome {
		Command:String::from("Publish::Digest"),

		Digest,

		Gate:String::from("bundle present"),

		Receipt:String::new(),
	})
}

/// Whether an optional string carries a value after trimming whitespace.
fn NonEmpty(Value:&Option<String>) -> bool {
	Value
		.as_deref()
		.is_some_and(|Each| !Each.trim().is_empty())
}

/// Whether the configuration asks for any distribution behaviour.
fn Distribution_Configured(Context:&Context) -> bool {
	let Some(Binary) = &Context.Config.Binary else {
		return false;
	};

	let Sign = Binary.Sign.as_ref().is_some_and(|Each| {
		Each.MacOS
			.as_ref()
			.is_some_and(|Each| NonEmpty(&Each.Identity))
			|| Each
				.Windows
				.as_ref()
				.is_some_and(|Each| {
					NonEmpty(&Each.Certificate) || NonEmpty(&Each.Thumbprint)
				})
			|| Each
				.Linux
				.as_ref()
				.is_some_and(|Each| NonEmpty(&Each.GPGKey))
	});

	let Notarize = Binary
		.Notarize
		.as_ref()
		.and_then(|Each| Each.MacOS.as_ref())
		.is_some_and(|Each| {
			NonEmpty(&Each.AppleID)
				|| NonEmpty(&Each.TeamID)
				|| NonEmpty(&Each.KeyPath)
				|| NonEmpty(&Each.KeyID)
				|| NonEmpty(&Each.Issuer)
		});

	let Updater = Binary
		.Updater
		.as_ref()
		.is_some_and(|Each| Each.Enabled == Some(true) && NonEmpty(&Each.Pubkey));

	Sign || Notarize || Updater
}

/// The bundle tier the `package` and `verify` hooks read.
fn Tier(Context:&Context) -> &'static str {
	match Context
		.Environment
		.get("NODE_ENV")
		.is_some_and(|Value| Value.as_str() == "production")
	{
		true => "release",

		false => "debug",
	}
}

/// The bundle path the `package` and `verify` hooks inspect: the server tree
/// for the `web-browser` profile, the host's Mountain bundle otherwise.
fn Bundle_Path(Context:&Context) -> PathBuf {
	let Level = Tier(Context);

	match Context.Profile == "web-browser" {
		true => Context.Root.join("Element/Rest/Target/Microsoft/VSCode"),

		false => {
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
							"Element/Mountain/Target/{Level}/{Relative}"
						)),
						Context.Root.join(format!("Target/{Level}/{Relative}")),
					]
				})
				.collect();

			match Candidates.iter().find(|Each| Each.exists()) {
				Some(Found) => Found.clone(),

				None => {
					Candidates
						.first()
						.cloned()
						.unwrap_or_else(|| Context.Root.join("Target"))
				},
			}
		},
	}
}

/// The first `.app` bundle at or directly inside `Path`.
fn Find_App(Path:&std::path::Path) -> Option<PathBuf> {
	if Path.extension().and_then(|Each| Each.to_str()) == Some("app")
		&& Path.is_dir()
	{
		return Some(Path.to_path_buf());
	}

	let Entries = std::fs::read_dir(Path).ok()?;

	let mut Apps:Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.path())
		.filter(|Each| {
			Each.extension().and_then(|Each| Each.to_str()) == Some("app")
		})
		.collect();

	Apps.sort();

	Apps.into_iter().next()
}

/// Every regular file with one of `Extensions` at or directly inside `Path`,
/// sorted.
fn Find_Files(Path:&std::path::Path, Extensions:&[&str]) -> Vec<PathBuf> {
	let mut Files:Vec<PathBuf> = Vec::new();

	let Matches = |At:&std::path::Path| {
		At.extension()
			.and_then(|Each| Each.to_str())
			.is_some_and(|Each| {
				Extensions
					.iter()
					.any(|Extension| Extension.eq_ignore_ascii_case(Each))
			})
	};

	if Path.is_file() {
		if Matches(Path) {
			Files.push(Path.to_path_buf());
		}
	} else if let Ok(Entries) = std::fs::read_dir(Path) {
		for Each in Entries.flatten() {
			let At = Each.path();

			if At.is_file() && Matches(&At) {
				Files.push(At);
			}
		}
	}

	Files.sort();

	Files
}

/// Run one verification program and refuse a non-zero exit, naming the
/// setting that asked for the check.
fn Verify_Command(
	Context:&Context,
	Setting:&str,
	Program:&str,
	Args:&[&str],
) -> Result<(), String> {
	let Done = crate::Runtime::Command::Run::Fn(Program, Args, &Context.Root)
		.map_err(|Cause| format!("{Setting} but {Program} could not run: {Cause}"))?;

	if Done.Code != 0 {
		return Err(format!(
			"{Setting} but `{Program} {}` exited {}: {}",
			Args.join(" "),
			Done.Code,
			Done.Stderr.trim()
		));
	}

	Ok(())
}

/// The updater manifest path for the configured tier, when a bundle root
/// exists.
fn Updater_Manifest(Context:&Context) -> Option<PathBuf> {
	let Level = Tier(Context);

	let Candidates = [
		Context
			.Root
			.join(format!("Element/Mountain/Target/{Level}/bundle")),
		Context.Root.join(format!("Target/{Level}/bundle")),
	];

	Candidates
		.iter()
		.find(|Each| Each.is_dir())
		.map(|Each| Each.join("updater").join("latest.json"))
}

/// Verify the pre-existing distribution artefacts a configured `binary` block
/// asks for: the platform signature, the macOS notarization ticket and the
/// updater manifest structure.
///
/// `Configuration::Binary::{Sign,Notarize,Updater}` are declared settings and
/// the scripts `Script::Sign`, `Script::Notarize` and `Script::Updater` produce
/// the artefacts they name. When a credential or key is filled in, silently
/// packaging an unsigned, unnotarized or non-updating artefact would
/// misrepresent the configuration, so the hook verifies the artefact on its own
/// host and refuses naming the setting when the check fails or the host cannot
/// perform it. Empty placeholder values (the shipped configuration has empty
/// identities, certificates, thumbprints, GPG keys, Apple IDs, API-key fields
/// and updater pubkey) are treated as "not configured".
fn Verify_Distribution(
	Context:&Context,
	Path:&std::path::Path,
) -> Result<(), String> {
	let Some(Binary) = &Context.Config.Binary else {
		return Ok(());
	};

	if Context.Profile == "web-browser" && Distribution_Configured(Context) {
		return Err(String::from(
			"binary distribution settings are configured but the web-browser \
			 profile produces no Tauri bundle to verify; clear binary.sign, \
			 binary.notarize and binary.updater or build a desktop profile",
		));
	}

	if let Some(Sign) = &Binary.Sign {
		if let Some(MacOS) = &Sign.MacOS {
			if NonEmpty(&MacOS.Identity) {
				if std::env::consts::OS != "macos" {
					return Err(format!(
						"binary.sign.macos.identity is set but a macOS signature \
						 can only be verified on macOS (host: {}); run `Maintain \
						 Script Sign` on macOS",
						std::env::consts::OS
					));
				}

				let App = Find_App(Path).ok_or_else(|| {
					format!(
						"binary.sign.macos.identity is set but no .app bundle \
						 was found at {} to verify",
						Path.display()
					)
				})?;

				Verify_Command(
					Context,
					"binary.sign.macos.identity is set",
					"codesign",
					&[
						"--verify",
						"--deep",
						"--strict",
						"--verbose",
						"2",
						&App.display().to_string(),
					],
				)?;
			}
		}

		if let Some(Windows) = &Sign.Windows {
			let Configured =
				NonEmpty(&Windows.Certificate) || NonEmpty(&Windows.Thumbprint);

			if Configured {
				if std::env::consts::OS != "windows" {
					return Err(format!(
						"binary.sign.windows is configured but a Windows \
						 signature can only be verified on Windows (host: {}); \
						 run `Maintain Script Sign` on Windows",
						std::env::consts::OS
					));
				}

				let Installer = Find_Files(Path, &["exe", "msi"])
					.into_iter()
					.next()
					.ok_or_else(|| {
						format!(
							"binary.sign.windows is configured but no \
							 .exe/.msi installer was found at {} to verify",
							Path.display()
						)
					})?;

				Verify_Command(
					Context,
					"binary.sign.windows is configured",
					"signtool",
					&["verify", "/pa", &Installer.display().to_string()],
				)?;
			}
		}

		if let Some(Linux) = &Sign.Linux {
			if NonEmpty(&Linux.GPGKey) {
				if std::env::consts::OS != "linux" {
					return Err(format!(
						"binary.sign.linux.gpg_key is set but a Linux package \
						 signature can only be verified on Linux (host: {}); run \
						 `Maintain Script Sign` on Linux",
						std::env::consts::OS
					));
				}

				let Packages = Find_Files(Path, &["deb", "rpm", "appimage"]);

				if Packages.is_empty() {
					return Err(format!(
						"binary.sign.linux.gpg_key is set but no \
						 .deb/.rpm/.AppImage package was found at {} to verify",
						Path.display()
					));
				}

				for Package in &Packages {
					let Signature =
						PathBuf::from(format!("{}.asc", Package.display()));

					if !Signature.is_file() {
						return Err(format!(
							"binary.sign.linux.gpg_key is set but the package {} \
							 has no detached signature {}; run `Maintain Script \
							 Sign`",
							Package.display(),
							Signature.display()
						));
					}

					Verify_Command(
						Context,
						"binary.sign.linux.gpg_key is set",
						"gpg",
						&[
							"--verify",
							&Signature.display().to_string(),
							&Package.display().to_string(),
						],
					)?;
				}
			}
		}
	}

	if let Some(Notarize) = &Binary.Notarize {
		if let Some(MacOS) = &Notarize.MacOS {
			let Configured = NonEmpty(&MacOS.AppleID)
				|| NonEmpty(&MacOS.TeamID)
				|| NonEmpty(&MacOS.KeyPath)
				|| NonEmpty(&MacOS.KeyID)
				|| NonEmpty(&MacOS.Issuer);

			if Configured {
				if std::env::consts::OS != "macos" {
					return Err(format!(
						"binary.notarize.macos is configured but a notarization \
						 ticket can only be verified on macOS (host: {}); run \
						 `Maintain Script Notarize` on macOS",
						std::env::consts::OS
					));
				}

				let App = Find_App(Path).ok_or_else(|| {
					format!(
						"binary.notarize.macos is configured but no .app bundle \
						 was found at {} to verify",
						Path.display()
					)
				})?;

				Verify_Command(
					Context,
					"binary.notarize.macos is configured",
					"xcrun",
					&["stapler", "validate", &App.display().to_string()],
				)?;
			}
		}
	}

	if let Some(Updater) = &Binary.Updater {
		if Updater.Enabled == Some(true) && NonEmpty(&Updater.Pubkey) {
			let Manifest = Updater_Manifest(Context).ok_or_else(|| {
				String::from(
					"binary.updater is enabled with a pubkey but the bundle \
					 root is absent; run `Maintain Build` and `Maintain Script \
					 Updater` first",
				)
			})?;

			if !Manifest.is_file() {
				return Err(format!(
					"binary.updater is enabled with a pubkey but no updater \
					 manifest exists at {}; run `Maintain Script Updater` \
					 after the bundle build",
					Manifest.display()
				));
			}

			let Text = std::fs::read_to_string(&Manifest).map_err(|Cause| {
				format!(
					"binary.updater manifest unreadable at {}: {Cause}",
					Manifest.display()
				)
			})?;

			let Value:serde_json::Value = serde_json::from_str(&Text)
				.map_err(|Cause| {
					format!(
						"binary.updater manifest is not valid JSON at {}: {Cause}",
						Manifest.display()
					)
				})?;

			let Version = Value
				.get("version")
				.and_then(|Each| Each.as_str())
				.is_some_and(|Each| !Each.trim().is_empty());

			if !Version {
				return Err(format!(
					"binary.updater manifest at {} has no version",
					Manifest.display()
				));
			}

			let Platforms = Value
				.get("platforms")
				.and_then(|Each| Each.as_object())
				.filter(|Each| !Each.is_empty());

			let Some(Platforms) = Platforms else {
				return Err(format!(
					"binary.updater manifest at {} has no platforms",
					Manifest.display()
				));
			};

			for (Name, Entry) in Platforms {
				let Url = Entry
					.get("url")
					.and_then(|Each| Each.as_str())
					.is_some_and(|Each| !Each.trim().is_empty());

				let Signature = Entry
					.get("signature")
					.and_then(|Each| Each.as_str())
					.is_some_and(|Each| !Each.trim().is_empty());

				if !Url || !Signature {
					return Err(format!(
						"binary.updater manifest at {} has an incomplete \
						 platform `{Name}`; url and signature are required",
						Manifest.display()
					));
				}
			}
		}
	}

	Ok(())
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

/// The `verify` hook: verify the pre-existing distribution artefacts a
/// configured `binary` block asks for through `Verify_Distribution`, then
/// refresh the derived tables and run the store checks through
/// `Refresh_Store`, reporting the zero-diagnostic outcome.
fn Verify(Context:&Context) -> Result<Outcome, String> {
	if Distribution_Configured(Context) {
		let Path = Bundle_Path(Context);

		Verify_Distribution(Context, &Path)?;
	}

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
