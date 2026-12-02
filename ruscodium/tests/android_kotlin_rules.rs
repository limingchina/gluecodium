use ruscodium::android_kotlin::{generate, parse_name_rules, validate, Options};
use ruscodium::{parse, Model};
use std::path::PathBuf;

fn model(source: &str) -> Model {
    Model {
        schema_version: 1,
        files: vec![parse("rules.lime", &format!("package sample\n{source}\n"), false).unwrap()],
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
