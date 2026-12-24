//! # Runtime::Shell::Resolve: find the POSIX shell a child script runs under
//!
//! ## Contract
//!
//! - `Program::Fn() -> String`: the POSIX shell a `.sh` child runs under.
//! - `Directory::Fn() -> Option<PathBuf>`: the directory of an absolute
//!   resolved shell, or `None` for the bare `sh` name.
//! - `Present::Fn() -> bool`: whether the child needs an explicit `PATH`.
//! - `Found::Fn()` and `Git_Locations::Fn()` are the private probes.
//!
//! ## Limits
//!
//! - Does not install Git or a shell; it only probes the filesystem.
//! - Does not validate that a found file is executable; `is_file` is the test.
//!
//! Schema index: `Resolve` declares its five leaves.

pub mod Directory;

pub mod Found;

pub mod Git_Locations;

pub mod Present;

pub mod Program;
