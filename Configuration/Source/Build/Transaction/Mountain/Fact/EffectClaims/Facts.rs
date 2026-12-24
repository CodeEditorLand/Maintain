//! # Build::Transaction::Mountain::Fact::EffectClaims::Facts: The upstream fact Rest writes for the effect claim table.

use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn as Fn;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// The upstream fact Rest writes for the effect claim table.
pub(crate) const Const:&str = "../Rest/Generated/Fact/effectClaims.json";
