//! # Test::Codegen::DTOParity::Parity::ParityPasses: The DTO parity gate accepts the committed tree.

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};

/// The DTO parity gate accepts the committed tree.
#[test]
	fn Fn() { Gate::Check::State::DTO_Parity::Fn().expect("DTO parity gate passes"); }
