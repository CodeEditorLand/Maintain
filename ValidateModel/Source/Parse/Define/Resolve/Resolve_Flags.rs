//! # ValidateModel::Parse::Define::Resolve::Resolve_Flags: leaf

/// Flags read from `ResolveDefines` in `Defines.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// `Env["__LAND_DEFINES__"]` appears.
	pub Environment_Land_Defines: bool,

	/// `DecodeBoundaryJSON(Raw)` appears.
	pub Decode_Boundary_Raw: bool,

	/// `for (const Row of DefineTable)` appears.
	pub Iterates_Table: bool,

	/// `Out[Row.Define] = String(Dev)` appears.
	pub Dev_Bare: bool,

	/// `Out[Row.Define] = JSON.stringify(Increment)` appears.
	pub Increment_JSON: bool,

	/// `Out[Row.Define] = JSON.stringify(Env[Row.Env] ?? Row.Default)`
	/// appears.
	pub Environment_JSON: bool,
}
