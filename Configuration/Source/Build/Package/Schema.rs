//! # Build::Package::Schema: the one typed portable-package and export-ledger schema
//!
//! ## Contract
//!
//! - `Package_Manifest`: the `land.portable-package/v1` document written as
//!   `BUILD.json` beside `app/`. It carries identity (`buildKind`, `source`,
//!   `variant`, `flavor`, `profile`, `target`), the typed `buildInfo`
//!   projection (schema, product, version, channel, commit, build date, build
//!   kind, platform, features), the canonical `land.build-plan/1` projection
//!   (`plan`), the feature lists, `counts`, `exeSha256`, the node record, the
//!   resource map, timestamps and optional test evidence.
//! - `Package_Facts`: the wire input the copy driver supplies to
//!   `Build::Package::Emit`. It never carries counts, hashes, timestamps or
//!   plan metadata: the emitter derives those from the copied tree and the
//!   canonical plan.
//! - `Verify_Report`: the `land.package-verify/1` result of
//!   `Build::Package::Verify`, mirroring the manifest, hash, coverage and count
//!   checks consumers need.
//! - `Ledger`: the `land.package-ledger/1` projection of every package below a
//!   built root; the typed rows an export-manifest generator consumes.
//! - Fields added by the plan migration (`plan`, `features`, `airFeatures`,
//!   `outDir`, `staging`, `shell`, `icon`, `commands`, `requiresDebugRepl`,
//!   `bundleMode`) default when absent so older `land.portable-package/v1`
//!   packages still parse and verify; the emitter always writes them.
//!
//! ## Limits
//!
//! - Schema only: no file I/O, hashing, path walking or plan resolution. Those
//!   live in the sibling `Checksum`, `Emit`, `Verify` and `Ledger` children.
//! - JSON stays an external boundary: `BUILD.json` is the portable package wire
//!   document and the ledger is a `.notes` report projection. Internal derived
//!   knowledge stays in typed rows.

/// The portable package manifest schema identifier.
pub const Schema_ID:&str = "land.portable-package/v1";

/// The package verification report schema identifier.
pub const Verify_Schema_ID:&str = "land.package-verify/1";

/// The package ledger projection schema identifier.
pub const Ledger_Schema_ID:&str = "land.package-ledger/1";

/// The manifest file written beside `app/`.
pub const Manifest_File:&str = "BUILD.json";

/// The checksum file written beside `app/`.
pub const Sums_File:&str = "SHA256SUMS.txt";

/// The canonical plan projection embedded in a package manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan_Metadata {

	/// The plan schema identifier (`land.build-plan/1`).
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The generated profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The base route profile name.
	#[serde(rename = "base")]
	pub Base:String,

	/// Whether this is the Reactor variation of `Base`.
	#[serde(rename = "reactor")]
	pub Reactor:bool,

	/// The canonical Cargo feature list.
	#[serde(rename = "features")]
	pub Features:Vec<String>,

	/// The Air sidecar Cargo feature list.
	#[serde(rename = "airFeatures")]
	pub Air_Features:Vec<String>,

	/// The route preset name.
	#[serde(rename = "route")]
	pub Route:String,

	/// The Wind route id.
	#[serde(rename = "landRoute")]
	pub Land_Route:String,

	/// The canonical shell variant.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The bundle variant the `LandBundle*` row publishes.
	#[serde(rename = "bundleVariant")]
	pub Bundle_Variant:String,

	/// The product flavour table key.
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The resolved icon variant key.
	#[serde(rename = "icon")]
	pub Icon:String,

	/// The compiled artifact output directory relative to the Land root.
	#[serde(rename = "outDir")]
	pub Out_Dir:String,

	/// The package staging path relative to the package root.
	#[serde(rename = "staging")]
	pub Staging:String,

	/// Whether the profile carries the `DebugREPL` gate.
	#[serde(rename = "requiresDebugRepl")]
	pub Requires_Debug_REPL:bool,

	/// The `LandBundleMode` value.
	#[serde(rename = "bundleMode")]
	pub Bundle_Mode:String,

	/// The canonical build command lines.
	#[serde(rename = "commands")]
	pub Commands:Vec<String>,

	/// The Cargo compiler profile (`dev` or `release`).
	#[serde(rename = "cargoProfile")]
	pub Cargo_Profile:String,

	/// Whether this is a release build.
	#[serde(rename = "release")]
	pub Release:bool,

	/// The route preset's shell dimension.
	#[serde(rename = "shell")]
	pub Shell:String,

	/// The route preset name.
	#[serde(rename = "preset")]
	pub Preset:String,

	/// The package path relative to the package root.
	#[serde(rename = "packagePath")]
	pub Package_Path:String,

	/// The resolved `LandBundleBuildID`.
	#[serde(rename = "buildId")]
	pub Build_ID:String,
}

impl Plan_Metadata {

	/// Project the canonical plan resolved by `Build::Resolution::Plan::Fn`.
	pub fn From_Plan(Plan:&crate::Build::Resolution::Plan::Struct) -> Self {
		Self {
			Schema:Plan.Schema.clone(),

			Profile:Plan.Profile.clone(),

			Base:Plan.Base.clone(),

			Reactor:Plan.Reactor,

			Features:Plan.Features.clone(),

			Air_Features:Plan.Air_Features.clone(),

			Route:Plan.Route.clone(),

			Land_Route:Plan.Land_Route.clone(),

			Variant:Plan.Variant.clone(),

			Bundle_Variant:Plan.Bundle_Variant.clone(),

			Flavor:Plan.Flavor.clone(),

			Icon:Plan.Icon.clone(),

			Out_Dir:Plan.Out_Dir.clone(),

			Staging:Plan.Staging.clone(),

			Requires_Debug_REPL:Plan.Requires_Debug_REPL,

			Bundle_Mode:Plan.Bundle_Mode.clone(),

			Commands:Plan.Commands.clone(),

			Cargo_Profile:Plan.Cargo_Profile.clone(),

			Release:Plan.Release,

			Shell:Plan.Shell.clone(),

			Preset:Plan.Preset.clone(),

			Package_Path:Plan.Package_Path.clone(),

			Build_ID:Plan.Build_ID.clone(),
		}
	}
}

/// File and directory totals under the package's `app/` root.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Counts {

	/// Regular file count.
	#[serde(rename = "files")]
	pub Files:u64,

	/// Directory count below `app/`.
	#[serde(rename = "directories")]
	pub Directories:u64,

	/// Total file bytes.
	#[serde(rename = "bytes")]
	pub Bytes:u64,
}

/// The executable record embedded in a Tauri package manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Executable_Metadata {

	/// The executable name under `app/`.
	#[serde(rename = "name")]
	pub Name:String,

	/// The override source recorded when `-ExePath` supplied the executable.
	#[serde(
		rename = "source",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Source:Option<String>,

	/// Whether an explicit executable override was used.
	#[serde(
		rename = "override",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Override:Option<bool>,

	/// Uppercase SHA-256 of the packaged executable.
	#[serde(rename = "sha256")]
	pub SHA256:String,
}

/// The executable facts the copy driver supplies before hashing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Executable_Facts {
	/// The executable name under `app/`.
	#[serde(rename = "name")]
	pub Name:String,

	/// Whether an explicit executable override was used.
	#[serde(rename = "override", default)]
	pub Override:bool,

	/// The override source when `Override` is true.
	#[serde(rename = "source", default)]
	pub Source:Option<String>,
}

/// The node record embedded in every package manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node_Metadata {
	/// The node executable name under `app/`.
	#[serde(rename = "name")]
	pub Name:String,

	/// The source node executable path.
	#[serde(rename = "source")]
	pub Source:String,

	/// The source node version directory.
	#[serde(rename = "sourceVersionDirectory")]
	pub Source_Version_Directory:String,

	/// The node version reported by the source executable.
	#[serde(rename = "version")]
	pub Version:String,

	/// Uppercase SHA-256 of the packaged node executable.
	#[serde(rename = "sha256")]
	pub SHA256:String,
}

/// The node facts the copy driver supplies before hashing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node_Facts {
	/// The node executable name under `app/`.
	#[serde(rename = "name")]
	pub Name:String,

	/// The source node executable path.
	#[serde(rename = "source")]
	pub Source:String,

	/// The source node version directory.
	#[serde(rename = "sourceVersionDirectory")]
	pub Source_Version_Directory:String,

	/// The node version reported by the source executable.
	#[serde(rename = "version")]
	pub Version:String,
}

/// The optional runtime companion evidence for a test build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test_Runtime_Metadata {
	/// The runtime manifest path relative to the target directory.
	#[serde(rename = "manifest")]
	pub Manifest:String,

	/// Uppercase SHA-256 of the runtime manifest.
	#[serde(rename = "manifestSha256")]
	pub Manifest_SHA256:String,

	/// The runtime digest.
	#[serde(rename = "digest")]
	pub Digest:String,

	/// The runtime manifest schema.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// Fixture file count.
	#[serde(rename = "fixtures")]
	pub Fixtures:u64,

	/// Module entry count.
	#[serde(rename = "entries")]
	pub Entries:u64,

	/// Available package count.
	#[serde(rename = "packages")]
	pub Packages:u64,

	/// Unavailable package count.
	#[serde(rename = "unavailable")]
	pub Unavailable:u64,
}

/// The optional static test-build contract certificate evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test_Certificate_Metadata {
	/// The certificate path relative to the Land root.
	#[serde(rename = "path")]
	pub Path:String,

	/// Uppercase SHA-256 of the certificate.
	#[serde(rename = "sha256")]
	pub SHA256:String,
}

/// The optional test evidence embedded in a test-build package manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test_Metadata {
	/// The test manifest path relative to the target directory.
	#[serde(rename = "manifest")]
	pub Manifest:String,

	/// Uppercase SHA-256 of the test manifest.
	#[serde(rename = "manifestSha256")]
	pub Manifest_SHA256:String,

	/// The test manifest schema.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The test selector.
	#[serde(rename = "selector")]
	pub Selector:String,

	/// Module row count.
	#[serde(rename = "modules")]
	pub Modules:u64,

	/// Module count whose runtime is unavailable.
	#[serde(rename = "notApplicable")]
	pub Not_Applicable:u64,

	/// Runtime companion evidence when staged.
	#[serde(
		rename = "runtime",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Runtime:Option<Test_Runtime_Metadata>,

	/// Static contract certificate evidence when present.
	#[serde(
		rename = "contractCertificate",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Contract_Certificate:Option<Test_Certificate_Metadata>,
}

/// One `land.portable-package/v1` package manifest (`BUILD.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Package_Manifest {
	/// The manifest schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The UTC-offset RFC 3339 emission timestamp.
	#[serde(rename = "createdAt")]
	pub Created_At:String,

	/// The build kind (`product` or `test`).
	#[serde(rename = "buildKind")]
	pub Build_Kind:String,

	/// The package source (`Tauri` or `Rest`).
	#[serde(rename = "source")]
	pub Source:String,

	/// The package variant label.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The package flavor label.
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The generated build profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The target label (`debug` or `release`).
	#[serde(rename = "target")]
	pub Target:String,

	/// The canonical plan projection; absent on packages that predate the
	/// plan migration.
	#[serde(rename = "plan", default, skip_serializing_if = "Option::is_none")]
	pub Plan:Option<Plan_Metadata>,

	/// The canonical Cargo feature list.
	#[serde(rename = "features", default)]
	pub Features:Vec<String>,

	/// The typed build version metadata; absent on packages that predate it.
	#[serde(
		rename = "buildInfo",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Build_Info:Option<Identity::BuildInfo::Struct>,

	/// The Air sidecar Cargo feature list.
	#[serde(rename = "airFeatures", default)]
	pub Air_Features:Vec<String>,

	/// The compiled artifact output directory relative to the Land root.
	#[serde(rename = "outDir", default)]
	pub Out_Dir:String,

	/// The package staging path relative to the package root.
	#[serde(rename = "staging", default)]
	pub Staging:String,

	/// The route preset's shell dimension.
	#[serde(rename = "shell", default)]
	pub Shell:String,

	/// The resolved icon variant key.
	#[serde(rename = "icon", default)]
	pub Icon:String,

	/// The canonical build command lines.
	#[serde(rename = "commands", default)]
	pub Commands:Vec<String>,

	/// Whether the profile carries the `DebugREPL` gate.
	#[serde(rename = "requiresDebugRepl", default)]
	pub Requires_Debug_REPL:bool,

	/// The `LandBundleMode` value.
	#[serde(rename = "bundleMode", default)]
	pub Bundle_Mode:String,

	/// The source commit recorded by the copy driver.
	#[serde(rename = "commit")]
	pub Commit:String,

	/// The build command line recorded from the log or canonical plan.
	#[serde(rename = "command")]
	pub Command:String,

	/// The host label.
	#[serde(rename = "host")]
	pub Host:String,

	/// The absolute package root.
	#[serde(rename = "packageRoot")]
	pub Package_Root:String,

	/// The absolute `app/` root.
	#[serde(rename = "appRoot")]
	pub App_Root:String,

	/// The absolute build target directory.
	#[serde(rename = "targetDir")]
	pub Target_Dir:String,

	/// The resource map kind (`tauriResources` or `restTree`).
	#[serde(rename = "mapKind")]
	pub Map_Kind:String,

	/// The resource map object.
	#[serde(rename = "map")]
	pub Map:Value,

	/// The selected destination paths.
	#[serde(rename = "destinations")]
	pub Destinations:Vec<String>,

	/// The measured `app/` totals.
	#[serde(rename = "counts")]
	pub Counts:Counts,

	/// The executable record for Tauri packages; null for Rest packages.
	#[serde(rename = "exe")]
	pub Executable:Option<Executable_Metadata>,

	/// The executable SHA-256; null for Rest packages.
	#[serde(rename = "exeSha256")]
	pub Executable_SHA256:Option<String>,

	/// The bundled node record.
	#[serde(rename = "node")]
	pub Node:Node_Metadata,

	/// The HTTP entrypoint name when present.
	#[serde(rename = "httpEntrypoint")]
	pub HTTP_Entrypoint:Option<String>,

	/// Whether the HTTP entrypoint is present.
	#[serde(rename = "httpEntrypointPresent")]
	pub HTTP_Entrypoint_Present:bool,

	/// Test evidence for a test build; null for a product package.
	#[serde(rename = "test")]
	pub Test:Option<Test_Metadata>,

	/// Alias of `test` kept for existing consumers.
	#[serde(rename = "testBuild")]
	pub Test_Build:Option<Test_Metadata>,

	/// Packaging notes.
	#[serde(rename = "notes", default)]
	pub Notes:Vec<String>,
}

/// The wire input the copy driver supplies to `Build::Package::Emit`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Package_Facts {
	/// The build kind (`product` or `test`).
	#[serde(rename = "buildKind")]
	pub Build_Kind:String,

	/// The package source (`Tauri` or `Rest`).
	#[serde(rename = "source")]
	pub Source:String,

	/// The package variant label.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The package flavor label.
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The generated build profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The target label (`debug` or `release`).
	#[serde(rename = "target")]
	pub Target:String,

	/// The source commit.
	#[serde(rename = "commit")]
	pub Commit:String,

	/// The build command line.
	#[serde(rename = "command")]
	pub Command:String,

	/// The host label.
	#[serde(rename = "host")]
	pub Host:String,

	/// The absolute package root.
	#[serde(rename = "packageRoot")]
	pub Package_Root:String,

	/// The absolute `app/` root.
	#[serde(rename = "appRoot")]
	pub App_Root:String,

	/// The absolute build target directory.
	#[serde(rename = "targetDir")]
	pub Target_Dir:String,

	/// The resource map kind.
	#[serde(rename = "mapKind")]
	pub Map_Kind:String,

	/// The resource map object.
	#[serde(rename = "map")]
	pub Map:Value,

	/// The selected destination paths.
	#[serde(rename = "destinations", default)]
	pub Destinations:Vec<String>,

	/// The executable facts for Tauri packages; null for Rest packages.
	#[serde(rename = "exe", default)]
	pub Executable:Option<Executable_Facts>,

	/// The node facts.
	#[serde(rename = "node")]
	pub Node:Node_Facts,

	/// The HTTP entrypoint name when present.
	#[serde(rename = "httpEntrypoint", default)]
	pub HTTP_Entrypoint:Option<String>,

	/// Whether the HTTP entrypoint is present.
	#[serde(rename = "httpEntrypointPresent", default)]
	pub HTTP_Entrypoint_Present:bool,

	/// Test evidence for a test build.
	#[serde(rename = "test", default)]
	pub Test:Option<Test_Metadata>,

	/// Packaging notes.
	#[serde(rename = "notes", default)]
	pub Notes:Vec<String>,
}

/// Byte length and uppercase SHA-256 of one package file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File_Stamp {
	/// The file byte length.
	#[serde(rename = "bytes")]
	pub Bytes:u64,

	/// The uppercase SHA-256 of the file bytes.
	#[serde(rename = "sha256")]
	pub SHA256:String,
}

/// The identity fields a verification report or ledger row exposes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verify_Identity {
	/// The manifest schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The manifest emission timestamp.
	#[serde(rename = "createdAt")]
	pub Created_At:String,

	/// The build kind.
	#[serde(rename = "buildKind")]
	pub Build_Kind:String,

	/// The package source.
	#[serde(rename = "source")]
	pub Source:String,

	/// The package variant label.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The package flavor label.
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The generated build profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The target label.
	#[serde(rename = "target")]
	pub Target:String,

	/// The recorded commit.
	#[serde(rename = "commit")]
	pub Commit:String,

	/// The host label.
	#[serde(rename = "host")]
	pub Host:String,

	/// The canonical Cargo feature list.
	#[serde(rename = "features")]
	pub Features:Vec<String>,

	/// The recorded executable SHA-256.
	#[serde(rename = "exeSha256")]
	pub Executable_SHA256:Option<String>,

	/// The HTTP entrypoint name.
	#[serde(rename = "httpEntrypoint")]
	pub HTTP_Entrypoint:Option<String>,
}

/// Declared versus actual package counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verify_Counts {
	/// Counts declared in `BUILD.json`.
	#[serde(rename = "declared")]
	pub Declared:Counts,

	/// Counts measured on disk.
	#[serde(rename = "actual")]
	pub Actual:Counts,

	/// Whether declared and actual counts agree.
	#[serde(rename = "match")]
	pub Matched:bool,
}

/// Declared versus actual hash of one package executable.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Verify_Hash_Check {
	/// The hash declared by the manifest.
	#[serde(rename = "declared")]
	pub Declared:Option<String>,

	/// The hash measured on disk.
	#[serde(rename = "actual")]
	pub Actual:Option<String>,

	/// Whether the declared and actual hashes agree.
	#[serde(rename = "match")]
	pub Matched:bool,
}

/// Verification statistics for `SHA256SUMS.txt`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Verify_Sums {
	/// Whether `SHA256SUMS.txt` exists.
	#[serde(rename = "exists")]
	pub Exists:bool,

	/// File byte length.
	#[serde(rename = "bytes")]
	pub Bytes:u64,

	/// Uppercase SHA-256 of the checksum file bytes.
	#[serde(rename = "sha256")]
	pub SHA256:Option<String>,

	/// Non-empty checksum lines.
	#[serde(rename = "lines")]
	pub Lines:u64,

	/// Parsed checksum entries.
	#[serde(rename = "entries")]
	pub Entries:u64,

	/// Entries whose file was hashed.
	#[serde(rename = "checked")]
	pub Checked:u64,

	/// Entries whose hash differs.
	#[serde(rename = "bad")]
	pub Bad:u64,

	/// Entries whose file is absent.
	#[serde(rename = "missing")]
	pub Missing:u64,

	/// Entries whose file could not be read.
	#[serde(rename = "unreadable")]
	pub Unreadable:u64,

	/// Malformed lines.
	#[serde(rename = "malformed")]
	pub Malformed:u64,

	/// Duplicate path entries.
	#[serde(rename = "duplicate")]
	pub Duplicate:u64,

	/// Files under `app/` not listed by the checksum file.
	#[serde(rename = "unlisted")]
	pub Unlisted:u64,

	/// Listed paths outside `BUILD.json` and `app/`.
	#[serde(rename = "extra")]
	pub Extra:u64,

	/// Whether entries are in canonical sorted path order.
	#[serde(rename = "sorted")]
	pub Sorted:bool,

	/// Whether the file is UTF-8 without a BOM.
	#[serde(rename = "utf8NoBom")]
	pub UTF_No_BOM:bool,

	/// Total bytes of the files verified.
	#[serde(rename = "bytesVerified")]
	pub Bytes_Verified:u64,

	/// Sample bad hash entries.
	#[serde(rename = "badSamples")]
	pub Bad_Samples:Vec<String>,

	/// Sample missing file entries.
	#[serde(rename = "missingSamples")]
	pub Missing_Samples:Vec<String>,

	/// Sample unlisted files.
	#[serde(rename = "unlistedSamples")]
	pub Unlisted_Samples:Vec<String>,

	/// Sample malformed lines.
	#[serde(rename = "malformedSamples")]
	pub Malformed_Samples:Vec<String>,

	/// Sample duplicate paths.
	#[serde(rename = "duplicateSamples")]
	pub Duplicate_Samples:Vec<String>,
}

/// The `land.package-verify/1` result of verifying one package directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verify_Report {
	/// The verification report schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The verified package root.
	#[serde(rename = "packageRoot")]
	pub Package_Root:String,

	/// Whether every verification check passed.
	#[serde(rename = "verified")]
	pub Verified:bool,

	/// Verification errors.
	#[serde(rename = "errors")]
	pub Errors:Vec<String>,

	/// Verification warnings.
	#[serde(rename = "warnings")]
	pub Warnings:Vec<String>,

	/// Manifest identity when `BUILD.json` parsed.
	#[serde(rename = "identity")]
	pub Identity:Option<Verify_Identity>,

	/// `BUILD.json` stamp when readable.
	#[serde(rename = "buildJson")]
	pub Build_JSON:Option<File_Stamp>,

	/// Declared versus actual counts.
	#[serde(rename = "counts")]
	pub Counts:Option<Verify_Counts>,

	/// Executable hash check.
	#[serde(rename = "exe")]
	pub Executable:Verify_Hash_Check,

	/// Bundled node hash check.
	#[serde(rename = "node")]
	pub Node:Verify_Hash_Check,

	/// Checksum file statistics.
	#[serde(rename = "sums")]
	pub Sums:Verify_Sums,
}

/// One typed export-ledger identity projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger_Identity {
	/// The manifest schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The manifest emission timestamp.
	#[serde(rename = "createdAt")]
	pub Created_At:String,

	/// The build kind.
	#[serde(rename = "buildKind")]
	pub Build_Kind:String,

	/// The package source.
	#[serde(rename = "source")]
	pub Source:String,

	/// The package variant label.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// The package flavor label.
	#[serde(rename = "flavor")]
	pub Flavor:String,

	/// The generated build profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The target label.
	#[serde(rename = "target")]
	pub Target:String,

	/// The recorded commit.
	#[serde(rename = "commit")]
	pub Commit:String,

	/// The host label.
	#[serde(rename = "host")]
	pub Host:String,

	/// The canonical Cargo feature list.
	#[serde(rename = "features")]
	pub Features:Vec<String>,

	/// The recorded executable SHA-256.
	#[serde(rename = "exeSha256")]
	pub Executable_SHA256:Option<String>,

	/// The HTTP entrypoint name.
	#[serde(rename = "httpEntrypoint")]
	pub HTTP_Entrypoint:Option<String>,
}

/// The checksum file stamp in a ledger row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger_Sums {
	/// File byte length.
	#[serde(rename = "bytes")]
	pub Bytes:u64,

	/// Uppercase SHA-256 of the checksum file bytes.
	#[serde(rename = "sha256")]
	pub SHA256:String,

	/// Newline count in the checksum file.
	#[serde(rename = "lines")]
	pub Lines:u64,
}

/// One package row in the typed export-ledger projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger_Row {
	/// Stable id: the package path relative to the ledger root with `/`.
	#[serde(rename = "id")]
	pub ID:String,

	/// The absolute package root.
	#[serde(rename = "packagePath")]
	pub Package_Path:String,

	/// Manifest identity when `BUILD.json` parsed.
	#[serde(rename = "identity")]
	pub Identity:Option<Ledger_Identity>,

	/// Counts declared in the manifest.
	#[serde(rename = "counts")]
	pub Counts:Option<Counts>,

	/// `BUILD.json` stamp when readable.
	#[serde(rename = "buildJson")]
	pub Build_JSON:Option<File_Stamp>,

	/// `SHA256SUMS.txt` stamp when present.
	#[serde(rename = "sha256Sums")]
	pub SHA256_Sums:Option<Ledger_Sums>,

	/// Verification result when the ledger ran verification.
	#[serde(rename = "verified")]
	pub Verified:Option<bool>,

	/// Row errors.
	#[serde(rename = "errors")]
	pub Errors:Vec<String>,

	/// Row warnings.
	#[serde(rename = "warnings")]
	pub Warnings:Vec<String>,
}

/// The `land.package-ledger/1` projection of every package below a root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
	/// The ledger schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The projection timestamp.
	#[serde(rename = "generatedAt")]
	pub Generated_At:String,

	/// The absolute ledger root.
	#[serde(rename = "root")]
	pub Root:String,

	/// Package rows in sorted id order.
	#[serde(rename = "artifacts")]
	pub Artifacts:Vec<Ledger_Row>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
