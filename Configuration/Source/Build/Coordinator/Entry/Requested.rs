//! # Build::Coordinator::Entry::Requested: whether the opt-in build-stage coordinator is requested

/// Whether the opt-in build-stage coordinator is requested
/// (`LAND_REACTOR_BUILD_STAGES` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so the synchronous build pipeline stays the default path.
pub fn Fn() -> bool {
	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

use crate::Build::Coordinator::Entry::Gate_Env::Const as Gate_Env;
