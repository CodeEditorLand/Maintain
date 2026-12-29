//! # Runtime::Command::Resolve: the executable a bare program name names
//!
//! ## Contract
//!
//! - `Path::Fn(Program:&str) -> Option<PathBuf>`: delegates to the one shared
//!   `Hosted::Environment::Toolchain::Search::Path` over the live `PATH` and
//!   the host's executable suffixes (`PATHEXT` on Windows, defaulting to
//!   `.COM;.EXE;.BAT;.CMD`; the literal name elsewhere); the first file found
//!   wins.
//! - `Fn::Fn(Program:&str) -> String`: the path `Path::Fn` found, else
//!   `Program` unchanged, so a caller can hand the answer straight to
//!   `std::process::Command::new`.
//! - `MUST` leave a name carrying a path separator (relative or absolute path)
//!   unchanged (mechanism: `Path::Fn` returns `None` for such a name).
//! - `MUST` check the live `PATH` on every call, not a cached list (mechanism:
//!   `Hosted::Environment::Read::OS` is read per call).
//!
//! ## Limits
//!
//! - Does not execute the program or check the executable bit on Unix.
//! - Does not consult the current directory unless it is on `PATH`.
//! - Does not expand environment variables in `Program`.
//!
//! Because: Windows `CreateProcess` appends only `.exe`, so a bare `pnpm` or
//! `sh` resolves to nothing when the tool is installed as `pnpm.cmd` or
//! `sh.exe`; one resolver makes the process seam find the same executable a
//! user's shell would.
//!
//! Schema index: `Resolve` declares its two leaves.

#[path = "Resolve/Fn.rs"]
pub mod Fn;

#[path = "Resolve/Path.rs"]
pub mod Path;
