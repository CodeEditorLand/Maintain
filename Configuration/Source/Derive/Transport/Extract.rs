//! # Derive::Transport::Extract: the transport source tables read as data
//!
//! ## Contract
//!
//! - `Handlers(LandRoot)`: reads `HandlerRegistry.json` into `Handler {
//!   FunctionName, WireName, File, Module }` rows.
//! - `Reverse(LandRoot)`: reads the `ReverseRoutes` array of
//!   `Generated/ReverseRoutes.ts` into `Reverse { Key, Kind, Shape, Proxy,
//!   Family, HandlerId, Source }` rows through the OXC parser, never by text
//!   scanning.
//! - `WaterRpc(LandRoot)`: reads `HANDLERS`, `METHODS`, `DISPATCH` and `GAPS`
//!   from the generated `Water/RPC.rs` through `syn` into `RpcRow` rows.
//! - `WaterRoute(LandRoot)`: reads `ROUTES` from the generated `Water/Route.rs`
//!   through `syn` into `RouteRow { ID, Kind, Transport, Route }` rows.
//! - `VineShapes(LandRoot)`: reads the `HANDLERS` shapes of Vine's generated
//!   `RPC.rs`; `ProtoShapes(LandRoot)`: reads the `rpc <Shape>(` names of
//!   Vine's generated `Water.proto`. Both are parity inputs for the Water RPC
//!   handler table, never a second manifest row source.
//! - `ChannelServer(LandRoot)`: reads the `(vanilla, Mountain prefix)` pairs of
//!   `ChannelServer/Registry.rs` `CHANNELS` through `syn`.
//! - Refuses an unreadable, unparseable or malformed source with
//!   `Enum::Manifest` naming the file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only the named constants and arrays; a differently named table is
//!   refused, never guessed.
//! - `WaterRpc` keeps the string cells only; numeric or computed fields are
//!   ignored.
//! - `ProtoShapes` reads `rpc` declarations line by line; a computed or
//!   multi-line rpc name is not supported (the generated proto never emits
//!   one).

use std::{collections::BTreeMap, path::Path};

use oxc_ast::ast;

use crate::{
	Derive::Editor::Parse,
	Runtime::Error::{Enum, Result::Type},
};

/// The HandlerRegistry table relative to the Land root.
const HandlerRegistryPath:&str =
	"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json";

/// The generated reverse route table relative to the Land root.
const ReversePath:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts";

/// The generated Water RPC table relative to the Land root.
const WaterRpcPath:&str =
	"Element/Mountain/Configuration/Generated/Water/RPC.rs";

/// The generated Water route table relative to the Land root.
const WaterRoutePath:&str =
	"Element/Mountain/Configuration/Generated/Water/Route.rs";

/// The generated Vine RPC table relative to the Land root.
const VineRpcPath:&str = "Element/Vine/Configuration/Generated/RPC.rs";

/// The generated Vine proto relative to the Land root.
const VineProtoPath:&str = "Element/Vine/Configuration/Generated/Water.proto";

/// The Mountain ChannelServer registry relative to the Land root.
const ChannelServerPath:&str =
	"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry.rs";

/// One HandlerRegistry row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Handler {
	/// The handler function name (`Route` or `Fn`).
	pub FunctionName:String,

	/// The wire the handler is registered under.
	pub WireName:String,

	/// The handler source file.
	pub File:String,

	/// The handler module path.
	pub Module:String,
}

/// The HandlerRegistry document.
#[derive(Debug, Clone, serde::Deserialize)]
struct Registry {
	/// The handler rows.
	Handlers:Vec<Handler>,
}

/// One reverse route row.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Reverse {
	/// The reverse route key.
	pub Key:String,

	/// `Notification` or `Request`.
	pub Kind:String,

	/// The ext-host proxy id.
	pub Shape:String,

	/// The ext-host method name.
	pub Proxy:String,

	/// The proxy family.
	pub Family:String,

	/// The handler id (`Reverse.ts#<Key>`).
	pub HandlerId:String,

	/// The sender or policy source.
	pub Source:String,
}

/// One generated RPC handler, method, dispatch or gap row.
#[derive(Debug, Clone, Default)]
pub struct RpcRow {
	/// The exact surface name.
	pub Surface:String,

	/// The shape segment.
	pub Shape:String,

	/// The method name, when the table carries one.
	pub Method:String,

	/// The gap reason, when the table carries one.
	pub Reason:String,
}

/// The generated Water RPC tables.
#[derive(Debug, Clone, Default)]
pub struct WaterRpc {
	/// The `ExtHostRPC/<Shape>` handler rows.
	pub Handlers:Vec<RpcRow>,

	/// The `ExtHostRPC/<Shape>/$<method>` method rows.
	pub Methods:Vec<RpcRow>,

	/// The `MainThread*Shape` dispatch rows.
	pub Dispatch:Vec<RpcRow>,

	/// The `MainThread*Shape` gap rows.
	pub Gaps:Vec<RpcRow>,
}

/// One generated Water route row.
#[derive(Debug, Clone)]
pub struct RouteRow {
	/// The stable row id.
	pub ID:String,

	/// `Route`, `Combination`, `Profile` or `Overlay`.
	pub Kind:String,

	/// The transport dimension value.
	pub Transport:String,

	/// The route/preset name.
	pub Route:String,
}

/// Read one file relative to the Land root.
fn Read(LandRoot:&Path, Relative:&str) -> Type<String> {
	let Path = LandRoot.join(Relative);

	std::fs::read_to_string(&Path).map_err(|Why| {
		Enum::Manifest(format!("transport: cannot read `{Relative}`: {Why}"))
	})
}

/// Read a `const <Name>: &[Struct]` table into named string cells.
fn Table(
	Text:&str,

	Path:&str,

	Name:&str,
) -> Result<Vec<BTreeMap<String, String>>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err(format!("{Path}: `{Name}` is not an array"));
		};

		let mut Out:Vec<BTreeMap<String, String>> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Struct(Struct) = Element else {
				continue;
			};

			let mut Row:BTreeMap<String, String> = BTreeMap::new();

			for Field in &Struct.fields {
				let Key = match &Field.member {
					syn::Member::Named(Ident) => Ident.to_string(),

					syn::Member::Unnamed(Index) => Index.index.to_string(),
				};

				if let syn::Expr::Lit(Literal) = &Field.expr {
					if let syn::Lit::Str(Value) = &Literal.lit {
						Row.insert(Key, Value.value());
					}
				}
			}

			Out.push(Row);
		}

		return Ok(Out);
	}

	Err(format!("{Path}: no `{Name}` const"))
}

/// Read a `const <Name>: &[(&str, &str)]` table into string pairs.
fn Pairs(
	Text:&str,

	Path:&str,

	Name:&str,
) -> Result<Vec<(String, String)>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err(format!("{Path}: `{Name}` is not an array"));
		};

		let mut Out:Vec<(String, String)> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Element else {
				continue;
			};

			let mut Parts:Vec<String> = Vec::new();

			for Part in &Tuple.elems {
				let syn::Expr::Lit(Literal) = Part else {
					continue;
				};

				let syn::Lit::Str(Value) = &Literal.lit else {
					continue;
				};

				Parts.push(Value.value());
			}

			if Parts.len() == 2 {
				Out.push((Parts[0].clone(), Parts[1].clone()));
			}
		}

		return Ok(Out);
	}

	Err(format!("{Path}: no `{Name}` const"))
}

/// The value of one named string cell, or an empty string.
fn Cell(Row:&BTreeMap<String, String>, Name:&str) -> String {
	Row.get(Name).cloned().unwrap_or_default()
}

/// Read the HandlerRegistry rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the registry is unreadable or malformed.
pub fn Handlers(LandRoot:&Path) -> Type<Vec<Handler>> {
	let Text = Read(LandRoot, HandlerRegistryPath)?;

	let Document:Registry = serde_json::from_str(&Text).map_err(|Why| {
		Enum::Manifest(format!("transport: {HandlerRegistryPath}: {Why}"))
	})?;

	Ok(Document.Handlers)
}

/// Read the generated reverse route rows through OXC.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the table is unreadable, does not parse or
/// misses a row field.
pub fn Reverse(LandRoot:&Path) -> Type<Vec<Reverse>> {
	let Text = Read(LandRoot, ReversePath)?;

	Parse::Fn(&Text, ReversePath, ReverseExtractor).map_err(|Errors| {
		Enum::Manifest(format!("transport: {}", Errors.join("; ")))
	})
}

/// The reverse route selection pass.
struct ReverseExtractor;

impl Parse::Visit<Vec<Reverse>> for ReverseExtractor {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Vec<Reverse>, Vec<String>> {
		for Statement in &Program.body {
			let Declaration = match Statement {
				ast::Statement::VariableDeclaration(Value) => Some(Value),

				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::VariableDeclaration(Value) => {
							Some(Value)
						},

						_ => None,
					}
				},

				_ => None,
			};

			let Some(Declaration) = Declaration else {
				continue;
			};

			for Declarator in &Declaration.declarations {
				let Name = match &Declarator.id {
					ast::BindingPattern::BindingIdentifier(Identifier) => {
						Identifier.name.as_str()
					},

					_ => continue,
				};

				if Name != "ReverseRoutes" {
					continue;
				}

				let Some(Init) = &Declarator.init else {
					continue;
				};

				let ast::Expression::ArrayExpression(Array) = Init else {
					continue;
				};

				let mut Rows:Vec<Reverse> = Vec::new();

				for Element in &Array.elements {
					let ast::ArrayExpressionElement::ObjectExpression(Object) =
						Element
					else {
						continue;
					};

					let mut Values:BTreeMap<String, String> = BTreeMap::new();

					for Property in &Object.properties {
						let ast::ObjectPropertyKind::ObjectProperty(Property) =
							Property
						else {
							continue;
						};

						let Key = match &Property.key {
							ast::PropertyKey::StaticIdentifier(Identifier) => {
								Identifier.name.as_str()
							},

							ast::PropertyKey::StringLiteral(Text) => {
								Text.value.as_str().unwrap_or("")
							},

							_ => continue,
						};

						if let ast::Expression::StringLiteral(Text) =
							&Property.value
						{
							if let Some(Value) = Text.value.as_str() {
								Values
									.insert(Key.to_string(), Value.to_string());
							}
						}
					}

					let Get = |Name:&str| -> Result<String, Vec<String>> {
						Values.get(Name).cloned().ok_or_else(|| {
							vec![format!(
								"{ReversePath}: a `ReverseRoutes` row has no \
								 string `{Name}`"
							)]
						})
					};

					Rows.push(Reverse {
						Key:Get("Key")?,

						Kind:Get("Kind")?,

						Shape:Get("Shape")?,

						Proxy:Get("Proxy")?,

						Family:Get("Family")?,

						HandlerId:Get("HandlerId")?,

						Source:Get("Source")?,
					});
				}

				return Ok(Rows);
			}
		}

		Err(vec![format!("{ReversePath}: no `ReverseRoutes` array")])
	}
}

/// Read the generated Water RPC tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or a
/// table is missing.
pub fn WaterRpc(LandRoot:&Path) -> Type<WaterRpc> {
	let Text = Read(LandRoot, WaterRpcPath)?;

	let Read_Rows = |Name:&str| -> Type<Vec<RpcRow>> {
		let Rows = Table(&Text, WaterRpcPath, Name).map_err(Enum::Manifest)?;

		Ok(Rows
			.iter()
			.map(|Row| {
				RpcRow {
					Surface:Cell(Row, "Surface"),

					Shape:Cell(Row, "Shape"),

					Method:Cell(Row, "Method"),

					Reason:Cell(Row, "Reason"),
				}
			})
			.collect())
	};

	Ok(WaterRpc {
		Handlers:Read_Rows("HANDLERS")?,

		Methods:Read_Rows("METHODS")?,

		Dispatch:Read_Rows("DISPATCH")?,

		Gaps:Read_Rows("GAPS")?,
	})
}

/// Read the generated Water route rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or the
/// `ROUTES` table is missing.
pub fn WaterRoute(LandRoot:&Path) -> Type<Vec<RouteRow>> {
	let Text = Read(LandRoot, WaterRoutePath)?;

	let Rows =
		Table(&Text, WaterRoutePath, "ROUTES").map_err(Enum::Manifest)?;

	Ok(Rows
		.iter()
		.map(|Row| {
			RouteRow {
				ID:Cell(Row, "ID"),

				Kind:Cell(Row, "Kind"),

				Transport:Cell(Row, "Transport"),

				Route:Cell(Row, "Route"),
			}
		})
		.collect())
}

/// Read the Vine RPC handler shapes.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or
/// the `HANDLERS` table is missing.
pub fn VineShapes(LandRoot:&Path) -> Type<Vec<String>> {
	let Text = Read(LandRoot, VineRpcPath)?;

	let Rows = Table(&Text, VineRpcPath, "HANDLERS").map_err(Enum::Manifest)?;

	Ok(Rows.iter().map(|Row| Cell(Row, "Shape")).collect())
}

/// Read the `rpc <Shape>(` names of the generated proto.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the proto is unreadable.
pub fn ProtoShapes(LandRoot:&Path) -> Type<Vec<String>> {
	let Text = Read(LandRoot, VineProtoPath)?;

	let mut Out:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("rpc ") else {
			continue;
		};

		let Some(Name) = Rest.split('(').next() else {
			continue;
		};

		let Name = Name.trim();

		if !Name.is_empty() {
			Out.push(Name.to_string());
		}
	}

	Ok(Out)
}

/// Read the Mountain ChannelServer `CHANNELS` pairs.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or the
/// `CHANNELS` table is missing.
pub fn ChannelServer(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	let Text = Read(LandRoot, ChannelServerPath)?;

	Pairs(&Text, ChannelServerPath, "CHANNELS").map_err(Enum::Manifest)
}
