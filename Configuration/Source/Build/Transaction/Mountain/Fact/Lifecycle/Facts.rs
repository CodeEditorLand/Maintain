//! # Build::Transaction::Mountain::Fact::Lifecycle::Facts: The upstream fact Rest writes for VS Code's lifecycle phases.

/// The upstream fact Rest writes for VS Code's lifecycle phases.
pub(crate) const Const:&str = "../Rest/Generated/Fact/lifecyclePhase.json";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;

use crate::Build::Transaction::Mountain::{
	Fact::Lifecycle::{
		EmitLifecycle::Fn as EmitLifecycle,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
		Selected::Const as Selected,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};
