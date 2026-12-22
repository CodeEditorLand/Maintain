//! # Knowledge::Pages: build Sky and publish its Pages artefact
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Store, Variant) -> Result<String, String>`: reads the
//!   `Rest/Tree` digest with `Knowledge::Ask::One`, checks `Store::Poll::Fn`
//!   readiness, resolves `Variant` through `Build::Variant::Route_Env` into the
//!   Route record env (`LandRoute` for a Wind route id/preset or the shell's
//!   representative route, plus the canonical `Variant` for a shell name;
//!   unknown values refused naming the known shells/routes/presets), runs `pnpm
//!   exec astro build` in `Element/Sky` into a per-builder staging tree
//!   (`Target.next.<pid>`) with `NODE_OPTIONS`, `Increment`, the provider's
//!   `__INCREMENT__`, the Route env and optional `MaintainBinary`, swaps the
//!   staging tree into `Target` on success, publishes `Sky/Pages`, records the
//!   producer edge, and returns a `pages ...` summary.
//! - `MUST` refuse an absent `Rest/Tree` artefact (mechanism: `Result` from
//!   `Ask::One`) and a tree that is not closed (mechanism: `Result`/guard);
//!   `MUST` refuse a missing `Element/Rest/Target/Microsoft/VSCode/out/vs`
//!   before the build in every case, including the store-absent path.
//! - `MUST` refuse a build that cannot run or exits non-zero (mechanism:
//!   `Result`), and a publish failure (mechanism: `Result` from
//!   `Store::Publish::Fn`).
//! - `MUST` record the `ProducedBy` edge only when the current executable path
//!   is non-empty (mechanism: `match SelfBinary.is_empty()`).
//!
//! ## Limits
//!
//! - Depends on `pnpm` and the Sky package; it does not build Sky itself.
//! - If the current executable path cannot be resolved, `SelfBinary` is empty
//!   and both `MaintainBinary` and the producer edge are omitted.
//! - Builds into `Target.next.<pid>` and swaps it into `Target` only after the
//!   build exits 0: Astro empties its outDir before writing, so an in-place
//!   build takes the served frontend offline for the whole build. The pid in
//!   the staging name keeps a live watch and a `Maintain Build` from colliding
//!   when both run `Maintain Pages`. A failed build leaves the previous
//!   `Target` tree in place.

use std::path::Path;

/// Whether a store error is the redb file-lock refusal.
fn Locked(Cause:&str) -> bool { Tabular::Open::Locked(Cause) }

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded exponential backoff.
fn Retry<T>(Op:impl Fn() -> Result<T, String>) -> Result<T, String> {
	Tabular::Open::Retry(Op)
}

/// Build Sky for one variant and publish its Pages artefact.
///
/// # Errors
///
/// Returns a message when `Rest/Tree` is absent or not closed, the Sky build
/// cannot run or exits non-zero, publishing fails, or the producer edge cannot
/// be recorded.
pub fn Fn(LandRoot:&Path, Store:&Path, Variant:&str) -> Result<String, String> {
	// Sky consumes the Route record, not a raw variant name: `Route_Env` maps
	// `--Variant` to `LandRoute` (and the canonical `Variant` for a shell
	// name), refusing unknown values naming the known shells/routes/presets
	// before any store or build work starts.
	let RouteEnv =
		crate::Build::Variant::Route_Env(Variant).map_err(|Cause| {
			match Cause {
				crate::Runtime::Error::Enum::Refused(Message) => Message,

				_ => "Variant resolution failed".to_string(),
			}
		})?;

	// The caller's `Increment` wins when set (Rest Watch passes the Rest-tree
	// digest); otherwise derive the raw digest from the published Rest/Tree.
	// `Common::Build::Increment` owns the canonical prefix and fallback; when
	// no raw digest is available we pass no `Increment` and let the provider
	// choose the fallback.
	//
	// R17: with `Knowledge.redb` absent there is no Rest/Tree publication to
	// read or poll; the Sky build still runs and the publish step below is an
	// explicit no-op with a note.
	let Increment:Option<String> = match std::env::var("Increment") {
		Ok(Value) if !Value.trim().is_empty() => Some(Value.trim().to_string()),

		_ => {
			match !crate::Build::Export::Absent(Store) {
				true => {
					let One = Retry(|| {
						crate::Knowledge::Ask::One(Store, "Rest", "Tree")
							.map_err(|Cause| Cause.to_string())
					})?;

					let Need = Store::Poll::Need {
						From:"Rest",

						Kind:"Tree",

						Variant:"",
					};

					let mut Readiness =
						Retry(|| Store::Poll::Fn(Store, &[Need.clone()]))?;

					// A nested `rest` prepublishOnly in the same turbo run
					// recompiles the Rest tree after `Rest Server` published
					// it, so the recorded digest can lag the bytes on disk.
					// Refresh the publication record from the recorded address
					// (recomputing the digest over the current tree) and
					// re-poll before refusing; a tree that is genuinely absent
					// or invalid still refuses.
					if !Readiness.Ready && !One.At.is_empty() {
						let Refreshed = Retry(|| {
							Store::Publish::Fn(
								Store,
								"Rest",
								"Tree",
								&One.At,
								&One.Variant,
							)
							.map(|_| ())
						});

						if Refreshed.is_ok() {
							Readiness = Retry(|| {
								Store::Poll::Fn(Store, &[Need.clone()])
							})?;
						}
					}

					M!(Guard(
						Readiness.Ready,
						format!(
							"Rest/Tree is not closed: {}",
							Readiness.Waiting.join(", ")
						)
					));

					match One.Digest.trim() {
						"" => None,

						Digest => Some(Digest.to_string()),
					}
				},

				false => {
					println!(
						"note: pages store absent ({}); Rest/Tree readiness not checked",
						Store.display()
					);

					None
				},
			}
		},
	};

	// The tree Sky's pages reference must exist before the build: with the
	// store present `Rest/Tree` readiness already gates it; with the store
	// absent this is the one gate (Maintain owns the Rest-tree check now that
	// Sky no longer asserts it).
	let Rest = LandRoot
		.join("Element")
		.join("Rest")
		.join("Target")
		.join("Microsoft")
		.join("VSCode")
		.join("out")
		.join("vs");

	if !Rest.is_dir() {
		return Err(format!(
			"Rest tree incomplete at {}: run Rest server before building Sky",
			Rest.display()
		));
	}

	let Sky = LandRoot.join("Element").join("Sky");

	// Stage the build and swap it into `Target` on success: Astro empties its
	// outDir before writing, so building in place takes the served frontend
	// offline for the whole build (open windows and the live dev server get
	// 404s for every `_astro` chunk until the build finishes). The staging
	// name carries the builder pid: the live watch and a `Maintain Build` can
	// both run `Maintain Pages` at once, and a shared staging path made the
	// two Astro builds collide (`ENOTEMPTY` on `.prerender/`).
	let Target = Sky.join("Target");

	let Builder = std::process::id();

	let Staging_Name = format!("Target.next.{Builder}");

	let Staging = Sky.join(&Staging_Name);

	let Previous = Sky.join(format!("Target.previous.{Builder}"));

	let OutDir = format!("./{Staging_Name}");

	if Staging.is_dir() {
		std::fs::remove_dir_all(&Staging).map_err(|Cause| {
			format!("Sky staging tree {}: {Cause}", Staging.display())
		})?;
	}

	let SelfBinary = M!(Take_Some_Or(
		std::env::current_exe().ok().map(|Each| M!(Each |> Lossy)),
		Each,
		String::new()
	));

	let mut Environment:Vec<(&str, &str)> =
		vec![("NODE_OPTIONS", "--max-old-space-size=16384")];

	// The Rest bundle handoff is explicit: Sky reads the manifest path and
	// URL base from the environment rather than inferring them from Pack/Boot.
	let Forwarded:Vec<(String, String)> = [
		"LAND_REST_BUNDLE_MANIFEST",
		"LAND_REST_BUNDLE_DIR",
		"LAND_REST_BUNDLE_VARIANT",
		"LAND_REST_BUNDLE_BASE",
		"LAND_REST_BUNDLE_BUILD_ID",
		"LAND_REST_BUNDLE_MODE",
		"LandBundleCacheKey",
		"LandBundleManifestDigest",
	]
	.iter()
	.filter_map(|Key| {
		std::env::var(*Key)
			.ok()
			.map(|Value| ((*Key).to_string(), Value))
	})
	.collect();

	if let Some(Increment) = &Increment {
		Environment.push(("Increment", Increment.as_str()));
	}

	// The Astro config consumes the already-resolved provider values; the
	// derivations stay in the Rust provider.
	let (Final, Dev, Track, Defines) = {
		let mut Env:std::collections::HashMap<String, String> =
			std::env::vars().collect();

		if let Some(Increment) = &Increment {
			Env.insert("Increment".to_string(), Increment.clone());
		}

		(
			Common::Build::Increment::Resolve(&Env),
			Common::Build::Dev::Resolve(&Env),
			Common::Build::Dev::Track(&Env),
			Common::Build::Define::Json(&Env),
		)
	};

	Environment.push(("__INCREMENT__", Final.as_str()));

	Environment.push((
		"__DEV__",
		match Dev {
			true => "true",

			false => "false",
		},
	));

	Environment.push((
		"__TRACK_DISPOSABLES__",
		match Track {
			true => "true",

			false => "false",
		},
	));

	Environment.push(("__LAND_DEFINES__", Defines.as_str()));

	for (Key, Value) in &RouteEnv {
		Environment.push((Key, Value.as_str()));
	}

	for (Key, Value) in &Forwarded {
		Environment.push((Key.as_str(), Value.as_str()));
	}

	if !SelfBinary.is_empty() {
		Environment.push(("MaintainBinary", SelfBinary.as_str()));
	}

	let Code = crate::Runtime::Command::Stream::Fn(
		"pnpm",
		&["exec", "astro", "build", "--outDir", OutDir.as_str()],
		&Sky,
		&Environment,
	)
	.map_err(|Cause| format!("Sky build could not run: {Cause}"))?;

	if Code != 0 {
		let _ = std::fs::remove_dir_all(&Staging);

		return Err(format!("Sky build exited {Code}"));
	}

	// Swap the staging tree into `Target`; the old tree stays reachable until
	// the new one is in place.
	if Previous.is_dir() {
		let _ = std::fs::remove_dir_all(&Previous);
	}

	if Target.is_dir() {
		std::fs::rename(&Target, &Previous)
			.map_err(|Cause| format!("Sky target swap: {Cause}"))?;
	}

	if let Err(Cause) = std::fs::rename(&Staging, &Target) {
		if Previous.is_dir() {
			let _ = std::fs::rename(&Previous, &Target);
		}

		return Err(format!("Sky target swap: {Cause}"));
	}

	let _ = std::fs::remove_dir_all(&Previous);

	// R17: no store, no publication to record.
	if crate::Build::Export::Absent(Store) {
		println!(
			"pages	store absent ({}); Sky/Pages not published",
			Store.display()
		);

		return Ok(String::from("pages	store absent; Sky/Pages not published"));
	}

	let At = Target;

	let At_Text = M!(At |> Lossy);

	let Published =
		Retry(|| Store::Publish::Fn(Store, "Sky", "Pages", &At_Text, Variant))?;

	// Record who produced the pages tree, at which profile, under which lock.
	let ProductVariant = M!(std::env::var("ProductFlavor") |> Default);

	let Lock_Digest = Store::ProducedBy::Lock_Digest(Store, &ProductVariant);

	match SelfBinary.is_empty() {
		false => {
			Store::ProducedBy::Record(
				Store,
				"Element/Sky/Target",
				"Sky build",
				match cfg!(debug_assertions) {
					true => "debug",

					false => "release",
				},
				std::path::Path::new(&SelfBinary),
				&Lock_Digest,
			)
			.map_err(|Cause| {
				format!("producer edge for Element/Sky/Target: {Cause}")
			})?;
		},

		true => {},
	}

	Ok(format!(
		"pages	{} {} {} {}",
		Published.Element, Published.Kind, Published.At, Published.Digest
	))
}
