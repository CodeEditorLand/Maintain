//! # Build::Transaction::Mountain::Fact::Constants::Selected: The selected upstream symbol and the Rust const name it is emitted as.

/// The selected upstream symbol and the Rust const name it is emitted as.
pub(crate) const Const:&[(&str, &str)] = &[
	("MANAGED_SETTINGS_MACOS_FILE_PATH", "ManagedSettingsMacOS"),
	("MANAGED_SETTINGS_LINUX_FILE_PATH", "ManagedSettingsLinux"),
	("MANAGED_SETTINGS_WINDOWS_DIR", "ManagedSettingsWindowsVendor"),
	("FOLDER_CONFIG_FOLDER_NAME", "FolderConfigFolderName"),
	("FOLDER_SETTINGS_NAME", "FolderSettingsName"),
	("FOLDER_SETTINGS_PATH", "FolderSettingsPath"),
	("EXTENSIONS_CONFIG", "ExtensionsConfig"),
	("DISABLED_EXTENSIONS_STORAGE_PATH", "DisabledExtensionsStoragePath"),
	("ENABLED_EXTENSIONS_STORAGE_PATH", "EnabledExtensionsStoragePath"),
];

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Constants::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Constants::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol;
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
