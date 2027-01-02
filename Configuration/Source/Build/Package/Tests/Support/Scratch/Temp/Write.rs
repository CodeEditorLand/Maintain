//! # Build::Package::Tests::Support::Scratch::Temp::Write: write one fixture file under the scratch directory

impl Struct {
	/// Write one fixture file under the scratch directory.
	pub(crate) fn Write(&self, Relative: &str, Bytes: &[u8]) {
		Write_File(&self.Path, Relative, Bytes);
	}
}

use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use super::Struct;
