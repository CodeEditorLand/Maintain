//! # ValidateModel::Parse::JSON::Is_Number_Literal: leaf

pub(in crate::Parse) fn Fn(Value: &str) -> bool {
	let Bytes = Value.as_bytes();

	let mut Index = 0usize;

	if Index < Bytes.len() && Bytes[Index] == b'-' {
		Index += 1;
	}

	let Start_Digits = Index;

	while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
		Index += 1;
	}

	if Index == Start_Digits {
		return false;
	}

	if Index < Bytes.len() && Bytes[Index] == b'.' {
		Index += 1;

		let Fraction_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Fraction_Start {
			return false;
		}
	}

	Index == Bytes.len()
}
