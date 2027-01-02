//! # Test::Validate::Extractor::Handler::property_random_blank_lines_and_comments_do_not_change_the_handler_list: Property random blank lines and comments do not change the handler list.

/// Property random blank lines and comments do not change the handler list.
#[test]
fn property_random_blank_lines_and_comments_do_not_change_the_handler_list() {

	let mut Random = Mulberry32(0x4A11D);

	for _ in 0..100 {
		let Count = RandomInt(&mut Random, 1, 6);

		let Names:Vec<String> =
			(0..Count).map(|Index| format!("Command{Index}")).collect();

		let mut Lines:Vec<String> = vec![
			String::from("fn Build() {"),

			String::from("tauri::generate_handler!["),
		];

		for (Index, Name) in Names.iter().enumerate() {
			if Index % 2 == 1 {
				Lines.push(String::from("#[cfg(feature = \"SomeFeature\")]"));
			}

			if Random() > 0.5 {
				Lines.push(String::new());
			}

			if Random() > 0.7 {
				Lines.push(format!(
					"// {}",

					RandomWord(&mut Random, 6, "abcdefghijklmnopqrstuvwxyz")
				));
			}

			Lines.push(format!("crate::Some::Path::{Name},"));
		}

		Lines.push(String::from("];"));

		Lines.push(String::from("}"));

		let Handler = Parse::Extract_Generate_Handler(&Lines.join("\n"))
			.expect("syn parses")
			.expect("handler present");

		let Observed:Vec<String> =
			Handler.Entries.iter().map(|Each| Each.Name.clone()).collect();

		assert_eq!(Observed, Names);
	}
}

use ::ValidateModel::Parse;

use crate::Support::Generator::Mulberry32::Fn as Mulberry32;
use crate::Support::Generator::Random_Integer::Fn as RandomInt;
use crate::Support::Generator::Random_Word::Fn as RandomWord;
