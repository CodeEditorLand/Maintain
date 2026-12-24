//! # Build::Transaction::Mountain::Fact::Constants::Find: Find one selected symbol in the parsed fact rows.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Find;
use crate::Build::Transaction::Mountain::Fact::Constants::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Constants::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Constants::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst;
use crate::Build::Transaction::Mountain::Fact::Constants::EmitConstants::Fn as EmitConstants;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Find one selected symbol in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed:&'a [Rest::Fact::Upstream::Constants::Row::Struct],

	Symbol:&str,

	At:&Path,
) -> Result<&'a Rest::Fact::Upstream::Constants::Row::Struct, String> {
	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the constants fact", At.display())
	})
}
