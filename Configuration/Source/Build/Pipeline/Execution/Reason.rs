//! # Build::Pipeline::Execution::Reason: map a checkpoint rebuild reason to its
//! stable report spelling

pub(crate) fn Fn(Why: Generator::Runtime::Error::RuntimeErrorEnum) -> String {
	match Why {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Text) => Text,

		Other => Other.to_string(),
	}
}
