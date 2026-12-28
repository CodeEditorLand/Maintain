//! # Repository::Read::State::Report: everything one repository reports about itself
//!
//! ## Contract
//!
//! - `Struct`: one repository, its differing paths, and its declared
//!   submodules.
//! - `MUST NOT` own a repository handle; every field is a value (mechanism:
//!   field types).
//!
//! ## Limits
//!
//! - Does not compute totals or span more than one repository; counting is the
//!   caller's job.
//! - Does not sort or validate `Changes`; ordering is the producer's.

/// Everything one repository reports about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The repository this report describes.
	pub Repository:crate::Repository::Struct,

	/// Every path that differs; `Status` produces this sorted by path.
	pub Changes:Vec<crate::Repository::Read::State::Change::Struct>,

	/// Every submodule the repository declares.
	pub Submodules:Vec<crate::Repository::Gitlink::Declare::Submodule::Struct>,
}
