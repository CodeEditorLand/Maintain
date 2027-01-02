//! # Test::Validate::Extractor::Runtime::extract_process_environment_finds_process_environment_reads: Extract process environment finds process environment reads.

/// Extract process environment finds process environment reads.
#[test]
fn extract_process_environment_finds_process_environment_reads() {
	assert_eq!(
		Parse::TypeScript::Environment::Extract_Process_Environment::Fn(
			"process.env.A; notprocess.env; process.env;",
			"Sample.ts",
		)
		.expect("OXC parses")
		.len(),
		2
	);
}

use ::ValidateModel::Parse;
