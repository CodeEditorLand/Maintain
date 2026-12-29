//! # Codegen::Generator::Identity::Fn: emit the typed identity and fan the product document out
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module through the TypeScript machine
//!   over the authored `ProductIdentity.ts` head, write it once to Common's
//!   generated TypeScript module and its compact scalar constants module
//!   `ProductIdentity/Constants.ts` re-exported by the main module, render and write the Rust identity
//!   projection, copy the document to the five `Destination` paths, and return
//!   whether any output changed. Consumers import the TypeScript projection
//!   through `@codeeditorland/common/Generated/ProductIdentity.js`.
//! - `MUST` also emit the typed build info projections through
//!   `BuildInfo::Emit::Fn` (Common Rust, Common TypeScript, generated Markdown,
//!   and the Tauri configuration `version` splice).
//! - `MUST` read the one `product.json` through `Product::Read` (mechanism:
//!   single reader call).
//! - `MUST` write only when the bytes on disk differ from the produced bytes
//!   (mechanism: `Codegen::Engine::Emit::Write` /
//!   `Codegen::Engine::Emit::Apply` byte comparison).
//! - Refuses a missing or non-string required field among the eight
//!   (`applicationName`, `commit`, `dataFolderName`, `nameLong`, `nameShort`,
//!   `serverApplicationName`, `urlProtocol`, `version`) (mechanism:
//!   `Enum::Manifest` from `Decode::Required`).
//! - `MUST NOT` write in `DryRun`: both `Codegen::Engine::Emit::Write` and
//!   `Codegen::Engine::Emit::Apply` receive the flag and compare without
//!   writing (mechanism: the flag is forwarded to the generation effect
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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Document = crate::Product::Read::Fn(LandRoot)?;

	let Resolved = super::Decode::Resolve::Fn(&Document.Data)?;

	let Content = super::Render::Render::Fn(&Resolved)?;

	let Constants_Content = super::Render::Render::Constants(&Resolved)?;

	let At = LandRoot.join(super::Constants::Types::Const);

	let Constants_At = LandRoot.join(super::Constants::Types::Constants);

	let Bytes = fs::read(&Document.Path)?;

	let mut SharedEmits:Vec<Emit::Struct::Struct> = vec![
		Emit::Write::Bytes::Fn(
			&At,
			Content.into_bytes(),
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?,
		Emit::Write::Bytes::Fn(
			&Constants_At,
			Constants_Content.into_bytes(),
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?,
	];

	SharedEmits.push(Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::Rust::Const),
		super::Render::Rust::Fn(&Resolved).into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?);

	let mut Copies:Vec<Emit::Struct::Struct> = Vec::new();

	for Each in super::Constants::Destination::Const {
		let To = LandRoot.join(Each);

		let Effect = Effect::Enum::Write {
			Path:To.display().to_string(),

			Bytes:Bytes.clone(),

			Producer:super::Constants::Producer::Const.to_string(),
		};

		Copies.push(Emit::Struct::Struct {
			Changed:Emit::Apply::Fn(&Effect, DryRun, None)?.Changed,
			Path:To,
		});
	}

	let VocabularyChanged = super::Vocabulary::Emit(LandRoot, DryRun)?;

	let BuildInfoChanged =
		super::BuildInfo::Emit::Fn(LandRoot, &Resolved, DryRun)?;

	Ok(Show::Fn("identity-types", &SharedEmits)
		|| Show::Fn("identity-copy", &Copies)
		|| VocabularyChanged
		|| BuildInfoChanged)
}

use std::{fs, path::Path};

use Store::Build::Generation::Effect;

use ::Generator::Codegen::Engine::{Emit, Show};
use ::Generator::Runtime::Error::Result::Type;
