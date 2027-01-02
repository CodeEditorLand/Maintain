//! # StateAuthority::Support::Fact::Mirror: build one mirror verdict row

pub(crate) fn Fn(Path: &str, Symbol: &str, Status: &str) -> Mirror {
	Mirror {
		Path: Path.to_string(),

		Symbol: Symbol.to_string(),

		Status: Status.to_string(),
	}
}

use crate::Model::Entry::Mirror::Struct::Struct as Mirror;
