//! # Manifest::NPM::Entry::Groups: The dependency blocks a `package.json` may declare.
//!
//! ## Contract
//!
//! - `Const`: The dependency blocks a `package.json` may declare.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::NPM::Entry`; the parent module owns the shared
//!   contract.

/// The dependency blocks a `package.json` may declare.
pub const Const:[&str; 4] = [
	"dependencies",

	"devDependencies",

	"optionalDependencies",

	"peerDependencies",
];
