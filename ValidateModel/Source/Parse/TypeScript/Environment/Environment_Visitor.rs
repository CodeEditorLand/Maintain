//! # ValidateModel::Parse::TypeScript::Environment::Environment_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Bases: Vec<usize>,

	pub(in crate::Parse) Dots: Vec<(usize, String)>,

	pub(in crate::Parse) Brackets: Vec<(usize, Option<String>)>,
}

pub mod ImplVisit;
