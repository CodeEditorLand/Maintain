//! # Test::Validate::TOML::property_seeded_random_documents_round_trip_through_the_toml_parser: Property seeded random documents round trip through the TOML parser.

/// Property seeded random documents round trip through the TOML parser.
#[test]
fn property_seeded_random_documents_round_trip_through_the_toml_parser() {

	for Seed in [0x1u32, 0xC0FFEE, 0x5EED, 0xDEADBEEF, 0x12345678] {
		let mut Random = Mulberry32(Seed);

		for _ in 0..60 {
			let Table_Count = RandomInt(&mut Random, 1, 4);

			let mut Lines:Vec<String> = Vec::new();

			let mut Expected:Vec<(String, Vec<(String, toml::Value)>)> =
				Vec::new();

			for Table_Index in 0..Table_Count {
				let Table_Name = format!("table_{Table_Index}");

				Lines.push(format!("[{Table_Name}]"));

				let Key_Count = RandomInt(&mut Random, 1, 5);

				let mut Rows:Vec<(String, toml::Value)> = Vec::new();

				for Key_Index in 0..Key_Count {
					let Key = format!(
						"{}_{Key_Index}",

						RandomWord(
							&mut Random,

							3,

							"abcdefghijklmnopqrstuvwxyz"
						)
					);

					let Value = match RandomInt(&mut Random, 0, 4) {
						0 => {
							let Text = RandomTrickyString(&mut Random);

							Lines.push(format!(
								"{Key} = {}",

								Escape_Basic(&Text)
							));

							toml::Value::String(Text)
						},

						1 => {
							let Number =
								(RandomInt(&mut Random, 0, 2000) as i64) - 1000;

							Lines.push(format!("{Key} = {Number}"));

							toml::Value::Integer(Number)
						},

						2 => {
							let Flag = Random() > 0.5;

							Lines.push(format!("{Key} = {Flag}"));

							toml::Value::Boolean(Flag)
						},

						3 => {
							let Count = RandomInt(&mut Random, 0, 4);

							let Items:Vec<String> = (0..Count)
								.map(|_| RandomTrickyString(&mut Random))
								.collect();

							Lines.push(format!(
								"{Key} = [{}]",

								Items
									.iter()
									.map(|Each| Escape_Basic(Each))
									.collect::<Vec<String>>()
									.join(", ")
							));

							toml::Value::Array(
								Items
									.into_iter()
									.map(toml::Value::String)
									.collect(),
							)
						},

						_ => {
							let Count = RandomInt(&mut Random, 0, 4);

							let Items:Vec<i64> = (0..Count)
								.map(|_| {
									(RandomInt(&mut Random, 0, 100) as i64) - 50
								})
								.collect();

							Lines.push(format!(
								"{Key} = [{}]",

								Items
									.iter()
									.map(i64::to_string)
									.collect::<Vec<String>>()
									.join(", ")
							));

							toml::Value::Array(
								Items
									.into_iter()
									.map(toml::Value::Integer)
									.collect(),
							)
						},
					};

					Rows.push((Key, Value));
				}

				Expected.push((Table_Name, Rows));
			}

			let Text = format!("{}\n", Lines.join("\n"));

			let Parsed = Parse::TOML(&Text, &format!("seed {Seed}"))
				.expect("round-trip parses");

			for (Table_Name, Rows) in &Expected {
				let Table = Parsed
					.get(Table_Name)
					.and_then(toml::Value::as_table)
					.expect("table");

				for (Key, Value) in Rows {
					assert_eq!(
						Table.get(Key),

						Some(Value),

						"{Table_Name}.{Key}\n{Text}"
					);
				}
			}
		}
	}
}

use ::ValidateModel::Parse;

use crate::Support::Generator::Mulberry32::Fn as Mulberry32;
use crate::Support::Generator::Random_Integer::Fn as RandomInt;
use crate::Support::Generator::Random_Word::Fn as RandomWord;
use crate::Support::Generator::Random_Tricky_String::Fn as RandomTrickyString;
use crate::Support::TOML::Escape_Basic::Fn as Escape_Basic;
