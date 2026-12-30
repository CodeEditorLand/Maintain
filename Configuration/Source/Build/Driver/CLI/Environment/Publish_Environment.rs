//! # Build::Driver::CLI::Environment::Publish_Environment: Fold the Rest tree digest and the Rest-bundle request cache key into the

/// Fold the Rest tree digest and the Rest-bundle request cache key into the
/// raw `Increment`, then publish the provider-owned `__INCREMENT__`, `__DEV__`,
/// `__TRACK_DISPOSABLES__` and `__LAND_DEFINES__` globals for every child
/// process (turbo, Sky, Cocoon, Tauri). Shared by `Maintain Build` and
/// `Maintain Run`.
pub(crate) fn Fn(
	CWD:&std::path::Path,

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
		if let Ok(Digest) = Store::Runtime::Publish::Digest::Fn(
			&CWD.join("Element/Rest/Target/Microsoft/VSCode/out"),
		) {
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
			Hosted::Environment::Read::Vars().into_iter().collect();

		Env.extend(
			Environment.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
		);

		(
			Common::Build::Increment::Resolve::Fn(&Env),
			Common::Build::Dev::Provider::Resolve::Fn(&Env),
			Common::Build::Dev::Tracking::Track::Fn(&Env),
			Common::Build::Define::JSON::Fn(&Env),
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
			Relevant::Fn as Relevant,
			Web::Fn as Web,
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
use self::Fn as Publish_Environment;
