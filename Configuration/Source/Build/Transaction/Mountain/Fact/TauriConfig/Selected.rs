//! # Build::Transaction::Mountain::Fact::TauriConfig::Selected: The selected dotted key and the Rust const name it is emitted as.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Fn::Fn as Fn;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// The selected dotted key and the Rust const name it is emitted as.
pub(crate) const Const:&[(&str, &str)] = &[
	("identifier", "Identifier"),
	("productName", "ProductName"),
	("version", "Version"),
	("bundle.externalBin[0]", "ExternalBinNode"),
];
