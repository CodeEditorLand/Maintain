//! # Build::Pipeline::Maintenance::Selection_Impact: Full Impact closure for a
//! named `Selection` run, read from the one `Validate::Impact` owner with the
//! default full selection request (the same closure `Regenerate::Run` reports
//! at CLI level). A metadata/query refusal leaves the optional report context
//! empty instead of failing the run.

/// Full Impact closure for a named `Selection` run, read from the one
/// `Validate::Impact` owner with the default full selection request (the same
/// closure `Regenerate::Run` reports at CLI level). A metadata/query refusal
/// leaves the optional report context empty instead of failing the run.
pub(crate) fn Fn(Root: &Path) -> Option<crate::Validate::Impact::Closure> {
	crate::Validate::Impact::Query_Request(
		Root,
		&crate::Validate::Select::Request::default(),
	)
	.ok()
	.map(|Query| Query.Closure())
}

use std::path::Path;
