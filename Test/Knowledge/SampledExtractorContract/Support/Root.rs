//! # Test::Knowledge::SampledExtractorContract::Support::Root: The crate root (`Element/Maintain`).

/// The crate root (`Element/Maintain`).
pub(crate) fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

use std::path::PathBuf;
use Derive::Command::Extract as CommandExtract;
use Derive::Registration::Extract as RegistrationExtract;
