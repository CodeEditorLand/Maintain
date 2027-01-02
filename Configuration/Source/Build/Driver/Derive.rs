//! # Build::Driver::Derive: thin build adapter over the shared stage DAG
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<()>`: run the Build selection of
//!   `Build::Pipeline` (`OrderCheck -> Facts -> Codegen -> Derivations ->
//!   StateAuthorityPublish -> Provenance -> RegistryProjectionPublish ->
//!   Gate`) and map its refusal into the existing
//!   `Generator::Runtime::Error::Enum` result. The stage bodies, semantic stage
//!   identities, DAG order, checkpoint/resume and outcome report are owned by
//!   `Build::Pipeline`; this hook owns only the Build surface selection and the
//!   error mapping.
//! - `MUST` keep the normal build reachable from one owner: every generator,
//!   catalog domain, state-authority publish, provenance publish, registry
//!   projection publish and gate row runs through the same
//!   `Build::Pipeline` stage bodies Regenerate uses (mechanism: one
//!   `Build::Pipeline::Execution::Run::Fn(LandRoot, Selection::Build)` call).
//! - `MUST NOT` run on a dry run; the caller gates it (mechanism: no flag; the
//!   caller decides).
//!
//! ## Limits
//!
//! - Does not cover Rest's generated facts directly; the DAG `Facts` stage
//!   calls `Facts::Ensure::Auto_Gated`, which runs the Rest fact generator when
//!   stale.
//! - Does not choose catalog membership or stage order; `Derivation::Catalog`
//!   owns membership and `Build::Pipeline`/`Build::Order` own the order.
//! - Because: a generator, derivation, codegen step or gate that has to be run
//!   by hand is not finished; the build system is the only producer and the
//!   only gate, so a clean checkout builds and validates without a human or an
//!   agent running a generator first.

/// Run the Build selection of the shared stage DAG.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the first stage refusal (including every
/// failed gate outcome).
pub fn Fn(LandRoot: &Path) -> ErrorResultType<()> {
	crate::Build::Pipeline::Execution::Run::Fn(
		LandRoot,
		crate::Build::Pipeline::Selection::Enum::Build,
	)
	.map(|_| ())
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
