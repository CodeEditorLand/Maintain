//! # Build::Transaction::Mountain::Fact::Constants::ManagedSettingsPathSymbol: The upstream symbol whose basename names the managed-settings file.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as ManagedSettingsPathSymbol;
use crate::Build::Transaction::Mountain::Fact::Constants::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Constants::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Constants::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst;
use crate::Build::Transaction::Mountain::Fact::Constants::EmitConstants::Fn as EmitConstants;
use crate::Build::Transaction::Mountain::Fact::Constants::Fn::Fn as Fn;
use crate::Build::Transaction::Mountain::Fact::Constants::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// The upstream symbol whose basename names the managed-settings file.
pub(crate) const Const:&str = "MANAGED_SETTINGS_MACOS_FILE_PATH";
