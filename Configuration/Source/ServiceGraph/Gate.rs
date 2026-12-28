//! # ServiceGraph::Gate: error-finding gate over the Land root
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: run `Validate::Fn` over the Land root with
//!   default options and refuse when any finding has severity `error`, naming
//!   each message.
//!
//! ## Limits
//!
//! - Not wired into `Gate::Fn` while the repository carries known
//!   `di-unresolved-registration` drift; the CLI and the shared `Validate`
//!   harness can register it explicitly.

/// Run the static service-graph check as a gate.
///
/// # Errors
///
/// Returns an error when the analysis cannot run or any error finding is
/// present.
pub fn Fn() -> Result<(), String> {

	let Root = crate::Runtime::Root::Fn::Fn().map_err(|Why| Why.to_string())?;

	let Result = crate::ServiceGraph::Validate::Fn(
		&Root,

		&crate::ServiceGraph::Options::Struct::default(),
	)?;

	let Errors:Vec<&crate::ServiceGraph::Model::Finding> = Result
		.Findings
		.iter()
		.filter(|Finding| Finding.severity == "error")
		.collect();

	match Errors.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"{} service-graph error(s): {}",

				Errors.len(),

				Errors
					.iter()
					.map(|Finding| Finding.message.clone())
					.collect::<Vec<_>>()
					.join("; ")
			))
		},
	}
}
