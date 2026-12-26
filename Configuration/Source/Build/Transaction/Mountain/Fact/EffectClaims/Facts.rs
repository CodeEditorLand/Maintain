//! # Build::Transaction::Mountain::Fact::EffectClaims::Facts: The upstream fact Rest writes for the effect claim table.

/// The upstream fact Rest writes for the effect claim table.
pub(crate) const Const:&str = "../Rest/Generated/Fact/effectClaims.json";

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;

use crate::Build::Transaction::Mountain::{
	Fact::EffectClaims::{
		EmitEffectClaims::Fn as EmitEffectClaims,
		File::Const as File,
		Fn::Fn,
		Require_Fact::Fn as Require_Fact,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};
