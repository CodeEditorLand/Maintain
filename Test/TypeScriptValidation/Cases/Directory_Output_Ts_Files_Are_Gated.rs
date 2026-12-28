//! # Test::TypeScriptValidation::Cases::Directory_Output_Ts_Files_Are_Gated: `Gate::Generation::At::TypeScript_Validity_Check_At::Fn` walks a directory output from the generation ledger and Gates each `.ts`/`.d.ts` file at its real path; a valid DTO directory passes and an invalid file is refused with its structured tsrs diagnostic.

#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("land-tsrs-directory-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let DTO = Root.join("Element/Test/Generated/DTO");

	std::fs::create_dir_all(&DTO).expect("DTO directory");

	let Ledger_Dir = Root.join("Element/Maintain/Model");

	std::fs::create_dir_all(&Ledger_Dir).expect("ledger directory");

	std::fs::write(
		Ledger_Dir.join("Generation.json"),

		serde_json::to_string(&serde_json::json!({
			"Generators":[{
				"Effect":"test",
				"Gate":"DTOParity",
				"ID":"Test.DTO",
				"Inputs":[],
				"Model":"test DTO directory",
				"Outputs":["Element/Test/Generated/DTO"],
				"Owner":"Test",
				"Producer":"Test",
				"Renderer":"tsrs",
				"Source":"Element/Test/Source.rs",
				"Status":"Registered"
			}],
			"Owners":[{"Name":"Test","Provides":[],"Root":"Element/Test"}],
			"Schema":"Land.Generation/1"
		}))
		.expect("serialise ledger"),
	)
	.expect("write ledger");

	std::fs::write(
		DTO.join("Good.d.ts"),

		"export interface Row { readonly Value: string; }\n",
	)
	.expect("write valid DTO");

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Fn(
		&Root,
	)
	.expect("a valid directory output passes");

	std::fs::write(
		DTO.join("Bad.ts"),

		"export const Value: number = \"not a number\";\n",
	)
	.expect("write invalid DTO");

	let Error =
		LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Fn(
			&Root,
		)
		.expect_err("an invalid directory output is refused");

	assert!(
		Error.contains("TS2322"),

		"the directory output Gate reports the tsrs diagnostic: {Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
