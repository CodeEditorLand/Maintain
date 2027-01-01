//! # Verify::Replay: two trees, byte for byte
//!
//! ## Contract
//!
//! - `Fn::Fn(A:&Path, B:&Path) -> Result<Report::ReplayReportRow,
//!   Fault::VerifyFaultEnum>`: walks both roots, matches files by relative path
//!   and compares their bytes.
//! - `Collect::Fn(Root:&Path) -> Result<BBTreeMap<String, PathBuf>,
//!   Fault::VerifyFaultEnum>`: every file under `Root`, keyed by its
//!   `/`-normalised relative path.
//! - `Cap::Const`: the maximum number of divergences recorded before the report
//!   stops collecting.
//! - `MUST` include `Truncated` in the result when more divergences exist than
//!   were recorded (mechanism: `Truncated = true` before `break`).
//! - `MUST` normalise paths to `/` so a Windows-built tree and a POSIX-built
//!   tree compare by the same names (mechanism: `Hosted::Path::Relative_Or`).
//! - Refuses a missing root as `Fault::VerifyFaultEnum::Missing` and a read
//!   failure as `Fault::VerifyFaultEnum::Read` (mechanism: `Guard` and
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not report divergences beyond `Cap::Const`; it only marks
//!   `Truncated`.
//! - Does not compare anything except relative paths and file bytes.
//!
//! Because: a replay that only counts files or compares sizes passes for the
//! wrong reasons; direct comparison cannot.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Cap;

pub mod Collect;

pub mod Divergence;

pub mod Fn;

pub mod Report;

pub mod Show;

pub mod Walk;
