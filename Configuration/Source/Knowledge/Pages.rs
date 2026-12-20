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
//!   exec astro build` in `Element/Sky` with `NODE_OPTIONS`, `Increment`, the
//!   Route env and optional `MaintainBinary`, publishes `Sky/Pages`, records
//!   the producer edge, and returns a `pages ...` summary.
//! - `MUST` refuse an absent `Rest/Tree` artefact (mechanism: `Result` from
//!   `Ask::One`) and a tree that is not closed (mechanism: `Result`/guard).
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
//! - Does not clean the target directory before the build.

use std::path::Path;

/// Whether a store error is the redb file-lock refusal.
fn Locked(Cause:&str) -> bool {

	Cause.contains("Database already open")

		|| Cause.contains("Cannot acquire lock")

		|| Cause.to_lowercase().contains("lock")
}

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded exponential backoff (8 attempts, ≈15 s total).
fn Retry<T>(Op:impl Fn() -> Result<T, String>) -> Result<T, String> {

	let mut Delay = 100u64;

	let mut Attempt = 0usize;

	loop {
		match Op() {
			Ok(Value) => return Ok(Value),

			Err(Cause) if Locked(&Cause) && Attempt < 8 => {
				std::thread::sleep(std::time::Duration::from_millis(Delay));

				Delay = (Delay * 2).min(2000);

				Attempt += 1;
			},

			Err(Cause) => return Err(Cause),
		}
	}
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

	let One = Retry(|| {
		crate::Knowledge::Ask::One(Store, "Rest", "Tree")
			.map_err(|Cause| Cause.to_string())
	})?;

	let Increment = One.Digest;

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:"" };

	let Readiness = Retry(|| Store::Poll::Fn(Store, &[Need.clone()]))?;

	M!(Guard(
		Readiness.Ready,

		format!("Rest/Tree is not closed: {}", Readiness.Waiting.join(", "))
	));

	let Sky = LandRoot.join("Element").join("Sky");

	let SelfBinary = M!(Take_Some_Or(
		std::env::current_exe().ok().map(|Each| M!(Each |> Lossy)),

		Each,

		String::new()
	));

	let mut Environment:Vec<(&str, &str)> = vec![
		("NODE_OPTIONS", "--max-old-space-size=16384"),

		("Increment", Increment.as_str()),
	];

	for (Key, Value) in &RouteEnv {
		Environment.push((Key, Value.as_str()));
	}

	if !SelfBinary.is_empty() {
		Environment.push(("MaintainBinary", SelfBinary.as_str()));
	}

	let Code = crate::Runtime::Command::Stream::Fn(
		"pnpm",

		&["exec", "astro", "build"],

		&Sky,

		&Environment,
	)
	.map_err(|Cause| format!("Sky build could not run: {Cause}"))?;

	if Code != 0 {
		return Err(format!("Sky build exited {Code}"));
	}

	let At = Sky.join("Target");

	let At_Text = M!(At |> Lossy);

	let Published =
		Retry(|| Store::Publish::Fn(Store, "Sky", "Pages", &At_Text, Variant))?;

	// Record who produced the pages tree, at which profile, under which lock.
	let ProductVariant = M!(std::env::var("ProductFlavor") |> Default);

	let Lock_Digest = Store::ProducedBy::Lock_Digest(Store, &ProductVariant);

	match SelfBinary.is_empty() {
		false => {
			let Profile = match cfg!(debug_assertions) {
				true => "debug",

				false => "release",
			};

			Store::ProducedBy::Record(
				Store,

				"Element/Sky/Target",

				"Sky build",

				Profile,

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
