//! Guarded Android/Kotlin backend. The guard is intentionally applied
//! before the C++ graph adapter: C++-specific filtering is inert in this slice.
use crate::{Decl, Model, TypeRef};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

mod jni_parameter_macros;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub schema: String,
    pub version: u64,
    #[serde(default = "default_package")]
    pub kotlin_base_package: Vec<String>,
    #[serde(default)]
    pub kotlin_internal_package: Vec<String>,
    #[serde(default)]
    pub cpp_root_namespace: Vec<String>,
    #[serde(default)]
    pub cpp_internal_namespace: Vec<String>,
    #[serde(default)]
    pub copyright_header: Option<String>,
    /// Kotlin naming overrides, using the upstream property keys.
    #[serde(skip)]
    pub name_rules: BTreeMap<String, String>,
}
fn default_package() -> Vec<String> {
    vec!["com".into(), "example".into()]
}
impl Default for Options {
    fn default() -> Self {
        Self {
            schema: "gluecodium.android-kotlin.options".into(),
            version: 1,
            kotlin_base_package: default_package(),
            kotlin_internal_package: vec![],
            cpp_root_namespace: vec![],
            cpp_internal_namespace: vec![],
            copyright_header: None,
            name_rules: BTreeMap::new(),
        }
    }
}
const KOTLIN_DEFAULTS: &[(&str, &str)] = &[
    ("field", "lowerCamelCase"),
    ("parameter", "lowerCamelCase"),
    ("constant", "UPPER_SNAKE_CASE"),
    ("enumerator", "UPPER_SNAKE_CASE"),
    ("method", "lowerCamelCase"),
    ("setter", "lowerCamelCase"),
    ("setter.prefix", "set"),
    ("getter", "lowerCamelCase"),
    ("getter.prefix", "get"),
    ("getter.prefix.boolean", "is"),
    ("property", "lowerCamelCase"),
    ("property.prefix.boolean", "is"),
    ("type", "UpperCamelCase"),
    ("error", "UpperCamelCase"),
    ("error.suffix", "Exception"),
];

/// Parse Java Properties.load(InputStream), which decodes bytes as ISO-8859-1.
pub fn parse_name_rules(bytes: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let input: String = bytes.iter().map(|&b| char::from(b)).collect();
    let rules = crate::template::native_cpp::parse_properties(&input)?;
    effective_rules(&rules)?;
    Ok(rules)
}

fn effective_rules(
    overrides: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, String> {
    let mut rules: BTreeMap<String, String> = KOTLIN_DEFAULTS
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    rules.extend(overrides.clone());
    crate::template::native_cpp::validate_cpp_name_rules(&rules)?;
    Ok(rules)
}
fn kotlin_name(
    rules: &BTreeMap<String, String>,
    category: &str,
    input: &str,
    boolean: bool,
) -> Result<String, String> {
    let result = crate::template::native_cpp::cpp_rule_name(rules, category, input, boolean)?;
    if !kotlin_identifier(&result) {
        return Err(format!("invalid Kotlin generated identifier {result:?}"));
    }
    Ok(result)
}
fn identifier(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphabetic())
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
// Explicit Kotlin names are used verbatim, including underscores and case.
fn kotlin_identifier(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && s.bytes().any(|c| c != b'_')
        && ![
            "as",
            "break",
            "class",
            "continue",
            "do",
            "else",
            "false",
            "for",
            "fun",
            "if",
            "in",
            "interface",
            "is",
            "null",
            "object",
            "package",
            "return",
            "super",
            "this",
            "throw",
            "true",
            "try",
            "typealias",
            "typeof",
            "val",
            "var",
            "when",
            "while",
        ]
        .contains(&s)
}
fn reserved_kotlin_function(name: &str) -> bool {
    [
        "disposeNativeHandle",
        "cacheThisInstance",
        "equals",
        "hashCode",
        "toString",
        "getClass",
        "wait",
        "notify",
        "notifyAll",
        "clone",
        "finalize",
    ]
    .contains(&name)
}
fn insert_package_paths(paths: &mut BTreeSet<String>, package: &str) {
    paths.insert(package.to_owned());
    for (index, _) in package.match_indices('.') {
        paths.insert(package[..index].to_owned());
    }
}
fn kotlin_override(d: &Decl) -> Result<Option<String>, String> {
    let mut result = None;
    let mut immutable = false;
    for a in &d.annotations {
        if a.raw.contains('`')
            && crate::lex("annotation", &a.raw)?
                .iter()
                .any(|token| token.kind == "id" && token.text.starts_with('`'))
        {
            return Err("unsupported quoted annotation name or key".into());
        }
        if a.name == "Immutable" && d.kind == "struct" && a.values.is_empty() && !immutable {
            immutable = true;
            continue;
        }
        if a.name != "Kotlin" || result.is_some() || a.values.len() != 1 || a.raw.contains('[') {
            return Err("unsupported annotations".into());
        }
        let v = &a.values[0];
        if !matches!(v.name.as_deref(), None | Some("Name")) || v.values.len() != 1 {
            return Err("unsupported Kotlin annotation".into());
        }
        let value = crate::decode_lime_string(&v.values[0]).map_err(|_| "invalid Kotlin name")?;
        if !kotlin_identifier(&value) {
            return Err(format!("invalid Kotlin name {value:?}"));
        }
        result = Some(value);
    }
    Ok(result)
}

fn reserved(s: &str) -> bool {
    [
        "abstract",
        "actual",
        "annotation",
        "as",
        "assert",
        "auto",
        "bool",
        "break",
        "by",
        "case",
        "catch",
        "char",
        "class",
        "companion",
        "const",
        "constructor",
        "continue",
        "data",
        "default",
        "delete",
        "do",
        "double",
        "else",
        "enum",
        "explicit",
        "export",
        "external",
        "false",
        "final",
        "finally",
        "float",
        "for",
        "friend",
        "fun",
        "if",
        "import",
        "in",
        "inline",
        "int",
        "interface",
        "internal",
        "is",
        "long",
        "namespace",
        "native",
        "new",
        "null",
        "object",
        "operator",
        "out",
        "override",
        "package",
        "private",
        "protected",
        "public",
        "return",
        "sealed",
        "short",
        "signed",
        "static",
        "struct",
        "super",
        "switch",
        "template",
        "this",
        "throw",
        "true",
        "try",
        "typealias",
        "typeof",
        "typename",
        "union",
        "unsigned",
        "using",
        "val",
        "var",
        "virtual",
        "void",
        "volatile",
        "when",
        "while",
    ]
    .contains(&s)
}
fn name(s: &str, upper: bool) -> Result<String, String> {
    if !identifier(s) {
        return Err(format!("unsupported identifier {s:?}"));
    }
    let key = if upper { "type" } else { "method" };
    let mut rules = BTreeMap::new();
    rules.insert(
        key.to_owned(),
        if upper {
            "UpperCamelCase"
        } else {
            "lowerCamelCase"
        }
        .to_owned(),
    );
    let result = crate::template::native_cpp::cpp_rule_name(&rules, key, s, false)?;
    if !identifier(&result) || reserved(&result) {
        return Err(format!(
            "reserved or unsupported generated identifier {result:?}"
        ));
    }
    Ok(result)
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum TypePosition {
    Constant,
    Property,
    Field,
    MethodParameter,
    MethodReturn,
}

fn validate_type(t: &TypeRef, position: TypePosition) -> Result<(), String> {
    let supported = match t.name.as_str() {
        "Byte" | "UByte" | "Short" | "UShort" | "Int" | "UInt" | "Long" | "ULong" | "Boolean"
        | "Float" | "Double" => true,
        "String" | "Blob" => position != TypePosition::Constant,
        "Void" => position == TypePosition::MethodReturn,
        _ => false,
    };
    if !t.builtin
        || (t.nullable && (position == TypePosition::Constant || t.name == "Void"))
        || !t.args.is_empty()
        || !t.annotations.is_empty()
        || !t.docs.is_empty()
        || !supported
    {
        return Err(format!("unsupported Android/Kotlin type {}", t.name));
    }
    Ok(())
}
// Named references must resolve to admitted top-level declarations. Alias
// targets are checked separately and are never nullable or another alias.
struct NamedType<'a> {
    decl: &'a Decl,
    kotlin_package: String,
    kotlin_name: String,
}

type NamedTypes<'a> = BTreeMap<String, NamedType<'a>>;

fn effective_type<'a>(
    t: &'a TypeRef,
    position: TypePosition,
    named: &'a NamedTypes<'a>,
) -> Result<&'a TypeRef, String> {
    if t.builtin {
        validate_type(t, position)?;
        return Ok(t);
    }
    if !t.args.is_empty()
        || !t.annotations.is_empty()
        || !t.docs.is_empty()
        || position == TypePosition::Constant
    {
        return Err(format!("unsupported Android/Kotlin type {}", t.name));
    }
    let n = t
        .resolved
        .as_ref()
        .and_then(|r| named.get(r))
        .ok_or_else(|| format!("unsupported Android/Kotlin type {}", t.name))?;
    match n.decl.kind.as_str() {
        "typealias" => {
            let target = n.decl.ty.as_ref().ok_or("missing alias type")?;
            validate_type(target, position)?;
            Ok(target)
        }
        "enum" => Ok(t),
        "struct" if position != TypePosition::Field => Ok(t),
        _ => Err(format!("unsupported Android/Kotlin type {}", t.name)),
    }
}

fn type_descriptor(
    t: &TypeRef,
    effective: &TypeRef,
    named: &NamedTypes<'_>,
) -> Result<String, String> {
    if effective.builtin {
        return Ok(
            crate::template::native_android::lime_descriptor(&effective.name, t.nullable)?
                .to_owned(),
        );
    }
    let n = named
        .get(t.resolved.as_ref().ok_or("unresolved enumeration")?)
        .ok_or("unknown enumeration")?;
    Ok(format!(
        "L{}/{};",
        n.kotlin_package.replace('.', "/"),
        n.kotlin_name
    ))
}

fn validate_enum(
    d: &Decl,
    rules: &BTreeMap<String, String>,
    enum_name: &str,
    cpp_name: &str,
) -> Result<(), String> {
    if !d.modifiers.is_empty()
        || !d.parents.is_empty()
        || d.ty.is_some()
        || !d.params.is_empty()
        || d.throws.is_some()
        || d.children.is_empty()
    {
        return Err("unsupported enumeration".into());
    }
    let mut kotlin_names = BTreeSet::new();
    let mut cpp_names = BTreeSet::new();
    let mut values = BTreeSet::new();
    let mut previous: Option<i32> = None;
    for entry in &d.children {
        if entry.kind != "enumerator"
            || entry.descriptor.is_some()
            || !entry.modifiers.is_empty()
            || entry.ty.is_some()
            || !entry.parents.is_empty()
            || !entry.params.is_empty()
            || !entry.children.is_empty()
            || entry.throws.is_some()
            || !entry.throws_docs.is_empty()
        {
            return Err("unsupported enumerator".into());
        }
        documentation(entry, DocumentationKind::Plain)?;
        let kotlin = match kotlin_override(entry)? {
            Some(n) => n,
            None => kotlin_name(rules, "enumerator", &entry.name, false)?,
        };
        let cpp = constant_name(&entry.name)?;
        if kotlin == enum_name
            || [
                "value", "values", "valueOf", "entries", "name", "ordinal", "JvmField",
            ]
            .contains(&kotlin.as_str())
            || !kotlin_names.insert(kotlin.clone())
            || cpp == cpp_name
            || !cpp_names.insert(cpp)
        {
            return Err(format!("colliding enumerator: {kotlin}"));
        }
        let value = match (&entry.value, &entry.literal) {
            (None, None) => match previous {
                Some(n) => n.checked_add(1).ok_or("enumerator value overflow")?,
                None => 0,
            },
            (Some(_), Some(l))
                if l.kind == "number" && l.children.is_empty() && l.name.is_none() =>
            {
                let raw: String = l.raw.chars().filter(|c| !c.is_whitespace()).collect();
                if raw.contains('_')
                    || raw.trim_start_matches(['+', '-']).len() > 1
                        && raw.trim_start_matches(['+', '-']).starts_with('0')
                {
                    return Err("unsupported enumerator value spelling".into());
                }
                raw.parse::<i32>()
                    .map_err(|_| "invalid or out of range enumerator value")?
            }
            _ => return Err("unsupported enumerator value".into()),
        };
        if !values.insert(value) {
            return Err("duplicate enumerator value".into());
        }
        previous = Some(value);
    }
    Ok(())
}

// Field defaults are deliberately limited to spellings that both unchanged
// production renderers can emit safely. Nullability belongs to the use site,
// including when the field uses a builtin alias.
fn validate_field_default(field: &Decl, t: &TypeRef, effective: &TypeRef) -> Result<(), String> {
    let literal = match (&field.value, &field.literal) {
        (None, None) => return Ok(()),
        (Some(value), Some(literal)) if value == &literal.raw => literal,
        _ => return Err("invalid field default".into()),
    };
    if literal.name.is_some() || !literal.children.is_empty() {
        return Err("unsupported field default".into());
    }
    if literal.kind == "null" {
        return if t.nullable && literal.raw == "null" {
            Ok(())
        } else {
            Err("null requires a nullable field".into())
        };
    }
    if !effective.builtin {
        return Err("unsupported named field default".into());
    }
    if effective.name == "String" {
        let bytes = literal.raw.as_bytes();
        return if literal.kind == "string"
            && bytes.len() >= 2
            && bytes[0] == b'"'
            && bytes[bytes.len() - 1] == b'"'
            && bytes[1..bytes.len() - 1]
                .iter()
                .all(|&c| (0x20..=0x7e).contains(&c) && !matches!(c, b'"' | b'\\' | b'$'))
        {
            Ok(())
        } else {
            Err("unsupported String field default".into())
        };
    }
    if effective.name == "Blob" {
        return Err("unsupported Blob field default".into());
    }
    let compact: String = literal.raw.chars().filter(|c| !c.is_whitespace()).collect();
    if literal.kind == "number"
        && ["NaN", "Infinity", "+Infinity", "-Infinity"].contains(&compact.as_str())
    {
        return Err("non-finite field default".into());
    }
    scalar_literal(effective, literal)
}

fn validate_struct(
    d: &Decl,
    rules: &BTreeMap<String, String>,
    named: &NamedTypes<'_>,
    class_name: &str,
    cpp_class_name: &str,
) -> Result<(), String> {
    if d.ty.is_some() || !d.params.is_empty() || d.throws.is_some() || d.children.is_empty() {
        return Err("unsupported struct".into());
    }
    let immutable = d.annotations.iter().any(|a| a.name == "Immutable");
    let mut kotlin_fields = BTreeSet::new();
    let mut cpp_fields = BTreeSet::new();
    struct Field {
        descriptor: String,
        cpp_type: (String, bool),
        defaulted: bool,
    }
    let mut fields = BTreeMap::new();
    let mut ordered = Vec::new();
    let mut ctors = Vec::new();
    for field in &d.children {
        if field.kind == "field_constructor" {
            plain(field, false)?;
            documentation(field, DocumentationKind::Plain)?;
            if !field.modifiers.is_empty()
                || !field.parents.is_empty()
                || field.ty.is_some()
                || !field.children.is_empty()
                || field.throws.is_some()
                || !field.return_docs.is_empty()
            {
                return Err("unsupported field constructor".into());
            }
            ctors.push(field);
            continue;
        }
        if field.descriptor.is_some() || !field.throws_docs.is_empty() {
            return Err("unsupported struct field".into());
        }
        let explicit = kotlin_override(field)?;
        documentation(field, DocumentationKind::Plain)?;
        if field.kind != "field"
            || !field.modifiers.is_empty()
            || !field.parents.is_empty()
            || !field.params.is_empty()
            || !field.children.is_empty()
            || field.throws.is_some()
            || !field.return_docs.is_empty()
        {
            return Err("unsupported struct field".into());
        }
        let t = field.ty.as_ref().ok_or("missing field type")?;
        let effective = effective_type(t, TypePosition::Field, named)?;
        validate_field_default(field, t, effective)?;
        let kotlin = match explicit {
            Some(n) => n,
            None => kotlin_name(rules, "field", &field.name, false)?,
        };
        let cpp = crate::template::native_cpp::cpp_rule_name(
            &BTreeMap::new(),
            "field",
            &field.name,
            false,
        )?;
        if kotlin == class_name || !kotlin_fields.insert(kotlin.clone()) {
            return Err(format!("colliding Kotlin struct field: {kotlin}"));
        }
        if !identifier(&field.name)
            || !safe_cpp_member(&cpp)
            || cpp == cpp_class_name
            || !cpp_fields.insert(cpp.clone())
        {
            return Err(format!("reserved or colliding C++ struct field: {cpp}"));
        }
        let descriptor = type_descriptor(t, effective, named)?;
        let cpp_type = (
            if effective.builtin {
                effective.name.clone()
            } else {
                t.resolved.clone().unwrap_or_default()
            },
            t.nullable,
        );
        let defaulted = t.nullable || field.literal.is_some();
        if fields
            .insert(
                field.name.as_str(),
                Field {
                    descriptor,
                    cpp_type,
                    defaulted,
                },
            )
            .is_some()
        {
            return Err("duplicate struct field".into());
        }
        ordered.push(field.name.as_str());
    }
    if ordered.is_empty() {
        return Err("struct requires fields".into());
    }
    let mut signatures = BTreeSet::new();
    let mut cpp_signatures = BTreeSet::new();
    let mut add_constructor = |names: &[&str]| -> Result<(), String> {
        let mut jvm = String::new();
        let mut cpp = Vec::new();
        let mut slots = 1usize;
        for name in names {
            let Field {
                descriptor,
                cpp_type,
                ..
            } = fields.get(name).ok_or("unknown constructor field")?;
            slots += if descriptor == "J" || descriptor == "D" {
                2
            } else {
                1
            };
            jvm.push_str(descriptor);
            cpp.push(cpp_type.clone());
        }
        if slots > 255 {
            return Err("JVM constructor parameter slot limit exceeded".into());
        }
        if !signatures.insert(jvm) {
            return Err("Kotlin constructor signature collision".into());
        }
        if !cpp_signatures.insert(cpp) {
            return Err("C++ constructor signature collision".into());
        }
        Ok(())
    };
    // Kotlin adds an all-fields overload to immutable structs when none
    // of the source constructors already takes every field.
    if ctors.is_empty() {
        let required: Vec<_> = ordered
            .iter()
            .copied()
            .filter(|n| !fields[n].defaulted)
            .collect();
        if required.len() != ordered.len() {
            add_constructor(&required)?;
        }
        if immutable || required.len() == ordered.len() {
            add_constructor(&ordered)?;
        }
    } else {
        let mut has_all = false;
        for ctor in ctors {
            let mut selected = BTreeSet::new();
            let mut names = Vec::new();
            for param in &ctor.params {
                plain(param, false)?;
                if !param.docs.is_empty()
                    || param.kind != "parameter"
                    || param.ty.is_some()
                    || !param.modifiers.is_empty()
                    || !param.parents.is_empty()
                    || !param.params.is_empty()
                    || !param.children.is_empty()
                    || param.throws.is_some()
                    || !param.return_docs.is_empty()
                {
                    return Err("unsupported field constructor parameter".into());
                }
                if !fields.contains_key(param.name.as_str()) {
                    return Err(format!("unknown constructor field: {}", param.name));
                }
                if !selected.insert(param.name.as_str()) {
                    return Err(format!("repeated constructor field: {}", param.name));
                }
                names.push(param.name.as_str());
            }
            for (name, field) in &fields {
                if !field.defaulted && !selected.contains(name) {
                    return Err(format!("missing required constructor field: {name}"));
                }
            }
            has_all |= names.len() == ordered.len();
            add_constructor(&names)?;
        }
        if immutable && !has_all {
            add_constructor(&ordered)?;
        }
    }
    Ok(())
}

fn safe_jni_parameter(name: &str) -> bool {
    // These names are used for generated JNI arguments, but are valid fields.
    safe_cpp_member(name)
        && !matches!(
            name,
            "nativeHandle" | "tag" | "_jenv" | "_jinstance" | "_result"
        )
}

fn safe_cpp_member(name: &str) -> bool {
    crate::cpp_generation::cpp_identifier(name)
        && !jni_parameter_macros::contains(name)
        && !constant_macro(name)
        && !name.starts_with("__")
        && !(name.starts_with('_') && name.as_bytes().get(1).is_some_and(u8::is_ascii_uppercase))
        && ![
            "int8_t", "uint8_t", "int16_t", "uint16_t", "int32_t", "uint32_t", "int64_t",
            "uint64_t",
        ]
        .contains(&name)
}
// Object-like macros from <cstdint> and <jni.h> are visible before the
// generated C++ class header in JNI translation units. Function-like macros
// (such as INT32_C) do not expand in a constant declaration.
fn constant_macro(s: &str) -> bool {
    if [
        "NULL",
        "BUFSIZ",
        "EOF",
        "FILENAME_MAX",
        "FOPEN_MAX",
        "TMP_MAX",
        "SEEK_CUR",
        "SEEK_DATA",
        "SEEK_END",
        "SEEK_HOLE",
        "SEEK_SET",
        "RENAME_EXCHANGE",
        "RENAME_NOREPLACE",
        "RENAME_WHITEOUT",
        "JNIIMPORT",
        "JNIEXPORT",
        "JNICALL",
        "JNI_FALSE",
        "JNI_TRUE",
        "JNI_VERSION_1_1",
        "JNI_VERSION_1_2",
        "JNI_VERSION_1_4",
        "JNI_VERSION_1_6",
        "JNI_VERSION_1_8",
        "JNI_VERSION_9",
        "JNI_VERSION_10",
        "JDK1_2",
        "JDK1_4",
        "JNI_OK",
        "JNI_ERR",
        "JNI_EDETACHED",
        "JNI_EVERSION",
        "JNI_ENOMEM",
        "JNI_EEXIST",
        "JNI_EINVAL",
        "JNI_COMMIT",
        "JNI_ABORT",
    ]
    .contains(&s)
    {
        return true;
    }
    let Some((base, suffix)) = s.rsplit_once('_') else {
        return false;
    };
    if !["MIN", "MAX", "WIDTH"].contains(&suffix) {
        return false;
    }
    if ["PTRDIFF", "SIG_ATOMIC", "WCHAR", "WINT"].contains(&base) {
        return true;
    }
    if base == "SIZE" {
        return suffix != "MIN";
    }
    let (unsigned, kind) = if let Some(rest) = base.strip_prefix("UINT") {
        (true, rest)
    } else if let Some(rest) = base.strip_prefix("INT") {
        (false, rest)
    } else {
        return false;
    };
    let width = kind
        .strip_prefix("_LEAST")
        .or_else(|| kind.strip_prefix("_FAST"))
        .unwrap_or(kind);
    (width == "MAX" || width == "PTR" || ["8", "16", "32", "64"].contains(&width))
        && !(unsigned && suffix == "MIN")
}
fn constant_name(s: &str) -> Result<String, String> {
    if !identifier(s) {
        return Err(format!("unsupported identifier {s:?}"));
    }
    let result =
        crate::template::native_cpp::cpp_rule_name(&BTreeMap::new(), "constant", s, false)?;
    if !identifier(&result) || reserved(&result) || constant_macro(&result) {
        return Err(format!("unsupported constant name {result:?}"));
    }
    Ok(result)
}
fn constant_literal(d: &Decl) -> Result<(), String> {
    let t = d.ty.as_ref().ok_or("missing constant type")?;
    validate_type(t, TypePosition::Constant)?;
    let l = d.literal.as_ref().ok_or("missing constant literal")?;
    scalar_literal(t, l)
}
fn scalar_literal(t: &TypeRef, l: &crate::Literal) -> Result<(), String> {
    if !l.children.is_empty() || l.name.is_some() {
        return Err("unsupported constant literal".into());
    }
    if t.name == "Boolean" {
        return if l.kind == "boolean" && ["true", "false"].contains(&l.raw.as_str()) {
            Ok(())
        } else {
            Err("invalid Boolean constant".into())
        };
    }
    if l.kind != "number" {
        return Err("unsupported constant literal".into());
    }
    let raw: String = l.raw.chars().filter(|c| !c.is_whitespace()).collect();
    let unsigned = raw.trim_start_matches(['+', '-']);
    let integer_part = unsigned.split(['.', 'e', 'E']).next().unwrap_or("");
    if integer_part.is_empty() || (integer_part.len() > 1 && integer_part.starts_with('0')) {
        return Err("unsupported numeric constant spelling".into());
    }
    if raw.contains('_') {
        return Err("numeric separators are unsupported in constants".into());
    }
    if ["Float", "Double"].contains(&t.name.as_str()) {
        if ["NaN", "Infinity", "+Infinity", "-Infinity"].contains(&raw.as_str()) {
            return Ok(());
        }
        // Integer Float literals become invalid C++ (for example 1f).
        if !raw.contains(['.', 'e', 'E']) {
            return Err("floating constant requires a decimal point or exponent".into());
        }
        let value: f64 = raw.parse().map_err(|_| "invalid floating constant")?;
        let significand = raw.split(['e', 'E']).next().unwrap_or("");
        let nonzero = significand.bytes().any(|c| (b'1'..=b'9').contains(&c));
        if !value.is_finite()
            || (value == 0.0 && nonzero)
            || (t.name == "Float"
                && (!(value as f32).is_finite() || (value as f32 == 0.0 && nonzero)))
        {
            return Err("floating constant out of range".into());
        }
        return Ok(());
    }
    let value: i128 = raw.parse().map_err(|_| "invalid integer constant")?;
    let (min, max) = match t.name.as_str() {
        "Byte" => (i8::MIN as i128, i8::MAX as i128),
        "UByte" => (0, u8::MAX as i128),
        "Short" => (i16::MIN as i128, i16::MAX as i128),
        "UShort" => (0, u16::MAX as i128),
        "Int" => (i32::MIN as i128, i32::MAX as i128),
        "UInt" => (0, u32::MAX as i128),
        "Long" => (i64::MIN as i128 + 1, i64::MAX as i128),
        "ULong" => (0, i64::MAX as i128),
        _ => return Err("invalid integer constant type".into()),
    };
    if value < min || value > max {
        return Err("integer constant out of range".into());
    }
    Ok(())
}
fn plain(d: &Decl, allow_kotlin_name: bool) -> Result<Option<String>, String> {
    if !d.throws_docs.is_empty() {
        return Err("unsupported API documentation".into());
    }
    if (!allow_kotlin_name && !d.annotations.is_empty()) || d.descriptor.is_some() {
        return Err("unsupported annotations or external binding".into());
    }
    if d.value.is_some() || d.literal.is_some() {
        return Err("unsupported default value".into());
    }
    kotlin_override(d)
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum DocumentationKind {
    Plain,
    Method,
    Property,
}

// Inspect source as well as parsed blocks: the adapter discards unknown and
// repeated blocks, so its graph alone cannot establish that no docs were lost.
fn documentation(
    d: &Decl,
    kind: DocumentationKind,
) -> Result<crate::cpp_adapter::docs::ParsedDocumentation, String> {
    use crate::cpp_adapter::docs::{parse_documentation, parse_inline, ParsedDocumentation};
    const PLATFORMS: [&str; 5] = ["Cpp", "Kotlin", "Java", "Swift", "Dart"];
    fn inspect_inline(mut text: &str) -> Result<(), String> {
        while let Some(index) = text.find(['@', '{', '}', '\\']) {
            text = &text[index..];
            if !text.starts_with("{@") {
                return Err("unsupported API documentation directive".into());
            }
            let (used, tags, value) = parse_inline(text)?;
            let mut unique = BTreeSet::new();
            if tags
                .iter()
                .any(|tag| !PLATFORMS.contains(&tag.as_str()) || !unique.insert(tag))
                || value.trim().is_empty()
                || text[..used].contains('\\')
            {
                return Err("unsupported inline documentation tag or body".into());
            }
            text = &text[used..];
        }
        Ok(())
    }
    fn inspect_paragraph(text: &str) -> Result<(), String> {
        let mut empty = false;
        for line in text.trim().lines() {
            let indent = line.bytes().take_while(|b| *b == b' ').count();
            let line = &line[indent..];
            if line.is_empty() {
                if empty {
                    return Err("unsupported API documentation spacing".into());
                }
                empty = true;
            } else {
                if indent >= 4
                    || line.starts_with(char::is_whitespace)
                    || line.starts_with(['-', '+', '='])
                {
                    return Err("unsupported API documentation markup or indentation".into());
                }
                let digits = line.bytes().take_while(u8::is_ascii_digit).count();
                if digits > 0
                    && matches!(line.as_bytes().get(digits), Some(b'.' | b')'))
                    && line
                        .as_bytes()
                        .get(digits + 1)
                        .is_none_or(u8::is_ascii_whitespace)
                {
                    return Err("unsupported API documentation list".into());
                }
                empty = false;
            }
        }
        Ok(())
    }
    // This deliberately uses prose boundaries, not CommonMark's delimiter
    // algorithm. Check sections before projection and projections afterwards:
    // a removed platform branch can otherwise join two invalid fragments.
    fn inspect_markup(text: &str) -> Result<(), String> {
        fn boundary(c: u8) -> bool {
            c == b' ' || (c.is_ascii_punctuation() && !matches!(c, b'*' | b'_' | b'`'))
        }
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let delimiter = bytes[i];
            if !matches!(delimiter, b'*' | b'_' | b'`') {
                i += 1;
                continue;
            }
            if i > 0 && bytes[i - 1] != b'\n' && !boundary(bytes[i - 1]) {
                return Err("unsupported API documentation markup".into());
            }
            let start = i;
            while i < bytes.len() && bytes[i] == delimiter {
                i += 1;
            }
            let width = i - start;
            if width > if delimiter == b'`' { 1 } else { 2 } {
                return Err("unsupported API documentation markup".into());
            }
            let payload = i;
            while i < bytes.len()
                && bytes[i] != b'\n'
                && if delimiter == b'`' {
                    bytes[i] != b'`'
                } else {
                    !matches!(bytes[i], b'*' | b'_' | b'`')
                }
            {
                i += 1;
            }
            if i == payload
                || i == bytes.len()
                || bytes[i] != delimiter
                || (delimiter != b'`' && (bytes[payload] == b' ' || bytes[i - 1] == b' '))
                || (delimiter == b'`' && bytes[payload..i].iter().all(|c| *c == b' '))
            {
                return Err("unsupported API documentation markup".into());
            }
            let closing = i;
            while i < bytes.len() && bytes[i] == delimiter {
                i += 1;
            }
            if i - closing != width || (i < bytes.len() && bytes[i] != b'\n' && !boundary(bytes[i]))
            {
                return Err("unsupported API documentation markup".into());
            }
        }
        Ok(())
    }
    fn inspect(
        docs: &[String],
        kind: DocumentationKind,
        parameters: &[Decl],
        allow_return: bool,
    ) -> Result<ParsedDocumentation, String> {
        let mut seen = BTreeSet::new();
        for token in docs {
            let body = if let Some(s) = token.strip_prefix("//") {
                s
            } else if let Some(s) = token.strip_prefix("/*").and_then(|s| s.strip_suffix("*/")) {
                s
            } else {
                return Err("invalid API documentation".into());
            };
            if body.contains("/*") || body.contains("*/") {
                return Err("unsafe API documentation delimiter".into());
            }
            let mut chars = body.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    continue;
                }
                if (c.is_whitespace() && !matches!(c, ' ' | '\n')) || (c.is_control() && c != '\n')
                {
                    return Err("unsupported API documentation whitespace".into());
                }
            }
            for line in body.lines() {
                let line = line.trim_start();
                if line.starts_with('@') {
                    let header = line.split_whitespace().next().unwrap_or("");
                    let allowed = match kind {
                        DocumentationKind::Plain => false,
                        DocumentationKind::Method => {
                            (header == "@return" && allow_return)
                                || header
                                    .strip_prefix("@param[")
                                    .and_then(|s| s.strip_suffix(']'))
                                    .is_some_and(|n| parameters.iter().any(|p| p.name == n))
                        }
                        DocumentationKind::Property => {
                            ["@value", "@description", "@get", "@set"].contains(&header)
                        }
                    };
                    if !allowed
                        || !seen.insert(header.to_owned())
                        || line[header.len()..].trim().is_empty()
                    {
                        return Err("unsupported or duplicate API documentation block".into());
                    }
                    inspect_inline(&line[header.len()..])?;
                } else {
                    inspect_inline(line)?;
                }
            }
        }
        let parsed = parse_documentation(docs)?;
        if kind == DocumentationKind::Property && !parsed.blocks.is_empty() {
            if !parsed.blocks.contains_key(&("value".into(), String::new())) {
                return Err("property documentation requires a value block".into());
            }
            if parsed
                .description
                .sections
                .iter()
                .any(|(_, text)| !text.trim().is_empty())
            {
                return Err("property documentation cannot combine prose and blocks".into());
            }
        }
        if parsed.blocks.values().any(|comment| {
            comment
                .sections
                .iter()
                .all(|(_, text)| text.trim().is_empty())
        }) {
            return Err("empty API documentation block".into());
        }
        for comment in std::iter::once(&parsed.description).chain(parsed.blocks.values()) {
            if comment.is_excluded {
                return Err("unsupported API documentation directive".into());
            }
            for (tag, text) in &comment.sections {
                if (!tag.is_empty() && !PLATFORMS.contains(&tag.as_str()))
                    || text.chars().any(|c| {
                        matches!(
                            c,
                            '[' | ']' | '<' | '>' | '\\' | '{' | '}' | '#' | '~' | '|' | '&'
                        ) || (c.is_control() && c != '\n')
                            || (c.is_whitespace() && !matches!(c, ' ' | '\n'))
                    })
                {
                    return Err("unsupported API documentation markup".into());
                }
                inspect_markup(text)?;
            }
            match comment.sections.as_slice() {
                [] => {}
                [(tag, text)] if tag.is_empty() => inspect_paragraph(text)?,
                _ => {
                    for platform in PLATFORMS {
                        let selected: String = comment
                            .sections
                            .iter()
                            .filter(|(tag, _)| tag.is_empty() || tag == platform)
                            .map(|(_, text)| text.as_str())
                            .collect();
                        inspect_markup(&selected)?;
                        inspect_paragraph(&selected)?;
                    }
                }
            }
        }
        Ok(parsed)
    }
    let nonvoid = d.ty.as_ref().is_some_and(|t| t.name != "Void");
    let parsed = inspect(&d.docs, kind, &d.params, nonvoid)?;
    inspect(&d.return_docs, DocumentationKind::Plain, &[], false)?;
    if kind != DocumentationKind::Method && !d.return_docs.is_empty() {
        return Err("unsupported API documentation".into());
    }
    if kind == DocumentationKind::Method && !nonvoid && !d.return_docs.is_empty() {
        return Err("unsupported void return documentation".into());
    }
    Ok(parsed)
}
pub fn validate(model: &Model, options: &Options) -> Result<(), String> {
    for file in &model.files {
        if file.contains_unsafe_quoted_identifiers {
            return Err(format!(
                "{}: Android/Kotlin: unsupported quoted identifier",
                file.path
            ));
        }
    }
    // load() returns a parsed model; resolve a private copy just as the C++
    // adapter does, leaving the caller's graph untouched.
    let mut resolved = model.clone();
    crate::resolve_cpp(&mut resolved)?;
    let model = &resolved;
    if options.schema != "gluecodium.android-kotlin.options" || options.version != 1 {
        return Err("unsupported Android/Kotlin options schema or version".into());
    }
    let rules = effective_rules(&options.name_rules)?;
    let default_rules = effective_rules(&BTreeMap::new())?;
    if options.kotlin_base_package.is_empty() {
        return Err("Kotlin base package cannot be empty".into());
    }
    for component in options
        .kotlin_base_package
        .iter()
        .chain(&options.kotlin_internal_package)
        .chain(&options.cpp_root_namespace)
        .chain(&options.cpp_internal_namespace)
    {
        if !identifier(component)
            || !crate::cpp_generation::cpp_identifier(component)
            || reserved(component)
            || !identifier(&component.replace('_', ""))
            || reserved(&component.replace('_', ""))
        {
            return Err(format!(
                "unsupported package or namespace component {component:?}"
            ));
        }
    }
    if model.files.is_empty() {
        return Err("no .lime input files found".into());
    }
    let base_package = options
        .kotlin_base_package
        .iter()
        .map(|component| component.replace('_', ""))
        .collect::<Vec<_>>()
        .join(".");
    let runtime_package = options
        .kotlin_base_package
        .iter()
        .chain(&options.kotlin_internal_package)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(".");
    let duration_package = format!("{runtime_package}.time");
    let mut package_paths = BTreeSet::new();
    insert_package_paths(&mut package_paths, &duration_package);
    let mut named = NamedTypes::new();
    for file in &model.files {
        let kotlin_package = format!("{base_package}.{}", file.package.replace('_', ""));
        for decl in &file.declarations {
            let kotlin_name = match kotlin_override(decl)? {
                Some(n) => n,
                None => kotlin_name(&rules, "type", &decl.name, false)?,
            };
            let key = format!("{}.{}", file.package, decl.name);
            if named
                .insert(
                    key,
                    NamedType {
                        decl,
                        kotlin_package: kotlin_package.clone(),
                        kotlin_name,
                    },
                )
                .is_some()
            {
                return Err("duplicate top-level declaration".into());
            }
        }
    }
    let mut constant_packages = BTreeSet::new();
    let mut blob_packages = BTreeSet::new();
    for file in model
        .files
        .iter()
        .filter(|file| !file.declarations.is_empty())
    {
        let package = format!("{base_package}.{}", file.package.replace('_', ""));
        insert_package_paths(&mut package_paths, &package);
        if file.declarations.iter().any(|d| {
            d.kind == "enum" || d.kind == "struct" || d.children.iter().any(|c| c.kind == "const")
        }) {
            constant_packages.insert(package);
        }
        if file.declarations.iter().any(|class| {
            (class.kind == "typealias"
                && class
                    .ty
                    .as_ref()
                    .is_some_and(|t| t.builtin && t.name == "Blob"))
                || class.children.iter().any(|member| {
                    (member.kind == "fun" || member.kind == "property" || member.kind == "field")
                        && (member.ty.as_ref().is_some_and(|t| {
                            effective_type(t, TypePosition::Property, &named).is_ok_and(
                                |effective| effective.builtin && effective.name == "Blob",
                            )
                        }) || member.params.iter().any(|p| {
                            p.ty.as_ref().is_some_and(|t| {
                                effective_type(t, TypePosition::Property, &named).is_ok_and(
                                    |effective| effective.builtin && effective.name == "Blob",
                                )
                            })
                        }))
                })
        }) {
            blob_packages.insert(format!("{base_package}.{}", file.package.replace('_', "")));
        }
    }
    // The templates attach @file:JvmName using the source type name. Reserve
    // those facade names alongside emitted types and package paths.
    let mut facades = BTreeSet::new();
    for n in named.values() {
        let facade = format!("{}.{}Extensions", n.kotlin_package, n.decl.name);
        if !facades.insert(facade.clone()) || package_paths.contains(&facade) {
            return Err(format!("Kotlin file facade name collision: {facade}"));
        }
    }
    let mut classes = BTreeSet::new();
    let mut output_paths = BTreeSet::new();
    for file in &model.files {
        if file.auxiliary {
            return Err("unsupported auxiliary input".into());
        }
        for component in file.package.split('.') {
            if !identifier(component)
                || !crate::cpp_generation::cpp_identifier(component)
                || reserved(component)
                || !identifier(&component.replace('_', ""))
                || reserved(&component.replace('_', ""))
            {
                return Err(format!("{}: unsupported package name", file.path));
            }
        }
        let normalized_package = file.package.replace('_', "");
        let api_package = format!("{base_package}.{normalized_package}");
        for class in &file.declarations {
            let mut check = || -> Result<(), String> {
                let explicit_class_name = plain(class, true)?;
                documentation(class, DocumentationKind::Plain)?;
                if !matches!(
                    class.kind.as_str(),
                    "class" | "enum" | "typealias" | "struct"
                ) || !class.modifiers.is_empty()
                    || !class.parents.is_empty()
                {
                    return Err(
                        "expected a top-level final class, enum, struct or type alias".into(),
                    );
                }
                let cpp_class_name = name(&class.name, true)?;
                if !crate::cpp_generation::cpp_identifier(&cpp_class_name) {
                    return Err(format!("invalid C++ class name: {cpp_class_name}"));
                }
                let class_name = match explicit_class_name {
                    Some(n) => n,
                    None => kotlin_name(&rules, "type", &class.name, false)?,
                };
                if [
                    "NativeBase",
                    "AbstractNativeList",
                    "Duration",
                    "Any",
                    "Unit",
                    "Byte",
                    "Short",
                    "Int",
                    "Long",
                    "Float",
                    "Double",
                    "Boolean",
                    "String",
                    "JvmName",
                    "JvmStatic",
                    "JvmSynthetic",
                    "Suppress",
                ]
                .contains(&class_name.as_str())
                {
                    return Err("reserved generated class name".into());
                }
                if class_name == "JvmField" && constant_packages.contains(&api_package) {
                    return Err("class name JvmField shadows the Kotlin annotation".into());
                }
                if class_name == "ByteArray" && blob_packages.contains(&api_package) {
                    return Err("class name ByteArray shadows the Kotlin Blob type".into());
                }
                let class_path = format!("{api_package}.{class_name}");
                if facades.contains(&class_path) {
                    return Err(format!("Kotlin file facade name collision: {class_path}"));
                }
                if package_paths.contains(&class_path) {
                    return Err(format!("Kotlin class conflicts with package: {class_path}"));
                }
                // A same-package class takes precedence over the implicit
                // Kotlin imports used in the unchanged common helpers.
                if (api_package == runtime_package
                    && [
                        "ArrayList",
                        "Collection",
                        "JvmField",
                        "MutableIterator",
                        "MutableList",
                        "MutableListIterator",
                        "MutableSet",
                        "NoSuchElementException",
                        "Throwable",
                        "UnsupportedOperationException",
                    ]
                    .contains(&class_name.as_str()))
                    || (api_package == duration_package
                        && ["ArithmeticException", "Comparable", "Throws", "java"]
                            .contains(&class_name.as_str()))
                {
                    return Err(format!(
                        "class name {class_name} shadows a Kotlin runtime type"
                    ));
                }
                let key = format!("{normalized_package}.{class_name}");
                if !classes.insert(key.clone()) {
                    return Err(format!("class name collision: {key}"));
                }
                let jni = format!("{}_{}", normalized_package.replace('.', "_"), class_name);
                if !output_paths.insert(jni.clone())
                    || !output_paths.insert(format!("{jni}__Conversion"))
                {
                    return Err("JNI output name collision".into());
                }
                if class.kind == "typealias" {
                    if !class.params.is_empty()
                        || !class.children.is_empty()
                        || class.throws.is_some()
                    {
                        return Err("unsupported type alias".into());
                    }
                    let target = class.ty.as_ref().ok_or("missing alias target")?;
                    if !target.builtin || target.nullable || target.name == "Void" {
                        return Err("alias target must be a non-null supported builtin".into());
                    }
                    validate_type(target, TypePosition::Property)?;
                    return Ok(());
                }
                if class.kind == "enum" {
                    if class_name == "Companion" {
                        return Err("reserved Kotlin enum name Companion".into());
                    }
                    validate_enum(class, &rules, &class_name, &cpp_class_name)?;
                    return Ok(());
                }
                // An imported declaration can shadow an implicit Kotlin type or
                // annotation in this particular generated class file.
                let mut referenced_types = BTreeMap::new();
                let mut uses_blob = false;
                for member in &class.children {
                    for t in member
                        .ty
                        .iter()
                        .chain(member.params.iter().filter_map(|p| p.ty.as_ref()))
                    {
                        if let Some(n) = t
                            .resolved
                            .as_ref()
                            .and_then(|r| named.get(r))
                            .filter(|n| n.decl.kind == "enum" || n.decl.kind == "struct")
                        {
                            let identity = t.resolved.as_ref().ok_or("unresolved type")?;
                            if n.kotlin_name == class_name
                                || referenced_types
                                    .insert(n.kotlin_name.as_str(), identity)
                                    .is_some_and(|previous| previous != identity)
                            {
                                return Err(format!(
                                    "colliding referenced type name: {}",
                                    n.kotlin_name
                                ));
                            }
                        }
                        uses_blob |= effective_type(t, TypePosition::Property, &named)
                            .is_ok_and(|effective| effective.builtin && effective.name == "Blob");
                    }
                }
                if uses_blob && referenced_types.contains_key("ByteArray") {
                    return Err("referenced type ByteArray shadows the Kotlin Blob type".into());
                }
                if (class.kind == "struct" || class.children.iter().any(|d| d.kind == "const"))
                    && referenced_types.contains_key("JvmField")
                {
                    return Err("referenced type JvmField shadows the Kotlin annotation".into());
                }
                if class.kind == "struct" {
                    validate_struct(class, &rules, &named, &class_name, &cpp_class_name)?;
                    return Ok(());
                }
                let mut methods = BTreeSet::new();
                let mut cpp_methods = BTreeSet::new();
                let mut accessor_names = BTreeSet::new();
                let mut cpp_accessors = BTreeSet::new();
                let mut constants = BTreeSet::new();
                let mut cpp_constants = BTreeSet::new();
                let mut source_member_names = BTreeSet::new();
                for member in &class.children {
                    let shares_source_name = !source_member_names.insert(member.name.as_str());
                    if member.kind == "property" {
                        plain(member, false)?;
                        let property_docs = documentation(member, DocumentationKind::Property)?;
                        if member.modifiers != ["static"] || member.throws.is_some() {
                            return Err("only static properties are supported".into());
                        }
                        let t = member.ty.as_ref().ok_or("missing property type")?;
                        effective_type(t, TypePosition::Property, &named)?;
                        if !identifier(&member.name) {
                            return Err("unsupported property name".into());
                        }
                        if !(member.children.is_empty()
                            || member.children.len() <= 2
                                && member.children[0].name == "get"
                                && (member.children.len() == 1 || member.children[1].name == "set"))
                        {
                            return Err("invalid property accessors".into());
                        }
                        let has_setter = member.children.is_empty() || member.children.len() == 2;
                        if !has_setter
                            && property_docs
                                .blocks
                                .contains_key(&("set".into(), String::new()))
                        {
                            return Err("setter documentation on read-only property".into());
                        }
                        for a in &member.children {
                            plain(a, true)?;
                            let attached = documentation(a, DocumentationKind::Plain)?;
                            if a.kind != "accessor"
                                || !a.modifiers.is_empty()
                                || a.ty.is_some()
                                || !a.params.is_empty()
                                || !a.children.is_empty()
                                || a.throws.is_some()
                            {
                                return Err("unsupported property accessor".into());
                            }
                            if property_docs
                                .blocks
                                .contains_key(&(a.name.clone(), String::new()))
                                && attached
                                    .description
                                    .sections
                                    .iter()
                                    .any(|(_, text)| !text.trim().is_empty())
                            {
                                return Err(format!("redundant {} documentation", a.name));
                            }
                        }
                        if has_setter {
                            let param_name = kotlin_name(&rules, "parameter", "value", false)?;
                            if !safe_jni_parameter(&param_name) {
                                return Err(format!(
                                    "reserved setter parameter name: {param_name}"
                                ));
                            }
                        }
                        for setter in [false, true] {
                            if setter && !has_setter {
                                continue;
                            }
                            let mode = if setter { "setter" } else { "getter" };
                            let boolean_getter = effective_type(t, TypePosition::Property, &named)?
                                .name
                                == "Boolean"
                                && !setter;
                            let explicit_name = member
                                .children
                                .iter()
                                .find(|a| a.name == if setter { "set" } else { "get" })
                                .map(kotlin_override)
                                .transpose()?
                                .flatten();
                            // With a suffixed property path the JVM Kotlin resolver
                            // falls back to `get`/`set`, but JNI uses the property name.
                            if shares_source_name && explicit_name.is_none() {
                                return Err(format!(
                                    "property source name collision for {} requires an explicit Kotlin {mode} name",
                                    member.name
                                ));
                            }
                            if let Some(n) = explicit_name
                                .as_deref()
                                .filter(|n| reserved_kotlin_function(n))
                            {
                                return Err(format!("reserved property accessor name: {n}"));
                            }
                            let n = match explicit_name {
                                Some(n) => n,
                                None => kotlin_name(&rules, mode, &member.name, boolean_getter)?,
                            };
                            if (reserved_kotlin_function(&n)
                                && n != kotlin_name(
                                    &default_rules,
                                    mode,
                                    &member.name,
                                    boolean_getter,
                                )?)
                                || !accessor_names.insert(n.clone())
                            {
                                return Err(format!("colliding property accessor: {n}"));
                            }
                            let cpp = crate::template::native_cpp::cpp_rule_name(
                                &BTreeMap::new(),
                                mode,
                                &member.name,
                                boolean_getter,
                            )?;
                            if !crate::cpp_generation::cpp_identifier(&cpp)
                                || !cpp_accessors.insert(cpp.clone())
                            {
                                return Err(format!("colliding C++ property accessor: {cpp}"));
                            }
                        }
                    } else if member.kind == "const" {
                        documentation(member, DocumentationKind::Plain)?;
                        if member.descriptor.is_some()
                            || !member.modifiers.is_empty()
                            || !member.params.is_empty()
                            || !member.children.is_empty()
                            || member.throws.is_some()
                            || !member.throws_docs.is_empty()
                        {
                            return Err("unsupported constant".into());
                        }
                        constant_literal(member)?;
                        let cpp_n = constant_name(&member.name)?;
                        let n = match kotlin_override(member)? {
                            Some(n) => n,
                            None => kotlin_name(&rules, "constant", &member.name, false)?,
                        };
                        if cpp_n == cpp_class_name
                            || !cpp_constants.insert(cpp_n)
                            || n == class_name
                            || !constants.insert(n.clone())
                        {
                            return Err(format!("colliding constant: {n}"));
                        }
                    }
                }
                // Special floating-point literals render as Float.NaN or
                // Double.POSITIVE_INFINITY in the same companion object.
                for member in &class.children {
                    if member.kind == "const" {
                        if let (Some(t), Some(l)) = (&member.ty, &member.literal) {
                            let raw: String =
                                l.raw.chars().filter(|c| !c.is_whitespace()).collect();
                            if ["Float", "Double"].contains(&t.name.as_str())
                                && ["NaN", "Infinity", "+Infinity", "-Infinity"]
                                    .contains(&raw.as_str())
                                && constants.contains(&t.name)
                            {
                                return Err(format!(
                                    "constant name shadows {} special values",
                                    t.name
                                ));
                            }
                        }
                    }
                }
                for method in &class.children {
                    if method.kind == "property" || method.kind == "const" {
                        continue;
                    }
                    let explicit_method_name = plain(method, true)?;
                    documentation(method, DocumentationKind::Method)?;
                    if method.kind != "fun"
                        || method.modifiers != ["static"]
                        || method.throws.is_some()
                    {
                        return Err("only non-throwing static functions are supported".into());
                    }
                    let method_name = match explicit_method_name {
                        Some(n) => n,
                        None => kotlin_name(&rules, "method", &method.name, false)?,
                    };
                    if reserved_kotlin_function(&method_name) {
                        return Err(format!("reserved function name: {method_name}"));
                    }
                    if accessor_names.contains(&method_name) || constants.contains(&method_name) {
                        return Err(format!(
                            "function name collides with property or constant: {method_name}"
                        ));
                    }
                    let cpp_method = crate::template::native_cpp::cpp_rule_name(
                        &BTreeMap::new(),
                        "method",
                        &method.name,
                        false,
                    )?;
                    if cpp_accessors.contains(&cpp_method)
                        || cpp_constants.contains(&cpp_method)
                        || !crate::cpp_generation::cpp_identifier(&cpp_method)
                    {
                        return Err(format!(
                            "reserved or colliding C++ function name: {cpp_method}"
                        ));
                    }
                    if let Some(t) = &method.ty {
                        effective_type(t, TypePosition::MethodReturn, &named)?;
                    }
                    let mut params = BTreeSet::new();
                    let mut cpp_params = BTreeSet::new();
                    let mut signature = String::new();
                    let mut slots = 1usize;
                    let mut cpp_signature = Vec::new();
                    for param in &method.params {
                        let explicit_param_name = plain(param, true)?;
                        documentation(param, DocumentationKind::Plain)?;
                        let param_name = match explicit_param_name {
                            Some(n) => n,
                            None => kotlin_name(&rules, "parameter", &param.name, false)?,
                        };
                        let param_type = param.ty.as_ref().ok_or("missing parameter type")?;
                        let effective =
                            effective_type(param_type, TypePosition::MethodParameter, &named)?;
                        let descriptor = type_descriptor(param_type, effective, &named)?;
                        let jni_type = if effective.builtin {
                            crate::template::native_android::jni_type(&descriptor)
                        } else {
                            "jobject"
                        };
                        // The JNI template prefixes every parameter name with `j`.
                        if jni_type
                            .strip_prefix('j')
                            .is_some_and(|name| params.contains(name))
                        {
                            return Err(format!(
                                "earlier JNI parameter shadows the {jni_type} typedef"
                            ));
                        }
                        if !safe_jni_parameter(&param_name) || !params.insert(param_name.clone()) {
                            return Err(format!(
                                "reserved or duplicate parameter name: {param_name}"
                            ));
                        }
                        let cpp_param = crate::template::native_cpp::cpp_rule_name(
                            &BTreeMap::new(),
                            "parameter",
                            &param.name,
                            false,
                        )?;
                        if !crate::cpp_generation::cpp_identifier(&cpp_param)
                            || !cpp_params.insert(cpp_param.clone())
                        {
                            return Err(format!(
                                "reserved or colliding C++ parameter name: {cpp_param}"
                            ));
                        }
                        slots += if descriptor == "J" || descriptor == "D" {
                            2
                        } else {
                            1
                        };
                        signature.push_str(&descriptor);
                        cpp_signature.push((
                            if effective.builtin {
                                effective.name.clone()
                            } else {
                                param_type.resolved.clone().unwrap_or_default()
                            },
                            param_type.nullable,
                        ));
                    }
                    if slots > 255 {
                        return Err("JVM function parameter slot limit exceeded".into());
                    }
                    if params.iter().any(|p| params.contains(&format!("j{p}"))) {
                        return Err("JNI parameter and local name collision".into());
                    }
                    if !methods.insert((method_name.clone(), signature)) {
                        return Err(format!(
                            "Kotlin function signature collision: {method_name}"
                        ));
                    }
                    if !cpp_methods.insert((cpp_method.clone(), cpp_signature)) {
                        return Err(format!("colliding C++ function signature: {cpp_method}"));
                    }
                }
                if constants.iter().any(|n| accessor_names.contains(n))
                    || cpp_constants.iter().any(|n| cpp_accessors.contains(n))
                {
                    return Err("constant name collides with property accessor".into());
                }
                Ok(())
            };
            check().map_err(|e| {
                format!(
                    "{}:{}:{}: Android/Kotlin: {e}",
                    file.path, class.span.line, class.span.column
                )
            })?;
        }
    }
    Ok(())
}

// Collect named dependencies through public members and struct fields.
fn android_named_dependencies(
    graph: &crate::template::Graph,
    element: &serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    use serde_json::Value;
    let get = |v: &Value, key: &str| {
        graph
            .property(v, key)?
            .ok_or_else(|| format!("missing {key}"))
    };
    let mut refs = Vec::new();
    let kind = element
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|id| graph.nodes.get(id))
        .ok_or("missing element")?
        .class
        .as_str();
    if kind.ends_with(".LimeStruct") {
        for field in get(element, "fields")?.as_array().ok_or("invalid fields")? {
            refs.push(get(field, "typeRef")?);
        }
    }
    for function in get(element, "functions")?
        .as_array()
        .ok_or("invalid functions")?
    {
        refs.push(get(&get(function, "returnType")?, "typeRef")?);
        for param in get(function, "parameters")?
            .as_array()
            .ok_or("invalid parameters")?
        {
            refs.push(get(param, "typeRef")?);
        }
    }
    for prop in get(element, "properties")?
        .as_array()
        .ok_or("invalid properties")?
    {
        refs.push(get(prop, "typeRef")?);
    }
    let mut result = BTreeMap::new();
    for reference in refs {
        let typ = get(&reference, "type")?;
        let id = typ
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid target")?;
        if graph
            .nodes
            .get(id)
            .ok_or("missing target")?
            .class
            .rsplit('.')
            .next()
            .is_some_and(|kind| matches!(kind, "LimeEnumeration" | "LimeStruct"))
        {
            result.insert(id.to_owned(), typ);
        }
    }
    Ok(result.into_values().collect())
}
struct AndroidNamedPath {
    raw_name: String,
    package: Vec<String>,
    jni_name: String,
    cpp_header: String,
}
fn android_named_path(
    graph: &crate::template::Graph,
    element: &serde_json::Value,
    options: &Options,
    rules: &BTreeMap<String, String>,
) -> Result<AndroidNamedPath, String> {
    use serde_json::Value;
    let path = graph
        .property(element, "path")?
        .ok_or("missing type path")?;
    let tail = graph.property(&path, "tail")?.ok_or("missing type name")?;
    let raw = tail
        .as_array()
        .and_then(|v| v.last())
        .and_then(Value::as_str)
        .ok_or("invalid type name")?
        .to_owned();
    let head = graph
        .property(&path, "head")?
        .ok_or("missing type package")?;
    let head: Vec<String> = head
        .as_array()
        .ok_or("invalid type package")?
        .iter()
        .map(|v| v.as_str().unwrap_or("").to_owned())
        .collect();
    let kotlin_name = crate::template::native_android::effective_class_name(graph, element, rules)?;
    let mut package = options.kotlin_base_package.clone();
    package.extend(head.clone());
    let package: Vec<String> = package.into_iter().map(|v| v.replace('_', "")).collect();
    let jni_name = format!("{}_{}", package.join("_"), kotlin_name);
    let mut cpp = options.cpp_root_namespace.clone();
    cpp.extend(head);
    cpp.push(name(&raw, true)?);
    Ok(AndroidNamedPath {
        raw_name: raw,
        package,
        jni_name,
        cpp_header: format!("{}.h", cpp.join("/")),
    })
}

// Nullable defaults are LimeValue$Null references. A missing default
// designates a required field. Keep the selected fields in parameter order
// for JNI construction and the omitted fields in declaration order for Kotlin.
fn derive_struct_constructors(graph: &mut crate::template::Graph, id: &str) -> Result<(), String> {
    use serde_json::{json, Value};
    let item = json!({"$ref": id});
    let fields = graph.property(&item, "fields")?.ok_or("missing fields")?;
    let fields = fields.as_array().ok_or("invalid fields")?;
    let mut initialized = Vec::new();
    let mut uninitialized = Vec::new();
    for field in fields {
        if graph
            .property(field, "defaultValue")?
            .ok_or("missing field default")?
            .is_null()
        {
            uninitialized.push(field.clone());
        } else {
            initialized.push(field.clone());
        }
    }
    let constructors = graph
        .property(&item, "fieldConstructors")?
        .ok_or("missing field constructors")?;
    let mut all_fields_constructor = Value::Null;
    for constructor in constructors
        .as_array()
        .ok_or("invalid field constructors")?
    {
        let refs = graph
            .property(constructor, "fieldRefs")?
            .ok_or("missing field refs")?;
        let mut selected = Vec::new();
        let mut selected_ids = BTreeSet::new();
        for field_ref in refs.as_array().ok_or("invalid field refs")? {
            let field = graph
                .property(field_ref, "element")?
                .ok_or("missing field")?;
            let field_id = field
                .get("$ref")
                .and_then(Value::as_str)
                .ok_or("invalid field reference")?;
            selected_ids.insert(field_id.to_owned());
            selected.push(field);
        }
        let mut omitted = Vec::new();
        for field in fields {
            let field_id = field
                .get("$ref")
                .and_then(Value::as_str)
                .ok_or("invalid struct field")?;
            if !selected_ids.contains(field_id) {
                omitted.push(field.clone());
            }
        }
        if omitted.is_empty() && all_fields_constructor.is_null() {
            all_fields_constructor = constructor.clone();
        }
        let constructor_id = constructor
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid constructor")?;
        let node = graph
            .nodes
            .get_mut(constructor_id)
            .ok_or("missing constructor")?;
        node.properties
            .insert("fields".into(), Value::Array(selected));
        node.properties
            .insert("omittedFields".into(), Value::Array(omitted));
        node.properties.insert("struct".into(), item.clone());
        node.properties.insert("thrownType".into(), Value::Null);
    }
    let node = graph.nodes.get_mut(id).ok_or("missing struct")?;
    node.properties
        .insert("initializedFields".into(), Value::Array(initialized));
    node.properties
        .insert("uninitializedFields".into(), Value::Array(uninitialized));
    node.properties
        .insert("allFieldsConstructor".into(), all_fields_constructor);
    Ok(())
}

/// Generate C++, Kotlin and JNI into memory before any filesystem writes.
pub fn generate(
    model: &Model,
    templates: impl AsRef<std::path::Path>,
    options: &Options,
) -> Result<Vec<crate::cpp_generation::GeneratedFile>, String> {
    use crate::{
        cpp_adapter,
        cpp_generation::{GeneratedFile, SourceSet},
        template::{self, native_android::Target, native_cpp::NativeCppConfig, Graph},
    };
    use serde_json::{json, Value};
    use std::path::PathBuf;
    validate(model, options)?;
    let rules = effective_rules(&options.name_rules)?;
    let cpp_options = cpp_adapter::Options {
        root_namespace: options.cpp_root_namespace.clone(),
        internal_namespace: options.cpp_internal_namespace.clone(),
        copyright_header: options.copyright_header.clone(),
        ..Default::default()
    };
    let job = cpp_adapter::build_job(model, &cpp_options)?;
    let mut files = crate::cpp_generation::generate(templates.as_ref(), &job)?;
    let mut graph = Graph::import_with_absences(
        job.get("snapshot"),
        job.get("property_overlays"),
        job.get("absent_properties"),
    )?;
    crate::cpp_generation::derive_enumerator_values(&mut graph)?;
    // Derive template properties on the canonical graph after validating the
    // supported declarations.
    let mut structs = Vec::new();
    for (id, node) in &mut graph.nodes {
        match node.class.rsplit('.').next().unwrap_or_default() {
            "LimeEnumeration" => {
                let enumerators = node
                    .properties
                    .get("enumerators")
                    .cloned()
                    .ok_or("missing enumerators")?;
                node.properties
                    .insert("uniqueEnumerators".into(), enumerators);
                node.properties.insert("aliasEnumerators".into(), json!([]));
            }
            "LimeEnumerator" => {
                node.properties.insert("isAlias".into(), json!(false));
            }
            "LimeClass" => {
                node.properties.insert("parentClass".into(), Value::Null);
                node.properties.insert("parentInterfaces".into(), json!([]));
                node.properties.insert("constructors".into(), json!([]));
                node.properties.insert("isNarrow".into(), json!(false));
            }
            "LimeStruct" => {
                structs.push(id.clone());
                node.properties.insert("constructors".into(), json!([]));
            }
            "LimeField" | "LimeTypeAlias" | "LimeConstant" => {}
            _ => continue,
        }
        // KotlinDocComment also serves accessors. These nodes have no enclosing property.
        node.properties.insert("property".into(), Value::Null);
    }
    for id in structs {
        derive_struct_constructors(&mut graph, &id)?;
    }
    let returns: Vec<_> = graph
        .nodes
        .iter()
        .filter(|(_, n)| n.class.ends_with(".LimeReturnType"))
        .map(|(id, _)| id.clone())
        .collect();
    for id in returns {
        let item = json!({"$ref":id});
        let reference = graph
            .property(&item, "typeRef")?
            .ok_or("missing return type")?;
        let basic = graph
            .property(&reference, "type")?
            .ok_or("missing return target")?;
        let basic_id = basic
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid return target")?;
        let is_basic = graph
            .nodes
            .get(basic_id)
            .ok_or("missing return target")?
            .class
            .ends_with(".LimeBasicType");
        let is_void = is_basic
            && graph
                .property(&basic, "typeId")?
                .and_then(|v| v.get("name").and_then(Value::as_str).map(str::to_owned))
                .as_deref()
                == Some("VOID")
            && graph
                .property(&reference, "isNullable")?
                .and_then(|v| v.as_bool())
                == Some(false);
        graph
            .nodes
            .get_mut(&id)
            .ok_or("missing return node")?
            .properties
            .insert("isVoid".into(), json!(is_void));
    }
    let root = graph.root.as_ref().ok_or("missing model root")?;
    let elements = graph
        .property(root, "topElements")?
        .ok_or("missing top elements")?
        .as_array()
        .ok_or("invalid top elements")?
        .clone();
    let config = NativeCppConfig {
        root_namespace: options.cpp_root_namespace.clone(),
        internal_namespace: options.cpp_internal_namespace.clone(),
        ..Default::default()
    };
    let mut renderer = template::PreparedRenderer::new(
        templates.as_ref(),
        graph.clone(),
        job.get("raw_comments"),
        config,
        json!(options.copyright_header),
        root,
    )?;
    let mut full_internal = options.kotlin_base_package.clone();
    full_internal.extend(options.kotlin_internal_package.clone());
    let push =
        |files: &mut Vec<GeneratedFile>, path: String, source_set: SourceSet, contents: String| {
            files.push(GeneratedFile {
                path: PathBuf::from(path),
                source_set,
                contents,
            })
        };
    renderer.set_android_target(
        Target::Kotlin,
        options.kotlin_base_package.clone(),
        rules.clone(),
    )?;
    let base_path = format!("android-kotlin/{}", full_internal.join("/"));
    for (template, path) in [
        ("KotlinNativeBase", "NativeBase.kt"),
        ("KotlinAbstractNativeList", "AbstractNativeList.kt"),
        ("KotlinDuration", "time/Duration.kt"),
    ] {
        let contents = renderer
            .render(&format!("kotlin/{template}"), json!(full_internal))
            .map_err(|e| format!("kotlin/{template}: {e}"))?;
        push(
            &mut files,
            format!("{base_path}/{path}"),
            SourceSet::COMMON,
            contents,
        );
    }
    for element in &elements {
        let id = element
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid element")?;
        let kind = graph
            .nodes
            .get(id)
            .ok_or("missing element")?
            .class
            .rsplit('.')
            .next()
            .unwrap_or("");
        let AndroidNamedPath {
            raw_name, package, ..
        } = android_named_path(&graph, element, options, &rules)?;
        let class_name =
            crate::template::native_android::effective_class_name(&graph, element, &rules)?;
        let mut imports = BTreeSet::new();
        if kind == "LimeClass" {
            let import_package: Vec<_> = full_internal
                .iter()
                .take_while(|s| s.chars().next().is_some_and(char::is_lowercase))
                .cloned()
                .collect();
            if import_package != package {
                imports.insert(format!("{}.NativeBase", full_internal.join(".")));
            }
        }
        if matches!(kind, "LimeClass" | "LimeStruct") {
            for dep in android_named_dependencies(&graph, element)? {
                let dep_package = android_named_path(&graph, &dep, options, &rules)?.package;
                if dep_package != package {
                    let dep_name = crate::template::native_android::effective_class_name(
                        &graph, &dep, &rules,
                    )?;
                    imports.insert(format!("{}.{dep_name}", dep_package.join(".")));
                }
            }
        }
        let content = match kind {
            "LimeClass" => "kotlin/KotlinClass",
            "LimeStruct" => "kotlin/KotlinStruct",
            "LimeEnumeration" => "kotlin/KotlinEnumeration",
            "LimeTypeAlias" => "kotlin/KotlinTypeAlias",
            _ => return Err(format!("unsupported element {kind}")),
        };
        let data = json!({"model":element,"modelName":raw_name,"contentTemplate":content,"package":package,"imports":imports,"optimizedLists":{},"optInAnnotationString":null,"internalApiAnnotation":null,"internalApiAnnotationClassPath":null,"noAttributes":false,"override":false,"isInterface":false,"isStructure":kind == "LimeStruct","isCached":false});
        let contents = renderer
            .render("kotlin/KotlinFile", data)
            .map_err(|e| format!("Kotlin {class_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/{}/{class_name}.kt", package.join("/")),
            SourceSet::MAIN,
            contents,
        );
    }
    renderer.set_android_target(
        Target::Jni,
        options.kotlin_base_package.clone(),
        rules.clone(),
    )?;
    let utility_data = json!({"internalNamespace":options.cpp_internal_namespace,"internalPackages":full_internal,"durationPackage":format!("{}/time",full_internal.join("/")),"platformName":"kotlin"});
    let utilities = [
        "CppProxyBase",
        "FieldAccessMethods",
        "JniBase",
        "JniCallbackErrorChecking",
        "JniCppConversionUtils",
        "JniJavaContainers",
        "BoxingConversionUtils",
        "JniClassCache",
        "JniNativeHandle",
        "JniWrapperCache",
        "JniExceptionThrower",
        "JniReference",
        "JniThrowNewException",
    ];
    for utility in utilities {
        for (suffix, ext) in [("Header", "h"), ("Implementation", "cpp")] {
            let template = format!("jni/utils/{utility}{suffix}");
            let contents = renderer
                .render(&template, utility_data.clone())
                .map_err(|e| format!("{template}: {e}"))?;
            push(
                &mut files,
                format!("android-kotlin/jni/{utility}.{ext}"),
                SourceSet::COMMON,
                contents,
            );
        }
    }
    for utility in [
        "JniCallJavaMethod",
        "ArrayConversionUtils",
        "JniTemplateMetainfo",
        "JniTypeId",
    ] {
        let template = format!("jni/utils/{utility}Header");
        let contents = renderer
            .render(&template, utility_data.clone())
            .map_err(|e| format!("{template}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{utility}.h"),
            SourceSet::COMMON,
            contents,
        );
    }
    let include = |s: String| json!({"fileName":s,"isSystem":false});
    for element in &elements {
        let id = element
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid element")?;
        let kind = graph
            .nodes
            .get(id)
            .ok_or("missing element")?
            .class
            .rsplit('.')
            .next()
            .unwrap_or("");
        if kind == "LimeTypeAlias" {
            continue;
        }
        let AndroidNamedPath {
            jni_name,
            cpp_header,
            ..
        } = android_named_path(&graph, element, options, &rules)?;
        let conversion = format!("{jni_name}__Conversion");
        if kind == "LimeEnumeration" {
            let mut data = json!({"enum":element,"includes":[include(cpp_header)],"internalNamespace":options.cpp_internal_namespace,"platformName":"kotlin"});
            let contents = renderer
                .render("jni/EnumConversionHeader", data.clone())
                .map_err(|e| format!("enum header {jni_name}: {e}"))?;
            push(
                &mut files,
                format!("android-kotlin/jni/{conversion}.h"),
                SourceSet::MAIN,
                contents,
            );
            data["includes"] = json!([include(format!("{conversion}.h"))]);
            let contents = renderer
                .render("jni/EnumConversionImplementation", data)
                .map_err(|e| format!("enum implementation {jni_name}: {e}"))?;
            push(
                &mut files,
                format!("android-kotlin/jni/{conversion}.cpp"),
                SourceSet::MAIN,
                contents,
            );
            continue;
        }
        let mut deps = Vec::new();
        for dep in android_named_dependencies(&graph, element)? {
            let dep_jni = android_named_path(&graph, &dep, options, &rules)?.jni_name;
            deps.push(format!("{dep_jni}__Conversion.h"));
        }
        deps.sort();
        deps.dedup();
        if kind == "LimeStruct" {
            let mut includes = vec![include(cpp_header)];
            includes.extend(deps.iter().map(|s| include(s.clone())));
            let mut data = json!({"struct":element,"includes":includes,"internalNamespace":options.cpp_internal_namespace,"platformName":"kotlin"});
            let contents = renderer
                .render("jni/StructConversionHeader", data.clone())
                .map_err(|e| format!("struct header {jni_name}: {e}"))?;
            push(
                &mut files,
                format!("android-kotlin/jni/{conversion}.h"),
                SourceSet::MAIN,
                contents,
            );
            data["includes"] = json!([include(format!("{conversion}.h"))]);
            let contents = renderer
                .render("jni/StructConversionImplementation", data)
                .map_err(|e| format!("struct implementation {jni_name}: {e}"))?;
            push(
                &mut files,
                format!("android-kotlin/jni/{conversion}.cpp"),
                SourceSet::MAIN,
                contents,
            );
            continue;
        }
        let mut data = json!({"container":element,"internalNamespace":options.cpp_internal_namespace,"platformName":"kotlin"});
        let contents = renderer
            .render("jni/Header", data.clone())
            .map_err(|e| format!("JNI header {jni_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{jni_name}.h"),
            SourceSet::MAIN,
            contents,
        );
        let mut includes = vec![format!("{jni_name}.h"), format!("{conversion}.h")];
        includes.extend(deps.iter().cloned());
        includes.sort();
        data["includes"] = json!(includes.into_iter().map(include).collect::<Vec<_>>());
        let contents = renderer
            .render("jni/Implementation", data)
            .map_err(|e| format!("JNI implementation {jni_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{jni_name}.cpp"),
            SourceSet::MAIN,
            contents,
        );
        let mut includes = vec![include(cpp_header)];
        includes.extend(deps.iter().map(|s| include(s.clone())));
        let mut data = json!({"model":element,"includes":includes,"basePackages":options.kotlin_base_package,"internalPackages":full_internal,"internalNamespace":options.cpp_internal_namespace,"descendantInterfaces":{},"platformName":"kotlin"});
        let contents = renderer
            .render("jni/InstanceConversionHeader", data.clone())
            .map_err(|e| format!("JNI conversion header {jni_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{conversion}.h"),
            SourceSet::MAIN,
            contents,
        );
        data["includes"] = json!([include(format!("{conversion}.h"))]);
        let contents = renderer
            .render("jni/InstanceConversionImplementation", data)
            .map_err(|e| format!("JNI conversion implementation {jni_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{conversion}.cpp"),
            SourceSet::MAIN,
            contents,
        );
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::{validate, Options};
    use crate::{parse, Model};

    fn check(source: &str) -> Result<(), String> {
        let text = format!("package sample\n{source}\n");
        check_file(&text)
    }

    fn check_file(text: &str) -> Result<(), String> {
        let model = Model {
            schema_version: 1,
            files: vec![parse("test.lime", text, false)?],
        };
        validate(&model, &Options::default())
    }

    fn check_sources(sources: &[&str], options: &Options) -> Result<(), String> {
        let model = Model {
            schema_version: 1,
            files: sources
                .iter()
                .enumerate()
                .map(|(i, source)| parse(&format!("{i}.lime"), source, false))
                .collect::<Result<_, _>>()?,
        };
        validate(&model, options)
    }

    #[test]
    fn structs_accept_supported_fields_and_class_api_uses() {
        let types = r#"package sample.geo
            typealias Count = UInt
            enum Zone { first, second = 3 }
            @Kotlin("Location") struct Coords {
                x_value: Double
                y: Double
                is_valid: Boolean
                name: String
                image: Blob?
                tag: Int
                num: Count
                current: Zone?
            }
            struct Optional { x: Int?
 y: Zone? }
        "#;
        let usage = r#"package app.service
            import sample.geo.Coords
            class Mapper {
                static fun adapt(input: Coords): Coords
                static fun adapt(count: Int): Coords?
                static property last: Coords?
            }
        "#;
        check_sources(&[types, usage], &Options::default()).unwrap();
    }

    #[test]
    fn struct_defaults_constructors_and_immutable_are_guarded() {
        for source in [
            r#"typealias Count = UInt
            @Kotlin("Window") @Immutable struct Span {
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
                limit: Count = 4294967295
                note: String? = null
                num: Int? = 4
                field constructor()
                field constructor(limit, selected)
            }"#,
            "@Immutable struct S { a: Int b: String = \"hi\" }",
            "struct S { x: Int? = null b: Boolean? = true d: Double? = 1.5 }",
            "typealias Num = Long\nstruct S { n: Num? = 2 }",
            "struct S { a: Int = 1 b: String = \"\" field constructor() }",
        ] {
            check(source).unwrap_or_else(|e| panic!("rejected {source}: {e}"));
        }
        for source in [
            "struct S { a: Int b: Int = 1 field constructor(b) }",
            "struct S { a: Int field constructor(a, a) }",
            "struct S { a: Int field constructor(a, missing) }",
            "struct S { a: Int = 1 b: Int = 2 field constructor(a) field constructor(b) }",
            "struct S { a: UByte = 1 b: Short = 2 field constructor(a) field constructor(b) }",
            "typealias Num = Int\nstruct S { a: Num = 1 b: Int = 2 field constructor(a) field constructor(b) }",
            "@Immutable struct S { a: Int = 1 b: Int = 2 field constructor(b, a) field constructor(a, b) }",
            "struct S { a: Int = null }",
            "struct S { a: Int = 2147483648 }",
            "struct S { a: UInt = -1 }",
            "struct S { a: Float = NaN }",
            "struct S { a: Float = 1 }",
            "struct S { a: String = \"hello\\\\world\" }",
            "struct S { a: String = \"$value\" }",
            "struct S { a: Blob = [1] }",
            "enum E { a } struct S { a: E = E.a }",
            "@Immutable @Immutable struct S { a: Int }",
            "@Immutable class C {}",
            "struct S { a: Int field constructor(@Kotlin(\"b\") a) }",
        ] {
            assert!(check(source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn explicit_struct_constructor_slot_limit_uses_order_and_nullable_descriptors() {
        let fields = |count: usize, ty: &str| -> String {
            (0..count).map(|i| format!("f{i}: {ty} = null\n")).collect()
        };
        let args = |count: usize| -> String {
            (0..count)
                .map(|i| format!("f{i}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        check(&format!(
            "struct S {{ {} field constructor({}) }}",
            fields(254, "Double?"),
            args(254)
        ))
        .unwrap();
        assert!(check(&format!(
            "struct S {{ {} field constructor({}) }}",
            fields(255, "Double?"),
            args(255)
        ))
        .is_err());
        let wide = |count: usize| -> String {
            (0..count)
                .map(|i| format!("f{i}: Double = 1.0\n"))
                .collect()
        };
        check(&format!(
            "struct S {{ {} field constructor({}) }}",
            wide(127),
            args(127)
        ))
        .unwrap();
        assert!(check(&format!(
            "struct S {{ {} field constructor({}) }}",
            wide(128),
            args(128)
        ))
        .is_err());
    }

    #[test]
    fn structs_reject_unsupported_fields_shapes_and_collisions() {
        for source in [
            "struct Empty {}",
            "struct S { x: Int\nstatic fun f() }",
            "struct S { x: Int\nconstructor() }",
            "struct S { x: Void }",
            "struct S { x: Int\nx: Int }",
            "struct S { x_value: Int\nxValue: Int }",
            "struct S { @Kotlin(\"same\") a: Int\n@Kotlin(\"same\") b: Int }",
            "struct S { @Kotlin(\"S\") s: Int }",
            "struct A { x: Int }\nstruct B { a: A }",
            "struct S { x: Int }\nclass C { static fun f(v: S)\nstatic fun f(v: S?) }",
            "class JvmField {}\nstruct S { x: Int }",
            "class ByteArray {}\nstruct S { b: Blob }",
        ] {
            assert!(check(source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn struct_constructor_jvm_slot_limit_counts_wide_and_nullable_types() {
        let fields = |count: usize, ty: &str| -> String {
            (0..count).map(|i| format!("f{i}: {ty}\n")).collect()
        };
        check(&format!("struct S {{ {} }}", fields(127, "Double"))).unwrap();
        assert!(check(&format!("struct S {{ {} }}", fields(128, "Double"))).is_err());
        check(&format!("struct S {{ {} }}", fields(254, "Double?"))).unwrap();
        check(&format!("struct S {{ {} }}", fields(255, "Double?"))).unwrap();
    }

    #[test]
    fn named_types_resolve_across_packages_and_accept_supported_values() {
        let types = r#"package transport.ty_pes
            typealias Switch = Boolean
            typealias Metric = Int
            typealias Buffer = Blob
            @Kotlin("Hue") enum Color { @Kotlin("scarlet") red = -2, green, blue = 9 }
        "#;
        let usage = r#"package app.view
            import transport.ty_pes.Switch
            import transport.ty_pes.Metric
            import transport.ty_pes.Buffer
            import transport.ty_pes.Color
            class Widget {
                static property pending: Switch?
                static property primary: Color?
                static fun setTone(color: Color, buffer: Buffer?): Metric
                static fun setTone(code: Metric, buffer: Buffer?): Color
            }
        "#;
        check_sources(&[types, usage], &Options::default()).unwrap();
        let mut options = Options::default();
        options
            .name_rules
            .insert("enumerator".into(), "lowerCamelCase".into());
        options
            .name_rules
            .insert("type.suffix".into(), "Type".into());
        check_sources(&[types, usage], &options).unwrap();
    }

    #[test]
    fn named_type_guards_reject_unsupported_shapes_and_collisions() {
        for source in [
            "typealias A = Int?",
            "typealias A = Int\ntypealias B = A",
            "enum E { one }\ntypealias A = E",
            "typealias A = Void",
            "enum E { one = 1, two = 1 }",
            "enum E { one = 2147483648 }",
            "enum E { one = 2147483647, two }",
            "enum E { one = -2147483649 }",
            "enum E { one, @Kotlin(\"ONE\") other }",
            "enum E { one = 1, two = one }",
            "class JvmField {}\nenum E { one }",
            "class ByteArray {}\ntypealias Data = Blob",
            "typealias A = Int\nclass C { static fun f(v: A)\nstatic fun f(v: UShort) }",
            "typealias A = Boolean\nclass C { static property ready: A\nstatic fun isReady() }",
            "enum E { a }\nclass C { static fun f(v: E)\nstatic fun f(v: E?) }",
        ] {
            assert!(
                check_sources(&[&format!("package p\n{source}")], &Options::default()).is_err(),
                "accepted {source}"
            );
        }
        check_sources(
            &["package p\nenum E { a = -2147483648, b = 2147483647 }"],
            &Options::default(),
        )
        .unwrap();
    }

    #[test]
    fn enum_names_cannot_shadow_generated_kotlin_members() {
        for source in [
            "@Kotlin(\"Companion\") enum E { a }",
            "enum companion { a }",
            "enum E { @Kotlin(\"name\") a }",
            "enum E { @Kotlin(\"ordinal\") a }",
            "enum E { @Kotlin(\"JvmField\") a }",
        ] {
            let failure =
                check_sources(&[&format!("package p\n{source}")], &Options::default()).unwrap_err();
            assert!(failure.contains("enum"), "unexpected failure: {failure}");
        }
        for (rule, entry) in [
            ("lowerCamelCase", "name"),
            ("lowerCamelCase", "ordinal"),
            ("UpperCamelCase", "jvm_field"),
        ] {
            let mut options = Options::default();
            options.name_rules.insert("enumerator".into(), rule.into());
            let failure = check_sources(&[&format!("package p\nenum E {{ {entry} }}")], &options)
                .unwrap_err();
            assert!(
                failure.contains("enumerator"),
                "unexpected failure: {failure}"
            );
        }
        let mut options = Options::default();
        options
            .name_rules
            .insert("type".into(), "UpperCamelCase".into());
        let failure = check_sources(&["package p\nenum companion { a }"], &options).unwrap_err();
        assert!(failure.contains("Companion"), "{failure}");
    }

    #[test]
    fn imported_names_cannot_shadow_blob_or_jvm_field() {
        for (types, usage, error) in [
            ("package types\nenum ByteArray { a }", "package usecase\nimport types.ByteArray\nclass C { static fun f(x: ByteArray, b: Blob) }", "ByteArray"),
            ("package types\nenum JvmField { a }", "package usecase\nimport types.JvmField\nclass C { const X: Int = 1\n static fun f(x: JvmField) }", "JvmField"),
        ] {
            let failure = check_sources(&[types, usage], &Options::default()).unwrap_err();
            assert!(failure.contains(error), "unexpected failure: {failure}");
        }
    }

    #[test]
    fn enum_imports_and_file_facades_have_unique_names() {
        let one = "package one\nenum Tone { a }";
        let two = "package two\nenum Tone { b }";
        let usage = "package usecase\nclass C { static fun f(x: one.Tone, y: two.Tone) }";
        let failure = check_sources(&[one, two, usage], &Options::default()).unwrap_err();
        assert!(failure.contains("colliding referenced type"), "{failure}");
        let usage = "package usecase\nclass Tone { static fun f(x: one.Tone) }";
        let failure = check_sources(&[one, usage], &Options::default()).unwrap_err();
        assert!(failure.contains("colliding referenced type"), "{failure}");
        let failure = check_sources(
            &["package p\ntypealias Foo = Int\nclass FooExtensions {}"],
            &Options::default(),
        )
        .unwrap_err();
        assert!(failure.contains("facade"), "{failure}");
        let failure = check_sources(
            &[
                "package p\ntypealias Foo = Int",
                "package p.FooExtensions\nclass C {}",
            ],
            &Options::default(),
        )
        .unwrap_err();
        assert!(failure.contains("facade"), "{failure}");
        check_sources(&["package p\nenum A { x }\nenum B { y }\nclass C { static fun f(x: A)\n static fun f(x: B) }"], &Options::default()).unwrap();
    }

    #[test]
    fn quoted_source_names_keep_existing_validation_and_metadata_rules() {
        let source = r#"package `sample`.`quoted`
class `class` {
    @Kotlin("do_read") static fun `fun`(@Kotlin("value_arg") `null`: Int): Int
    @Kotlin("do_read") static fun `fun`(@Kotlin("value_arg") `null`: Long): Long
    static property `property`: Int
    const `const`: Int = 7
}"#;
        check_file(source).unwrap();
        for source in [
            "package `sample.quoted`\nclass A {}",
            "package sample\nimport `sample.other`\nclass A {}",
            "package sample\nclass `_Name` {}",
            "package sample\nclass `Bad Name` {}",
            "package sample\nclass `Éclair` {}",
            "package sample\nclass `a-b` {}",
            "package sample\n@`Kotlin`(\"Renamed\") class A {}",
            "package sample\n@Kotlin(`Name`=\"Renamed\") class A {}",
            "package sample\nclass A { static fun f(value: `Int`): Int }",
            "package sample\nclass A { @Kotlin(\"class\") static fun `fun`() }",
            "package sample\nclass A { static fun `delete`() }",
            "package sample\nclass A { static fun f(`a`: Int, `ja`: Int) }",
            "package sample\nclass A { @Kotlin(\"same\") static fun `a`(v: UByte) @Kotlin(\"same\") static fun `b`(v: Short) }",
        ] {
            assert!(check_file(source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn quoted_token_provenance_is_not_serialized() {
        let file = parse("test.lime", "package `sample.quoted`\nclass A {}", false).unwrap();
        assert!(file.contains_quoted_identifiers);
        assert!(file.contains_unsafe_quoted_identifiers);
        let json = serde_json::to_value(&file).unwrap();
        assert!(json.get("contains_quoted_identifiers").is_none());
        assert!(json.get("contains_unsafe_quoted_identifiers").is_none());
        let safe = parse("test.lime", "package `sample`.`quoted`\nclass A {}", false).unwrap();
        assert!(safe.contains_quoted_identifiers);
        assert!(!safe.contains_unsafe_quoted_identifiers);
        assert_eq!(safe.package, file.package);
    }

    #[test]
    fn explicit_names_guard_kotlin_jni_and_original_cpp_names() {
        check(r#"@Kotlin("Renamed_Api") class A {
            @Kotlin(Name="NewValue") const old_value: UInt = 2
            @Kotlin("renamed") static fun old(@Kotlin("public_arg") arg: Int): Int
            static property flag: Boolean { @Kotlin("read_flag") get @Kotlin(Name="write_flag") set }
        }"#).unwrap();
        for source in [
            r#"@Kotlin("same") class A {} @Kotlin("same") class B {}"#,
            r#"@Kotlin("A__Conversion") class A {} @Kotlin("A") class B {}"#,
            r#"class A { @Kotlin("same") static fun a(v: UByte) @Kotlin("same") static fun b(v: Short) }"#,
            r#"class A { static property p: Int { @Kotlin("same") get } @Kotlin("same") static fun f(v: Int) }"#,
            r#"class A { static fun f(@Kotlin("decltype") p: Int) }"#,
            r#"class A { static fun f(@Kotlin("JNI_OK") p: Int) }"#,
            r#"class A { static fun f(@Kotlin("NULL") p: Int) }"#,
            r#"class A { static fun f(@Kotlin("EOF") p: Int) }"#,
            r#"class A { static fun f(@Kotlin("a") p: Int, @Kotlin("ja") q: Int) }"#,
            r#"class A { @Kotlin("Float") const value: Int = 1 const special: Float = NaN }"#,
            r#"@Kotlin("class") class A {}"#,
            r#"@Kotlin("a/b") class A {}"#,
            r#"@Kotlin(Name=["Foo"]) class A {}"#,
            r#"@Kotlin(Name="Foo", Other="bar") class A {}"#,
            r#"class A { @Kotlin("ignored") static property p: Int }"#,
        ] {
            assert!(check(source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn overload_signatures_use_emitted_names_and_ordered_widened_types() {
        check("class A { static fun do_work(): Int static fun doWork(a: UInt, b: Boolean): Int static fun do_work(a: Boolean, b: UInt): Int }\nclass B { static fun doWork(): Int }").unwrap();
        for (left, right) in [
            ("Short", "UByte"),
            ("Int", "UShort"),
            ("Long", "UInt"),
            ("ULong", "UInt"),
            ("Long", "ULong"),
        ] {
            let source = format!("class A {{ static fun do_work(a: {left}): Int static fun doWork(a: {right}): Double }}");
            assert!(
                check(&source).unwrap_err().contains("collision"),
                "{source}"
            );
        }
    }

    #[test]
    fn property_accessors_reject_jni_name_sharing() {
        check("class A { static property ready: Boolean\nstatic property count: Int { get }\nstatic fun get_count_other(): Int }").unwrap();
        for members in [
            "static property ready: Boolean\nstatic fun is_ready(value: Int): Int",
            "static property ready: Boolean\nstatic property Ready: Int",
            "static property count: Int { get }\nstatic fun get_count(value: Int): Int",
            "static property class: Int { get }",
            "const same_name: Int = 1\nconst sameName: Int = 2",
        ] {
            let source = format!("class A {{\n{members}\n}}");
            assert!(check(&source).is_err(), "accepted {source}");
        }
        assert!(check("class JvmField {}\nclass A { const x: Int = 1\n}").is_err());
        check("class JvmField {}\nclass A { static fun f() }").unwrap();
    }

    #[test]
    fn shadowed_property_needs_explicit_accessor_names() {
        check("class A { static property flag: Boolean\nstatic fun flag() }").unwrap();
        check(
            r#"class A {
            static fun flag()
            static property flag: Boolean {
                @Kotlin("readFlag") get
                @Kotlin("writeFlag") set
            }
        }"#,
        )
        .unwrap();
        check(
            r#"class A {
            const flag: Int = 1
            static property flag: Boolean { @Kotlin("readFlag") get }
        }"#,
        )
        .unwrap();
        for source in [
            "class A {\nstatic fun flag()\nstatic property flag: Boolean\n}",
            "class A {\nconst flag: Int = 1\nstatic property flag: Boolean { get }\n}",
            r#"class A {
                static fun flag()
                static property flag: Boolean { @Kotlin("readFlag") get set }
            }"#,
        ] {
            assert!(
                check(source)
                    .unwrap_err()
                    .contains("property source name collision"),
                "{source}"
            );
        }
    }

    #[test]
    fn constants_reject_macros_visible_in_generated_cpp() {
        use super::constant_macro;
        for n in [
            "INT32_MAX",
            "INT_FAST16_MIN",
            "UINT_LEAST64_MAX",
            "UINTPTR_MAX",
            "SIZE_MAX",
            "WCHAR_MIN",
            "INT8_WIDTH",
            "JNI_OK",
            "JNIEXPORT",
            "NULL",
        ] {
            assert!(constant_macro(n), "missed {n}");
        }
        for n in [
            "INT32_C",
            "UINT8_MIN",
            "INT128_MAX",
            "PRIU32",
            "INT32_MAXIMUM",
            "COUNT",
        ] {
            assert!(!constant_macro(n), "overbroad rejection {n}");
        }
        assert!(check("class A {\nconst int32_max: Int = 1\n}").is_err());
        assert!(check("class A {\nconst jni_ok: Int = 1\n}").is_err());
        assert!(check("class A {\nconst eof: Int = 1\n}").is_err());
        check("class A {\nconst int32_maximum: Int = 1\n}").unwrap();
    }

    #[test]
    fn primitive_constants_guard_kotlin_and_cpp_literal_ranges() {
        check("class A { const uint: UInt = 4294967295\nconst ulong: ULong = 9223372036854775807\nconst nan: Float = NaN\nconst inf: Double = -Infinity\nconst n: Float = 1.25\n}").unwrap();
        for constant in [
            "const n: ULong = 18446744073709551615",
            "const n: Long = -9223372036854775808",
            "const n: UByte = 256",
            "const n: Double = 01.0",
            "const n: Double = .5",
            "const n: Float = 1",
            "const n: Float = 1e-100",
            "const n: Int = 1_000",
            "const n: Boolean = 1",
            "const n: Float = 1e100",
        ] {
            let source = format!("class A {{\n{constant}\n}}");
            assert!(check(&source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn plain_documentation_checks_source_before_adapter_drops_blocks() {
        check("// Class prose.\nclass A {\n// Method prose.\n// @param[value] Input.\n//   Continued.\n// @return Result.\nstatic fun test(value: Int): Int\n}").unwrap();
        check("/* First line.\r\nSecond line. */\nclass A {}").unwrap();
        check("// {@Kotlin target}\nclass A {}").unwrap();
        check("// **bold**\nclass A {}").unwrap();
        for doc in [
            "// See [reference].",
            "// unsafe */ delimiter",
            "// Text.\u{85}",
            "/* Text.\rLost. */",
            "// @param[missing] Lost.",
            "// @return First.\n// @return Second.",
            "// @param[value]\n// @return Result.",
            "// @return\n// Result.",
            "// @throws Lost.",
            "// First.\n// 1.\n// Second.",
            "// First.\n//     code",
        ] {
            let source = format!("class A {{\n{doc}\nstatic fun test(value: Int): Int\n}}");
            assert!(check(&source).is_err(), "accepted {doc:?}");
        }
        assert!(check("// @return Lost.\nclass A {}").is_err());
        assert!(check("class A {\n// @return Lost.\nstatic fun test()\n}").is_err());
    }

    #[test]
    fn structured_property_documentation_is_bounded_and_conflict_free() {
        for source in [
            "class A {\n// @value Value.\nstatic property p: Int\n}",
            "class A {\n/* @value Value.\r\n Continued.\r\n @description Details.\r\n @get Reads.\r\n @set Writes. */\nstatic property p: Boolean\n}",
            "class A {\n// @value Value.\n// @get Reads.\nstatic property p: Int { get }\n}",
            "class A {\n// @value Value.\nstatic property p: Int {\n// Reads.\nget\n// Writes.\nset\n}\n}",
            "class A {\n// Ordinary prose.\nstatic property p: Int {\n// Reads.\nget\n}\n}",
            "class A {\n// @value Value.\n// @description {@Kotlin text}\nstatic property p: Int\n}",
            "class A {\n// @value **bold**\nstatic property p: Int\n}",
        ] {
            check(source).unwrap_or_else(|e| panic!("rejected {source:?}: {e}"));
        }
        for doc in [
            "// @description Details.",
            "// @get Reads.",
            "// @value Value.\n// @value Again.",
            "// @value Value.\n// @get Reads.\n// @get Again.",
            "// @value Value.\n// @unknown Text.",
            "// @value[arg] Value.",
            "// @value\n// Continuation.",
            "// @value Value.\n// @set",
            "// Prose.\n// @value Value.",
            "// @value Value. @get Reads.",
            "// @value See [reference].",
            "// @value Text.\n//     indented",
            "// @value Text.\n// @get Reads.\u{85}",
            "// @value Text.\n// @set unsafe */ delimiter",
        ] {
            let source = format!("class A {{\n{doc}\nstatic property p: Int\n}}");
            assert!(check(&source).is_err(), "accepted {doc:?}");
        }
        for source in [
            "class A {\n// @value Value.\n// @set Writes.\nstatic property p: Int { get }\n}",
            "class A {\n// @value Value.\n// @get Reads.\nstatic property p: Int {\n// Own getter.\nget\n}\n}",
            "class A {\n// @value Value.\n// @set Writes.\nstatic property p: Int {\nget\n// Own setter.\nset\n}\n}",
            "class A {\nstatic property p: Int {\n// @get Reads.\nget\n}\n}",
        ] {
            assert!(check(source).is_err(), "accepted {source:?}");
        }
    }

    #[test]
    fn inline_platform_documentation_has_bounded_source_and_projections() {
        for doc in [
            "{@Cpp C} {@Kotlin K} {@Java J} {@Swift S} {@Dart D}",
            "Common {@Cpp @Kotlin both}{@Kotlin next} end",
            "Common{@Cpp  Cpp prose.}{@Kotlin  Kotlin prose.}",
            "{@Java ignored}",
            "{@Java **bold**}",
            "{@Cpp cpp}\n// {@Kotlin kotlin}",
        ] {
            let source = format!("// {doc}\nclass A {{\n// @return {doc}\nstatic fun f(): Int\n}}");
            check(&source).unwrap_or_else(|e| panic!("rejected {doc:?}: {e}"));
        }
        for doc in [
            "{@cpp text}",
            "{@Unknown text}",
            "{@Cpp @Cpp text}",
            "{@Cpp  @Kotlin text}",
            "{@Cpp @Kotlin  }",
            "{@Cpp }",
            "{@Cpp text",
            "{@Cpp {@Kotlin text}}",
            "{@Cpp text\\.}",
            "{@Cpp\n// text}",
            "{@Swift [reference]}",
            "{@Java - list}",
            "{@Dart unsafe */ text}",
            "{@Java text @return nope}",
            "1.{@Kotlin x} ",
            "First\n// {@Kotlin ignored}\n// \n// \n// End",
            "First\n//  {@Kotlin ignored}   code",
        ] {
            let source = format!("// {doc}\nclass A {{}}");
            assert!(check(&source).is_err(), "accepted {doc:?}");
        }
        for doc in [
            "// @value {@Java value}\n// @get {@Cpp read}\n// @set {@Kotlin write}",
            "// @value {@Cpp @Kotlin shared}",
        ] {
            let source = format!("class A {{\n{doc}\nstatic property p: Int\n}}");
            check(&source).unwrap_or_else(|e| panic!("rejected {doc:?}: {e}"));
        }
    }

    #[test]
    fn bounded_inline_markup_checks_sections_and_projections() {
        for doc in [
            "*one* _two_ **three** __four__ ` five *_ six  `",
            "(*one*), _two_; `null`!",
            "First *line*\n//  Continued **line**.",
            "{@Cpp @Kotlin *shared*}{@Java _ignored_}",
            "Before {@Kotlin **target**} after {@Cpp ` cpp *_ `}.",
            "É *élan* `é_ *`.",
        ] {
            let source = format!("// {doc}\nclass A {{}}");
            check(&source).unwrap_or_else(|e| panic!("rejected {doc:?}: {e}"));
        }
        for doc in [
            "(*one*),[_no_]",
            "word*em*",
            "*em*word",
            "word_em_",
            "_em_word",
            "word`code`",
            "*one*_two_",
            "*one*`two`",
            "***three***",
            "___three___",
            "``code``",
            "*",
            "_",
            "`",
            "**",
            "__",
            "* *",
            "_ _",
            "` `",
            "* leading*",
            "*trailing *",
            "*one _two_*",
            "**one *two***",
            "*one `two`*",
            "*one\n// two*",
            "`one\n// two`",
            "`one`two`",
            "`[link]`",
            "{@Java *unclosed}",
            "{@Swift `bad`word}",
            "*split {@Kotlin hidden}span*",
            "*one*{@Java removed}_two_",
            "word{@Java removed}*span*",
            "*span*{@Java removed}word",
        ] {
            let source = format!("// {doc}\nclass A {{}}");
            assert!(check(&source).is_err(), "accepted {doc:?}");
        }
    }
}
