//! # Build::Transaction::Mountain::Fact::Agent::Facts: The upstream fact Rest writes for the prompt and agent paths.

/// The upstream fact Rest writes for the prompt and agent paths.
pub(crate) const Const:&str = "../Rest/Generated/Fact/promptLocations.json";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Agent::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Agent::EmitAgentDirectories::Fn as EmitAgentDirectories;
use crate::Build::Transaction::Mountain::Fact::Agent::Fn::Fn as Fn;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
