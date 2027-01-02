//! # Format::Integrity: parser-based structural integrity detection and the rewrite guard
//!
//! ## Contract
//!
//! - `Check::Rust::Fn` parses Rust through `syn::parse_file`;
//!   `Check::TypeScript::Fn` parses TypeScript/JavaScript through the one
//!   shared OXC boundary `Syntactic::TypeScript::Parse::File::Fn`; both then
//!   apply `Tail::Fn`.
//! - `Tail::Fn` refuses a suspicious appended closing-token tail: two or more
//!   unindented (column zero) trailing closing-delimiter-only lines; indented
//!   closing-only lines at the end of a healthy multi-line literal, array or
//!   table are accepted.
//! - `Guard::Fn` refuses any native rewrite whose after text does not parse,
//!   carries a suspicious tail, or drops more than the bounded `Drop_Budget`
//!   lines; it never appends closing tokens.
//! - `Scan::Files::Fn` checks every first-party Rust/TypeScript/JavaScript file
//!   under the `Source` and `Configuration/Source` roots discovered below
//!   `Element` and `Substrate`; `Scan::Targets::Fn` checks one format target
//!   list before and after passes. Both skip test/fixture paths through the one
//!   canonical `Boundary::Test_Path::Fn` so malformed test fixtures never block
//!   a format run.
//! - Native rules refuse a damaging rewrite before writing through
//!   `Guard::Fn`. External programs (`rustfmt`, `prettier`, shell and Python
//!   formatters) write files themselves; before the external pass
//!   `Backup::Take::Fn` snapshots the parser-scanned non-test targets within
//!   `Backup::Budget::Const` (64 MiB), and when the post-pass
//!   `Scan::Targets::Fn` refuses on structural damage (or the external pass
//!   fails) `Backup::Restore::Fn` writes those snapshots back through the
//!   retry-lock writer. A failed or over-budget snapshot disables rollback for
//!   the whole pass rather than restoring partially.
//! - `MUST` report parser errors (truncated files, unterminated strings,
//!   templates and comments, unexpected EOF) as errors; `MUST NOT` repair a
//!   source.
//!
//! ## Limits
//!
//! - Parser acceptance does not prove completeness: `Tail::Fn` is a bounded
//!   trailing-line heuristic, not an AST completeness proof.
//! - Only Rust and TypeScript/JavaScript are parsed; Shell, Python, Markdown,
//!   JSON, TOML and style files get the guard's line-drop check only.
//! - `Scan::Files` checks the discovered source roots; test trees outside those
//!   roots are covered by `Scan::Targets` on the format walk.
//! - `Backup::Take` snapshots only parser-scanned non-test targets up to
//!   `Backup::Budget::Const`; shell/Python/Markdown targets and over-budget
//!   trees are not restored.
//!
//! Because: a formatter or repair pass must refuse to rewrite a file it cannot
//! parse instead of truncating it and appending closing tokens.

pub mod Backup;

pub mod Check;

pub mod Guard;

pub mod Scan;

pub mod Tail;
