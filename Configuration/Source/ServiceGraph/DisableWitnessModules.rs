//! # ServiceGraph::DisableWitnessModules: Rest's `Disable::Witness` as `vs/...ts` paths
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: the modules of Rest's `Disable::Witness`
//!   (`Rest::Disable::Witness::Fn`), normalized to `vs/...ts` source paths
//!   (`.js` -> `.ts`, `vs/` prefix added). Rest owns the one manual witness
//!   list; this module projects it for the service graph instead of keeping a
//!   second copy.
//! - `Const`: lazily cached `Fn()` for callers that need a static-looking
//!   value; derefs to `Vec<String>`.
//!
//! ## Limits
//!
//! - A witness selection, not an allowlist of findings. The list is read once
//!   per process through `Const`.

use std::sync::LazyLock;

/// The `Disable::Witness` modules normalized to `vs/...ts` source paths.
pub static Const:LazyLock<Vec<String>> = LazyLock::new(Fn);

/// Project Rest's `Disable::Witness` selections to `vs/...ts` module paths.
pub fn Fn() -> Vec<String> {
	Rest::Disable::Witness::Fn()
		.into_iter()
		.map(|Each| Normalize(&Each.Module))
		.collect()
}

fn Normalize(Module:&str) -> String {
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
