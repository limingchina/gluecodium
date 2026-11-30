//! Guarded Android/Kotlin scalar backend. The guard is intentionally applied
//! before the C++ graph adapter: C++-specific filtering is inert in this slice.
use crate::{Decl, Model, TypeRef};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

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
        }
    }
}
fn identifier(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphabetic())
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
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
fn ty(t: &TypeRef, allow_void: bool) -> Result<(), String> {
    if !t.builtin
        || t.nullable
        || !t.args.is_empty()
        || !t.annotations.is_empty()
        || !t.docs.is_empty()
        || !matches!(
            t.name.as_str(),
            "Byte"
                | "UByte"
                | "Short"
                | "UShort"
                | "Int"
                | "UInt"
                | "Long"
                | "ULong"
                | "Boolean"
                | "Float"
                | "Double"
        ) && !(allow_void && t.name == "Void")
    {
        return Err(format!("unsupported Android/Kotlin type {}", t.name));
    }
    Ok(())
}
fn plain(d: &Decl) -> Result<(), String> {
    if !d.throws_docs.is_empty() {
        return Err("unsupported API documentation".into());
    }
    if !d.annotations.is_empty() || d.descriptor.is_some() {
        return Err("unsupported annotations or external binding".into());
    }
    if d.value.is_some() || d.literal.is_some() {
        return Err("unsupported default value".into());
    }
    Ok(())
}
// Inspect source as well as parsed blocks: the adapter discards unknown and
// repeated blocks, so its graph alone cannot establish that no docs were lost.
fn documentation(d: &Decl, method: bool) -> Result<(), String> {
    use crate::cpp_adapter::docs::parse_documentation;
    fn inspect(
        docs: &[String],
        allow_blocks: bool,
        parameters: &[Decl],
        allow_return: bool,
    ) -> Result<(), String> {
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
                    let is_param = header
                        .strip_prefix("@param[")
                        .and_then(|s| s.strip_suffix(']'))
                        .is_some_and(|n| parameters.iter().any(|p| p.name == n));
                    if !allow_blocks
                        || !(is_param || (header == "@return" && allow_return))
                        || !seen.insert(header.to_owned())
                        || line[header.len()..].trim().is_empty()
                    {
                        return Err("unsupported or duplicate API documentation block".into());
                    }
                    if line[header.len()..].contains('@') {
                        return Err("unsupported API documentation directive".into());
                    }
                } else if line.contains('@') {
                    return Err("unsupported API documentation directive".into());
                }
            }
        }
        let parsed = parse_documentation(docs)?;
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
                if !tag.is_empty()
                    || text.chars().any(|c| {
                        matches!(
                            c,
                            '*' | '_'
                                | '['
                                | ']'
                                | '<'
                                | '>'
                                | '`'
                                | '\\'
                                | '{'
                                | '}'
                                | '#'
                                | '~'
                                | '|'
                                | '&'
                        ) || (c.is_control() && c != '\n')
                            || (c.is_whitespace() && !matches!(c, ' ' | '\n'))
                    })
                {
                    return Err("unsupported API documentation markup".into());
                }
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
                            return Err(
                                "unsupported API documentation markup or indentation".into()
                            );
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
            }
        }
        Ok(())
    }
    let nonvoid = d.ty.as_ref().is_some_and(|t| t.name != "Void");
    inspect(&d.docs, method, &d.params, nonvoid)?;
    inspect(&d.return_docs, false, &[], false)?;
    if !method && !d.return_docs.is_empty() {
        return Err("unsupported API documentation".into());
    }
    if method && !nonvoid && !d.return_docs.is_empty() {
        return Err("unsupported void return documentation".into());
    }
    Ok(())
}
pub fn validate(model: &Model, options: &Options) -> Result<(), String> {
    if options.schema != "gluecodium.android-kotlin.options" || options.version != 1 {
        return Err("unsupported Android/Kotlin options schema or version".into());
    }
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
    let mut classes = BTreeSet::new();
    let mut output_paths = BTreeSet::new();
    for file in &model.files {
        if file.auxiliary {
            return Err("unsupported auxiliary input".into());
        }
        if file.contains_quoted_identifiers {
            return Err(format!(
                "{}: Android/Kotlin: unsupported quoted identifier",
                file.path
            ));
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
        let normalized_package = file
            .package
            .split('.')
            .map(|component| component.replace('_', ""))
            .collect::<Vec<_>>()
            .join(".");
        let api_package = format!("{base_package}.{normalized_package}");
        for class in &file.declarations {
            let mut check = || -> Result<(), String> {
                plain(class)?;
                documentation(class, false)?;
                if class.kind != "class" || !class.modifiers.is_empty() || !class.parents.is_empty()
                {
                    return Err("only final top-level classes are supported".into());
                }
                let class_name = name(&class.name, true)?;
                if !crate::cpp_generation::cpp_identifier(&class_name) {
                    return Err(format!("invalid C++ class name: {class_name}"));
                }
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
                        && ["ArithmeticException", "Comparable", "Throws"]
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
                if !output_paths.insert(jni) {
                    return Err("JNI output name collision".into());
                }
                let mut methods = BTreeSet::new();
                let mut cpp_methods = BTreeSet::new();
                for method in &class.children {
                    plain(method)?;
                    documentation(method, true)?;
                    if method.kind != "fun"
                        || method.modifiers != ["static"]
                        || method.throws.is_some()
                    {
                        return Err("only non-throwing static functions are supported".into());
                    }
                    let method_name = name(&method.name, false)?;
                    if [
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
                    .contains(&method_name.as_str())
                    {
                        return Err(format!("reserved function name: {method_name}"));
                    }
                    let cpp_method = crate::template::native_cpp::cpp_rule_name(
                        &BTreeMap::new(),
                        "method",
                        &method.name,
                        false,
                    )?;
                    if !crate::cpp_generation::cpp_identifier(&cpp_method) {
                        return Err(format!(
                            "reserved or colliding C++ function name: {cpp_method}"
                        ));
                    }
                    if let Some(t) = &method.ty {
                        ty(t, true)?;
                    }
                    let mut params = BTreeSet::new();
                    let mut cpp_params = BTreeSet::new();
                    let mut signature = String::new();
                    let mut cpp_signature = Vec::new();
                    for param in &method.params {
                        plain(param)?;
                        documentation(param, false)?;
                        let param_name = name(&param.name, false)?;
                        if ["nativeHandle", "tag", "_jenv", "_jinstance", "_result"]
                            .contains(&param_name.as_str())
                            || !params.insert(param_name.clone())
                        {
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
                        let param_type = param.ty.as_ref().ok_or("missing parameter type")?;
                        ty(param_type, false)?;
                        signature.push_str(crate::template::native_android::lime_descriptor(
                            &param_type.name,
                        )?);
                        cpp_signature.push(param_type.name.clone());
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
    // These derived getters have fixed values after the A1 inheritance and
    // constructor guard. Keep the adapter's canonical node identities.
    for node in graph.nodes.values_mut() {
        if node.class.ends_with(".LimeClass") {
            node.properties.insert("parentClass".into(), Value::Null);
            node.properties.insert("parentInterfaces".into(), json!([]));
            node.properties.insert("constructors".into(), json!([]));
            node.properties.insert("isNarrow".into(), json!(false));
            // KotlinDocComment also serves property accessors. Classes have
            // no enclosing property, which is absent in the JVM model.
            node.properties.insert("property".into(), Value::Null);
        }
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
        let type_id = graph
            .property(&basic, "typeId")?
            .ok_or("missing return type ID")?;
        let is_void = type_id.get("name").and_then(Value::as_str) == Some("VOID");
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
    renderer.set_android_target(Target::Kotlin, options.kotlin_base_package.clone())?;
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
        let path = graph
            .property(element, "path")?
            .ok_or("missing class path")?;
        let tail = graph.property(&path, "tail")?.ok_or("missing class name")?;
        let raw_name = tail
            .as_array()
            .and_then(|v| v.last())
            .and_then(Value::as_str)
            .ok_or("invalid class name")?;
        let class_name = name(raw_name, true)?;
        let head = graph
            .property(&path, "head")?
            .ok_or("missing class package")?;
        let mut package = options.kotlin_base_package.clone();
        package.extend(
            head.as_array()
                .ok_or("invalid class package")?
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_owned()),
        );
        package = package.into_iter().map(|v| v.replace('_', "")).collect();
        let import = format!("{}.NativeBase", full_internal.join("."));
        let import_package: Vec<_> = full_internal
            .iter()
            .take_while(|s| s.chars().next().is_some_and(char::is_lowercase))
            .cloned()
            .collect();
        let imports = if import_package == package {
            vec![]
        } else {
            vec![import]
        };
        let data = json!({"model":element,"modelName":raw_name,"contentTemplate":"kotlin/KotlinClass","package":package,"imports":imports,"optimizedLists":{},"optInAnnotationString":null,"internalApiAnnotation":null,"internalApiAnnotationClassPath":null,"noAttributes":false,"override":false,"isInterface":false,"isStructure":false,"isCached":false});
        let contents = renderer
            .render("kotlin/KotlinFile", data)
            .map_err(|e| format!("Kotlin class {class_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/{}/{class_name}.kt", package.join("/")),
            SourceSet::MAIN,
            contents,
        );
    }
    renderer.set_android_target(Target::Jni, options.kotlin_base_package.clone())?;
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
        let path = graph
            .property(element, "path")?
            .ok_or("missing class path")?;
        let tail = graph.property(&path, "tail")?.ok_or("missing class name")?;
        let raw_name = tail
            .as_array()
            .and_then(|v| v.last())
            .and_then(Value::as_str)
            .ok_or("invalid class name")?;
        let class_name = name(raw_name, true)?;
        let head = graph
            .property(&path, "head")?
            .ok_or("missing class package")?;
        let head: Vec<String> = head
            .as_array()
            .ok_or("invalid class package")?
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_owned())
            .collect();
        let mut jni_parts = options.kotlin_base_package.clone();
        jni_parts.extend(head.clone());
        let jni_name = format!(
            "{}_{}",
            jni_parts
                .iter()
                .map(|v| v.replace('_', ""))
                .collect::<Vec<_>>()
                .join("_"),
            class_name
        );
        let conversion = format!("{jni_name}__Conversion");
        let mut cpp_path = options.cpp_root_namespace.clone();
        cpp_path.extend(head);
        cpp_path.push(class_name.clone());
        let cpp_header = format!("{}.h", cpp_path.join("/"));
        let mut data = json!({"container":element,"internalNamespace":options.cpp_internal_namespace,"platformName":"kotlin"});
        let contents = renderer
            .render("jni/Header", data.clone())
            .map_err(|e| format!("JNI header {class_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{jni_name}.h"),
            SourceSet::MAIN,
            contents,
        );
        data["includes"] = json!([
            include(format!("{jni_name}.h")),
            include(format!("{conversion}.h"))
        ]);
        let contents = renderer
            .render("jni/Implementation", data)
            .map_err(|e| format!("JNI implementation {class_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{jni_name}.cpp"),
            SourceSet::MAIN,
            contents,
        );
        let mut data = json!({"model":element,"includes":[include(cpp_header)],"basePackages":options.kotlin_base_package,"internalPackages":full_internal,"internalNamespace":options.cpp_internal_namespace,"descendantInterfaces":{},"platformName":"kotlin"});
        let contents = renderer
            .render("jni/InstanceConversionHeader", data.clone())
            .map_err(|e| format!("JNI conversion header {class_name}: {e}"))?;
        push(
            &mut files,
            format!("android-kotlin/jni/{conversion}.h"),
            SourceSet::MAIN,
            contents,
        );
        data["includes"] = Value::Array(vec![include(format!("{conversion}.h"))]);
        let contents = renderer
            .render("jni/InstanceConversionImplementation", data)
            .map_err(|e| format!("JNI conversion implementation {class_name}: {e}"))?;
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
        let model = Model {
            schema_version: 1,
            files: vec![parse("test.lime", &text, false)?],
        };
        validate(&model, &Options::default())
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
    fn plain_documentation_checks_source_before_adapter_drops_blocks() {
        check("// Class prose.\nclass A {\n// Method prose.\n// @param[value] Input.\n//   Continued.\n// @return Result.\nstatic fun test(value: Int): Int\n}").unwrap();
        check("/* First line.\r\nSecond line. */\nclass A {}").unwrap();
        for doc in [
            "// **bold**",
            "// See [reference].",
            "// {@Kotlin target}",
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
}
