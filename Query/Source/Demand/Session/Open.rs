//! # Query::Demand::Session::Open: open the pinned repository

impl super::DemandSession {
	/// Open the pinned repository. Nothing is read until a demand asks.
	///
	/// # Errors
	///
	/// Returns an error when `Revision` is not a 40-character hex commit ID,
	/// the repository cannot be opened, or the commit is not in the repository.
	pub fn Open(Editor: &Path, Revision: &str) -> Result<Self> {
		match Revision.len() == 40
			&& Revision.bytes().all(|Byte| Byte.is_ascii_hexdigit())
		{
			true => {},

			false => {
				return Err("a full upstream commit ID is required".into());
			},
		}

		let Revision = M!(Take_Ok(Oid::from_str(Revision), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Repository = M!(Take_Ok(Repository::open(Editor), It, Cause, {
			return Err(format!("{}: {}", Editor.display(), Cause));
		}));

		match Repository.find_commit(Revision) {
			Ok(_) => {},

			Err(Cause) => {
				return Err(format!(
					"{}: the pin is not in this repository: {}",
					Revision, Cause
				));
			},
		}

		Ok(Self {
			Inputs: RefCell::new(BBTreeMap::new()),

			Repository,

			Revision,

			Store: Default::default(),
		})
	}
}

use std::{cell::RefCell, path::Path};

use bbtree::unsync::BBTreeMap;
use git2::{Oid, Repository};

use super::super::Contract::Result::ContractResultType as Result;
