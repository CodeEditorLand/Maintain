//! # Build/Model: editor, track and protocol-authority emitters
//!
//! ## Contract
//!
//! - `EmitEditorModel(<Directives>) -> Result<(), Box<dyn std::error::Error>>`:
//!   reads the `Editor` plan from `Knowledge.redb`, validates and lowers it
//!   through `Lower::Plan`, and writes `Generated/Rest/EditorModel.rs`.
//! - `EmitTrackModel(<Directives>) -> Result<(), Box<dyn std::error::Error>>`:
//!   derives the track registration table from the source tree and writes
//!   `Generated/Rest/TrackModel.rs`.
//! - `Track_Model_Text(<MountainRoot>) -> Result<String, String>`: renders the
//!   same `TrackModel.md` header and lowered model that `EmitTrackModel`
//!   writes, for the Gate's committed-file byte comparison.
//! - `VerifyProtocolAuthority(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: compares `Proto/Vine.proto` against the Vine owner
//!   copy when that checkout is present.
//! - `VerifyClaims() -> Result<(), Box<dyn std::error::Error>>`: refuses when a
//!   `Mountain` claim in `Knowledge.redb` is not ready, naming the missing
//!   artefact.
//! - `VerifyChannelMirror(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: renders `ChannelRouteMap.ts` from Common's `Route`
//!   table (`Alias`, `Predicate`, `Tier`) and refuses when the on-disk mirror
//!   differs, naming the fix.
//! - `MUST` watch `Knowledge.redb`, `Proto/Vine.proto`,
//!   `Configuration/Source/Track/Effect/CreateEffectForRequest.rs` and its
//!   directory, and every file the track derivation reads.
//! - `MUST` reuse the committed `Generated/Rest/EditorModel.rs` with a note
//!   when the optional legacy store (`LAND_STORE_LEGACY=1`) is disabled or the
//!   store/`Editor` plan is absent (mechanism: early return after printing the
//!   note); `EmitEditorModel` does not fail a plain build without a store.
//! - Refuses a plan that fails `Lower::Plan`, and a drifted protocol copy
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `VerifyProtocolAuthority` warns and skips when the sibling Vine checkout
//!   is absent.
//! - `EmitEditorModel` and `VerifyClaims` read the optional legacy
//!   `Knowledge.redb` store (`LAND_STORE_LEGACY=1`); when the legacy store path
//!   is disabled or the store/plan is absent they reuse the checked-in
//!   `EditorModel.rs` / skip the claim check and print a note. This is
//!   deliberate R17 optional-store reuse, not a stale Rest-fact fallback: a
//!   plain build reads the checked-in generated tree, not the store.
//! - `VerifyClaims` returns `Ok(())` when `Knowledge.redb` is absent, so an
//!   unpublished Sky/Pages tree is not caught without a store.

use super::*;

/// The documented header of the generated `EditorModel.rs`; prose lives in the
/// sibling `EditorModel.md` asset.
const EditorModel_Header_Text:&str = include_str!("EditorModel.md");

/// The documented header of the generated `TrackModel.rs`; prose lives in the
/// sibling `TrackModel.md` asset.
const TrackModel_Header_Text:&str = include_str!("TrackModel.md");

// ===========================================================================
// Editor model: the `Editor` plan is a record in `Knowledge.redb` (no JSON
// file). This script validates it and emits the macro invocation into
// `Generated/Rest/`, so `Source/Editor/Model.rs` is ordinary generated Rust and
// the consumer never reads the plan by itself.
//
// The schema check happens here rather than in the macro so a stale plan
// fails with the file name and the version it declared, which is the
// message a reader needs. The macro re-checks the version because it must
// also be safe when a caller feeds it a literal directly.
// ===========================================================================

/// Reads the `Editor` plan from `Knowledge.redb`, lowers it and writes
/// `Generated/Rest/EditorModel.rs`.
///
/// # Errors
///
/// Returns an error when `Lower::Plan` rejects the plan or the output cannot
/// be written; an absent legacy store or `Editor` plan reuses the committed
/// module with a note.
pub(super) fn EmitEditorModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	if !crate::Build::Fact::Legacy() {
		println!(
			"cargo:warning=store legacy disabled; reusing existing EditorModel.rs"
		);

		return Ok(());
	}

	let Plans = match Store::Plan::Read(Knowledge) {
		Ok(Plans) => Plans,

		Err(Error) => {
			println!(
				"cargo:warning=Store plan `Editor` unavailable from Knowledge.redb ({Error}); reusing existing EditorModel.rs"
			);

			return Ok(());
		},
	};

	let Some(Plan) = Plans.iter().find(|Each| Each.ID == "Editor") else {
		println!(
			"cargo:warning=Store plan `Editor` was absent from Knowledge.redb; reusing existing EditorModel.rs"
		);

		return Ok(());
	};

	// The schema check and the expansion are one call, because both are
	// decisions about the plan rather than about building. They live in the
	// consumer library where a test exercises them; this script knows only
	// where the plan is and where the output goes.
	let Model = Lower::Plan(&Plan.Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Header = Store::Emit::Header_Asset(EditorModel_Header_Text);

	Out("EditorModel.rs", &format!("{Header}{Model}\n"))?;

	Ok(())
}

// ===========================================================================
// Track model: `Lower::Track` reads the dispatcher and its domain modules and
// emits the registration table and the derived evidence into `Generated/Rest/`.
// The source stays the only authority - there is no frozen copy to go stale -
// and the directory watch means a change to any domain module re-derives it.
// ===========================================================================

// ===========================================================================
// Protocol authority: Vine owns `Proto/Vine.proto`. Mountain ships a copy as a
// bundle resource, so a copy that drifts is a second protocol definition. The
// check runs only when the sibling checkout is present, because a standalone
// Mountain checkout is a supported build and a monorepo-only invariant must not
// break it.
// ===========================================================================

/// Compares `Proto/Vine.proto` against the Vine owner copy when that
/// checkout is present.
///
/// # Errors
///
/// Returns an error when either file cannot be read or the copies differ.
pub(super) fn VerifyProtocolAuthority(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Constructive::Emit::Verify_Protocol_Authority(
		Directives,
		std::path::Path::new("Proto/Vine.proto"),
		std::path::Path::new("../Vine/Proto/Vine.proto"),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

/// Derives the track registration table from the source tree and writes
/// `Generated/Rest/TrackModel.rs`.
///
/// # Errors
///
/// Returns an error when `CARGO_MANIFEST_DIR` is unset, the derivation fails,
/// or the output cannot be written.
pub(super) fn EmitTrackModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest.rs");

	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest");

	let RootDirectory = std::env::var("CARGO_MANIFEST_DIR")?;

	let Model = Lower::Track::Emit::Fn(std::path::Path::new(&RootDirectory))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Every file the derivation read is a rebuild input. A derivation that
	// reads a file it does not declare is a stale model waiting for a rebuild
	// that never comes.
	for Each in &Model.Input {
		Directives.Watch(Each);
	}

	// Rewrite only when the bytes change: touching the file forces every
	// consumer to rebuild for a model that is identical.
	Out("TrackModel.rs", &Track_Model_Render(&Model))?;

	Ok(())
}

/// Render the generated `TrackModel.rs` text for one lowered model: the
/// documented `TrackModel.md` header followed by the lowered model and a final
/// newline.
fn Track_Model_Render(Model:&Lower::Track::Emit::Struct) -> String {
	let Header = Store::Emit::Header_Asset(TrackModel_Header_Text);

	format!("{Header}{}\n", Model.Text)
}

/// Render the generated `TrackModel.rs` text from one Mountain root.
///
/// # Errors
///
/// Returns the derivation message when `Lower::Track::Emit::Fn` refuses the
/// source tree.
pub(crate) fn Track_Model_Text(Root:&Path) -> Result<String, String> {
	let Model = Lower::Track::Emit::Fn(Root)?;

	Ok(Track_Model_Render(&Model))
}

// ===========================================================================
// Claims: Mountain waits for Sky/Pages. The build polls the store when it is
// present and refuses naming the missing artefact, so a Mountain build cannot
// silently run on a tree Sky has not published yet.
// ===========================================================================

/// Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.
///
/// # Errors
///
/// Returns an error naming the waiting artefacts when a claim is not ready;
/// an absent store skips the check.
pub(super) fn VerifyClaims() -> Result<(), Box<dyn std::error::Error>> {
	if !crate::Build::Fact::Legacy() {
		println!("cargo:warning=store legacy disabled; claim check skipped");

		return Ok(());
	}

	Constructive::Emit::Verify_Claims(std::path::Path::new(
		"../../Target/Knowledge.redb",
	))
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

/// Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's
/// `Route` table (`Alias`, `Predicate`, `Tier`).
///
/// # Errors
///
/// Returns an error naming the mirror when its bytes differ from what
/// `Codegen::Sync::Route` renders.
pub(super) fn VerifyChannelMirror(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch("../Common/Configuration/Source/IPC/Channel.rs");

	Directives.Watch("../Wind/Source/IPC/ChannelRouteMap.ts");

	let LandRoot = crate::Runtime::Root::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Artefact = crate::Codegen::Sync::Route::Fn(&LandRoot)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Drifted = crate::Codegen::Emit::Write(
		&Artefact.Path,
		&Artefact.Text,
		"Maintain Codegen Sync",
		true,
		None,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })?
	.Changed;

	if Drifted {
		return Err(format!(
			"{}: drifted from Common's Route table; run `Maintain Codegen Sync`",
			Artefact.Path.display()
		)
		.into());
	}

	Ok(())
}
