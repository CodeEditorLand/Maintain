//! # Runtime::Walk::Skip::Cache::Fn: tool caches

/// Tool caches.
pub fn Fn(Name:&str) -> bool {

	matches!(
		Name,

		"out"
			| "dist"
			| "build"
			| "bin"
			| "gen"
			| ".turbo"
			| ".astro"
			| ".cache"
			| ".eslintcache"
			| ".next"
			| ".parcel-cache"
			| ".swc"
			| ".fingerprint"
			| "incremental"
			| "deps"
			| "tauri-codegen-assets"
	)
}
