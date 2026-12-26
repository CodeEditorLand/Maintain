//! # Test::Codegen::DTOParity::Parity::ParityPasses: The DTO parity gate accepts the committed tree.

/// The DTO parity gate accepts the committed tree.
#[test]
fn Fn() {

	Gate::Check::State::DTO_Parity::Fn().expect("DTO parity gate passes");
}

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};
