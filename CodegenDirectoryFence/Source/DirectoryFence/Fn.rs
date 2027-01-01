//! # CodegenDirectoryFence::DirectoryFence::Fn: emit the three directory fence projections
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render and write each
//!   target in `Constants::Targets::Const` through
//!   `Generator::Codegen::Engine::Emit::Write`, honoring `DryRun`, and return
//!   whether any file changed.
//! - Each target probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with its fence material,
//!   renderer identity and producer before rendering; a hit whose existing
//!   output still has its recorded SHA-256 skips rendering and writing, missed
//!   targets render concurrently on the bounded ordered pool, then write
//!   through the one write stage in target order and record their pre-render
//!   markers on a real run.
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a render or write failure as `Enum::Manifest` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify the generated Rust compiles beyond `Emit::Write`'s Rust
//!   parse; the fences are plain constant tables.

/// Emit the three directory fence projections from the shared fence owner.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a target cannot be compared or written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Jobs: Vec<::CodegenOutput::Output::Batch::Job> =
		super::Constants::Targets::Const
			.iter()
			.map(|Target| {
				::CodegenOutput::Output::Batch::Job {
					At: LandRoot.join(Target.Path),
					Producer: super::Constants::Producer::Const,
					Renderer: "Codegen::Generator::DirectoryFence::Render/1",
					Material: super::Render::Material(Target),
					Render: Box::new(move || {
						Ok(super::Render::Fn(Target).into_bytes())
					}),
				}
			})
			.collect();

	let Emits =
		::CodegenOutput::Output::Batch::Bytes_Emits(LandRoot, DryRun, Jobs)?;

	Ok(::Generator::Codegen::Engine::Show::Fn("directory-fence", &Emits))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
