//! # Test::VerifyCacheGc::Support::Pass: record one passing verification row for a stage, name and generator

/// Record one passing verification row for a stage, name and generator.
pub(crate) fn Fn(Root: &Path, Stage: &str, Name: &str, Generator: &str) -> bool {
	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity = Identity(&Namespace, Stage, Name, Generator);

	Incremental::Record(Root, &Identity, Stage, Name)
}

use std::path::Path;

use LibraryMaintain::Validate::Incremental;

use crate::Support::Identity::Fn as Identity;
