//! # CodegenReverse::Reverse::Fn: emit the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows and the
//!   ExtHost protocol projection through `DeriveReverse::Reverse::Fn::Derive`,
//!   render every output, write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts`,
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts` and
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts` through
//!   `Generator::Codegen::Engine::Emit::Write`, and write the `RouteFacts`
//!   section of `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts`
//!   only when their bytes differ and `DryRun` is false; the shared write stage
//!   gates each changed emitted `.ts` output once at its real path.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `DeriveReverse::Reverse::Fn::Derive` ignores the generated
//!   section).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the policy write follows the `if DryRun` early return).
//! - `MUST` validate the generated policy TypeScript only when the rendered
//!   policy differs from the authored file, so an unchanged policy is not
//!   parsed or type-checked (mechanism: the `PolicyChanged` match). The policy
//!   is written directly, so this `Table::Validate` call is its one tsrs gate.
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical derived-row
//!   material, renderer identity and producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering, validation
//!   and writing, missed route/adapter/protocol files render concurrently on
//!   the bounded ordered pool, then write in declaration order and record their
//!   pre-render markers on a real run; the policy section renders and validates
//!   only on its own miss.
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - The runtime registry consumes the generated rows as the dispatch surface:
//!   generated adapter rows own the transparent `Arguments`/`Single`/`Codec`
//!   default, hand-authored route modules own provider semantics and dynamic
//!   selectors, and the emitted rows must be regenerated after a policy or
//!   derivation change.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - `ReversePolicy.ts` is authored except for the generated `RouteFacts`
//!   section, so that one section is compared and written directly; the shared
//!   write stage would stamp a second provenance banner and reformat the
//!   authored sections.

/// Emit the generated reverse route manifest and fact section.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, rendered or
/// validated, or the route cannot be written, and `Enum::IO` when the authored
/// policy cannot be written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Derived = ::DeriveReverse::Reverse::Fn::Derive(LandRoot)?;

	let Rows = &Derived.Rows;

	let Routes_Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
		"reverse-route",
		Rows,
	);

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let PolicyPath = LandRoot.join(super::Constants::PolicyTarget::Const);

	let Current = Hosted::Scan::File::Text(&PolicyPath).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyPath.display()
		))
	})?;

	let AdaptersPath = LandRoot.join(super::Constants::AdaptersTarget::Const);

	let ProtocolPath = LandRoot.join(super::Constants::ProtocolTarget::Const);

	let Protocol_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"reverse-protocol",
			std::slice::from_ref(&Derived.Protocol),
		);

	let RouteChanged = ::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: TargetPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Reverse::Render/1",
				Material: Routes_Material.clone(),
				Render: Box::new(|| Ok(super::Render::Fn(Rows)?.into_bytes())),
			},
			::CodegenOutput::Output::Batch::Job {
				At: AdaptersPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Reverse::RenderAdapters/1",
				Material: Routes_Material.clone(),
				Render: Box::new(|| {
					Ok(super::RenderAdapters::Fn(Rows)?.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: ProtocolPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Reverse::RenderProtocol/1",
				Material: Protocol_Material,
				Render: Box::new(|| {
					Ok(super::RenderProtocol::Fn(&Derived.Protocol)?
						.into_bytes())
				}),
			},
		],
	)?;

	let Policy_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&Routes_Material,
			&Hosted::Digest::Bytes::Fn(Current.as_bytes()),
		]);

	let PolicyChanged = match ::Generator::Codegen::Engine::Emit::Skip::Begin(
		LandRoot,
		&PolicyPath,
		super::Constants::Producer::Const,
		"Codegen::Generator::Reverse::RenderPolicy/1",
		&Policy_Material,
	) {
		::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => false,

		::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(Ticket) => {
			let PolicyText = super::RenderPolicy::Fn(Rows, &Current)?;

			let Changed = PolicyText.as_str() != Current.as_ref();

			let PolicyText = match Changed {
				true => {
					::Generator::Codegen::Engine::Table::Validate::Fn(
						"ReversePolicy",
						&PolicyText,
					)?
				},

				false => PolicyText,
			};

			if !DryRun && Changed {
				std::fs::write(&PolicyPath, &PolicyText)
					.map_err(RuntimeErrorEnum::IO)?;
			}

			Ticket.Record(DryRun);

			Changed
		},
	};

	Ok(RouteChanged || PolicyChanged)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
