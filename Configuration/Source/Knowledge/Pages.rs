//! # Knowledge::Pages: build Sky and publish its Pages artefact
//!
//! ## What this is
//!
//! The Pages procedure as one call: read the `Rest/Tree` digest the build
//! increments from (`Knowledge::Ask::One`), poll the store until the tree is
//! closed (`Store::Poll::Fn`), run Sky's `astro build` with the increment and
//! variant in its environment, and publish the `Sky/Pages` artefact
//! (`Store::Publish::Fn`).
//!
//! ## Why it exists
//!
//! The Sky package carried the procedure as a shell string in
//! `package.json#prepublishOnly` - four steps, two fallback binary paths and a
//! `cross-env` wrapper. As a verb the steps are typed, the binaries come from
//! the same `Build::Binary` rule the rest of the build uses, the placement
//! hook inherits this exact binary, and a failure names the step.
//!
//! ## What it refuses
//!
//! - An absent `Rest/Tree` artefact: refused by name, never an empty increment.
//! - A tree that is not closed: refused with the store's waiting sentence.
//! - A build that exits non-zero: refused with its exit code.
//! - A publish of a missing tree: refused by `Store::Publish` before any record
//!   is written.

use std::path::Path;

/// Build Sky for one variant and publish its Pages artefact.
pub fn Fn(LandRoot:&Path, Store:&Path, Variant:&str) -> Result<String, String> {
	let One = crate::Knowledge::Ask::One(Store, "Rest", "Tree")?;

	let Increment = One.Digest;

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:"" };

	let Readiness = Store::Poll::Fn(Store, &[Need])?;

	if !Readiness.Ready {
		return Err(format!(
			"Rest/Tree is not closed: {}",
			Readiness.Waiting.join(", ")
		));
	}

	let Sky = LandRoot.join("Element").join("Sky");

	let SelfBinary = match std::env::current_exe() {
		Ok(Each) => Each.to_string_lossy().to_string(),

		Err(_) => String::new(),
	};

	let mut Environment:Vec<(&str, &str)> = vec![
		("NODE_OPTIONS", "--max-old-space-size=16384"),
		("Increment", Increment.as_str()),
		("Variant", Variant),
	];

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

	let At_Text = At.to_string_lossy().to_string();

	let Published =
		Store::Publish::Fn(Store, "Sky", "Pages", &At_Text, Variant)?;

	// Record who produced the pages tree, at which profile, under which lock.
	let Locks = Store::Lock::Read(Store).unwrap_or_default();

	let ProductVariant = std::env::var("ProductFlavor").unwrap_or_default();

	let Lock_Digest = match Locks.iter().find(|Each| Each.Variant == ProductVariant) {
		Some(Each) => Each.Digest.clone(),

		None => match Locks.iter().find(|Each| Each.Variant != "Build") {
			Some(Each) => Each.Digest.clone(),

			None => String::new(),
		},
	};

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
