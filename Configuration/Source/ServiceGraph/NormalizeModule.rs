//! # ServiceGraph::NormalizeModule: normalize a module name to a `vs/...ts` path
//!
//! ## Contract
//!
//! - `Fn(<Module>) -> String`: slash-normalizes through
//!   `ServiceGraph::NormalizePath`, maps a trailing `.js` to `.ts` and prefixes
//!   `vs/` when absent.
//!
//! ## Limits
//!
//! - Extension and prefix normalization only; no file lookup or resolution.

/// Normalize one module name to the service graph's `vs/...ts` source spelling.
pub fn Fn(Module:&str) -> String {

	let mut Result = crate::ServiceGraph::NormalizePath::Fn(Module);

	if Result.ends_with(".js") {
		let Length = Result.len();

		Result.truncate(Length - 3);

		Result.push_str(".ts");
	}

	if !Result.starts_with("vs/") {
		Result = format!("vs/{Result}");
	}

	Result
}
