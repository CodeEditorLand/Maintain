//! # Build::Contract::Argument::Variable::Build::CompilerEnvironmentVariable: The variable naming the compiler variant.

/// The variable naming the compiler variant.
pub(crate) const Const:&str = "Compiler";

use clap::Parser;

use crate::Build::Contract::{
	Argument::{
		Struct,
		Variable::{
			Build::{
				CargoFeaturesEnvironmentVariable::Const as CargoFeaturesEnvironmentVariable,
				DependencyEnvironmentVariable::Const as DependencyEnvironmentVariable,
			},
			Flavour::{
				BrowserEnvironmentVariable::Const as BrowserEnvironmentVariable,
				BundleEnvironmentVariable::Const as BundleEnvironmentVariable,
				CleanEnvironmentVariable::Const as CleanEnvironmentVariable,
				CompileEnvironmentVariable::Const as CompileEnvironmentVariable,
				DebugEnvironmentVariable::Const as DebugEnvironmentVariable,
				ElectronEnvironmentVariable::Const as ElectronEnvironmentVariable,
				MountainEnvironmentVariable::Const as MountainEnvironmentVariable,
			},
			Identity::{
				DirEnvironmentVariable::Const as DirEnvironmentVariable,
				NameEnvironmentVariable::Const as NameEnvironmentVariable,
				PrefixEnvironmentVariable::Const as PrefixEnvironmentVariable,
			},
			Node::{
				NodeEnvironmentVariable::Const as NodeEnvironmentVariable,
				NodeVersionEnvironmentVariable::Const as NodeVersionEnvironmentVariable,
			},
		},
	},
	Environment::Cocoon::Const as CocoonTierDefineEnvironmentVariable,
	Fallback::{
		Const as DirectoryDefault,
		Name::Const as NameDefault,
		Prefix::Const as PrefixDefault,
	},
};

use self::Const as CompilerEnvironmentVariable;
