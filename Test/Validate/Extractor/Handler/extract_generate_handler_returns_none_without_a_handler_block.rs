//! # Test::Validate::Extractor::Handler::extract_generate_handler_returns_none_without_a_handler_block: Extract generate handler returns none without a handler block.

/// Extract generate handler returns none without a handler block.
#[test]
fn extract_generate_handler_returns_none_without_a_handler_block() {

	assert!(
		Parse::Extract_Generate_Handler("fn Main() {}")
			.expect("syn parses")
			.is_none()
	);
}

use ::ValidateModel::Parse;
