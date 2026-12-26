//! # Build::Transaction::Mountain::Fact::Agent::Facts: The upstream fact Rest writes for the prompt and agent paths.

/// The upstream fact Rest writes for the prompt and agent paths.
pub(crate) const Const:&str = "../Rest/Generated/Fact/promptLocations.json";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;

use crate::Build::Transaction::Mountain::{
	Fact::Agent::{
		EmitAgentDirectories::Fn as EmitAgentDirectories,
		File::Const as File,
		Fn::Fn,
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
