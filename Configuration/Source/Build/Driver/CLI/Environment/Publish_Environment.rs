//! # Build::Driver::CLI::Environment::Publish_Environment: Fold the Rest tree digest and the Rest-bundle request cache key into the

/// Fold the Rest tree digest and the Rest-bundle request cache key into the
/// raw `Increment`, then publish the provider-owned `__INCREMENT__`, `__DEV__`,
/// `__TRACK_DISPOSABLES__` and `__LAND_DEFINES__` globals for every child
/// process (turbo, Sky, Cocoon, Tauri). Shared by `Maintain Build` and
/// `Maintain Run`.
pub(crate) fn Fn(
	Cwd:&std::path::Path,

	Environment:&mut HashMap<String, String>,
) {
	// The Worker bakes `__INCREMENT__` into the service worker's cache names.
	// Pass the Rest tree digest as the raw `Increment` when the caller did not
	// supply one; the canonical shape (prefix and fallback) is owned by
	// `Common::Build::Increment`, which Rest Compile and Maintain Pages
	// consume. Leaving it unset on a failed digest lets that provider choose
	// the fallback instead of pinning every rebuild to `Unversioned`.
	if Environment
		.get("Increment")
		.map(|Value| Value.trim().is_empty())
		.unwrap_or(true)
	{
		let Rest = Cwd.join("Element/Rest/Target/Microsoft/VSCode/out");

		if let Ok(Digest) = Store::Runtime::Publish::Digest::Fn(&Rest) {
			if !Digest.trim().is_empty() {
				Environment.insert(String::from("Increment"), Digest);
			}
		}
	}

	// The Sky/Worker cache must also invalidate when the Rest bundle changes
	// even if the compiled Rest tree digest did not: fold the request cache key
	// and manifest digest into the raw `Increment` that `__INCREMENT__` derives
	// from.
	if let Some(Cache_Key) = Environment.get("LandBundleCacheKey").cloned() {
		let Manifest_Digest = Environment
			.get("LandBundleManifestDigest")
			.cloned()
			.unwrap_or_default();

		let Bundle_Key = match Manifest_Digest.trim().is_empty() {
			true => Cache_Key,

			false => format!("{Cache_Key}|{Manifest_Digest}"),
		};

		if !Bundle_Key.trim().is_empty() {
			let Current =
				Environment.get("Increment").cloned().unwrap_or_default();

			let Combined = match Current.trim().is_empty() {
				true => Bundle_Key,

				false => {
					Projective::File::Digest_Of::Fn(&format!(
						"{Current}|{Bundle_Key}"
					))
				},
			};

			Environment.insert(String::from("Increment"), Combined);
		}
	}

	// Resolve the provider-owned globals once for the whole build environment:
	// the raw digest travels as `Increment`; the final `__INCREMENT__`,
	// `__DEV__` and `__TRACK_DISPOSABLES__` values travel to every child
	// (turbo, Sky, Cocoon, Tauri).
	let (Increment, Dev, Track, Defines) = {
		let mut Env:std::collections::HashMap<String, String> =
			std::env::vars().collect();

		Env.extend(
			Environment.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
		);

		(
			Common::Build::Increment::Resolve::Fn(&Env),
			Common::Build::Dev::Provider::Resolve::Fn(&Env),
			Common::Build::Dev::Tracking::Track::Fn(&Env),
			Common::Build::Define::Json::Fn(&Env),
		)
	};

	Environment.insert(String::from("__INCREMENT__"), Increment);

	Environment.insert(String::from("__DEV__"), Dev.to_string());

	Environment
		.insert(String::from("__TRACK_DISPOSABLES__"), Track.to_string());

	Environment.insert(String::from("__LAND_DEFINES__"), Defines);
}

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;
