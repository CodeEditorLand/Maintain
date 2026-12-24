//! # Test::TypeScriptValidation::Support::Checked: A minimal artifact kind whose Verify state runs the shared tsrs gate.

/// A minimal artifact kind whose Verify state runs the shared tsrs gate.
pub(crate) struct Struct;

#[path = "Checked/ImplKind.rs"]
pub mod ImplKind;
