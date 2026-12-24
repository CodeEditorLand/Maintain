//! # Build::Transaction::Mountain::Config::Environment: Emits the resolved environment rows as build directives and writes

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;

/// Emits the resolved environment rows as build directives and writes
/// `Generated/Rest/Environment.rs`.
///
/// # Errors
///
/// Returns an error when the generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	Out(
		"Environment.rs",
		&Compositional::Environment::Prewarm::Prewarm::Fn(
			Directives,
			Environment,
			Discovered,
		),
	)?;

	Ok(())
}
