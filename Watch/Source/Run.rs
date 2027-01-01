//! # Watch::Run: start the Rest live provider for Tauri dev
//!
//! ## Contract
//!
//! - `Fn(Port, Variant) -> Type<()>`: resolves the live-reload port (`--Port`,
//!   then `LiveReloadPort`, then 8129) and the Sky shell variant (`--Variant`,
//!   then `Variant`, then `Mountain`), resolves the Land root, publishes
//!   `LiveReloadPort`, `TauriDev=true`, `Variant` and the `node_modules/.bin`
//!   PATH prefix to this process, and runs Rest's live watch pipeline
//!   (`Rest::CLI::Run::Fn::Fn` with the parsed `Watch --Live` verb) in-process
//!   on the memory-aware Maintain Tokio topology through
//!   `Hosted::Execution::Runtime::Build` until the process is stopped.
//! - `MUST` publish the environment before the runtime starts: Rest's owner
//!   classifier reads `TauriDev` on every watcher event, and the turbo
//!   `prepublishOnly` children inherit `Variant` and the PATH prefix.
//! - Refuses a runtime that cannot start, a verb that cannot be parsed or a
//!   watcher that returns an error as
//!   `Generator::Runtime::Error::Enum::Refused`.
//!
//! ## Limits
//!
//! - Owns no watcher loop of its own; Rest's `Watch::Live::Fn` owns root
//!   discovery, the dev server, the file watcher, the pipeline and the reload.

/// Run the Rest live provider for Tauri dev.
///
/// # Errors
///
/// Returns `Generator::Runtime::Error::Enum::Refused` when the Land root cannot
/// be resolved, the Tokio runtime cannot start, the Rest `Watch --Live` verb
/// cannot be parsed, or the watcher returns an error.
pub fn Fn(Port: Option<u16>, Variant: Option<String>) -> ErrorResultType<()> {

	let Root = ::Runtime::Root::Fn::Fn()?;

	let From_Env = Hosted::Environment::Read::String("LiveReloadPort");

	let Port = super::Port::Fn(Port, From_Env.as_deref());

	let From_Env = Hosted::Environment::Read::String("Variant");

	let Variant = super::Variant::Fn(Variant, From_Env.as_deref());

	super::Apply::Fn(&super::Environment::Fn(&Root, Port, &Variant));

	let Verb = super::Verb::Fn(Port, &Variant)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Runtime = Hosted::Execution::Runtime::Build(
		Hosted::Execution::Topology::Topology::Maintain().Tokio,
	)
	.map_err(|Cause| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"watch runtime: {Cause}"
		))
	})?;

	Hosted::Execution::Runtime::Block_On_Owned(
		&Runtime,

		Rest::CLI::Run::Fn::Fn(Some(Verb)),
	)
	.map_err(|Cause| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"watch: {Cause}"
		))
	})
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
