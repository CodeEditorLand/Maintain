//! # Build::Transaction::Mountain::Fact::Lifecycle::EmitLifecycle: Emit `Generated/Rest/Lifecycle.rs` from Rest's lifecyclePhase fact.

/// Emit `Generated/Rest/Lifecycle.rs` from Rest's lifecyclePhase fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch(Facts);

	Require_Fact(Path::new(Facts), "lifecycle", File)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = super::Fn::Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as EmitLifecycle;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
