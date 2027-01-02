//! # StateAuthority::Constant::Inputs: repository-relative inputs the matrix reads, fingerprints and hashes

/// Repository-relative inputs the matrix reads, fingerprints and hashes into
/// `SourceDigests`; file inputs hash file text and directory inputs hash their
/// full tree (the Services manifest row-leaf tree).
pub const Const: &[&str] = &[
	ServicesPath,
	ServicesTreePath,
	SkyEventPath,
	SkyBridgePolicyPath,
	"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallDiagnostics.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallTasksAndDecorations.ts",
	ProgressTerminalWorkSpacePath,
	LanguageFeaturesPath,
	"Element/Sky/Source/Function/Sky/Bridge/InstallInlineCompletions.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts",
];

use crate::Constant::Source::LanguageFeaturesPath::Const as LanguageFeaturesPath;
use crate::Constant::Source::ProgressTerminalWorkSpacePath::Const as ProgressTerminalWorkSpacePath;
use crate::Constant::Source::ServicesPath::Const as ServicesPath;
use crate::Constant::Source::ServicesPath::Tree as ServicesTreePath;
use crate::Constant::Source::SkyBridgePolicyPath::Const as SkyBridgePolicyPath;
use crate::Constant::Source::SkyEventPath::Const as SkyEventPath;
