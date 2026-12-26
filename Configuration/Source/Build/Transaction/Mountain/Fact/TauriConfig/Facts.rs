//! # Build::Transaction::Mountain::Fact::TauriConfig::Facts: The upstream fact Rest writes for Mountain's Tauri configuration.

/// The upstream fact Rest writes for Mountain's Tauri configuration.
pub(crate) const Const:&str = "../Rest/Generated/Fact/tauriConfig.json";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;

use crate::Build::Transaction::Mountain::{
	Fact::TauriConfig::{
		EmitTauriConfig::Fn as EmitTauriConfig,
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
