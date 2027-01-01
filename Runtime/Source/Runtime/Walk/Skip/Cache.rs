//! # Runtime::Walk::Skip::Cache::Fn: tool caches

/// Tool caches.
pub const Const:&[&str] = &[
	"out",

	"dist",

	"build",

	"bin",

	"gen",

	".turbo",

	".astro",

	".cache",

	".eslintcache",

	".next",

	".parcel-cache",

	".swc",

	".fingerprint",

	"incremental",

	"deps",

	"tauri-codegen-assets",

	".cargo",

	"obj",

	"coverage",
];

/// Whether `Name` is a tool cache directory.
pub fn Fn(Name:&str) -> bool { Const.contains(&Name) }
