//! # Build::Driver::CLI::Environment::Web: Whether a profile builds the node server product instead of the Tauri app.

/// Whether a profile builds the node server product instead of the Tauri app.
///
/// The `web-browser` profile is the browser deployment without Tauri
/// dependencies; a profile that declares the same shape under another name
/// (workbench `Browser` with `tauri_ipc` and `mountain_providers` off) is
/// the same product.
pub(crate) fn Fn(Name:&str, Entry:&Profile) -> bool {
	if Name == "web-browser" {
		return true;
	}

	(Entry.Workbench.as_deref() == Some("Browser"))
		&& Entry.Features.as_ref().is_some_and(|Each| {
			M!(Each |> Key("tauri_ipc")) == Some(&false)
				&& M!(Each |> Key("mountain_providers")) == Some(&false)
		})
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Web;
