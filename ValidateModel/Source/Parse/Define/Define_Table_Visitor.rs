//! # ValidateModel::Parse::Define::Define_Table_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Rows: Vec<Define_Row>,

	pub(in crate::Parse) Found: bool,
}

pub mod ImplVisit;

use crate::Parse::Define::Define_Row::Struct as Define_Row;
