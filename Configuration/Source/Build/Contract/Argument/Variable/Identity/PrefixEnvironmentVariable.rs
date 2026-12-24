//! # Build::Contract::Argument::Variable::Identity::PrefixEnvironmentVariable: The variable naming the bundle identifier prefix.

use clap::Parser;

use crate::Build::{
	Contract::{
		Environment::Cocoon::Const as CocoonTierDefineEnvironmentVariable,
		Fallback::{
			Const as DirectoryDefault,
			Name::Const as NameDefault,
			Prefix::Const as PrefixDefault,
		},
	},
};

use self::Const as PrefixEnvironmentVariable;
use crate::Build::Contract::Argument::Struct as Struct;
use crate::Build::Contract::Argument::Variable::Identity::DirEnvironmentVariable::Const as DirEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Identity::NameEnvironmentVariable::Const as NameEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::BrowserEnvironmentVariable::Const as BrowserEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::BundleEnvironmentVariable::Const as BundleEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::CompileEnvironmentVariable::Const as CompileEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::CleanEnvironmentVariable::Const as CleanEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::MountainEnvironmentVariable::Const as MountainEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::ElectronEnvironmentVariable::Const as ElectronEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::CompilerEnvironmentVariable::Const as CompilerEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::CargoFeaturesEnvironmentVariable::Const as CargoFeaturesEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::DependencyEnvironmentVariable::Const as DependencyEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Node::NodeEnvironmentVariable::Const as NodeEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Node::NodeVersionEnvironmentVariable::Const as NodeVersionEnvironmentVariable;

/// The variable naming the bundle identifier prefix.
pub(crate) const Const:&str = "MOUNTAIN_BUNDLE_ID_PREFIX";
