//! # ServiceGraph::Constants: default roots and file paths
//!
//! ## Contract
//!
//! - `DefaultFactsDirectory`: generated Rest fact tree relative to the Land
//!   root.
//! - `DefaultEditorSource`: vendored VS Code source root relative to the root.
//! - `DefaultAccessorSource`: Rest payload module that builds
//!   `__CEL_SERVICES__`.
//! - `DefaultAccessorModule`: final on-disk module path the accessor imports
//!   are written against.
//! - `DefaultBagDeclaration`: Sky bridge declaration of `CelServicesProbe`.
//! - `DefaultBagReaderDirectories`: shell sources that read `__CEL_SERVICES__`.
//! - `DefaultMountainSource`: Mountain's authored Rust source root.
//! - `BagReaderExtensions`: parsed reader-source extensions (`.astro` is not
//!   parsed as TS/JS).
//!
//! ## Limits
//!
//! - Constants only; no logic.

/// Generated Rest fact tree relative to the Land root.
pub const DefaultFactsDirectory:&str = "Element/Rest/Generated/Fact";

/// Vendored VS Code source root relative to the Land root.
pub const DefaultEditorSource:&str =
	"Dependency/Microsoft/Dependency/Editor/src";

/// Rest payload module that builds `__CEL_SERVICES__`.
pub const DefaultAccessorSource:&str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts";

/// Final on-disk module path the accessor imports are written against.
pub const DefaultAccessorModule:&str =
	"vs/workbench/browser/CELExposeAccessor.ts";

/// Sky bridge declaration of `CelServicesProbe`.
pub const DefaultBagDeclaration:&str =
	"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts";

/// Shell sources that read `__CEL_SERVICES__`.
pub const DefaultBagReaderDirectories:[&str; 2] =
	["Element/Sky/Source", "Element/Wind/Source"];

/// Mountain's authored Rust source root relative to the Land root.
pub const DefaultMountainSource:&str = "Element/Mountain/Configuration/Source";

/// Extensions of reader sources parsed through the OXC boundary.
pub const BagReaderExtensions:[&str; 4] = [".ts", ".tsx", ".js", ".mjs"];
