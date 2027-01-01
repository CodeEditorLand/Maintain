//! # Integration::Block: render one repository's branch state
//!
//! ## Contract
//!
//! - `Fn(Target) -> Type<String>`: renders one repository's branch, its
//!   upstream and the distance to it.
//!
//! ## Limits
//!
//! - Reads through `Repository::Read::State::Status::Fn`; does not merge or
//!   write.

/// Render one repository's branch, its upstream and the distance to it.
pub(in crate::Integration) fn Fn(
	Target: &crate::RepositoryRepository,
) -> ErrorResultType<String> {
	let mut Out = String::new();

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"open {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	let Branch = super::Head::Fn(&Handle);

	let Upstream = super::Tracked::Fn(&Handle, &Branch);

	let (Ahead, Behind) =
		super::Distance::Fn(&Handle, &Branch, Upstream.as_deref());

	let _ = writeln!(Out, "  repo\t{}\t{}", Target.Name, Target.Path.display());

	let _ = writeln!(
		Out,
		"  branch\t{}\tupstream\t{}\tahead\t{}\tbehind\t{}\tchanges\t{}",
		Branch,
		super::Shown::Fn(Upstream.as_deref()),
		Ahead,
		Behind,
		crate::Read::State::Status::Fn(Target)?.len()
	);

	Ok(Out)
}

use std::fmt::Write as _;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
