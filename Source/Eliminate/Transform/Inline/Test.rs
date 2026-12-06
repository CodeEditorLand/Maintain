//! # Eliminate::Transform::Inline::Test: what the rewriter must produce
//!
//! ## What this is
//!
//! The battery that pins the inliner's behaviour: the cases that must be
//! inlined, the cases that must be kept, the loop-body and move-safety
//! regressions, and the idempotency check.
//!
//! ## Why it exists
//!
//! The emitted source is the product. A test here compares the whole
//! transformed text against a normalised expectation, so a change to the
//! pass order, the safety predicates or the precedence wrapping fails a
//! named case rather than passing unnoticed.
//!
//! ## What it refuses
//!
//! - A renamed case: every name here is discovery identity.
//! - A loosened assertion: the comparison is the whole text.
//! - A skipped regression: the loop-body and move-safety cases stay.

use crate::Eliminate::Options;

fn Transform(Source:&str) -> String {
	let ResolvedOptions = Options::Struct::Default();

	crate::Eliminate::Transform::Run::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
		.unwrap_or_else(|| {
			let AST:syn::File = syn::parse_str(Source).unwrap();

			prettyplease::unparse(&AST)
		})
}

fn Normalise(Source:&str) -> String {
	let AST:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&AST)
}

fn AssertEliminates(Input:&str, Expected:&str) {
	assert_eq!(Transform(Input), Normalise(Expected));
}

fn AssertUnchanged(Input:&str) {
	let ResolvedOptions = Options::Struct::Default();

	let Result = crate::Eliminate::Transform::Run::Fn(Input, &ResolvedOptions)
		.expect("transform");

	assert!(
		Result.is_none(),
		"expected no change but got:\n{}",
		Result.unwrap()
	);
}

#[test]
fn SimpleInline() {
	AssertEliminates(
		r#"fn f() { let X = 5; println!("{}", X); }"#,
		r#"fn f() { println!("{}", 5); }"#,
	);
}

#[test]
fn ChainInline() {
	AssertEliminates(
		"fn f() { let A = 1; let B = A + 1; g(B); }",
		"fn f() { g(1 + 1); }",
	);
}

#[test]
fn BinaryExprParens() {
	AssertEliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",
		"fn f() { let _ = Y * (A + B); }",
	);
}

#[test]
fn BinaryExprNoParensInFnArg() {
	AssertEliminates(
		"fn f() { let X = A + B; foo(X); }",
		"fn f() { foo(A + B); }",
	);
}

#[test]
fn QuestionMarkInlined() {
	AssertEliminates(
		concat!(
			"async fn f() -> Result<(), E> { let X = foo()",
			".map_err(|e| e)?; bar(X); Ok(()) }"
		),
		concat!(
			"async fn f() -> Result<(), E> { bar(foo()",
			".map_err(|e| e)?); Ok(()) }"
		),
	);
}

#[test]
fn InlineIntoJSONMacro() {
	AssertEliminates(
		r#"fn f() {
			let DataString = compute_data();
			emit(json!({ "data": DataString }));
		}"#,
		r#"fn f() {
			emit(json!({ "data": compute_data() }));
		}"#,
	);
}

#[test]
fn MacroAndExprMultiUseKept() {
	AssertUnchanged(
		r#"fn f() {
			let URI = compute_uri();
			dev_log!("{}", URI);
			let _ = Url::parse(URI);
		}"#,
	);
}

#[test]
fn MacroDoubleUseKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = val();
			emit(json!({ "a": X, "b": X }));
		}"#,
	);
}

/// A binding read only inside a `for` body must not be inlined: moving the
/// initialiser into the loop would run it once per iteration.
#[test]
fn LoopBodyBindingKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			for item in &collection { process(item, X); }
		}"#,
	);
}

#[test]
fn WhileBodyBindingKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			while cond { process(X); }
		}"#,
	);
}

#[test]
fn LoopExprBindingKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			loop { process(X); break; }
		}"#,
	);
}

#[test]
fn OutsideLoopStillInlined() {
	AssertEliminates(
		"fn f() { let X = compute(); g(X); }",
		"fn f() { g(compute()); }",
	);
}

/// The clone helper must stay when the original is moved into a request
/// struct between the declaration and the log line.
#[test]
fn DisplayCloneKeptWhenOriginalMovedFirst() {
	AssertUnchanged(
		r#"
			pub async fn get_file_info(
				request_id: String,

				path: String,
			) -> Result<(), E> {
				let path_display = path.clone();

				client
					.get_file_info(Request::new(FileInfoRequest {
						request_id,
						path,
					}))
					.await?;

				devlog!("{}", path_display, path.clone());

				Ok(())
			}
		"#,
	);
}

#[test]
fn SectionDisplayCloneKeptWhenOriginalMovedFirst() {
	AssertUnchanged(
		r#"
			pub async fn get_configuration(
				request_id: String,

				section: String,
			) -> Result<(), E> {
				let section_display = section.clone();

				client
					.get_configuration(Request::new(ConfigurationRequest {
						request_id,
						section,
					}))
					.await?;

				devlog!("{}", section_display, section.clone());

				Ok(())
			}
		"#,
	);
}

/// When the original is not moved, the clone helper is inlined normally.
#[test]
fn DisplayCloneInlinedWhenOriginalNotMoved() {
	AssertEliminates(
		r#"
			pub async fn log_path(path: String) -> Result<(), E> {
				let path_display = path.clone();

				devlog!("{}", path_display);

				Ok(())
			}
		"#,
		r#"
			pub async fn log_path(path: String) -> Result<(), E> {
				devlog!("{}", path.clone());

				Ok(())
			}
		"#,
	);
}

#[test]
fn URLPatternInlined() {
	let Input = r#"
		pub async fn Fn(
			Service: &CocoonServiceImpl,

			Request: ProvideCodeLensesRequest,
		) -> Result<Response<ProvideCodeLensesResponse>, Status> {
			let URI = Request.uri.as_ref().map(|U| U.value.as_str())
				.unwrap_or("");

			let DocumentURI = Url::parse(URI)
				.map_err(|E| Status::invalid_argument(
					format!("Invalid URI: {}", E)
				))?;

			match Service.environment.ProvideCodeLenses(DocumentURI).await {
				Ok(_) => Ok(Response::new(
					ProvideCodeLensesResponse::default(),
				)),

				Err(Error) => Err(Status::internal(format!(
					"Code lenses failed: {}",

					Error
				))),
			}
		}

	"#;

	let Expected = r#"
		pub async fn Fn(
			Service: &CocoonServiceImpl,

			Request: ProvideCodeLensesRequest,
		) -> Result<Response<ProvideCodeLensesResponse>, Status> {
			match Service
				.environment
				.ProvideCodeLenses(
					Url::parse(
						Request.uri.as_ref().map(|U| U.value.as_str())
							.unwrap_or(""),
					)
					.map_err(|E| Status::invalid_argument(
						format!("Invalid URI: {}", E)
					))?,
				)
				.await
			{
				Ok(_) => Ok(Response::new(
					ProvideCodeLensesResponse::default(),
				)),

				Err(Error) => Err(Status::internal(format!(
					"Code lenses failed: {}",

					Error
				))),
			}
		}

	"#;

	let Got = Transform(Input);

	let Norm = Normalise(Expected);

	assert_eq!(Got, Norm, "URL pattern not inlined as expected");
}

#[test]
fn MultiUseKept() {
	AssertUnchanged("fn f() { let X = foo(); bar(X); baz(X); }");
}

#[test]
fn MutKept() { AssertUnchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

#[test]
fn ClosureCaptureKept() {
	AssertEliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",
		"fn f() { let X = heavy(); call(move || X); }",
	);
}

#[test]
fn Idempotent() {
	let ResolvedOptions = Options::Struct::Default();

	let Source = r#"fn f() { let X = 5; println!("{}", X); }"#;

	let First = crate::Eliminate::Transform::Run::Fn(Source, &ResolvedOptions)
		.unwrap()
		.expect("first pass should change");

	let Second =
		crate::Eliminate::Transform::Run::Fn(&First, &ResolvedOptions).unwrap();

	assert!(Second.is_none(), "second pass must be a no-op:\n{}", First);
}
