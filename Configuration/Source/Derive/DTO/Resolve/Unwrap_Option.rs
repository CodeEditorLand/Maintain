//! # Derive::DTO::Resolve::Unwrap_Option: Unwrap `Option<T>` and report its optional/nullable treatment.
//!
//! ## Contract
//!
//! - `Fn`: Unwrap `Option<T>` and report its optional/nullable treatment.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Resolve`; the parent module owns the shared
//!   contract.

/// Unwrap `Option<T>` and report its optional/nullable treatment.
pub(crate) fn Fn(Raw:Raw_Type, Skip_If:Option<&str>) -> (Raw_Type, bool, bool) {

	if let Raw_Type::Path(Segments, Args) = &Raw {
		if Segments.len() == 1 && Segments[0] == "Option" && Args.len() == 1 {
			let Optional = matches!(Skip_If, Some("Option::is_none"));

			return (Args[0].clone(), Optional, !Optional);
		}
	}

	(Raw, false, false)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;
