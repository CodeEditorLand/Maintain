//! # Runtime::Shell: the POSIX shell and the PATH a child script needs
//!
//! ## Contract
//!
//! - `Resolve::Program::Fn() -> String`: the POSIX shell a `.sh` child runs
//!   under. On Unix it is `sh`; on Windows it is `sh.exe` found on `PATH` or
//!   under the standard Git for Windows locations
//!   (`%ProgramFiles%\Git\usr\bin`, `%ProgramFiles%\Git\bin`, the x86 and
//!   per-user equivalents, and the install root's `usr/bin`/`bin` for any
//!   `git.exe` on `PATH`, including portable Git layouts), falling back to
//!   `sh`.
//! - `Resolve::Directory::Fn() -> Option<PathBuf>`: the directory of an
//!   absolute resolved shell, so a child can find `sh` by name; `None` when the
//!   shell is the bare `sh` name.
//! - `Environment::Path::Fn(Prefixes:&[PathBuf]) -> String`: the `PATH` value
//!   for a child: `Prefixes` first, then the resolved shell's directory when
//!   absent, then the inherited `PATH`, joined with `std::env::join_paths`
//!   (never a literal separator).
//! - `Environment::Path_Value::Fn(Base:&str, Prefixes:&[PathBuf]) -> String`:
//!   the same over an explicit base `PATH` value.
//! - `Resolve::Present::Fn() -> bool`: whether the child needs an explicit
//!   `PATH` (a shell directory was found, or an inherited `PATH` exists on
//!   Windows).
//! - `MUST NOT` use a literal `:` or `;` to join or split `PATH` (mechanism:
//!   `std::env::join_paths` and `std::env::split_paths`).
//!
//! ## Limits
//!
//! - Does not install Git or a shell; it only probes the filesystem.
//! - Does not validate that a found file is executable; `is_file` is the test.
//! - A `PATH` value `join_paths` cannot represent falls back to the base value
//!   unchanged.
//!
//! Schema index: `Shell` declares the shell resolution and `PATH` children.

#[path = "Shell/Environment.rs"]
pub mod Environment;

#[path = "Shell/Resolve.rs"]
pub mod Resolve;
