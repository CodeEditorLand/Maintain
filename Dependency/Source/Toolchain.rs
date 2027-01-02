//! # Dependency::Toolchain: required toolchain versions for the shared resolver
//!
//! ## Contract
//!
//! - `Required(Tool)`: the pinned requirement for one tool, read from
//!   `Dependency::Manifest::Static()`: the Rust channel for cargo, rustc and
//!   rustdoc; the exact Node, pnpm and Tauri CLI versions; `Any` for unpinned
//!   linker, protoc, MSVC and LLVM.
//! - `Rows()`: every tool's requirement as a serializable Build Plan row
//!   (`tool`, `required`, `override`).
//! - `Node_Runtime_Minimum()`: the runtime Node warning floor
//!   (`Requirement::Minimum("20")`) owned by
//!   `Hosted::Environment::Toolchain::Requirement::Node_Minimum`; it is a
//!   warning floor only and stays distinct from the exact build pin
//!   `Required(Tool::Node)`.
//! - `Resolve(Tool)`: one typed `Hosted::Environment::Toolchain::Resolve::Fn`
//!   call with the pinned requirement.
//! - `Diagnostics()`: every tool's resolution diagnostics.
//! - `MUST NOT` repeat version literals; `Manifest::Static()` owns the pins.
//!
//! ## Limits
//!
//! - `Rows()` is a pure projection; it never probes a tool or writes a file.

/// The pinned requirement for one tool.
pub fn Required(Tool: Tool) -> Requirement {
	let Manifest = crate::Manifest::Static();

	match Tool {
		Tool::Cargo | Tool::Rustc | Tool::Rustdoc => {
			Requirement::Channel(Manifest.Upstream.RustToolchain)
		},

		Tool::Node => Requirement::Exact(Manifest.Upstream.NodeVersion),

		Tool::Pnpm => Requirement::Exact(Manifest.Package_Manager.PnpmVersion),

		Tool::TauriCLI => Requirement::Exact(Manifest.Package_Manager.TauriCLI),

		_ => Requirement::Any,
	}
}

/// The runtime Node minimum the bundled extension host warns below.
pub fn Node_Runtime_Minimum() -> Requirement {
	Hosted::Environment::Toolchain::Requirement::Node_Minimum
}

/// Resolve one tool with its pinned requirement.
pub fn Resolve(Tool: Tool) -> Resolution {
	Hosted::Environment::Toolchain::Resolve::Fn(Tool, Required(Tool))
}

/// Every diagnostic from resolving every registered tool.
pub fn Diagnostics() -> Vec<Diagnostic> {
	Tool::ALL.iter().flat_map(|Each| Resolve(*Each).Diagnostics).collect()
}

/// One Build Plan toolchain requirement row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
	/// Stable lowercase tool word.
	#[serde(rename = "tool")]
	pub Tool: &'static str,

	/// Stable requirement text.
	#[serde(rename = "required")]
	pub Required: &'static str,

	/// First executable override variable, empty when none is registered.
	#[serde(rename = "override")]
	pub Override: &'static str,
}

/// Every tool's requirement row in authored tool order.
pub fn Rows() -> Vec<Row> {
	Tool::ALL
		.iter()
		.map(|Each| {
			let Override = Table::Find(*Each)
				.and_then(|Descriptor| Descriptor.Overrides.first().copied())
				.unwrap_or("");

			Row {
				Tool: Each.As_Str(),

				Required: Required(*Each).Text(),

				Override,
			}
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use Hosted::Environment::Toolchain::{
		Requirement::Requirement,
		Tool::Tool,
	};

	use super::{Node_Runtime_Minimum, Required, Rows};

	#[test]
	fn Requirements_Come_From_The_Pinned_Manifest() {
		let Manifest = crate::Manifest::Static();

		assert_eq!(
			Required(Tool::Node),
			Requirement::Exact(Manifest.Upstream.NodeVersion)
		);

		assert_eq!(
			Required(Tool::Pnpm),
			Requirement::Exact(Manifest.Package_Manager.PnpmVersion)
		);

		assert_eq!(
			Required(Tool::TauriCLI),
			Requirement::Exact(Manifest.Package_Manager.TauriCLI)
		);

		assert_eq!(
			Required(Tool::Rustc),
			Requirement::Channel(Manifest.Upstream.RustToolchain)
		);

		assert_eq!(Required(Tool::Protoc), Requirement::Any);
	}

	#[test]
	fn Node_Runtime_Minimum_Stays_A_Warning_Floor() {
		let Minimum = Node_Runtime_Minimum();

		assert_eq!(Minimum, Requirement::Minimum("20"));

		assert!(Minimum.Satisfies("20.0.0"));

		assert!(!Minimum.Satisfies("19.9.9"));

		assert_eq!(
			Required(Tool::Node),
			Requirement::Exact(crate::Manifest::Static().Upstream.NodeVersion)
		);
	}

	#[test]
	fn Rows_Cover_Every_Tool_In_Order() {
		let Rows = Rows();

		assert_eq!(Rows.len(), Tool::ALL.len());

		for (Row, Tool) in Rows.iter().zip(Tool::ALL.iter()) {
			assert_eq!(Row.Tool, Tool.As_Str());

			assert!(!Row.Required.is_empty());
		}
	}

	#[test]
	fn Rows_Use_The_Same_Requirement_As_Required() {
		for Row in Rows() {
			let Tool = Tool::From_Str(Row.Tool).expect(Row.Tool);

			assert_eq!(Row.Required, Required(Tool).Text());
		}
	}
}

/// Validates one Row row: Tool is required.
pub fn Validate_Row(Body: &Row) -> Result<(), String> {
	if Body.Tool.trim().is_empty() {
		return Err(String::from("DependencyRow: Tool is required"));
	}

	Ok(())
}

// Canonical DependencyRow Container kind (`Body = Row`).
Carrier::Define_Container_Kind!(
	RowKind,
	"DependencyRow",
	Row,
	Columns = ["Tool", "Required", "Override"],
	Validate = Validate_Row
);
/// Canonical Container row for one Row.
pub type RowContainer = Carrier::Row<RowKind>;

impl Row {
	/// Wraps this Row row as one canonical Container row.
	pub fn As_Container(&self) -> RowContainer {
		RowContainer::From_Body(
			format!("DependencyRow:{}", self.Tool),
			self.clone(),
		)
	}
}

use Hosted::Environment::Toolchain::{
	Diagnostic::Diagnostic,
	Requirement::Requirement,
	Resolution::Resolution,
	Table,
	Tool::Tool,
};
use serde::Serialize;
