use ruscodium::android_kotlin::{generate, parse_name_rules, validate, Options};
use ruscodium::{parse, Model};
use std::path::PathBuf;

fn model(source: &str) -> Model {
    Model {
        schema_version: 1,
        files: vec![
            parse("rules.lime", &format!("package sample\n{source}\n"), false)
                .unwrap_or_else(|e| panic!("{source}: {e}")),
        ],
    }
}
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}
fn options(rules: &[(&str, &str)]) -> Options {
    Options {
        name_rules: rules
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        ..Options::default()
    }
}
#[test]
fn properties_are_latin1_with_java_lines_comments_and_escapes() {
    let rules = parse_name_rules(b"# comment ends in slash\\\rmethod=lowerCamelCase\r\ntype\\u002esuffix: a\\\r  b\rmethod=lower_snake_case\rfield.prefix=\xe9\runknown=ignored\r").unwrap();
    assert_eq!(rules["method"], "lower_snake_case");
    assert_eq!(rules["type.suffix"], "ab");
    assert_eq!(rules["field.prefix"], "é");
    assert_eq!(rules["unknown"], "ignored");
    assert!(parse_name_rules(b"type=wrong").is_err());
    assert!(parse_name_rules(b"type=\\u00XX").is_err());
    let continued_to_eof = parse_name_rules(b"=previous\n\\\n").unwrap();
    assert_eq!(continued_to_eof[""], "");
    for input in [b"=previous\r\n\\\r\n".as_slice(), b"=previous\n\\\n\n"] {
        assert_eq!(parse_name_rules(input).unwrap()[""], "previous");
    }
    let fixture =
        std::fs::read(root().join("functional-tests/namerules/input/namerules/kotlin.properties"))
            .unwrap();
    assert!(parse_name_rules(&fixture).is_ok());
}
#[test]
fn rules_control_emitted_names_without_changing_cpp_and_overrides_win() {
    let m = model(
        r#"class ExampleService {
      static fun do_work(someValue: Int): Int
      @Kotlin("customMethod") static fun another_work(@Kotlin("customArg") value: Int): Int
      static property ready: Boolean
      const sample_value: Int = 1
    }"#,
    );
    let o = options(&[
        ("type", "UPPER_SNAKE_CASE"),
        ("type.suffix", "kt"),
        ("method", "lower_snake_case"),
        ("parameter", "lower_snake_case"),
        ("getter.prefix.boolean", "has"),
        ("constant", "lowerCamelCase"),
    ]);
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &o,
    )
    .unwrap();
    let find = |suffix: &str| {
        files
            .iter()
            .find(|f| f.path.to_string_lossy().ends_with(suffix))
            .unwrap()
    };
    let kotlin = &find("EXAMPLE_SERVICE_KT.kt").contents;
    assert!(kotlin.contains("fun do_work(some_value: Int)"), "{kotlin}");
    assert!(
        kotlin.contains("fun customMethod(customArg: Int)"),
        "{kotlin}"
    );
    assert!(kotlin.contains("fun hasReady()"), "{kotlin}");
    assert!(kotlin.contains("val sampleValue"), "{kotlin}");
    let cpp = &find("sample/ExampleService.h").contents;
    assert!(cpp.contains("do_work"));
    assert!(cpp.contains("SAMPLE_VALUE"));
    let jni = &find("com_example_sample_EXAMPLE_SERVICE_KT.cpp").contents;
    assert!(jni.contains("do_1work"));
    assert!(jni.contains("hasReady"));
}
#[test]
fn empty_affixes_and_guarded_names_follow_effective_rules() {
    let m = model("class Service { static fun do_work(value: Int) }");
    let o = options(&[("method.prefix", "")]);
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &o,
    )
    .unwrap();
    let kotlin = files
        .iter()
        .find(|f| f.path.ends_with("Service.kt"))
        .unwrap();
    assert!(kotlin.contents.contains("fun DoWork("));
    for o in [
        options(&[("parameter", "lower_snake_case"), ("parameter.prefix", "_")]),
        options(&[("type.prefix", "..")]),
        options(&[("method.prefix", "../")]),
        options(&[("constant", "incorrect")]),
    ] {
        assert!(validate(&m, &o).is_err());
    }
    let setter = model("class Service { static property ready: Boolean\n}");
    assert!(validate(
        &setter,
        &options(&[("parameter", "lower_snake_case"), ("parameter.prefix", "_")])
    )
    .is_err());
}

#[test]
fn accessor_overrides_win_and_setter_macros_are_rejected() {
    let overridden = model(
        r#"class Service { static property ready: Boolean { @Kotlin("readReady") get }
}"#,
    );
    let invalid_generated_getter = options(&[("getter.prefix.boolean", "../")]);
    validate(&overridden, &invalid_generated_getter).unwrap();
    let setter = model("class Service { static property ready: Boolean\n}");
    assert!(validate(
        &setter,
        &options(&[
            ("parameter", "lower_snake_case"),
            ("parameter.prefix", "si")
        ])
    )
    .unwrap_err()
    .contains("setter parameter"));
    assert!(serde_json::from_str::<Options>(
        r#"{"schema":"gluecodium.android-kotlin.options","version":1,"name_rules":{}}"#
    )
    .is_err());
}

#[test]
fn property_blocks_project_to_accessor_comments_with_emitted_parameter_name() {
    let m = model(
        r#"class Service {
// @value Stored count.
// @description Additional context.
// @get Reads the count.
// @set Writes the count.
static property count: Int {
@Kotlin("read_count") get
@Kotlin("write_count") set
}
// @value Enabled flag.
static property enabled: Boolean
}"#,
    );
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &options(&[("parameter.prefix", "the")]),
    )
    .unwrap();
    let kotlin = &files
        .iter()
        .find(|f| f.path.ends_with("Service.kt"))
        .unwrap()
        .contents;
    assert!(kotlin.contains("Reads the count."), "{kotlin}");
    assert!(kotlin.contains("Writes the count."), "{kotlin}");
    assert!(kotlin.contains("@return Stored count."), "{kotlin}");
    assert!(kotlin.contains("@param theValue Stored count."), "{kotlin}");
    assert!(kotlin.contains("fun read_count("), "{kotlin}");
    assert!(kotlin.contains("fun write_count("), "{kotlin}");
    assert!(!kotlin.contains("Additional context."), "{kotlin}");
    assert!(kotlin.contains("@return Enabled flag."), "{kotlin}");
    let cpp = &files
        .iter()
        .find(|f| f.path.ends_with("sample/Service.h"))
        .unwrap()
        .contents;
    for text in [
        "Stored count.",
        "Additional context.",
        "Reads the count.",
        "Writes the count.",
    ] {
        assert!(cpp.contains(text), "{cpp}");
    }
}

#[test]
fn bounded_markup_survives_kotlin_and_cpp_documentation() {
    let m = model(
        r#"// Class *emphasis*, _underscore_, **strong**, __strong__, and ` two *_  `.
class Service {
// Compute **value**.
// @param[value] A `null` value.
// @return An _answer_.
static fun compute(value: Int): Int
// @value A **count**.
// @description More *detail*.
// @get Read `count`.
// @set Write `count`.
static property count: Int
// A `DEFAULT` constant.
const default: Int = 1
}"#,
    );
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let kotlin = &files
        .iter()
        .find(|f| f.path.ends_with("Service.kt"))
        .unwrap()
        .contents;
    let cpp = &files
        .iter()
        .find(|f| f.path.ends_with("sample/Service.h"))
        .unwrap()
        .contents;
    for text in [
        "*emphasis*",
        "_underscore_",
        "**strong**",
        "__strong__",
        "` two *_  `",
        "**value**",
        "`null`",
        "_answer_",
        "**count**",
        "`count`",
        "`DEFAULT`",
    ] {
        assert!(
            kotlin.contains(text),
            "missing {text:?} in Kotlin: {kotlin}"
        );
        assert!(cpp.contains(text), "missing {text:?} in C++: {cpp}");
    }
    assert!(!kotlin.contains("More *detail*."));
    assert!(cpp.contains("More *detail*."));
}

#[test]
fn string_methods_render_reference_conversion_and_ordered_overload_descriptors() {
    let m = model(
        r#"class Service {
        @Kotlin("relay_value") static fun relay(value: String): String
        @Kotlin("relay_value") static fun relay(value: Int): Int
        @Kotlin("relay_value") static fun relay(): String
        @Kotlin("relay_value") static fun relay(left: Int, right: String): String
        static fun consume(value: String)
        static property count: Int
        const limit: Int = 1
    }"#,
    );
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let kotlin = &files
        .iter()
        .find(|f| f.path.ends_with("Service.kt"))
        .unwrap()
        .contents;
    assert!(
        kotlin.contains("fun relay_value(value: String) : String"),
        "{kotlin}"
    );
    let jni = &files
        .iter()
        .find(|f| f.path.ends_with("com_example_sample_Service.cpp"))
        .unwrap()
        .contents;
    for expected in [
        "relay_1value__Ljava_lang_String_2(",
        "relay_1value__I(",
        "relay_1value__(",
        "relay_1value__ILjava_lang_String_2(",
        "jstring jvalue",
        "::std::string value = ::jni::convert_from_jni(_jenv,",
        "::jni::make_non_releasing_ref(jvalue)",
        "::jni::TypeId<::std::string>{}",
        "return ::jni::convert_to_jni(_jenv, _result).release();",
        "int32_t value = jvalue;",
    ] {
        assert!(jni.contains(expected), "missing {expected:?} in {jni}");
    }
}

#[test]
fn string_scope_and_ordered_jni_typedef_shadow_are_checked_with_effective_names() {
    for source in [
        "class Service { const text: String = \"abc\"\n }",
        "class Service { static fun f(string: Int, value: String) }",
        r#"class Service { static fun f(@Kotlin("string") value: Int, text: String) }"#,
        r#"class Service { @Kotlin("same") static fun a(value: String)
 @Kotlin("same") static fun b(text: String) }"#,
    ] {
        assert!(
            validate(&model(source), &Options::default()).is_err(),
            "accepted {source}"
        );
    }
    for source in [
        "class Service { static fun f(string: String) }",
        "class Service { static fun f(value: String, string: Int): String }",
        "class Service { static fun f(string: Int): String }",
    ] {
        validate(&model(source), &Options::default()).unwrap();
    }
    let o = options(&[
        ("parameter.prefix", "string"),
        ("parameter", "lowerCamelCase"),
    ]);
    let renamed =
        model(r#"class Service { static fun f(@Kotlin("string") value: Int, text: String) }"#);
    assert!(validate(&renamed, &o)
        .unwrap_err()
        .contains("jstring typedef"));
    let m = model("class Service { static fun f(value: Int, text: String) }");
    validate(&m, &o).unwrap();
    let generated = model("class Service { static fun f(STRING: Int, text: String) }");
    validate(&generated, &options(&[("parameter", "UpperCamelCase")])).unwrap();
    assert!(
        validate(&generated, &options(&[("parameter", "lower_snake_case")]))
            .unwrap_err()
            .contains("jstring typedef")
    );
}

#[test]
fn blob_methods_render_reference_conversion_and_ordered_descriptors() {
    let m = model(
        r#"class Service {
        @Kotlin("relay_value") static fun relay(value: Blob): Blob
        @Kotlin("relay_value") static fun relay(value: String): String
        @Kotlin("relay_value") static fun relay(): Blob
        @Kotlin("relay_value") static fun relay(value: Blob, count: Int): Blob
        @Kotlin("relay_value") static fun relay(count: Int, value: Blob): Blob
        static fun consume(left: Blob, right: Blob): Void
    }"#,
    );
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |suffix: &str| {
        &files
            .iter()
            .find(|f| f.path.to_string_lossy().ends_with(suffix))
            .unwrap()
            .contents
    };
    let kotlin = find("Service.kt");
    assert!(
        kotlin.contains("fun relay_value(value: ByteArray) : ByteArray"),
        "{kotlin}"
    );
    let jni = find("com_example_sample_Service.cpp");
    for expected in [
        "#include \"ArrayConversionUtils.h\"",
        "relay_1value___3B(",
        "relay_1value__Ljava_lang_String_2(",
        "relay_1value__(",
        "relay_1value___3BI(",
        "relay_1value__I_3B(",
        "jbyteArray jleft, jbyteArray jright",
        "::std::shared_ptr< ::std::vector< uint8_t > > value = ::jni::convert_from_jni(_jenv,",
        "::jni::make_non_releasing_ref(jvalue)",
        "::jni::TypeId<::std::shared_ptr< ::std::vector< uint8_t > >>{}",
        "return ::jni::convert_to_jni(_jenv, _result).release();",
    ] {
        assert!(jni.contains(expected), "missing {expected:?} in {jni}");
    }
}

#[test]
fn blob_scope_and_ordered_typedef_shadow_are_checked() {
    for source in [
        "class Service { const value: Blob = {}\n }",
        "class Service { static fun f(byte_array: Int, value: Blob) }",
        r#"class Service { static fun f(@Kotlin("byteArray") first: Int, value: Blob) }"#,
        "class Service { static fun f(byte: Int, value: Byte): Blob }",
        r#"class Service { static fun f(@Kotlin("boolean") first: Int, flag: Boolean): Blob }"#,
        r#"class Service { @Kotlin("same") static fun a(value: Blob) @Kotlin("same") static fun b(value: Blob) }"#,
        r#"class Service { @Kotlin("same") static fun a(value: UByte) @Kotlin("same") static fun b(value: Short) }"#,
    ] {
        assert!(
            validate(&model(source), &Options::default()).is_err(),
            "accepted {source}"
        );
    }
    for source in [
        "class Service { static fun f(byte_array: Blob) }",
        "class Service { static fun f(value: Blob, byte_array: Int): Blob }",
        "class Service { static fun f(byte_array: Int): Blob }",
        "class Service { static fun f(byte_array: Int, value: String) }",
        "class Service { static fun f(value: Byte, byte: Int): Blob }",
        "class Service { static fun f(byte: Int, value: Blob): Blob }",
    ] {
        validate(&model(source), &Options::default()).unwrap();
    }
    let m = model("class Service { static fun f(byte_array: Int, value: Blob) }");
    validate(&m, &options(&[("parameter", "lower_snake_case")])).unwrap();
    assert!(validate(&m, &Options::default())
        .unwrap_err()
        .contains("jbyteArray typedef"));
    let m = model("class Service { static fun f(array: Int, value: Blob) }");
    assert!(validate(&m, &options(&[("parameter.prefix", "byte")]))
        .unwrap_err()
        .contains("jbyteArray typedef"));
}

#[test]
fn blob_class_shadow_checks_all_normalized_packages_and_effective_names() {
    let multi = |class: &str, blob_package: &str| Model {
        schema_version: 1,
        files: vec![
            parse(
                "class.lime",
                &format!("package sample.foo_bar\n{class}"),
                false,
            )
            .unwrap(),
            parse(
                "blob.lime",
                &format!("package {blob_package}\nclass Service {{ static fun f(): Blob }}"),
                false,
            )
            .unwrap(),
        ],
    };
    let same = multi("class ByteArray {}", "sample.foobar");
    assert!(validate(&same, &Options::default())
        .unwrap_err()
        .contains("ByteArray"));
    let mut nullable = multi("class ByteArray {}", "sample.foobar");
    nullable.files[1].declarations[0].children[0]
        .ty
        .as_mut()
        .unwrap()
        .nullable = true;
    assert!(validate(&nullable, &Options::default())
        .unwrap_err()
        .contains("ByteArray"));
    let alias = multi(
        r#"@Kotlin("ByteArray") class Something {}"#,
        "sample.foobar",
    );
    assert!(validate(&alias, &Options::default())
        .unwrap_err()
        .contains("ByteArray"));
    let renamed = multi("class BYTE {}", "sample.foobar");
    assert!(validate(&renamed, &options(&[("type.suffix", "Array")]))
        .unwrap_err()
        .contains("ByteArray"));
    validate(
        &multi("class ByteArray {}", "sample.other"),
        &Options::default(),
    )
    .unwrap();
    validate(
        &model("class ByteArray {}\nclass Service { static fun f(): String }"),
        &Options::default(),
    )
    .unwrap();
}

#[test]
fn nullable_builtin_methods_render_boxed_and_reference_conversions() {
    let types = [
        ("Byte", "Byte", "jobject"),
        ("UByte", "Short", "jobject"),
        ("Short", "Short", "jobject"),
        ("UShort", "Int", "jobject"),
        ("Int", "Int", "jobject"),
        ("UInt", "Long", "jobject"),
        ("Long", "Long", "jobject"),
        ("ULong", "Long", "jobject"),
        ("Boolean", "Boolean", "jobject"),
        ("Float", "Float", "jobject"),
        ("Double", "Double", "jobject"),
        ("String", "String", "jstring"),
        ("Blob", "ByteArray", "jbyteArray"),
    ];
    let mut source = String::from("class Service {\n");
    for (index, (lime, _, _)) in types.iter().enumerate() {
        source.push_str(&format!(
            "static fun value{index}(value: {lime}?): {lime}?\n"
        ));
    }
    source.push_str("static fun mixed(first: Int?, second: String, third: Blob?): Void\nstatic fun result(): Boolean?\n}");
    let files = generate(
        &model(&source),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |suffix: &str| {
        &files
            .iter()
            .find(|f| f.path.to_string_lossy().ends_with(suffix))
            .unwrap()
            .contents
    };
    let kotlin = find("Service.kt");
    let jni = find("com_example_sample_Service.cpp");
    for (index, (_, kt, jni_type)) in types.iter().enumerate() {
        assert!(
            kotlin.contains(&format!("fun value{index}(value: {kt}?) : {kt}?")),
            "{kotlin}"
        );
        assert!(jni.contains(&format!("{jni_type}\nJava_com_example_sample_Service_value{index}(JNIEnv* _jenv, jobject _jinstance, {jni_type} jvalue)")), "{jni}");
    }
    for expected in [
        "::jni::make_non_releasing_ref(jvalue)",
        "::jni::TypeId<::optional< int32_t >>{}",
        "::jni::TypeId<::optional< ::std::string >>{}",
        "return ::jni::convert_to_jni(_jenv, _result).release();",
        "jobject jfirst, jstring jsecond, jbyteArray jthird",
    ] {
        assert!(jni.contains(expected), "missing {expected} in {jni}");
    }
}

#[test]
fn nullable_overloads_use_ordered_descriptors_and_cpp_nullability() {
    let source = r#"class Service {
        static fun f(value: Int): Int
        static fun f(value: Int?): Int?
        static fun f(): Int?
        static fun f(first: Int?, second: Boolean): Int?
        static fun f(first: Boolean, second: Int?): Int?
    }"#;
    let files = generate(
        &model(source),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let jni = &files
        .iter()
        .find(|f| f.path.ends_with("com_example_sample_Service.cpp"))
        .unwrap()
        .contents;
    for symbol in [
        "Service_f__I(",
        "Service_f__Ljava_lang_Integer_2(",
        "Service_f__(",
        "Service_f__Ljava_lang_Integer_2Z(",
        "Service_f__ZLjava_lang_Integer_2(",
    ] {
        assert!(jni.contains(symbol), "missing {symbol} in {jni}");
    }
    for (left, right) in [
        ("UByte?", "Short?"),
        ("UShort?", "Int?"),
        ("UInt?", "Long?"),
        ("Long?", "ULong?"),
        ("String", "String?"),
        ("Blob", "Blob?"),
    ] {
        let source = format!("class Service {{ @Kotlin(\"same\") static fun a(v: {left}) @Kotlin(\"same\") static fun b(v: {right}) }}");
        assert!(
            validate(&model(&source), &Options::default())
                .unwrap_err()
                .contains("collision"),
            "{source}"
        );
    }
    assert!(validate(
        &model("class Service { static fun f(): Int static fun f(): Int? }"),
        &Options::default()
    )
    .is_err());
}

#[test]
fn nullable_scope_and_actual_ordered_jni_typedef_guards() {
    for source in [
        "class Service { const value: Int? = 1\n }",
        "class Service { static fun f(): Void? }",
        "class Other {}\nclass Service { static fun f(value: Other?) }",
        "typealias Alias = Int?\nclass Service { static fun f(value: Alias?) }",
        "class Service { static fun f(value: Date?) }",
        "class Service { static fun f(value: Duration?) }",
        "class Service { static fun f(value: Locale?) }",
        "class Service { static fun f(value: List<Int>?) }",
        "class Service { static fun f(string: Int, value: String?) }",
        "class Service { static fun f(byte_array: Int, value: Blob?) }",
        r#"class Service { static fun f(@Kotlin("object") first: Int, value: Int?) }"#,
    ] {
        assert!(
            validate(&model(source), &Options::default()).is_err(),
            "accepted {source}"
        );
    }
    for source in [
        "typealias Alias = Int\nclass Service { static fun f(value: Alias?) }",
        "class Service { static fun f(string: String?) }",
        "class Service { static fun f(value: String?, string: Int) }",
        "class Service { static fun f(byte_array: Blob?) }",
        "class Service { static fun f(value: Blob?, byte_array: Int) }",
        "class Service { static fun f(string: Int, value: Int?) }",
    ] {
        validate(&model(source), &Options::default()).unwrap_or_else(|e| panic!("{source}: {e}"));
    }
}

#[test]
fn named_overloads_expand_nullable_aliases_and_reference_enum_conversions() {
    let files = generate(
        &model(
            r#"typealias Count = UInt
            @Kotlin("Hue") enum Color { red = -1, green, blue }
            class Service {
                static fun echo(value: Count?): Count?
                static fun echo(value: Color?): Color?
            }"#,
        ),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |suffix: &str| {
        &files
            .iter()
            .find(|f| f.path.ends_with(suffix))
            .unwrap_or_else(|| panic!("missing {suffix}"))
            .contents
    };
    assert!(find("Count.kt").contains("typealias Count = Long"));
    assert!(find("Hue.kt").contains("GREEN(0)"));
    let kotlin = find("Service.kt");
    assert!(kotlin.contains("fun echo(value: Long?) : Long?"));
    assert!(kotlin.contains("fun echo(value: Hue?) : Hue?"));
    let jni = find("com_example_sample_Service.cpp");
    assert!(jni.contains("Service_echo__Ljava_lang_Long_2"));
    assert!(jni.contains("Service_echo__Lcom_example_sample_Hue_2"));
    assert!(jni.contains("com_example_sample_Hue__Conversion.h"));
    assert!(find("com_example_sample_Hue__Conversion.cpp").contains("::sample::Color::GREEN"));
    assert!(!files
        .iter()
        .any(|f| f.path.ends_with("com_example_sample_Count__Conversion.cpp")));
}

#[test]
fn struct_fields_and_static_signatures_use_the_same_resolved_types() {
    let sources = [
        "package sample.ty_pes\ntypealias RowId = UInt\n@Kotlin(\"Importance\") enum Priority { normal, urgent }",
        r#"package sample.records
        import sample.ty_pes.RowId
        import sample.ty_pes.Priority
        // One record.
        @Kotlin("Line") struct Row {
            id: RowId
            // Display text.
            @Kotlin("title") label: String?
            priority: Priority
            thumbnail: Blob?
        }"#,
        r#"package sample.api
        import sample.records.Row
        class Table {
            static fun load(input: Row): Row
            static fun load(index: Int): Row?
            static property last: Row?
        }"#,
    ];
    // Load the consumer first to exercise order-independent resolution.
    let m = Model {
        schema_version: 1,
        files: sources
            .iter()
            .rev()
            .enumerate()
            .map(|(i, source)| parse(&format!("{i}.lime"), source, false).unwrap())
            .collect(),
    };
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |suffix: &str| {
        &files
            .iter()
            .find(|f| f.path.ends_with(suffix))
            .unwrap_or_else(|| panic!("missing {suffix}"))
            .contents
    };
    let line = find("sample/records/Line.kt");
    assert!(line.contains("import com.example.sample.types.Importance"));
    assert!(!line.contains("RowId"));
    assert!(line.contains("Display text."));
    assert!(line.contains("@JvmField var title: String?"));
    assert!(line.contains("constructor(id: Long, priority: Importance)"));
    assert!(line.contains("this.title = null"));
    assert!(line.contains("this.thumbnail = null"));
    let table = find("sample/api/Table.kt");
    assert!(table.contains("import com.example.sample.records.Line"));
    assert!(table.contains("fun getLast() : Line?"));
    assert!(table.contains("fun setLast(value: Line?)"));
    let jni = find("com_example_sample_api_Table.cpp");
    assert!(jni.contains("Table_load__Lcom_example_sample_records_Line_2"));
    assert!(jni.contains("com_example_sample_records_Line__Conversion.h"));
    let header = find("com_example_sample_records_Line__Conversion.h");
    assert!(header.contains("sample/records/Row.h"));
    assert!(header.contains("com_example_sample_types_Importance__Conversion.h"));
    let conversion = find("com_example_sample_records_Line__Conversion.cpp");
    assert!(conversion.contains("Lcom/example/sample/types/Importance;"));
    assert!(conversion.contains(r#""title", _ninput.label"#));
    assert!(conversion.contains("::optional<::sample::records::Row>"));
    assert!(!files
        .iter()
        .any(|f| f.path.ends_with("com_example_sample_records_Line.cpp")));
}

#[test]
fn implicit_struct_constructors_preserve_field_order_and_null_defaults() {
    let files = generate(
        &model("struct Point { y: Double\nx: Double }\nstruct Maybe { s: String?\nn: UInt? }"),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let kotlin = |file: &str| {
        &files
            .iter()
            .find(|f| f.path.ends_with(file))
            .unwrap()
            .contents
    };
    let point = kotlin("Point.kt");
    assert!(point.contains("constructor(y: Double, x: Double)"));
    assert_eq!(point.matches("constructor(").count(), 1);
    let maybe = kotlin("Maybe.kt");
    assert!(maybe.contains("constructor()"));
    assert_eq!(maybe.matches("constructor(").count(), 1);
    assert!(maybe.contains("this.s = null"));
    assert!(maybe.contains("this.n = null"));
}

#[test]
fn explicit_constructors_preserve_order_for_kotlin_and_native_construction() {
    let files = generate(
        &model(
            r#"@Kotlin("Window")
            @Immutable
            struct Span {
                @Kotlin("lower") start: Int
                finish: Int = 30
                title: String = "default"
                // From a start.
                field constructor(start)
                field constructor(finish, title, start)
            }
            struct Options {
                selected: Boolean = true
                scale: Float = 1.5
                limit: UInt = 4294967295
                note: String? = null
                field constructor()
                field constructor(limit, selected)
            }"#,
        ),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |file: &str| {
        &files
            .iter()
            .find(|f| f.path.ends_with(file))
            .unwrap()
            .contents
    };
    let window = find("Window.kt");
    assert_eq!(window.matches("constructor(").count(), 2);
    assert!(window.contains("@JvmField val lower: Int"));
    assert!(window.contains("From a start."));
    assert!(window.contains("@param lower"));
    assert!(window.contains("constructor(lower: Int)"));
    assert!(window.contains("this.finish = 30"));
    assert!(window.contains(r#"this.title = "default""#));
    assert!(window.contains("constructor(finish: Int, title: String, lower: Int)"));
    let jni = find("com_example_sample_Window__Conversion.cpp");
    assert!(jni.contains(
        "return ::sample::Span(std::move(n_finish), std::move(n_title), std::move(n_start));"
    ));
    assert!(find("Span.h").contains("const int32_t start;"));

    let options = find("Options.kt");
    assert_eq!(options.matches("constructor(").count(), 2);
    assert!(options.contains("constructor()"));
    assert!(options.contains("constructor(limit: Long, selected: Boolean)"));
    assert!(options.contains("this.selected = true"));
    assert!(options.contains("this.limit = 4294967295L"));
    assert!(options.contains("this.note = null"));
    assert_eq!(options.matches("this.scale = 1.5f").count(), 2);
}

#[test]
fn immutable_structs_get_an_all_fields_constructor_when_needed() {
    let files = generate(
        &model(
            r#"typealias Count = UInt
            @Immutable struct Full { amount: Count }
            @Immutable struct WithDefaults {
                amount: Count = 42
                name: String
            }
            @Immutable struct WithSelection {
                amount: Count = 42
                name: String
                field constructor(name)
            }"#,
        ),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |file: &str| {
        &files
            .iter()
            .find(|f| f.path.ends_with(file))
            .unwrap()
            .contents
    };
    assert_eq!(find("Full.kt").matches("constructor(").count(), 1);
    for name in ["WithDefaults", "WithSelection"] {
        let source = find(&format!("{name}.kt"));
        assert_eq!(source.matches("constructor(").count(), 2);
        assert!(source.contains("constructor(name: String)"));
        assert!(source.contains("this.amount = 42L"));
        assert!(source.contains("constructor(amount: Long, name: String)"));
        let jni = find(&format!("com_example_sample_{name}__Conversion.cpp"));
        assert!(jni.contains(&format!(
            "return ::sample::{name}(std::move(n_amount), std::move(n_name));"
        )));
    }
}

#[test]
fn static_properties_render_all_supported_value_types() {
    let types = [
        ("Byte", "Byte", "jbyte"),
        ("UByte", "Short", "jshort"),
        ("Short", "Short", "jshort"),
        ("UShort", "Int", "jint"),
        ("Int", "Int", "jint"),
        ("UInt", "Long", "jlong"),
        ("Long", "Long", "jlong"),
        ("ULong", "Long", "jlong"),
        ("Boolean", "Boolean", "jboolean"),
        ("Float", "Float", "jfloat"),
        ("Double", "Double", "jdouble"),
        ("String", "String", "jstring"),
        ("Blob", "ByteArray", "jbyteArray"),
    ];
    let mut source = String::from("class Service {\n");
    for (index, (lime, _, _)) in types.iter().enumerate() {
        for (suffix, nullable) in [("", ""), ("Optional", "?")] {
            source.push_str(&format!("static property mutable{index}{suffix}: {lime}{nullable}\nstatic property fixed{index}{suffix}: {lime}{nullable} {{ get }}\n"));
        }
    }
    source.push('}');
    let files = generate(
        &model(&source),
        root().join("gluecodium/src/main/resources/templates"),
        &Options::default(),
    )
    .unwrap();
    let find = |suffix: &str| {
        &files
            .iter()
            .find(|f| f.path.to_string_lossy().ends_with(suffix))
            .unwrap()
            .contents
    };
    let kotlin = find("Service.kt");
    let jni = find("com_example_sample_Service.cpp");
    for (index, (lime, kt, jni_type)) in types.iter().enumerate() {
        for (suffix, nullable) in [("", ""), ("Optional", "?")] {
            let getter = if *lime == "Boolean" { "is" } else { "get" };
            let jni_type = if nullable.is_empty() || *lime == "String" || *lime == "Blob" {
                *jni_type
            } else {
                "jobject"
            };
            for property in ["Mutable", "Fixed"] {
                let name = format!("{property}{index}{suffix}");
                assert!(
                    kotlin.contains(&format!("fun {getter}{name}() : {kt}{nullable}")),
                    "{kotlin}"
                );
                assert!(jni.contains(&format!("{jni_type}\nJava_com_example_sample_Service_{getter}{name}(JNIEnv* _jenv, jobject _jinstance)")), "{jni}");
                if property == "Mutable" {
                    assert!(
                        kotlin.contains(&format!("fun set{name}(value: {kt}{nullable}) : Unit")),
                        "{kotlin}"
                    );
                    assert!(jni.contains(&format!("Service_set{name}(JNIEnv* _jenv, jobject _jinstance, {jni_type} jvalue)")), "{jni}");
                } else {
                    assert!(!kotlin.contains(&format!("fun set{name}(")), "{kotlin}");
                    assert!(!jni.contains(&format!("Service_set{name}(")), "{jni}");
                }
            }
        }
    }
    for expected in [
        "::jni::TypeId<::optional< bool >>{}",
        "::jni::TypeId<::std::string>{}",
        "::jni::TypeId<::optional< ::std::string >>{}",
        "::jni::TypeId<::std::shared_ptr< ::std::vector< uint8_t > >>{}",
        "::jni::TypeId<::optional< ::std::shared_ptr< ::std::vector< uint8_t > > >>{}",
        "return ::jni::convert_to_jni(_jenv, _result).release();",
    ] {
        assert!(jni.contains(expected), "missing {expected} in {jni}");
    }
}

#[test]
fn property_value_scope_and_collisions_remain_guarded() {
    for ty in [
        "Void",
        "Void?",
        "Date",
        "Duration?",
        "Locale",
        "List<Int>",
        "Other?",
    ] {
        let source = format!("class Other {{}}\nclass Service {{ static property value: {ty}\n}}");
        assert!(
            validate(&model(&source), &Options::default()).is_err(),
            "accepted {source}"
        );
    }
    for source in [
        "class Service { const value: String = \"abc\"\n}",
        "class Service { const value: Int? = 1\n}",
        "class Service { static property ready: Boolean?\nstatic fun is_ready(value: Int) }",
        "class Service { static property data: Blob?\nstatic fun get_data(value: Int) }",
        "class Service { static property text: String?\nstatic property Text: Int\n}",
    ] {
        assert!(
            validate(&model(source), &Options::default()).is_err(),
            "accepted {source}"
        );
    }
    let m = model("class Service { static property ready: Boolean?\n}");
    let files = generate(
        &m,
        root().join("gluecodium/src/main/resources/templates"),
        &options(&[("getter.prefix.boolean", "has")]),
    )
    .unwrap();
    let kotlin = &files
        .iter()
        .find(|f| f.path.ends_with("Service.kt"))
        .unwrap()
        .contents;
    assert!(kotlin.contains("fun hasReady() : Boolean?"), "{kotlin}");
}

#[test]
fn blob_properties_guard_same_normalized_package_byte_array_shadow() {
    for property in ["Blob", "Blob?"] {
        for accessor in ["", " { get }"] {
            let m = Model {
                schema_version: 1,
                files: vec![
                    parse("class.lime", "package sample.foo_bar\n@Kotlin(\"ByteArray\") class Other {}", false).unwrap(),
                    parse("property.lime", &format!("package sample.foobar\nclass Service {{ static property value: {property}{accessor}\n}}"), false).unwrap(),
                ],
            };
            assert!(validate(&m, &Options::default())
                .unwrap_err()
                .contains("ByteArray"));
        }
    }
    validate(
        &model("class ByteArray {}\nclass Service { static property value: String?\n}"),
        &Options::default(),
    )
    .unwrap();
}
