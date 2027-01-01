//! # Codegen::Engine::Emit::Apply: apply one generation effect through the write stage
//!
//! ## Contract
//!
//! - `Fn(Effect:&Effect::Enum, DryRun:bool, Store:Option<&Path>) ->
//!   Type<Effect::Apply::Outcome>`: run one
//!   `Store::Build::Generation::Effect::Enum` through `Effect::Apply::Fn` with
//!   the `Eliminated::Stage`; a dry run compares without writing.
//! - Refuses an invalid effect, parse or stage refusal as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not render text, choose a path or implement the write stage; the
//!   generator, `Eliminated::Stage` and `Eliminate::Stage::Emit::Form::Fn` own
//!   those.

/// Apply one generation effect through the codegen write stage.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or stage refusal.
pub fn Fn(
	Effect: &Effect::GenerationEffect,

	DryRun: bool,

	Store: Option<&Path>,
) -> ErrorResultType<Effect::Apply::Outcome::ApplyOutcomeRow> {
	Effect::Apply::Fn(
		Effect,
		DryRun,
		Store,
		&crate::Codegen::Output::Eliminated::Stage::Contract::StageContract,
	)
	.map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!("generation effect: {Why}"))
	})
}

use std::path::Path;

use Store::Build::Generation::Effect;

use crate::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
