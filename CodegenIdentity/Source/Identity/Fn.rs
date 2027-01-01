//! # CodegenIdentity::Identity::Fn: emit the typed identity and fan the product document out
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module through the TypeScript machine
//!   over the authored `ProductIdentity.ts` head, write it once to Common's
//!   generated TypeScript module and its compact scalar constants module
//!   `ProductIdentity/Constants.ts` re-exported by the main module, render and
//!   write the Rust identity projection (including the `extensionsGallery`
//!   constants Common's `Probe::Gallery` reads), copy the document to the five
//!   `Destination` paths, and return whether any output changed. Consumers
//!   import the TypeScript projection through
//!   `@codeeditorland/common/Generated/ProductIdentity.js`.
//! - `MUST` also emit the typed build info projections through
//!   `BuildInfo::Emit::Fn` (Common Rust, Common TypeScript, generated Markdown,
//!   and the Tauri configuration `version` splice).
//! - `MUST` read the one `product.json` through `Product::Read` (mechanism:
//!   single reader call).
//! - `MUST` write only when the bytes on disk differ from the produced bytes
//!   (mechanism: `Generator::Codegen::Engine::Emit::Write` /
//!   `Generator::Codegen::Engine::Emit::Apply` byte comparison).
//! - Each identity module, Rust projection and product copy probes the shared
//!   `Hosted::Stage::Cache` through `Output::Batch::Bytes_Emits`/
//!   `Emit::Skip::Begin` with the canonical resolved identity material,
//!   renderer identity and producer before rendering; a hit whose existing
//!   output still has its recorded SHA-256 skips rendering and writing, missed
//!   outputs render concurrently on the bounded ordered pool, then write
//!   through the one write stage in declaration order and record their
//!   pre-render markers on a real run.
//! - Refuses a missing or non-string required field among the eight
//!   (`applicationName`, `commit`, `dataFolderName`, `nameLong`, `nameShort`,
//!   `serverApplicationName`, `urlProtocol`, `version`) (mechanism:
//!   `Enum::Manifest` from `Decode::Required`).
//! - `MUST NOT` write in `DryRun`: both
//!   `Generator::Codegen::Engine::Emit::Write` and
//!   `Generator::Codegen::Engine::Emit::Apply` receive the flag and compare
//!   without writing (mechanism: the flag is forwarded to the generation effect
//!   interpreter).
//!
//! ## Limits
//!
//! - Does not validate optional fields: a non-string optional value is treated
//!   as absent by `Decode::Optional`.
//! - Does not verify the generated TypeScript compiles.
//! - Does not create a missing destination directory beyond what the
//!   `Eliminate` write stage does.

/// Emit the typed identity and fan the product document out.
///
/// # Errors
///
/// Returns `Enum::IO` on a read failure, and `Enum::Manifest` when
/// `product.json` is not an object, a required field is missing or a write is
/// refused.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Document = ::CodegenProduct::Product::Read::Fn(LandRoot)?;

	let Resolved = super::Decode::Resolve::Fn(&Document.Data)?;

	let At = LandRoot.join(super::Constants::Types::Const);

	let Constants_At = LandRoot.join(super::Constants::Types::Constants);

	let Bytes = fs::read(&Document.Path)?;

	let Material =
		Emit::Skip::Digest_Rows("identity", std::slice::from_ref(&Resolved));

	let mut Jobs: Vec<::CodegenOutput::Output::Batch::Job> = vec![
		::CodegenOutput::Output::Batch::Job {
			At,

			Producer: super::Constants::Producer::Const,

			Renderer: "Codegen::Generator::Identity::Render::Render/1",

			Material: Material.clone(),

			Render: Box::new(|| {
				Ok(super::Render::Render::Fn(&Resolved)?.into_bytes())
			}),
		},
		::CodegenOutput::Output::Batch::Job {
			At: Constants_At,

			Producer: super::Constants::Producer::Const,

			Renderer: "Codegen::Generator::Identity::Render::Constants/1",

			Material: Material.clone(),

			Render: Box::new(|| {
				Ok(super::Render::Render::Constants(&Resolved)?.into_bytes())
			}),
		},
		::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(super::Constants::Rust::Const),

			Producer: super::Constants::Producer::Const,

			Renderer: "Codegen::Generator::Identity::Render::Rust/1",

			Material,

			Render: Box::new(|| {
				Ok(super::Render::Rust::Fn(&Resolved).into_bytes())
			}),
		},
	];

	let Copy_Material =
		Emit::Skip::Digest_Material(&[&Hosted::Digest::Bytes::Fn(&Bytes)]);

	for Each in super::Constants::Destination::Const {
		Jobs.push(::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(Each),
			Producer: super::Constants::Producer::Const,
			Renderer: "Codegen::Generator::Identity::Copy/1",
			Material: Copy_Material.clone(),
			Render: Box::new(|| Ok(Bytes.clone())),
		});
	}

	let Emits =
		::CodegenOutput::Output::Batch::Bytes_Emits(LandRoot, DryRun, Jobs)?;

	let VocabularyChanged = super::Vocabulary::Emit(LandRoot, DryRun)?;

	let BuildInfoChanged =
		super::BuildInfo::Emit::Fn(LandRoot, &Resolved, DryRun)?;

	Ok(Show::Fn("identity-types", &Emits[..3])
		|| Show::Fn("identity-copy", &Emits[3..])
		|| VocabularyChanged
		|| BuildInfoChanged)
}

use std::{fs, path::Path};

use ::Generator::{
	Codegen::Engine::{Emit, Show},
	Runtime::Error::Result::ErrorResultType,
};
