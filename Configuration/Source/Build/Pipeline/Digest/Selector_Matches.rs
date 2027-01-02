//! # Build::Pipeline::Digest::Selector_Matches: test whether a changed path
//! matches a stage selector

pub(crate) fn Fn(Selector: &str, Path: &str) -> bool {
	let Selector = Hosted::Path::Slash::Fn(Selector.trim());

	if Selector.is_empty() || Path.is_empty() {
		return false;
	}

	if Selector == Path {
		return true;
	}

	if let Some(Prefix) = Selector.strip_suffix("/**") {
		if Path == Prefix || Path.starts_with(&format!("{Prefix}/")) {
			return true;
		}
	}

	if let Some(Prefix) = Selector.strip_suffix("/*") {
		if let Some(Rest) = Path.strip_prefix(&format!("{Prefix}/")) {
			if !Rest.contains('/') {
				return true;
			}
		}
	}

	if Selector.contains('*')
		&& crate::Ownership::Collect::Input_Matches(&Selector, Path)
	{
		return true;
	}

	if Path.contains('*')
		&& crate::Ownership::Collect::Input_Matches(Path, &Selector)
	{
		return true;
	}

	false
}

use std::path::Path;
