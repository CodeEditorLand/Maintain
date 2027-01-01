//! # Fact: read typed fact tables and name the fact regeneration command
//!
//! ## Contract
//!
//! - `Read::Fn(Store, Name, From_Store)`: reads one typed Rest fact table
//!   through the caller's typed `Store` family reader from `Knowledge.redb`,
//!   naming the table in the refusal message.
//! - `Legacy::Fn() -> bool`: whether the legacy store path is explicitly
//!   enabled (`LAND_STORE_LEGACY=1`).
//! - `Regen_Instruction() -> String`: the exact command to regenerate the
//!   scanned Rest facts with the existing Rest generator.
//! - `Upstream_Root`: the upstream VS Code source root relative to the Land
//!   root that the product proposal merge scans.
//!
//! ## Limits
//!
//! - The store must be populated before the read; `Facts::Prelude` /
//!   `Facts::Ensure::Auto` verify and regenerate it through `Rest Fact`.
//! - No generated JSON table fallback: the scanned Rest facts live only as
//!   typed redb rows written by `Rest Inspect Fact`.

/// Upstream source root relative to the Land root.
pub const Upstream_Root: &str = "Dependency/Microsoft/Dependency/Editor";

pub mod Legacy;

pub mod Read;

/// The exact command to regenerate facts with the existing Rest generator.
pub fn Regen_Instruction() -> String {

	String::from(
		"cargo build -p Rest --bin Rest; then run `Maintain Facts` (or \
		 `Rest.exe Fact` with working directory Element/Rest)",
	)
}
