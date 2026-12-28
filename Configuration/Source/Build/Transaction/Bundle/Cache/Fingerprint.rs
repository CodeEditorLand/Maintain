//! # Build::Transaction::Bundle::Cache::Fingerprint: content digest over the workbench bundle stage inputs

/// Format/key version tag; bump when the fingerprint material changes.
const TAG:&str = "maintain-bundle/3";

/// Environment variables that shape the Rest workbench bundle beyond the
/// request document itself: the bundle-specific switches followed by every
/// define key `Common::Build::Define::Environment::Keys` derives from the
/// shared define table and its `Dev` / `Increment` resolvers.
fn Env_Names() -> Vec<&'static str> {

	let mut Names:Vec<&'static str> = vec![
		"Minify",

		"Product",

		"ProductFlavor",

		"Variant",

		"LandPreset",

		"LandRoute",

		"Clean",

		"SourceMaps",
	];

	for Key in Common::Build::Define::Environment::Keys() {
		if !Names.contains(&Key) {
			Names.push(Key);
		}
	}

	Names
}

/// Content digest of the bundle stage inputs, or `None` when the stage cannot
/// be fingerprinted safely (the Rest generator binary is absent or unreadable).
pub(crate) fn Fn(
	Request:&Request,

	Out_Rel:&str,

	Generator:Option<&Path>,

	Env:&HashMap<String, String>,
) -> Option<String> {

	let Meta = std::fs::metadata(Generator?).ok()?;

	if !Meta.is_file() {
		return None;
	}

	let Mtime = Meta
		.modified()
		.ok()?
		.duration_since(std::time::UNIX_EPOCH)
		.ok()?
		.as_nanos();

	// The explicit test-build identity is part of the bundle cache key: a
	// test-staged Rest tree must not reuse a product bundle (and vice versa).
	let Test = match crate::Build::Driver::CLI::Environment::Test_Build::Read(
		&crate::Build::Driver::CLI::Environment::Test_Build::Effective(Env),
	) {
		Ok(Axis) => Axis.Identity(),

		Err(_) => return None,
	};

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(b"land-bundle-cache-key/1\0");

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	Push(&mut Material, "test", &Test);

	Push(&mut Material, "schema", &Request.Schema);

	Push(&mut Material, "buildID", &Request.Build_ID);

	Push(&mut Material, "profile", &Request.Profile);

	Push(&mut Material, "route", &Request.Route);

	Push(&mut Material, "variant", &Request.Variant);

	Push(&mut Material, "mode", &Request.Mode);

	Push(&mut Material, "entry", &Request.Entry);

	Push(&mut Material, "outDir", &Request.Out_Dir);

	Push(&mut Material, "baseURL", &Request.Base_URL);

	Push(&mut Material, "sourceDigest", &Request.Source_Digest);

	Push(&mut Material, "cacheKey", &Request.Cache_Key);

	Push(&mut Material, "outRel", Out_Rel);

	for Each in &Request.Shims {
		Push(&mut Material, "shim", Each);
	}

	for Each in &Request.Overlays {
		Push(&mut Material, "overlay", Each);
	}

	for Each in &Request.Externals {
		Push(&mut Material, "external", Each);
	}

	for (Key, Value) in &Request.Defines {
		Push(&mut Material, "define", &format!("{Key}={Value}"));
	}

	for Name in Env_Names() {
		let Value = Env.get(Name).map(String::as_str).unwrap_or("<unset>");

		Push(&mut Material, "env", &format!("{Name}={Value}"));
	}

	Material.extend_from_slice(b"generator\0");

	Material.extend_from_slice(&Meta.len().to_be_bytes());

	Material.extend_from_slice(&Mtime.to_be_bytes());

	Material.push(0);

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// Append one labelled, NUL-terminated factor to `Material`.
fn Push(Material:&mut Vec<u8>, Label:&str, Value:&str) {

	Material.extend_from_slice(Label.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Value.as_bytes());

	Material.push(0);
}

use std::{collections::HashMap, path::Path};

use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
