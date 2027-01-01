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
pub const Const:[(&str, Kind::FormatKindEnum); 27] = [
	("sh", Kind::FormatKindEnum::Shell),

	("bash", Kind::FormatKindEnum::Shell),

	("zsh", Kind::FormatKindEnum::Shell),

	("rs", Kind::FormatKindEnum::Rust),

	("ts", Kind::FormatKindEnum::Prettier),

	("tsx", Kind::FormatKindEnum::Prettier),

	("mts", Kind::FormatKindEnum::Prettier),

	("cts", Kind::FormatKindEnum::Prettier),

	("js", Kind::FormatKindEnum::Prettier),

	("jsx", Kind::FormatKindEnum::Prettier),

	("mjs", Kind::FormatKindEnum::Prettier),

	("cjs", Kind::FormatKindEnum::Prettier),

	("json", Kind::FormatKindEnum::Prettier),

	("jsonc", Kind::FormatKindEnum::Prettier),

	("css", Kind::FormatKindEnum::Prettier),

	("scss", Kind::FormatKindEnum::Prettier),

	("html", Kind::FormatKindEnum::Prettier),

	("astro", Kind::FormatKindEnum::Prettier),

	("vue", Kind::FormatKindEnum::Prettier),

	("svelte", Kind::FormatKindEnum::Prettier),

	("toml", Kind::FormatKindEnum::Prettier),

	("yml", Kind::FormatKindEnum::Prettier),

	("yaml", Kind::FormatKindEnum::Prettier),

	("mdx", Kind::FormatKindEnum::Prettier),

	("py", Kind::FormatKindEnum::Python),

	("md", Kind::FormatKindEnum::Prettier),

	("markdown", Kind::FormatKindEnum::Prettier),
];

use crate::Kind;
