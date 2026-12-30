//! # Template::Stage: per-output semantic-digest stage cache reuse for Template projections
//!
//! ## Contract
//!
//! - `At(LandRoot, Path) -> String`: the root-relative forward-slashed output
//!   selector recorded in a stage marker; a path outside the root stays
//!   absolute.
//! - `Identity(Slot, Input) -> Identity`: the shared `Hosted::Stage::Cache`
//!   identity for one Template output slot, keyed by the semantic input digest
//!   and the `Maintain.Template@2` semantic generator (`Generator`, bumped only
//!   when template projection semantics change, never on a package-version
//!   bump).
//! - `Metadata_Digest(LandRoot) -> String`: semantic digest of the Registry,
//!   Ownership, WorkspaceTopology and Dependency metadata sources through
//!   `Generator::Provenance::Digest::Declared_Inputs_Digest`; template index and
//!   card inputs include it so metadata/count/link changes invalidate docs caches.
//! - `Input(Slot, At, Digest) -> String`: the canonical input digest combining
//!   the slot, the output selector and the caller's semantic input digest, so
//!   an output-path change invalidates the slot.
//! - `Probe(LandRoot, Manager, Identity) -> Probe`: verify the recorded output
//!   files against the current tree through `Files_Current_At`; never writes.
//! - `Project_Text(LandRoot, Manager, Slot, At, Digest, DryRun, Render)` and
//!   `Project_Output(...)`: skip rendering on a verified hit; on a miss render,
//!   compare, write write-if-changed when not `DryRun`, and record the verified
//!   file digest through `Hosted::Stage::Cache::Record`.
//! - `Record_File` / `Record_Files`: record one or many verified file outputs.
//! - `Card_Probe` / `Card_Read` / `Card_Store`: one rendered Element index card
//!   per slot, stored as a verified content-addressed text object referenced by
//!   the slot marker's `Element/README.md#Card/<Name>` row; a hit reads the
//!   object without rendering, a missing or corrupt object misses and re-renders.
//!
//! ## Limits
//!
//! - Reuses `Hosted::Stage::Cache`, `Hosted::Digest` and
//!   `Hosted::File::WriteChanged`; owns no storage, cache or digest algorithm.
//! - Cache I/O never fails the projection; a probe miss or corrupt entry falls
//!   back to rendering and write-if-changed.

/// Semantic generator identity of the template stage; bump when template
/// projection semantics change (never on an unrelated package-version bump).
pub const Generator:&str = "Maintain.Template@2";

/// Semantic digest of the Registry, Ownership, WorkspaceTopology and Dependency
/// metadata sources that generated documentation counts and links derive from.
pub fn Metadata_Digest(LandRoot:&Path) -> String {
	::Generator::Provenance::Digest::Declared_Inputs_Digest(
		LandRoot,
		&[
			"Element/Maintain/GeneratorRegistry/Source/Library.rs",
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry",
			"Element/Maintain/Configuration/Source/Ownership",
			"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
			"Element/Maintain/Configuration/Source/Dependency",
		],
	)
}

/// The root-relative forward-slashed selector of one output path.
pub fn At(LandRoot:&Path, Path:&Path) -> String {
	Path.strip_prefix(LandRoot)
		.unwrap_or(Path)
		.to_string_lossy()
		.replace('\\', "/")
}

/// The shared stage-cache identity for one Template output slot.
pub fn Identity(Slot:&str, Input:&str) -> Hosted::Stage::Cache::Identity {
	let Configuration = ::Generator::Provenance::Digest::Configuration_Digest(
		&[("stage", "maintain-template")],
	);

	Hosted::Stage::Cache::Identity::New("maintain-template", Slot, Generator)
		.With_Input(Input)
		.With_Configuration(&Configuration)
}

/// The canonical input digest combining slot, output selector and semantic
/// caller digest.
pub fn Input(Slot:&str, At:&str, Digest:&str) -> String {
	Hosted::Stage::Digest_Parts(&["land.template-output/1", Slot, At, Digest])
}

/// Probe one output slot, verifying recorded files against the current tree.
pub fn Probe(
	LandRoot:&Path,

	Manager:&Hosted::Cache::Manager::Manager,

	Identity:&Hosted::Stage::Cache::Identity,
) -> Hosted::Stage::Cache::Probe {
	Hosted::Stage::Cache::Probe(Manager, Identity, |Outputs| {
		Hosted::Stage::Cache::Files_Current_At(LandRoot, Outputs)
	})
}

/// Project one output file: skip on a verified hit, otherwise render, compare,
/// write write-if-changed when not `DryRun`, and record the file digest.
///
/// # Errors
///
/// Returns an error when rendering or writing fails.
pub fn Project_Text<F>(
	LandRoot:&Path,

	Manager:&Hosted::Cache::Manager::Manager,

	Slot:&str,

	At:&str,

	Digest:&str,

	DryRun:bool,

	Render:F,
) -> Result<bool, String>
where
	F: FnOnce() -> Result<String, String>, {
	let Slot_Identity = Identity(Slot, &Input(Slot, At, Digest));

	if let Hosted::Stage::Cache::Probe::Hit(_) =
		Probe(LandRoot, Manager, &Slot_Identity)
	{
		return Ok(false);
	}

	let Text = Render()?;

	let Absolute = LandRoot.join(At);

	let Existing = std::fs::read_to_string(&Absolute).ok();

	let Changed = Existing.as_deref() != Some(Text.as_str());

	if DryRun {
		return Ok(Changed);
	}

	Hosted::File::WriteChanged::Fn(&Absolute, &Text)
		.map_err(|Cause| format!("{}: {Cause}", Absolute.display()))?;

	let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Absolute.clone()]);

	Record_Files(
		LandRoot,
		Manager,
		&Slot_Identity,
		&[(At.to_string(), Absolute)],
	);

	Ok(Changed)
}

/// Record one verified file output for `Identity`.
pub fn Record_File(
	LandRoot:&Path,

	Manager:&Hosted::Cache::Manager::Manager,

	Identity:&Hosted::Stage::Cache::Identity,

	At:&str,

	Absolute:&Path,
) {
	Record_Files(
		LandRoot,
		Manager,
		Identity,
		&[(At.to_string(), Absolute.to_path_buf())],
	);
}

/// Record every verified file output for `Identity`.
pub fn Record_Files(
	LandRoot:&Path,

	Manager:&Hosted::Cache::Manager::Manager,

	Identity:&Hosted::Stage::Cache::Identity,

	Files:&[(String, PathBuf)],
) {
	let mut Outputs:Vec<Hosted::Stage::Cache::Output> = Vec::new();

	for (At, Absolute) in Files {
		if let Ok(Digest) = Hosted::Digest::File::Fn(Absolute) {
			Outputs.push(Hosted::Stage::Cache::Output {
				At:At.clone(),

				Digest,
			});
		}
	}

	if Outputs.is_empty() {
		return;
	}

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Template",
		Identity,
		&Output_Digest,
		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record(Manager, LandRoot, Identity, &Marker);
}

/// Probe one rendered-card slot by verifying its content-addressed object.
pub fn Card_Probe(
	Manager:&Hosted::Cache::Manager::Manager,

	Identity:&Hosted::Stage::Cache::Identity,
) -> Hosted::Stage::Cache::Probe {
	Hosted::Stage::Cache::Probe(Manager, Identity, |Outputs| {
		match !Outputs.is_empty()
			&& Outputs.iter().all(|Each| {
				Hosted::Stage::Cache::Read_Object(Manager, &Each.Digest)
					.is_some()
			})
		{
			true => Hosted::Stage::Cache::Output_State::Current,

			false => Hosted::Stage::Cache::Output_State::Missing,
		}
	})
}

/// Read one cached rendered card from its verified content-addressed object,
/// returning the card text (when the slot verified) and the probe decision.
pub fn Card_Read(
	Manager:&Hosted::Cache::Manager::Manager,

	Identity:&Hosted::Stage::Cache::Identity,
) -> (
	Option<String>,
	Hosted::Stage::Cache_Status,
	Hosted::Stage::Why_Rebuilt,
) {
	let Decision = Card_Probe(Manager, Identity);

	let Cache = Decision.Cache();

	let Why = Decision.Why();

	let Text = match Decision {
		Hosted::Stage::Cache::Probe::Hit(Marker) => Marker
			.Outputs
			.first()
			.and_then(|Each| {
				Hosted::Stage::Cache::Read_Object(Manager, &Each.Digest)
			})
			.and_then(|Bytes| String::from_utf8(Bytes).ok()),

		Hosted::Stage::Cache::Probe::Miss { .. } => None,
	};

	(Text, Cache, Why)
}

/// Store and record one rendered card text as a content-addressed object
/// referenced by its slot marker.
pub fn Card_Store(
	Manager:&Hosted::Cache::Manager::Manager,

	LandRoot:&Path,

	Identity:&Hosted::Stage::Cache::Identity,

	At:&str,

	Text:&str,
) {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Digest = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	if !Hosted::Stage::Cache::Store_Object(Manager, &Digest, Text.as_bytes()) {
		return;
	}

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At:At.to_string(),

		Digest,
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Template.Card",
		Identity,
		&Output_Digest,
		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record(Manager, LandRoot, Identity, &Marker);
}

use std::path::{Path, PathBuf};
