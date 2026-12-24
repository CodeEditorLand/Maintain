//! # Build::Transaction::Mountain::Fact::Lifecycle::Selected: The selected upstream phase symbols, in declaration order.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::EmitLifecycle::Fn as EmitLifecycle;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Fn::Fn as Fn;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// The selected upstream phase symbols, in declaration order.
pub(crate) const Const:&[&str] = &["Starting", "Ready", "Restored", "Eventually"];
