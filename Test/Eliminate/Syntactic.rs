#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]
//=============================================================================//
// File Path: Element/Maintain/tests/Eliminate.rs
//=============================================================================//
// Integration tests for the Eliminate module.
//
// Each test exercises the public `Maintain::Eliminate::Transform::Run` API with
// representative Rust source snippets.  Tests are grouped by behaviour:
//
//   [INLINED]   - the binding should be eliminated.
//   [KEPT]      - the binding must remain unchanged.
//   [SPECIAL]   - edge cases, options, or behavioural contracts.
//=============================================================================//

#[macro_use]
#[path = "../../Configuration/Source/Lexeme.rs"]
mod Template;
use Maintain::Eliminate::{Options, Transform};

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

/// Run the elimination transform and return the output (or the pretty-printed
/// original if nothing changed).
fn transform(Source:&str) -> String {
	transform_with(Source, Options::Struct::Default())
}

fn transform_with(Source:&str, ResolvedOptions:Options::Struct) -> String {
	norm(&match Transform::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	})
}

/// Normalise `Source` through prettyplease so whitespace differences are
/// ignored.
fn norm(Source:&str) -> String {
	let Program:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
}

fn assert_eliminates(Input:&str, Expected:&str) {
	assert_eq!(transform(Input), norm(Expected));
}

fn assert_unchanged(Input:&str) {
	let Result = Transform::Preserve::Fn(Input, &Options::Struct::Default())
		.expect("transform");

	assert!(
		Result.is_none(),
		"expected no change but got:\n{}",
		Result.unwrap()
	);
}

// ---------------------------------------------------------------------------
// [INLINED] tests
// ---------------------------------------------------------------------------

/// (1) A plain literal is inlined at its single use site.
#[test]
fn SimpleInline() {
	assert_eliminates(
		r#"fn f() { let X = 5; println!("{}", X); }"#,
		r#"fn f() { println!("{}", 5); }"#,
	);
}

/// (2) Chained single-use bindings collapse over two passes.
#[test]
fn ChainInline() {
	assert_eliminates(
		"fn f() { let A = 1; let B = A + 1; g(B); }",
		"fn f() { g(1 + 1); }",
	);
}

/// (7) Shadow: first binding used once before the shadow; second used once
///     after.  Both should be inlined independently.
#[test]
fn ShadowFirstThenInline() {
	assert_eliminates(
		"fn f() { let X = 1; f(X); let X = 2; g(X); }",
		"fn f() { f(1); g(2); }",
	);
}

/// (9) Binary expression gets parentheses when placed as a binary operand.
#[test]
fn BinaryExprParens() {
	assert_eliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",
		"fn f() { let _ = Y * (A + B); }",
	);
}

/// Function-argument position does NOT get extra parentheses.
#[test]
fn BinaryExprNoParensInFnArg() {
	assert_eliminates(
		"fn f() { let X = A + B; foo(X); }",
		"fn f() { foo(A + B); }",
	);
}

/// (10) The `?` operator in the initialiser is safely inlined.
#[test]
fn QuestionMarkInlined() {
	assert_eliminates(
		"async fn f() -> Result<(), E> { let X = foo().map_err(|e| e)?; \
		 bar(X); Ok(()) }",
		"async fn f() -> Result<(), E> { bar(foo().map_err(|e| e)?); Ok(()) }",
	);
}

/// (11) Struct literal initialiser is inlined.
#[test]
fn StructInlined() {
	assert_eliminates(
		"fn f() { let Opts = MyOpts { a: 1, b: 2 }; call(Opts); }",
		"fn f() { call(MyOpts { a: 1, b: 2 }); }",
	);
}

/// (12) `json!` macro call is inlined.
#[test]
fn JSONMacroInlined() {
	assert_eliminates(
		r#"fn f() { let Dto = json!({ "k": val }); call(Dto); }"#,
		r#"fn f() { call(json!({ "k": val })); }"#,
	);
}

/// (13) URL-parsing two-step pattern - the primary motivating example.
///      Pass 1: URI (str) -> inlined into URL::parse.
///      Pass 2: DocumentURI (URL) -> inlined into ProvideCodeLenses call.
#[test]
fn URLPatternInlined() {
	assert_eq!(
		transform(
			r#"
        pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideCodeLensesRequest,
        ) -> Result<Response<ProvideCodeLensesResponse>, Status> {
            let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

            let DocumentURI = URL::parse(URI)
                .map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

            match Service.environment.ProvideCodeLenses(DocumentURI).await {
                Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

                Err(Error) => Err(Status::internal(format!("Code lenses failed: {}", Error))),
            }
        }

    "#
		),
		norm(
			r#"
        pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideCodeLensesRequest,
        ) -> Result<Response<ProvideCodeLensesResponse>, Status> {
            match Service
                .environment
                .ProvideCodeLenses(
                    URL::parse(
                        Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
                    )
                    .map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
                )
                .await
            {
                Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

                Err(Error) => Err(Status::internal(format!("Code lenses failed: {}", Error))),
            }
        }

    "#
		)
	);
}

/// (14) `match` expression initialiser is inlined.
#[test]
fn MatchExprInlined() {
	assert_eliminates(
		"fn f() { let R = match x { 1 => true, _ => false }; use_result(R); }",
		"fn f() { use_result(match x { 1 => true, _ => false }); }",
	);
}

/// (15) Block expression initialiser is inlined.
#[test]
fn BlockExprInlined() {
	assert_eliminates(
		"fn f() { let V = { compute() }; g(V); }",
		"fn f() { g({ compute() }); }",
	);
}

/// (16) Type annotation on the let binding is kept: the annotation is not
///      carried to the use site.
#[test]
fn TypeAnnotationKept() {
	assert_unchanged("fn f() { let X: i32 = 5; g(X); }");
}

/// (19) Both inner and outer single-use bindings are eliminated: Inner in the
///      nested block, Outer in the outer scope.
#[test]
fn NestedScopeInlined() {
	assert_eliminates(
		r#"fn f() {
            let Outer = 99;
            {
                let Inner = 42;

                use_inner(Inner);
            }
            use_outer(Outer);
        }"#,
		r#"fn f() {
            { use_inner(42); }
            use_outer(99);
        }"#,
	);
}

/// (20) Borrow (`&expr`) initialiser is inlined.
#[test]
fn BorrowInlined() {
	assert_eliminates(
		"fn f() { let X = &foo; bar(X); }",
		"fn f() { bar(&foo); }",
	);
}

/// (21) Both `DocURI` and `PositionDTO_` are single-use - both are eliminated.
#[test]
fn PositionDtoInlined() {
	assert_eliminates(
		r#"async fn f() -> Result<(), E> {
            let DocURI = parse_uri()?;
            let PositionDTO_ = PositionDTO { LineNumber: 0, Column: 0 };
            env.ProvideHover(DocURI, PositionDTO_).await?;
            Ok(())
        }"#,
		r#"async fn f() -> Result<(), E> {
            env.ProvideHover(parse_uri()?, PositionDTO { LineNumber: 0, Column: 0 }).await?;
            Ok(())
        }"#,
	);
}

// ---------------------------------------------------------------------------
// [KEPT] tests
// ---------------------------------------------------------------------------

/// (3) Multi-use binding is kept.
#[test]
fn MultiUseKept() {
	assert_unchanged("fn f() { let X = foo(); bar(X); baz(X); }");
}

/// (4) Mutable binding is kept.
#[test]
fn MutKept() { assert_unchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

/// (5) Destructuring pattern is kept.
#[test]
fn DestructuringKept() {
	assert_unchanged("fn f() { let (A, B) = pair; g(A); }");
}

/// (6) Identifier referenced inside a macro at a second site is kept.
#[test]
fn MacroDoubleReferenceKept() {
	assert_unchanged(
		r#"fn f() {
            let URI = "x";
            dev_log!("{}", URI);
            let _ = URL::parse(URI);
        }"#,
	);
}

/// (8) `F` (the closure itself, single-use) is inlined; `X` (captured inside
///     the closure body) is conservatively kept.
#[test]
fn ClosureCaptureKept() {
	assert_eliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",
		"fn f() { let X = heavy(); call(move || X); }",
	);
}

/// (22) Initialiser exceeding `MaxSize` is kept.
#[test]
fn SizeThresholdKept() {
	assert!(
		Transform::Preserve::Fn(
			"fn f() { let X = a + b + c + d + e + f + g + h + i + j; \
			 use_x(X); }",
			&Options::Struct { MaxSize:5, ..Options::Struct::Default() }
		)
		.expect("transform")
		.is_none(),
		"oversized initialiser should not be inlined"
	);
}

/// (23) Binding whose initialiser is `unsafe { ... }` is kept.
#[test]
fn UnsafeNotInlined() {
	assert_unchanged("fn f() { let X = unsafe { *ptr }; g(X); }");
}

/// (24) `let ... = ... else { ... }` (diverging let) is kept.
#[test]
fn LetElseKept() {
	assert_unchanged(
		r#"fn f() {
            let Ok(X) = foo() else { return; };
            g(X);
        }"#,
	);
}

// ---------------------------------------------------------------------------
// [SPECIAL] tests
// ---------------------------------------------------------------------------

/// (17) A file with no single-use variables returns `None` (no write needed).
#[test]
fn AlreadyMinimalReturnsNone() {
	assert!(
		Transform::Preserve::Fn(
			"fn f() { let X = foo(); bar(X); baz(X); }",
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none()
	);
}

/// (18) Empty function body does not panic.
#[test]
fn EmptyFnNoCrash() { assert_unchanged("fn foo() {}"); }

/// (25) Applying the transform twice produces the same output (idempotent).
#[test]
fn Idempotent() {
	let ResolvedOptions = Options::Struct::Default();

	let First = Transform::Preserve::Fn(
		r#"fn f() { let X = 5; println!("{}", X); }"#,
		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should change");

	assert!(
		Transform::Preserve::Fn(&First, &ResolvedOptions).unwrap().is_none(),
		"second pass must be a no-op:\n{}",
		First
	);
}

/// `InlineComments = true` allows a binding with an attribute to be inlined.
#[test]
fn AttributedLetInlinedWhenOptIn() {
	assert_eq!(
		transform_with(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			Options::Struct {
				InlineComments:true,
				..Options::Struct::Default()
			}
		),
		norm("fn f() { g(5); }")
	);
}

/// `InlineComments = false` (default) keeps a binding with an attribute.
#[test]
fn AttributedLetKeptByDefault() {
	assert!(
		Transform::Preserve::Fn(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none(),
		"attributed let should not be inlined by default"
	);
}

// ---------------------------------------------------------------------------
// [MOUNTAIN] real-world patterns
// ---------------------------------------------------------------------------

#[test]
fn MountainDataStringIntoJSONMacro() {
	assert_eliminates(
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: AcceptTerminalProcessDataRequest,
        ) -> Result<Response<AcceptTerminalProcessDataResponse>, Status> {
            let DataString = String::from_utf8_lossy(&Request.data).to_string();

            let _ = Service
                .environment
                .ApplicationHandle
                .emit("sky://terminal/data", json!({ "id": Request.terminal_id, "data": DataString }));

            Ok(Response::new(AcceptTerminalProcessDataResponse {}))
        }"#,
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: AcceptTerminalProcessDataRequest,
        ) -> Result<Response<AcceptTerminalProcessDataResponse>, Status> {
            let _ = Service
                .environment
                .ApplicationHandle
                .emit("sky://terminal/data", json!({ "id": Request.terminal_id, "data": String::from_utf8_lossy(&Request.data).to_string() }));

            Ok(Response::new(AcceptTerminalProcessDataResponse {}))
        }"#,
	);
}

#[test]
fn MountainContextDtoIntoFnArg() {
	assert_eliminates(
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideReferencesRequest,
        ) -> Result<Response<ProvideReferencesResponse>, Status> {
            let DocumentURI = parse_uri(&Request)?;

            let PositionDTO_ = build_position(&Request);

            let ContextDTO = json!({ "includeDeclaration": true });

            match Service.environment.ProvideReferences(DocumentURI, PositionDTO_, ContextDTO).await {
                Ok(_) => Ok(Response::new(ProvideReferencesResponse::default())),

                Err(E) => Err(Status::internal(E.to_string())),
            }
        }"#,
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideReferencesRequest,
        ) -> Result<Response<ProvideReferencesResponse>, Status> {
            match Service.environment.ProvideReferences(
                parse_uri(&Request)?,

                build_position(&Request),

                json!({ "includeDeclaration": true }),
            ).await {
                Ok(_) => Ok(Response::new(ProvideReferencesResponse::default())),

                Err(E) => Err(Status::internal(E.to_string())),
            }
        }"#,
	);
}

#[test]
fn CastExprInlined() {
	assert_eliminates(
		"fn f() { let Code = raw_val() as i32; app_exit(Code); }",
		"fn f() { app_exit(raw_val() as i32); }",
	);
}

#[test]
fn CastExprNeedsParen() {
	assert_eliminates(
		"fn f() { let X = val() as u16; let _ = X + 1; }",
		"fn f() { let _ = (val() as u16) + 1; }",
	);
}

#[test]
fn DerefOnceLockIntoJSONMacro() {
	assert_eliminates(
		r#"fn f() {
            let Dark = *DARK_MODE.get_or_init(detect_dark_mode);
            Ok(json!({ "dark": Dark, "highContrast": false }))
        }"#,
		r#"fn f() {
            Ok(json!({ "dark": *DARK_MODE.get_or_init(detect_dark_mode), "highContrast": false }))
        }"#,
	);
}

#[test]
fn NegatedBoolGuardInlined() {
	assert_eliminates(
		r#"fn f() {
            let IsKnown = ALLOWED.contains(&Scheme.as_str());
            if !IsKnown {
                return Err("unknown scheme".into());
            }
        }"#,
		r#"fn f() {
            if !ALLOWED.contains(&Scheme.as_str()) {
                return Err("unknown scheme".into());
            }
        }"#,
	);
}

#[test]
fn OptionBindingIntoMatchScrutinee() {
	assert_eliminates(
		r#"fn f(Response: &Value) -> Result<u64, String> {
            let TermID = Response.get("id").and_then(Value::as_u64);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
		r#"fn f(Response: &Value) -> Result<u64, String> {
            match Response.get("id").and_then(Value::as_u64) {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
	);
}

#[test]
fn ChainIntoMatchDiscriminant() {
	assert_eliminates(
		r#"fn f(Options: &Value) -> MessageKind {
            let DialogType = M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default);
            let Kind = match DialogType.as_str() {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            };
            Kind
        }"#,
		r#"fn f(Options: &Value) -> MessageKind {
            match M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default)
                .as_str()
            {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            }
        }"#,
	);
}

#[test]
fn ClosureLocalBindingsInlined() {
	assert_eliminates(
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    let Handle = Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string();

                    let Label  = Item.get("label").and_then(Value::as_str).unwrap_or("").to_string();

                    TreeItem { handle: Handle, label: Label }
                })
                .collect()
        }"#,
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    TreeItem {
                        handle: Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string(),
                        label: Item.get("label").and_then(Value::as_str).unwrap_or("").to_string(),
                    }
                })
                .collect()
        }"#,
	);
}

#[test]
fn RangeDoubleBoundKept() {
	assert_unchanged(
		r#"fn find_free_port() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if is_free(Port) { return Port; }
            }
            0
        }"#,
	);
}

#[test]
fn PreCloneForMoveClosureKept() {
	assert_unchanged(
		r#"async fn f(AppHandle: AppHandle) {
            let Handle = AppHandle.clone();
            tokio::task::spawn_blocking(move || {
                let _ = Handle.dialog().message("hello").show();
            });
        }"#,
	);
}

#[test]
fn LoopBodySingleUseInlined() {
	assert_eliminates(
		r#"fn f(v: &[i32]) {
            let Label = "item";
            for _ in v {
                println!("{}", Label);
            }
        }"#,
		r#"fn f(v: &[i32]) {
            for _ in v {
                println!("{}", "item");
            }
        }"#,
	);
}

#[test]
fn ShorthandFieldBecomesExplicit() {
	assert_eliminates(
		r#"fn f() {
            let Holes = 1 + 2;
            Out.push(Type { Holes });
        }"#,
		r#"fn f() {
            Out.push(Type { Holes: 1 + 2 });
        }"#,
	);
}

#[test]
fn ReceiverOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = 1 + 2;
            let _ = X.to_string();
        }"#,
		r#"fn f() {
            let _ = (1 + 2).to_string();
        }"#,
	);
}

#[test]
fn FieldBaseOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = 1 + 2;
            let _ = X.Foo;
        }"#,
		r#"fn f() {
            let _ = (1 + 2).Foo;
        }"#,
	);
}

#[test]
fn IndexOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = 1 + 2;
            let _ = X[0];
        }"#,
		r#"fn f() {
            let _ = (1 + 2)[0];
        }"#,
	);
}

#[test]
fn TryOperandWrapped() {
	assert_eliminates(
		r#"fn f() -> Result<i32, ()> {
            let X = 1 + 2;
            let _ = X?;
        }"#,
		r#"fn f() -> Result<i32, ()> {
            let _ = (1 + 2)?;
        }"#,
	);
}

#[test]
fn CastOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = 1 + 2;
            let _ = X as u64;
        }"#,
		r#"fn f() {
            let _ = (1 + 2) as u64;
        }"#,
	);
}

#[test]
fn ReferenceOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = 1 + 2;
            let _ = &X;
        }"#,
		r#"fn f() {
            let _ = &(1 + 2);
        }"#,
	);
}

#[test]
fn NonAdjacentCallKept() {
	assert_unchanged(
		r#"fn f() {
            let X = a();
            b();
            g(X);
        }"#,
	);
}

#[test]
fn MatchOperandWrapped() {
	assert_eliminates(
		r#"fn f(x: Option<i32>) -> bool {
            let Key = match x {
                Some(K) => K,
                None => 0,
            };
            Key == 2
        }"#,
		r#"fn f(x: Option<i32>) -> bool {
            (match x {
                Some(K) => K,
                None => 0,
            }) == 2
        }"#,
	);
}

#[test]
fn NonAdjacentLiteralInlined() {
	assert_eliminates(
		r#"fn f() {
            let X = 5;
            b();
            g(X);
        }"#,
		r#"fn f() {
            b();
            g(5);
        }"#,
	);
}

#[test]
fn QuoteInterpolationKept() {
	assert_unchanged(
		r#"fn f() {
            let X = 1 + 2;
            let _ = quote! { #X };
        }"#,
	);
}

#[test]
fn StringifyKept() {
	assert_unchanged(
		r#"fn f() {
            let X = 1 + 2;
            let _ = stringify!(X);
        }"#,
	);
}

#[test]
fn ClosureIntoShapeCallKept() {
	assert_unchanged(
		r#"fn f() {
            let F = |a, b| a + b;
            let _ = T!(Map(Items, F));
        }"#,
	);
}
