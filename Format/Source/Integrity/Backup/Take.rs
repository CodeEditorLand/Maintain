//! # Format::Integrity::Backup::Take: snapshot parser-scanned targets before external formatters
//!
//! ## Contract
//!
//! - `Fn(Targets) -> Option<Vec<(PathBuf, Vec<u8>)>>`: snapshot the raw bytes of
//!   every parser-scanned, non-test target; return `None` when any read fails or
//!   the total size would exceed `Budget::Const`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Backup`; the parent module owns the shared
//!   contract.

/// Snapshot the raw bytes of parser-scanned non-test targets within the memory budget.
pub fn Fn(
	Targets: &[crate::Target::Struct],
) -> Option<Vec<(std::path::PathBuf, Vec<u8>)>> {
	let mut Total: usize = 0;

	let mut Entries: Vec<(std::path::PathBuf, Vec<u8>)> = Vec::new();

	for Target in Targets {
		let Extension = match Target
			.Path
			.extension()
			.and_then(|Each| Each.to_str())
			.map(str::to_ascii_lowercase)
		{
			Some(Each) => Each,

			None => continue,
		};

		let Parsed = matches!(
			Extension.as_str(),
			"rs" | "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs"
		);

		if !Parsed {
			continue;
		}

		let Label = Target.Path.display().to_string();

		if ::Boundary::Test_Path::Fn(&::Hosted::Path::Slash::Fn(&Label)) {
			continue;
		}

		let Ok(Meta) = std::fs::metadata(&Target.Path) else {
			return None;
		};

		let Ok(Size) = usize::try_from(Meta.len()) else {
			return None;
		};

		Total = Total.checked_add(Size)?;

		if Total > crate::Integrity::Backup::Budget::Const {
			return None;
		}

		let Ok(Bytes) = std::fs::read(&Target.Path) else {
			return None;
		};

		Entries.push((Target.Path.clone(), Bytes));
	}

	Some(Entries)
}

#[cfg(test)]
mod Test {
	use super::*;
	use crate::Kind::FormatKindEnum;
	use std::fs;
	use std::path::PathBuf;

	fn Temp_Dir(Name: &str) -> PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"Maintain-Format-Backup-Take-{Name}-{}",
			std::process::id()
		));

		let _ = fs::remove_dir_all(&Root);

		fs::create_dir_all(&Root).expect("the temporary fixture directory is created");

		Root
	}

	#[test]
	fn SnapshotsParsedNonTestTargetsAndReturnsNoneOnReadFailureOrOverBudget() {
		let Root = Temp_Dir("fixtures");

		let Rust_Path = Root.join("Sample.rs");

		let TypeScript_Path = Root.join("Sample.ts");

		let Text_Path = Root.join("Sample.txt");

		let Test_Path = Root.join("Sample.test.ts");

		fs::write(&Rust_Path, b"fn main() {}\n").expect("rust fixture");

		fs::write(&TypeScript_Path, b"const X = 1;\n").expect("typescript fixture");

		fs::write(&Text_Path, b"text\n").expect("text fixture");

		fs::write(&Test_Path, b"test\n").expect("test fixture");

		let Targets = vec![
			crate::Target::Struct {
				Path: Rust_Path.clone(),

				Kind: FormatKindEnum::Rust,
			},
			crate::Target::Struct {
				Path: TypeScript_Path.clone(),

				Kind: FormatKindEnum::Prettier,
			},
			crate::Target::Struct {
				Path: Text_Path.clone(),

				Kind: FormatKindEnum::Prettier,
			},
			crate::Target::Struct {
				Path: Test_Path.clone(),

				Kind: FormatKindEnum::Prettier,
			},
		];

		let Snapshot = Fn(&Targets).expect("the parser targets snapshot");

		assert_eq!(Snapshot.len(), 2, "only the parser-scanned non-test targets");

		assert!(Snapshot.iter().any(|(Path, Bytes)| {
			Path == &Rust_Path && Bytes.as_slice() == b"fn main() {}\n".as_slice()
		}));

		assert!(Snapshot.iter().any(|(Path, Bytes)| {
			Path == &TypeScript_Path && Bytes.as_slice() == b"const X = 1;\n".as_slice()
		}));

		assert!(
			!Snapshot
				.iter()
				.any(|(Path, _)| Path == &Text_Path || Path == &Test_Path),
			"text and test targets are not snapshotted"
		);

		let Missing = vec![crate::Target::Struct {
			Path: Root.join("Absent.rs"),

			Kind: FormatKindEnum::Rust,
		}];

		assert!(
			Fn(&Missing).is_none(),
			"a read failure disables rollback for the whole pass"
		);

		let Huge = Root.join("Huge.ts");

		let File = fs::File::create(&Huge).expect("the sparse fixture is created");

		File
			.set_len(crate::Integrity::Backup::Budget::Const as u64 + 1)
			.expect("the sparse fixture grows past the budget");

		drop(File);

		assert!(
			Fn(&[crate::Target::Struct {
				Path: Huge,

				Kind: FormatKindEnum::Prettier,
			}])
			.is_none(),
			"an over-budget tree disables rollback for the whole pass"
		);

		let _ = fs::remove_dir_all(&Root);
	}
}
