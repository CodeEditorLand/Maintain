//! # ValidateModel::Parse::Rust::Runtime::Is_Parser_Crate_Name: leaf

pub(in crate::Parse) fn Fn(Name: &str) -> bool {
	Name == "Syntactic"
		|| Name == "Style"
		|| Name == "Eliminate"
		|| Name == "Typecheck"
		|| Name.starts_with("oxc_")
		|| Name.starts_with("tsrs_")
}
