//! # Build::Driver::CLI::Producer::Rest_Producer: The producer side of the `Rest/Tree` junction: the one place that knows how

/// The producer side of the `Rest/Tree` junction: the one place that knows how
/// the tree is made.
///
/// The profile environment is the producer's input: every pair is passed to
/// `Rest server`, so the tree closed through the seam is the one the profile
/// asked for (`Prepare()` forwards the resolved environment).
pub(crate) struct Struct {

	/// The resolved `Rest` binary to run as `Rest server`.
	pub(crate) Program:String,

	/// The `Element/Rest` directory the server runs in.
	pub(crate) Directory:PathBuf,

	/// The profile environment pairs passed to the server process.
	pub(crate) Environment:Vec<(String, String)>,
}

pub mod ImplProducer;

use std::path::PathBuf;

use self::Struct as Rest_Producer;

use crate::Build::Driver::CLI::{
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
		Web::Fn as Web,
	},
	Fn,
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
};
