//! # CodegenDTO::Generator::DTO::Alias::Node: one node of the Mountain alias module tree
//!
//! ## Contract
//!
//! - `AliasNode`: one node of the Mountain alias module tree: the `(alias name,
//!   Common path)` rows in this module and its child modules by name.

/// One node of the Mountain alias module tree.
#[derive(Default, Clone)]
pub struct AliasNode {
	/// `(alias name, Common path)` rows in this module.
	pub Aliases: BBTreeMap<String, String>,

	/// Child modules by name.
	pub Children: BBTreeMap<String, AliasNode>,
}

// Canonical CodegenDTOAliasNode Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	AliasNodeKind,
	"CodegenDTOAliasNode",
	AliasNode,
	Columns = ["Aliases", "Children"]
);

/// Canonical Container row for one AliasNode.
pub type AliasNodeContainer = Carrier::Row<AliasNodeKind>;

impl AliasNode {
	/// Wraps this AliasNode row as one canonical Container row.
	pub fn As_Container(&self) -> AliasNodeContainer {
		AliasNodeContainer::From_Body(
			String::from("CodegenDTOAliasNode"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
