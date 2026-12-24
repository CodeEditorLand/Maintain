//! # Build::Transaction::Mountain::Fact::EffectClaims::Require_Fact: Refuse a missing effectClaims fact instead of reusing a stale generated

use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Refuse a missing effectClaims fact instead of reusing a stale generated
/// module.
///
/// # Errors
///
/// Returns a message naming the absent fact when `At` is not a file.
pub fn Fn(At:&Path) -> Result<(), String> {
	crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn(
		At,
		"effect claim",
		File,
	)
}
