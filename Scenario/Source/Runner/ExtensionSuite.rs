//! # Scenario::Runner::ExtensionSuite: the extension-suite launch contract
//!
//! ## Contract
//!
//! - `Target_Root::Fn(Manifest:&Path) -> PathBuf`: the staging root of a Rest
//!   test manifest (`<Target>/out/vs/land-test/manifest.json`).
//! - `Rows::Fn(Manifest:&Value, Selected:&[String]) -> Result<Vec<Value>,
//!   String>`: the manifest `extensions.suites` launch rows, filtered by the
//!   requested suite ids (all rows when `Selected` is empty); a manifest
//!   without rows or a missing suite is refused.
//! - `Arguments::Fn(Row, Target_Root, Workspace, User_Data_Dir) ->
//!   Result<Vec<String>, String>`: resolves one suite row's `launch` contract
//!   into the packaged app argv: relative path flag values resolve against the
//!   staging root, a `temporary` workspace appends the fresh `--Folder`, and
//!   the run-scoped `--user-data-dir` isolates the profile.
//!
//! ## Limits
//!
//! - Pure manifest and argv resolution; the launch runs through
//!   `Runner::Execute::Process::ExtensionSuite::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Arguments;

pub mod Rows;

pub mod Target_Root;
