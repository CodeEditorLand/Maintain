//=============================================================================//
// File Path: Element/Maintain/Source/Variable/Default.rs
//=============================================================================//
// Module: Default
//
// Brief Description: The values Land assumes when the policy file is silent.
//
// WHY THIS EXISTS:
// ================
//
// `Policy.json` is allowed to be partial. Every key it omits must still
// resolve to a value, and that value must be the one Land has always
// behaved with, so a short file and a long file produce the same pass. The
// constants here are that baseline: the loader merges the file over them
// and nothing else supplies a fallback.
//
// WHAT IT REFUSES:
// ================
//
// - A second default site: a verb that writes `12` or `"latest"` itself
//   has moved a default out of this file.
// - A value the policy file decides: an empty list at the merge site means
//   "the file names the entries", not "the entries are empty by policy".
// - A dependency version: nothing here names a crate or package version,
//   because a version is a decision and never a default.
//
// Implementation detail: the policy loader reads every constant below and
// no other module may.
//=============================================================================//

use crate::Interface::Policy::Mode::Mode;
use crate::Interface::Policy::Mode::Mode::Defined;

/// The policy format version this build understands.
pub const Version:u32 = 1;

/// The pass that runs when the file names no mode.
pub const Mode:Mode = Defined;

/// The directories a walk starts from.
pub const Roots:[&str; 2] = [".", "Element"];

/// The directory names a walk never enters.
pub const Exclude:[&str; 15] = [
	"Dependency",
	"Documentation",
	"node_modules",
	"Target",
	"target",
	"dist",
	"build",
	"Archive",
	"Generated",
	".turbo",
	".astro",
	".next",
	".swc",
	".parcel-cache",
	".git",
];

/// Whether a pass may move across an incompatible version bound.
pub const Incompatible:bool = true;

/// Whether a pass may move past the manifest's `rust-version`.
pub const IgnoreRustVersion:bool = true;

/// Whether a requirement is widened before it is rewritten.
pub const ExpandVersions:bool = true;

/// The requirement spelling a Cargo write uses.
pub const PinStyle:&str = "exact";

/// The dependency blocks of a `package.json` a pass visits.
pub const DepGroups:[&str; 5] =
	["prod", "dev", "optional", "peer", "bundle"];

/// How many registry lookups may run at the same time.
pub const Concurrency:u32 = 12;

/// What an npm lookup asks for.
pub const Target:&str = "latest";

/// The manager that owns Python requirements.
pub const Manager:&str = "none";

/// The command a writing verb runs to prove the graph still solves.
pub const VerifyCommand:&str = "pnpm install --lockfile-only";

/// How many seconds that command may run.
pub const VerifyTimeout:u64 = 900;

/// The workspace package that names the protocol Land targets.
pub const ProtoOrdinate:&str = "@codeeditorland/land";

/// The organisations that own the forks in the chain.
pub const Providers:[&str; 2] = ["CodeEditorLand", "tauri-apps"];

/// The lookup used for everything outside the chain.
pub const Fallback:&str = "ncu";
