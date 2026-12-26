//! # Format::Context::Dispatch::Owned: Every extension a formatter owns, and the pass that owns it.
//!
//! ## Contract
//!
//! - `Const`: Every extension a formatter owns, and the pass that owns it.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Dispatch`; the parent module owns the shared
//!   contract.

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML, YAML and the two Markdown extensions. A Markdown file also
/// receives the native table pass, which `Tree` adds beside this one so the
/// tables are normalised before Prettier reads the prose.
pub const Const:[(&str, Kind::Enum); 27] = [
	("sh", Kind::Enum::Shell),

	("bash", Kind::Enum::Shell),

	("zsh", Kind::Enum::Shell),

	("rs", Kind::Enum::Rust),

	("ts", Kind::Enum::Prettier),

	("tsx", Kind::Enum::Prettier),

	("mts", Kind::Enum::Prettier),

	("cts", Kind::Enum::Prettier),

	("js", Kind::Enum::Prettier),

	("jsx", Kind::Enum::Prettier),

	("mjs", Kind::Enum::Prettier),

	("cjs", Kind::Enum::Prettier),

	("json", Kind::Enum::Prettier),

	("jsonc", Kind::Enum::Prettier),

	("css", Kind::Enum::Prettier),

	("scss", Kind::Enum::Prettier),

	("html", Kind::Enum::Prettier),

	("astro", Kind::Enum::Prettier),

	("vue", Kind::Enum::Prettier),

	("svelte", Kind::Enum::Prettier),

	("toml", Kind::Enum::Prettier),

	("yml", Kind::Enum::Prettier),

	("yaml", Kind::Enum::Prettier),

	("mdx", Kind::Enum::Prettier),

	("py", Kind::Enum::Python),

	("md", Kind::Enum::Prettier),

	("markdown", Kind::Enum::Prettier),
];

use crate::Format::Kind;
