//! # Derivation::ReactorDescriptors::Inputs: one authored Reactor descriptor constant
//!
//! ## Contract
//!
//! - `Const`: the former `ReactorDescriptors::Inputs` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Canonical repository-relative inputs, in fingerprint order.
pub const Const: &[&str] = &[
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
	"Substrate/Store/Source/Foundation/Vocabulary",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Canonical.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Projection.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeDts.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeAPI.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/EffectClaim.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Reverse.rs",
];


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
