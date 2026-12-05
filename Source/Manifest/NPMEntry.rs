
//! # Manifest::NPMEntry: one dependency declaration of a `package.json`
//!
//! ## What this is
//!
//! One package declaration: the block it sits in, the package name, and the
//! specifier string the file holds.
//!
//! ## Why it exists
//!
//! A `package.json` names its dependencies in four sibling blocks that mean
//! different things to the installer: a runtime dependency, a development
//! one, an optional one and a peer one. A rewrite has to know which block an
//! entry came from, because moving a package between blocks changes the
//! graph, while changing only the version string does not.
//!
//! ## What it refuses
//!
//! - A flattened name: two blocks may declare the same package, and a map
//!   keyed by name would silently keep one of them.
//! - A range: the value is the string the file holds, so the caller decides
//!   what a specifier means.
//! - A line: JSON is parsed and re-serialised, so there is no line to point
//!   at and none is offered.

/// One dependency declaration of a `package.json`.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The dependency block the entry sits in.
	pub Group:String,

	/// The package name, as the key of the declaration.
	pub Name:String,

	/// The specifier string the declaration names.
	pub Version:String,
}
