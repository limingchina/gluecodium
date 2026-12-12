//! Guarded whole-file C++ generation from a full JVM reference-model snapshot.
mod collect;
mod filter;

pub(crate) fn same_tag(left: &str, right: &str) -> bool {
    if left.is_ascii() && right.is_ascii() {
        left.eq_ignore_ascii_case(right)
    } else {
        left.to_lowercase() == right.to_lowercase()
    }
}

use crate::template::{self, native_cpp::NativeCppConfig, Graph};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum SourceSet {
    MAIN,
    COMMON,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GeneratedFile {
    pub path: PathBuf,
    pub source_set: SourceSet,
    pub contents: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    schema: String,
    version: u64,
    snapshot: Value,
    #[serde(default)]
    raw_comments: Option<Value>,
    #[serde(default)]
    property_overlays: Option<Value>,
    #[serde(default)]
    absent_properties: Option<Value>,
    #[serde(default)]
    options: Options,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    #[serde(default)]
    root_namespace: Vec<String>,
    #[serde(default)]
    internal_namespace: Vec<String>,
    #[serde(default = "default_export")]
    export: String,
    #[serde(default)]
    export_common: Option<String>,
    #[serde(default)]
    copyright_header: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    name_rules: BTreeMap<String, String>,
    #[serde(default)]
    werror: Vec<String>,
    #[serde(default, rename = "docs_placeholders")]
    _docs_placeholders: BTreeMap<String, String>,
}
fn default_export() -> String {
    "_GLUECODIUM_CPP".into()
}
impl Default for Options {
    fn default() -> Self {
        Self {
            root_namespace: vec![],
            internal_namespace: vec![],
            export: default_export(),
            export_common: None,
            copyright_header: None,
            tags: vec![],
            name_rules: BTreeMap::new(),
            werror: vec![],
            _docs_placeholders: BTreeMap::new(),
        }
    }
}
fn identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c == '_' || unicode_ident::is_xid_start(c))
        && chars.all(|c| c == '_' || unicode_ident::is_xid_continue(c))
}
pub(crate) fn cpp_identifier(s: &str) -> bool {
    identifier(s)
        && ![
            "alignas",
            "alignof",
            "and",
            "and_eq",
            "asm",
            "auto",
            "bitand",
            "bitor",
            "bool",
            "break",
            "case",
            "catch",
            "char",
            "char16_t",
            "char32_t",
            "class",
            "compl",
            "const",
            "constexpr",
            "const_cast",
            "continue",
            "decltype",
            "default",
            "delete",
            "do",
            "double",
            "dynamic_cast",
            "else",
            "enum",
            "explicit",
            "export",
            "extern",
            "false",
            "float",
            "for",
            "friend",
            "goto",
            "if",
            "inline",
            "int",
            "long",
            "mutable",
            "namespace",
            "new",
            "noexcept",
            "not",
            "not_eq",
            "nullptr",
            "operator",
            "or",
            "or_eq",
            "private",
            "protected",
            "public",
            "register",
            "reinterpret_cast",
            "return",
            "short",
            "signed",
            "sizeof",
            "static",
            "static_assert",
            "static_cast",
            "struct",
            "switch",
            "template",
            "this",
            "thread_local",
            "throw",
            "true",
            "try",
            "typedef",
            "typeid",
            "typename",
            "union",
            "unsigned",
            "using",
            "virtual",
            "void",
            "volatile",
            "wchar_t",
            "while",
            "xor",
            "xor_eq",
        ]
        .contains(&s)
}
fn check_options(options: &Options) -> Result<(), String> {
    template::native_cpp::validate_cpp_name_rules(&options.name_rules)?;
    for name in options
        .root_namespace
        .iter()
        .chain(&options.internal_namespace)
        .chain([&options.export])
        .chain(options.export_common.iter())
    {
        if !cpp_identifier(name) {
            return Err(format!("invalid C++ identifier {name:?}"));
        }
    }
    Ok(())
}
pub(crate) fn validate_options(value: &Value) -> Result<(), String> {
    let options = serde_json::from_value(value.clone()).map_err(|e| format!("options: {e}"))?;
    check_options(&options)
}
fn export_file_name(name: &str, infix: &str) -> String {
    // NameHelper.toUpperCamelCase uses lower-underscore conversion when an
    // underscore is present, even when the input is already uppercase.
    let converted = if name.contains('_') {
        name.split('_')
            .filter(|s| !s.is_empty())
            .map(|part| {
                let mut c = part.chars();
                c.next()
                    .map(|first| {
                        first.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase()
                    })
                    .unwrap_or_default()
            })
            .collect::<String>()
    } else if name.bytes().any(|c| c.is_ascii_lowercase())
        && name.bytes().any(|c| c.is_ascii_uppercase())
    {
        let mut c = name.chars();
        c.next()
            .map(|first| first.to_ascii_uppercase().to_string() + c.as_str())
            .unwrap_or_default()
    } else {
        let mut c = name.chars();
        c.next()
            .map(|first| first.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase())
            .unwrap_or_default()
    };
    format!("Export{infix}{converted}")
}
fn class<'a>(graph: &'a Graph, value: &'a Value) -> Result<&'a str, String> {
    graph
        .class(value)
        .map(|s| s.rsplit('.').next().unwrap_or(s))
        .ok_or_else(|| format!("expected model reference: {value}"))
}
fn field(graph: &Graph, value: &Value, key: &str) -> Result<Value, String> {
    graph
        .property(value, key)?
        .ok_or_else(|| format!("missing {key} on {value}"))
}
fn array(graph: &Graph, value: &Value, key: &str) -> Result<Vec<Value>, String> {
    field(graph, value, key)?
        .as_array()
        .cloned()
        .ok_or_else(|| format!("{key} must be an array"))
}

fn attributes<'a>(
    graph: &'a Graph,
    value: &Value,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    let attrs = field(graph, value, "attributes")?;
    graph
        .nodes
        .get(ref_id(&attrs)?)
        .and_then(|n| n.properties.get("attributes"))
        .and_then(Value::as_object)
        .ok_or_else(|| "invalid attributes".into())
}
fn external_cpp<'a>(
    graph: &'a Graph,
    value: &Value,
) -> Result<Option<&'a serde_json::Map<String, Value>>, String> {
    let external = field(graph, value, "external")?;
    if external.is_null() {
        return Ok(None);
    }
    let descriptors = graph
        .nodes
        .get(ref_id(&external)?)
        .and_then(|n| n.properties.get("descriptors"))
        .and_then(Value::as_object)
        .ok_or("invalid external descriptor")?;
    descriptors
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("cpp"))
        .map(|(_, v)| v.as_object().ok_or_else(|| "invalid C++ descriptor".into()))
        .transpose()
}
fn function_signature_name(
    graph: &Graph,
    config: &NativeCppConfig,
    function: &Value,
) -> Result<String, String> {
    if let Some(name) = attributes(graph, function)?
        .get("CPP")
        .and_then(Value::as_object)
        .and_then(|v| v.get("NAME"))
        .and_then(Value::as_str)
    {
        return Ok(name.to_owned());
    }
    let path = field(graph, function, "path")?;
    let tail = array(graph, &path, "tail")?;
    let name = tail
        .last()
        .and_then(Value::as_str)
        .ok_or("missing function name")?;
    template::native_cpp::cpp_rule_name(&config.name_rules, "method", name, false)
}
fn validate_cpp_skip(graph: &Graph) -> Result<(), String> {
    let root = graph.root.as_ref().ok_or("missing model root")?;
    let refs = field(graph, root, "referenceMap")?;
    let indexed: BTreeSet<_> = refs
        .as_object()
        .ok_or("invalid reference map")?
        .values()
        .map(ref_id)
        .collect::<Result<_, _>>()?;
    for (id, node) in &graph.nodes {
        let kind = node.class.rsplit('.').next().unwrap_or("");
        if indexed.contains(id.as_str())
            && node.properties.contains_key("path")
            && node.properties.contains_key("external")
            && !matches!(kind, "LimeFieldConstructor" | "LimeConstant")
        {
            let value = json!({"$ref":id});
            if attributes(graph, &value)?
                .get("CPP")
                .and_then(Value::as_object)
                .and_then(|v| v.get("SKIP"))
                .is_some_and(|v| !v.is_null() && v != &Value::Bool(false))
            {
                return Err(
                    "@Cpp(Skip) can only be used on a field constructor or a constant".into(),
                );
            }
        }
    }
    Ok(())
}
fn function_usings(
    graph: &Graph,
    config: &NativeCppConfig,
    types: &[Value],
) -> Result<Value, String> {
    fn inherited(
        graph: &Graph,
        container: &Value,
        seen: &mut BTreeSet<String>,
    ) -> Result<Vec<Value>, String> {
        if !seen.insert(ref_id(container)?.to_owned()) || seen.len() > 128 {
            return Err("cyclic inheritance".into());
        }
        let mut result = Vec::new();
        for parent in array(graph, container, "parents")? {
            let mut ty = field(graph, &parent, "type")?;
            let mut aliases = BTreeSet::new();
            while class(graph, &ty)? == "LimeTypeAlias" {
                if !aliases.insert(ref_id(&ty)?.to_owned()) || aliases.len() > 128 {
                    return Err("cyclic alias".into());
                }
                ty = field(graph, &field(graph, &ty, "typeRef")?, "type")?;
            }
            if matches!(class(graph, &ty)?, "LimeClass" | "LimeInterface") {
                result.extend(array(graph, &ty, "functions")?);
                result.extend(inherited(graph, &ty, seen)?);
            }
        }
        seen.remove(ref_id(container)?);
        Ok(result)
    }
    let mut result = serde_json::Map::new();
    for ty in types {
        if !matches!(class(graph, ty)?, "LimeClass" | "LimeInterface")
            || array(graph, ty, "parents")?.is_empty()
        {
            continue;
        }
        let inherited = inherited(graph, ty, &mut BTreeSet::new())?;
        let mut selected = Vec::new();
        for function in array(graph, ty, "functions")? {
            let name = function_signature_name(graph, config, &function)?;
            for parent in &inherited {
                if field(graph, parent, "isStatic")? == json!(false)
                    && function_signature_name(graph, config, parent)? == name
                {
                    if !selected.contains(parent) {
                        selected.push(parent.clone());
                    }
                    break;
                }
            }
        }
        let path = field(graph, ty, "path")?;
        let parts = array(graph, &path, "head")?
            .into_iter()
            .chain(array(graph, &path, "tail")?)
            .map(|v| v.as_str().map(str::to_owned).ok_or("invalid path"))
            .collect::<Result<Vec<_>, _>>()?;
        result.insert(parts.join("."), json!(selected));
    }
    Ok(Value::Object(result))
}
fn live_nodes(graph: &Graph) -> Result<BTreeSet<String>, String> {
    let mut live = BTreeSet::new();
    let mut pending = vec![graph.root.as_ref().ok_or("missing model root")?];
    while let Some(value) = pending.pop() {
        if let Ok(id) = ref_id(value) {
            if !live.insert(id.to_owned()) {
                continue;
            }
            let node = graph.nodes.get(id).ok_or("dangling model reference")?;
            let constructor = node.class.ends_with(".LimeFieldConstructor");
            pending.extend(node.properties.iter().filter_map(|(key, value)| {
                let computed = matches!(
                    key.as_str(),
                    "actualType"
                        | "uniqueEnumerators"
                        | "uninitializedFields"
                        | "exception"
                        | "struct"
                ) || (constructor && key == "fields");
                (!computed).then_some(value)
            }));
        } else if let Some(items) = value.as_array() {
            pending.extend(items);
        } else if let Some(map) = value.as_object() {
            pending.extend(map.values());
        }
    }
    Ok(live)
}
pub(crate) fn derive_enumerator_values(graph: &mut Graph) -> Result<(), String> {
    let live = live_nodes(graph)?;
    let mut int_ref = graph.nodes.iter().find_map(|(id, n)| {
        if !n.class.ends_with(".LimeBasicTypeRef") {
            return None;
        }
        let target = n.properties.get("type")?;
        (field(graph, target, "typeId").ok()?.get("name")?.as_str()? == "INT32")
            .then(|| json!({"$ref":id}))
    });
    let enums = graph
        .nodes
        .iter()
        .filter(|(id, n)| live.contains(*id) && n.class.ends_with(".LimeEnumeration"))
        .map(|(id, _)| json!({"$ref":id}))
        .collect::<Vec<_>>();
    if int_ref.is_none() && !enums.is_empty() {
        let root = graph.root.clone().ok_or("missing model root")?;
        let refs = field(graph, &root, "referenceMap")?;
        let int = refs.get("Int").cloned().ok_or("missing integer builtin")?;
        let attrs = field(graph, &enums[0], "attributes")?;
        let id = "$ruscodium.enum-int-ref";
        if graph.nodes.contains_key(id) {
            return Err("reserved synthetic node id".into());
        }
        let mut node = graph.nodes.get(ref_id(&enums[0])?).unwrap().clone();
        node.class = "com.here.gluecodium.model.lime.LimeBasicTypeRef".into();
        node.properties = serde_json::Map::from_iter([
            ("attributes".into(), attrs),
            ("element".into(), int.clone()),
            ("type".into(), int),
            ("elementFullName".into(), json!("INT32")),
            ("isNullable".into(), json!(false)),
        ]);
        graph.nodes.insert(id.into(), node);
        int_ref = Some(json!({"$ref":id}));
    }
    for enumeration in enums {
        let mut previous: Option<i32> = None;
        for item in array(graph, &enumeration, "enumerators")? {
            let explicit = field(graph, &item, "explicitValue")?;
            let value = if explicit.is_null() {
                let n = previous.map(|v| v.wrapping_add(1)).unwrap_or(0);
                let id = format!("$ruscodium.enum-value.{}", ref_id(&item)?);
                if graph.nodes.contains_key(&id) {
                    return Err("reserved synthetic node id".into());
                }
                let type_ref = int_ref.clone().ok_or("missing integer type reference")?;
                let attrs = field(graph, &item, "attributes")?;
                let mut node = graph
                    .nodes
                    .get(ref_id(&item)?)
                    .ok_or("missing enumerator")?
                    .clone();
                node.class = "com.here.gluecodium.model.lime.LimeValue$Literal".into();
                node.properties = serde_json::Map::from_iter([
                    ("attributes".into(), attrs),
                    ("typeRef".into(), type_ref),
                    ("value".into(), json!(n.to_string())),
                ]);
                graph.nodes.insert(id.clone(), node);
                previous = Some(n);
                json!({"$ref":id})
            } else {
                previous = if class(graph, &explicit)? == "LimeValue$Literal" {
                    field(graph, &explicit, "value")?
                        .as_str()
                        .and_then(|s| s.parse().ok())
                } else {
                    None
                };
                explicit
            };
            graph
                .nodes
                .get_mut(ref_id(&item)?)
                .ok_or("missing enumerator")?
                .properties
                .insert("value".into(), value);
        }
    }
    let live = live_nodes(graph)?;
    let positional = graph
        .nodes
        .iter()
        .filter(|(id, n)| live.contains(*id) && n.class.ends_with(".LimePositionalEnumeratorRef"))
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    for id in positional {
        let reference = json!({"$ref":id});
        let index = field(graph, &reference, "index")?
            .as_i64()
            .ok_or("invalid positional enumerator index")?;
        let mut ty = field(graph, &field(graph, &reference, "typeRef")?, "type")?;
        let mut aliases = BTreeSet::new();
        while class(graph, &ty)? == "LimeTypeAlias" {
            if !aliases.insert(ref_id(&ty)?.to_owned()) || aliases.len() > 128 {
                return Err("cyclic alias".into());
            }
            ty = field(graph, &field(graph, &ty, "typeRef")?, "type")?;
        }
        if class(graph, &ty)? != "LimeEnumeration" {
            return Err("positional enumerator requires enumeration".into());
        }
        let mut matched = None;
        for enumerator in array(graph, &ty, "enumerators")? {
            let value = field(graph, &enumerator, "value")?;
            if class(graph, &value)? == "LimeValue$Literal"
                && field(graph, &value, "value")?
                    .as_str()
                    .and_then(|s| s.parse::<i64>().ok())
                    == Some(index)
            {
                matched = Some(enumerator);
                break;
            }
        }
        graph.nodes.get_mut(&id).unwrap().properties.insert(
            "element".into(),
            matched.ok_or("positional enumerator not found")?,
        );
    }
    Ok(())
}

/// Generate all files before any filesystem writes. No caller-supplied render
/// contexts or replay hooks are accepted by the job schema.
pub fn generate(templates: impl AsRef<Path>, input: &Value) -> Result<Vec<GeneratedFile>, String> {
    generate_with_diagnostics(templates, input).map(|(files, _)| files)
}

pub fn generate_with_diagnostics(
    templates: impl AsRef<Path>,
    input: &Value,
) -> Result<(Vec<GeneratedFile>, Vec<String>), String> {
    let job: Job =
        serde_json::from_value(input.clone()).map_err(|e| format!("generation job: {e}"))?;
    if job.schema != "gluecodium.cpp-generation-job" || ![1, 2].contains(&job.version) {
        return Err("unsupported C++ generation job schema or version".into());
    }
    if (job.version == 1 && input.get("raw_comments").is_some())
        || (job.version == 2 && job.raw_comments.is_none())
    {
        return Err("raw_comments requires generation job version 2".into());
    }
    check_options(&job.options)?;
    validate_snapshot_shape(&job.snapshot)?;
    let mut graph = Graph::import_with_absences(
        Some(&job.snapshot),
        job.property_overlays.as_ref(),
        job.absent_properties.as_ref(),
    )?;
    validate_snapshot_values(&graph, &job.snapshot)?;
    if let Some(raw) = &job.raw_comments {
        if let Some(overlays) = &job.property_overlays {
            for (id, fields) in overlays.as_object().ok_or("invalid overlays")? {
                if graph
                    .nodes
                    .get(id)
                    .is_some_and(|n| n.class.ends_with(".LimeComment"))
                    && fields.get("isEmpty").is_some()
                {
                    return Err("version 2 forbids comment isEmpty overlay".into());
                }
            }
        }
        graph.attach_raw_comments(raw)?;
    }
    validate_graph(&graph, &job)?;
    validate_cpp_skip(&graph)?;
    filter::apply(&mut graph, &job.options.tags, true)?;
    filter::remap_parents(&mut graph)?;
    filter::remap_field_constructors(&mut graph)?;
    derive_enumerator_values(&mut graph)?;
    validate_type_cycles(&graph)?;
    validate_method_names(&graph, &job.options)?;
    validate_values(&graph)?;
    let root = graph.root.as_ref().ok_or("missing model root")?;
    let roots = array(&graph, root, "topElements")?;
    let config = NativeCppConfig {
        root_namespace: job.options.root_namespace.clone(),
        internal_namespace: job.options.internal_namespace.clone(),
        predicates: true,
        sorters: true,
        name_rules: job.options.name_rules.clone(),
        werror_doc_links: job.options.werror.iter().any(|v| v == "DocLinks"),
    };
    let common_export = job
        .options
        .export_common
        .as_deref()
        .unwrap_or(&job.options.export);
    let internal = job.options.internal_namespace.join("/");
    let export_name = export_file_name(&job.options.export, "");
    let mut files = Vec::new();
    let overlays = derived_overlays(&graph, &job)?;
    let mut absences = job.absent_properties.clone().unwrap_or_else(|| json!({}));
    let absence_map = absences
        .as_object_mut()
        .ok_or("invalid absent_properties")?;
    let class_properties = graph.class_properties();
    for (id, node) in &graph.nodes {
        if node
            .class
            .starts_with("com.here.gluecodium.model.lime.Lime")
        {
            let entry = absence_map.entry(id).or_insert_with(|| json!([]));
            let values = entry.as_array_mut().ok_or("invalid absent property list")?;
            for name in [
                "contentTemplate",
                "cppRef",
                "cppNoexcept",
                "parentName",
                "namespace",
                "rootNamespace",
                "structName",
                "className",
                "enum",
                "enumName",
                "thisEnum",
                "functionUsings",
                "equatables",
                "errorEnums",
                "internalNamespace",
                "exportName",
                "structElement",
                "propertyElement",
                "isVirtual",
                "isConst",
                "isAsyncHelper",
                "storageQualifier",
                "needsExport",
                "iter",
            ] {
                if !class_properties[&node.class].contains(name)
                    && !values.iter().any(|v| v == name)
                {
                    values.push(json!(name));
                }
            }
        }
    }
    let mut renderer = None;
    let mut render = |name: &str, data: Value| -> Result<String, String> {
        if renderer.is_none() {
            let mut snapshot = job.snapshot.clone();
            let nodes = snapshot["nodes"]
                .as_array_mut()
                .ok_or("invalid snapshot nodes")?;
            let original_ids: BTreeSet<_> = nodes
                .iter()
                .filter_map(|n| n["id"].as_str().map(str::to_owned))
                .collect();
            for (id, node) in &graph.nodes {
                if !original_ids.contains(id) {
                    nodes.push(json!({"id":id,"class":node.class,"properties":node.properties}));
                }
            }
            let mut render_graph =
                Graph::import_with_absences(Some(&snapshot), Some(&overlays), Some(&absences))?;
            for raw in job.snapshot["nodes"]
                .as_array()
                .ok_or("invalid snapshot nodes")?
            {
                let id = raw["id"].as_str().ok_or("invalid snapshot id")?;
                let filtered = graph.nodes.get(id).ok_or("missing filtered node")?;
                let node = render_graph
                    .nodes
                    .get_mut(id)
                    .ok_or("missing render node")?;
                for key in raw["properties"]
                    .as_object()
                    .ok_or("invalid snapshot properties")?
                    .keys()
                {
                    node.properties
                        .insert(key.clone(), filtered.properties[key].clone());
                }
            }
            renderer = Some(template::PreparedRenderer::new(
                templates.as_ref(),
                render_graph,
                job.raw_comments.as_ref(),
                config.clone(),
                json!(job.options.copyright_header),
                &data,
            )?);
        }
        renderer
            .as_mut()
            .expect("renderer initialized")
            .render(name, data)
    };
    let context = collect::Context::new(&graph, &config)?;
    let mut all_error_enums = BTreeSet::new();
    for root in &roots {
        for ty in context.all_types(root)? {
            if class(&graph, &ty)? == "LimeException" {
                let error = field(&graph, &ty, "errorType")?;
                let target = field(&graph, &error, "type")?;
                if class(&graph, &target)? == "LimeEnumeration"
                    && external_cpp(&graph, &target)?.is_none()
                {
                    all_error_enums.insert(ref_id(&target)?.to_owned());
                }
            }
        }
    }
    for element in roots {
        let kind = class(&graph, &element)?;
        let content = match kind {
            "LimeClass" | "LimeInterface" => "cpp/CppClass",
            "LimeStruct" => "cpp/CppStruct",
            "LimeEnumeration" => "cpp/CppEnumeration",
            "LimeTypeAlias" => "cpp/CppTypeAlias",
            "LimeLambda" => "cpp/CppLambda",
            "LimeException" => continue,
            _ => return Err(format!("unsupported generation root {kind}")),
        };
        let filename = context.output(&element)?;
        let error_enums = context
            .all_types(&element)?
            .into_iter()
            .filter(|v| ref_id(v).is_ok_and(|id| all_error_enums.contains(id)))
            .collect::<Vec<_>>();
        let types = context.all_types(&element)?;
        let mut equatables = Vec::new();
        for ty in &types {
            if external_cpp(&graph, ty)?.is_none()
                && attributes(&graph, ty)?.contains_key("EQUATABLE")
            {
                equatables.push(ty.clone());
            }
        }
        let function_usings = function_usings(&graph, &config, &types)?;
        let needs_header = external_cpp(&graph, &element)?.is_none();
        let needs_implementation = !error_enums.is_empty()
            || matches!(
                kind,
                "LimeClass" | "LimeInterface" | "LimeStruct" | "LimeEnumeration"
            );
        if !needs_header && !needs_implementation {
            continue;
        }
        let imports = collect::collect(&context, &element, !error_enums.is_empty())?;
        let path = field(&graph, &element, "path")?;
        let mut namespace = job.options.root_namespace.clone();
        namespace.extend(
            array(&graph, &path, "head")?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or("invalid package component")
                })
                .collect::<Result<Vec<_>, _>>()?,
        );
        let mut header_includes = imports.header_includes;
        header_includes.push(collect::Include {
            file_name: join_path(&internal, &format!("{export_name}.h")),
            is_system: false,
        });
        header_includes.sort();
        header_includes.dedup();
        let header_path = format!("cpp/include/{filename}.h");
        header_includes.retain(|i| !header_path.ends_with(&i.file_name));
        let mut data = json!({"namespace":namespace,"rootNamespace":job.options.root_namespace,"internalNamespace":job.options.internal_namespace,"exportName":job.options.export,"model":element,"equatables":equatables,"errorEnums":error_enums,"forwardDeclarations":imports.forward_declarations,"functionUsings":function_usings,"includes":header_includes.iter().map(|i| json!({"fileName":i.file_name,"isSystem":i.is_system})).collect::<Vec<_>>(),"contentTemplate":content});
        if needs_header {
            files.push(GeneratedFile {
                path: header_path.into(),
                source_set: SourceSet::MAIN,
                contents: render("cpp/CppHeader", data.clone())?,
            });
        }
        if needs_implementation {
            let mut includes = imports.implementation_includes;
            if needs_header {
                includes.push(collect::Include {
                    file_name: format!("{filename}.h"),
                    is_system: false,
                });
            } else if let Some(include) = external_cpp(&graph, &element)?
                .and_then(|d| d.iter().find(|(k, _)| k.eq_ignore_ascii_case("include")))
                .and_then(|(_, v)| v.as_str())
            {
                includes.extend(include.split(',').map(|s| collect::Include {
                    file_name: s.trim().into(),
                    is_system: false,
                }));
            }
            includes.sort();
            includes.dedup();
            data["includes"] = json!(includes
                .iter()
                .map(|i| json!({"fileName":i.file_name,"isSystem":i.is_system}))
                .collect::<Vec<_>>());
            data["contentTemplate"] = json!(format!("{content}Impl"));
            files.push(GeneratedFile {
                path: format!("cpp/src/{filename}.cpp").into(),
                source_set: SourceSet::MAIN,
                contents: render("cpp/CppImplementation", data)?,
            });
        }
    }
    let common_name = export_file_name(common_export, "Common");
    let common_data = json!({"internalNamespace":job.options.internal_namespace,"exportName":common_export,"exportFileName":common_name});
    for (names, dir, suffix) in [
        (
            &[
                "DurationHash",
                "Hash",
                "Locale",
                "Optional",
                "OptionalImpl",
                "Return",
                "StringView",
                "StringViewImpl",
                "TimePointHash",
                "TypeRepository",
                "UnorderedMapHash",
                "UnorderedSetHash",
                "VectorHash",
            ][..],
            "include",
            "h",
        ),
        (
            &["LocaleImpl", "StringViewImplDefs", "TypeRepositoryImpl"][..],
            "src",
            "cpp",
        ),
    ] {
        for name in names {
            files.push(GeneratedFile {
                path: format!(
                    "cpp/{dir}/{}",
                    join_path(&internal, &format!("{name}.{suffix}"))
                )
                .into(),
                source_set: SourceSet::COMMON,
                contents: render(&format!("cpp/common/{name}"), common_data.clone())?,
            });
        }
    }
    for (macro_name, infix, source_set) in [
        (common_export, "Common", SourceSet::COMMON),
        (job.options.export.as_str(), "", SourceSet::MAIN),
    ] {
        files.push(GeneratedFile {
            path: format!(
                "cpp/include/{}",
                join_path(
                    &internal,
                    &format!("{}.h", export_file_name(macro_name, infix))
                )
            )
            .into(),
            source_set,
            contents: render(
                "cpp/common/Export",
                json!({"internalNamespace":job.options.internal_namespace,"exportName":macro_name}),
            )?,
        });
    }
    let mut seen = BTreeSet::new();
    for file in &files {
        if !safe_relative(&file.path) || !seen.insert(file.path.clone()) {
            return Err(format!(
                "unsafe or duplicate output path {}",
                file.path.display()
            ));
        }
    }
    drop(render);
    let diagnostics = renderer
        .as_ref()
        .map(|r| r.diagnostics())
        .unwrap_or_default();
    Ok((files, diagnostics))
}
fn join_path(prefix: &str, suffix: &str) -> String {
    if prefix.is_empty() {
        suffix.into()
    } else {
        format!("{prefix}/{suffix}")
    }
}
fn safe_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty() && path.components().all(|c| matches!(c, Component::Normal(_)))
}

/// Preflight paths and existing components before creating any directories.
/// Individual I/O failures during the subsequent write phase are reported, but
/// are not rolled back.
pub fn preflight_files(output: impl AsRef<Path>, files: &[GeneratedFile]) -> Result<(), String> {
    let output = output.as_ref();
    let mut seen = BTreeSet::new();
    for file in files {
        if !safe_relative(&file.path) || !seen.insert(&file.path) {
            return Err(format!(
                "unsafe or duplicate output path {}",
                file.path.display()
            ));
        }
    }
    check_no_symlinks(output)?;
    for file in files {
        let path = output.join(&file.path);
        check_no_symlinks(&path)?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() => {
                return Err(format!("output file is a directory {}", path.display()))
            }
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(format!("output path {}: {e}", path.display())),
        }
    }
    Ok(())
}
pub fn write_files(output: impl AsRef<Path>, files: &[GeneratedFile]) -> Result<(), String> {
    let output = output.as_ref();
    preflight_files(output, files)?;
    for file in files {
        let path = output.join(&file.path);
        fs::create_dir_all(path.parent().ok_or("output path has no parent")?)
            .map_err(|e| format!("output directory: {e}"))?;
        fs::write(&path, &file.contents).map_err(|e| format!("output {}: {e}", path.display()))?;
    }
    Ok(())
}
fn check_no_symlinks(path: &Path) -> Result<(), String> {
    let mut current = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                current.push(part.as_os_str())
            }
            Component::CurDir => (),
            Component::ParentDir => return Err("output path contains parent traversal".into()),
        }
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "output path contains symlink {}",
                    current.display()
                ))
            }
            Ok(metadata) if current != path && !metadata.is_dir() => {
                return Err(format!(
                    "output parent is not a directory {}",
                    current.display()
                ));
            }
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(format!("output path {}: {e}", current.display())),
        }
    }
    Ok(())
}

fn validate_graph(graph: &Graph, job: &Job) -> Result<(), String> {
    let root = graph.root.as_ref().ok_or("snapshot root is required")?;
    if class(graph, root)? != "LimeModel" {
        return Err("snapshot root must be LimeModel".into());
    }
    let references = field(graph, root, "referenceMap")?;
    let references = references
        .as_object()
        .ok_or("model referenceMap must be an object")?;
    for builtin in [
        "Void", "Byte", "UByte", "Short", "UShort", "Int", "UInt", "Long", "ULong", "Float",
        "Double", "Boolean", "String", "Blob", "Date", "Duration", "Locale",
    ] {
        if !references.contains_key(builtin) {
            return Err(format!("missing builtin reference {builtin}"));
        }
    }
    let roots = array(graph, root, "topElements")?;
    let auxiliary = array(graph, root, "auxiliaryElements")?;
    let all_references: BTreeSet<String> = references
        .values()
        .map(|v| ref_id(v).map(str::to_owned))
        .collect::<Result<_, _>>()?;
    let mut numbered_parents = BTreeMap::<String, Vec<&Value>>::new();
    for (name, value) in references {
        if let Some((base, suffix)) = name.rsplit_once(':') {
            if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
                numbered_parents
                    .entry(base.to_owned())
                    .or_default()
                    .push(value);
            }
        }
    }
    let mut owners = BTreeSet::new();
    for item in roots.iter().chain(&auxiliary) {
        let id = ref_id(item)?;
        if !owners.insert(id.to_owned()) || !all_references.contains(id) {
            return Err("duplicate or unindexed model root".into());
        }
        let path = field(graph, item, "path")?;
        if array(graph, &path, "tail")?.len() != 1 {
            return Err("model root must have exactly one container component".into());
        }
    }
    for (name, element) in references {
        let kind = class(graph, element)?;
        if kind == "LimeBasicType" {
            let expected = match name.as_str() {
                "Void" => "VOID",
                "Byte" => "INT8",
                "UByte" => "UINT8",
                "Short" => "INT16",
                "UShort" => "UINT16",
                "Int" => "INT32",
                "UInt" => "UINT32",
                "Long" => "INT64",
                "ULong" => "UINT64",
                "Float" => "FLOAT",
                "Double" => "DOUBLE",
                "Boolean" => "BOOLEAN",
                "String" => "STRING",
                "Blob" => "BLOB",
                "Date" => "DATE",
                "Duration" => "DURATION",
                "Locale" => "LOCALE",
                _ => return Err(format!("invalid builtin reference {name}")),
            };
            if field(graph, element, "typeId")?
                .get("name")
                .and_then(Value::as_str)
                != Some(expected)
            {
                return Err(format!("builtin reference {name} has wrong type"));
            }
            continue;
        }
        let path = field(graph, element, "path")?;
        let head = array(graph, &path, "head")?;
        let tail = array(graph, &path, "tail")?;
        if tail.is_empty() {
            return Err(format!("missing path for reference {name}"));
        }
        let components = head
            .iter()
            .chain(&tail)
            .map(|v| v.as_str().ok_or("non-string path component"))
            .collect::<Result<Vec<_>, _>>()?;
        let suffix = field(graph, &path, "disambiguator")?;
        let suffix = suffix.as_str().ok_or("invalid path disambiguator")?;
        let full = format!(
            "{}{}",
            components.join("."),
            if suffix.is_empty() {
                String::new()
            } else {
                format!(":{suffix}")
            }
        );
        if *name != full && !(name == full.split(':').next().unwrap_or("") && !suffix.is_empty()) {
            return Err(format!("referenceMap path mismatch: {name}"));
        }
        let owner = head
            .iter()
            .chain(tail.iter().take(1))
            .map(|v| v.as_str().unwrap_or(""))
            .collect::<Vec<_>>()
            .join(".");
        let owner_ref = references
            .get(&owner)
            .ok_or_else(|| format!("missing owning root {owner}"))?;
        if !owners.contains(ref_id(owner_ref)?) {
            return Err(format!("unowned reference {name}"));
        }
        if tail.len() > 1 {
            let mut parent = head
                .iter()
                .chain(tail.iter().take(tail.len() - 1))
                .map(|v| v.as_str().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(".");
            if matches!(kind, "LimeParameter" | "LimeLambdaParameter") && !suffix.is_empty() {
                parent.push(':');
                parent.push_str(suffix);
            }
            let collection = match kind {
                "LimeClass" => "classes",
                "LimeInterface" => "interfaces",
                "LimeStruct" => "structs",
                "LimeEnumeration" => "enumerations",
                "LimeException" => "exceptions",
                "LimeTypeAlias" => "typeAliases",
                "LimeLambda" => "lambdas",
                "LimeConstant" => "constants",
                "LimeField" => "fields",
                "LimeFunction" => "functions",
                "LimeProperty" => "properties",
                "LimeEnumerator" => "enumerators",
                "LimeFieldConstructor" => "fieldConstructors",
                "LimeParameter" | "LimeLambdaParameter" => "parameters",
                _ => return Err(format!("unsupported indexed declaration {kind}")),
            };
            let mut candidates = BTreeMap::new();
            if let Some(value) = references.get(&parent) {
                candidates.insert(ref_id(value)?.to_owned(), value);
            }
            // Overloaded containers share an ambiguous path. A child path
            // names that path, while its actual owner can be any one of the
            // numbered containers in the original model.
            if !matches!(kind, "LimeParameter" | "LimeLambdaParameter") {
                for value in numbered_parents.get(&parent).into_iter().flatten() {
                    candidates.insert(ref_id(value)?.to_owned(), value);
                }
            }
            if candidates.is_empty() {
                return Err(format!("missing parent {parent}"));
            }
            let mut owners = Vec::new();
            for value in candidates.values() {
                let node = graph
                    .nodes
                    .get(ref_id(value)?)
                    .ok_or("missing parent node")?;
                if node.properties.contains_key(collection)
                    && array(graph, value, collection)?.contains(element)
                {
                    owners.push(*value);
                }
            }
            if owners.len() > 1 {
                return Err(format!("indexed declaration {name} has multiple parents"));
            }
            let parent_value = owners
                .first()
                .copied()
                .or_else(|| references.get(&parent))
                .ok_or_else(|| format!("missing parent {parent}"))?;
            let stale_overloads = kind == "LimeFunction"
                && array(graph, parent_value, collection)?.is_empty()
                && references.keys().any(|candidate| {
                    candidate.starts_with(&format!("{parent}.")) && candidate.contains(':')
                });
            if owners.is_empty() && !stale_overloads {
                return Err(format!(
                    "indexed declaration {name} is absent from its parent"
                ));
            }
            if kind == "LimeFieldConstructor" {
                let struct_ref = field(graph, element, "structRef")?;
                let target = field(graph, &struct_ref, "type")?;
                let deferred_alias = if target.is_null() || target == *parent_value {
                    false
                } else if class(graph, &struct_ref)? == "LimeLazyTypeRef" {
                    let name = field(graph, &struct_ref, "elementFullName")?;
                    name.as_str() == Some(parent.as_str())
                        && candidates.values().any(|candidate| **candidate == target)
                } else {
                    false
                };
                if !target.is_null() && target != *parent_value && !deferred_alias {
                    return Err(format!(
                        "field constructor {name} refers to a different struct"
                    ));
                }
                let fields = if deferred_alias {
                    array(graph, &target, "fields")?
                } else {
                    array(graph, parent_value, "fields")?
                };
                for reference in array(graph, element, "fieldRefs")? {
                    let target = field(graph, &reference, "element")?;
                    if !target.is_null() && !fields.contains(&target) {
                        return Err(format!(
                            "field constructor {name} refers to a field of another struct"
                        ));
                    }
                }
            }
        }
    }
    // Exception references are valid solely as the owned throws clause of an
    // ordinary indexed function. Check each use, including generic children,
    // rather than trusting a reference node merely because it is also thrown.
    let mut thrown_owners = std::collections::BTreeMap::<String, usize>::new();
    for (id, node) in &graph.nodes {
        let kind = node.class.rsplit('.').next().unwrap_or("");
        for key in [
            "typeRef",
            "errorType",
            "structRef",
            "structTypeRef",
            "parentTypeRef",
            "elementType",
            "keyType",
            "valueType",
        ] {
            if let Some(reference) = node.properties.get(key) {
                if is_type_ref(class(graph, reference)?) {
                    let target = field(graph, reference, "type")?;
                    if !target.is_null()
                        && class(graph, &target)? == "LimeException"
                        && !(kind == "LimeThrownType" && key == "typeRef")
                    {
                        return Err("exception cannot be used as a value type".into());
                    }
                }
            }
        }
        if kind == "LimeFunction" {
            let thrown = &node.properties["thrownType"];
            if !thrown.is_null() {
                *thrown_owners.entry(ref_id(thrown)?.to_owned()).or_default() += 1;
            }
        }
        if kind == "LimeThrownType" && !node.properties.contains_key("typeRef") {
            return Err(format!("invalid thrown type {id}"));
        }
    }
    for (id, node) in &graph.nodes {
        if node.class.ends_with(".LimeThrownType") && thrown_owners.get(id) != Some(&1) {
            return Err("thrown type must have exactly one function owner".into());
        }
    }
    // Measured getter views are constrained by class. Names here are LIME
    // getter names, never resolved C++ names or generator projections.
    if let Some(overlays) = &job.property_overlays {
        for (id, entries) in overlays
            .as_object()
            .ok_or("property_overlays must be an object")?
        {
            let node = graph
                .nodes
                .get(id)
                .ok_or("overlay references unknown node")?;
            let kind = node.class.rsplit('.').next().unwrap_or("");
            for (key, value) in entries.as_object().ok_or("overlay must be an object")? {
                let named = node.properties.contains_key("path")
                    && !matches!(kind, "LimePath" | "LimeComment");
                let permitted = match key.as_str() {
                    "name" | "fullName" => named,
                    "actualType" => {
                        ref_id(value).is_ok()
                            && matches!(
                                kind,
                                "LimeClass"
                                    | "LimeInterface"
                                    | "LimeStruct"
                                    | "LimeEnumeration"
                                    | "LimeException"
                                    | "LimeTypeAlias"
                                    | "LimeLambda"
                                    | "LimeBasicType"
                                    | "LimeList"
                                    | "LimeMap"
                                    | "LimeSet"
                            )
                    }
                    "isEmpty" => kind == "LimeComment",
                    "isVoid" => kind == "LimeReturnType",
                    "exception" => kind == "LimeFunction",
                    "uniqueEnumerators" => kind == "LimeEnumeration",
                    "uninitializedFields" => kind == "LimeStruct",
                    "fields" | "struct" => kind == "LimeFieldConstructor",
                    _ => false,
                };
                if !permitted {
                    return Err(format!("unsupported overlay {kind}.{key}"));
                }
                let valid = match key.as_str() {
                    "name" | "fullName" => value.is_string(),
                    "isEmpty" | "isVoid" => value.is_boolean(),
                    "exception" => value.is_null() || class(graph, value) == Ok("LimeException"),
                    "actualType" => matches!(
                        class(graph, value),
                        Ok("LimeClass"
                            | "LimeInterface"
                            | "LimeStruct"
                            | "LimeEnumeration"
                            | "LimeException"
                            | "LimeTypeAlias"
                            | "LimeLambda"
                            | "LimeBasicType"
                            | "LimeList"
                            | "LimeMap"
                            | "LimeSet")
                    ),
                    "struct" => ref_id(value).is_ok() && class(graph, value) == Ok("LimeStruct"),
                    "uniqueEnumerators" | "uninitializedFields" | "fields" => {
                        value.as_array().is_some_and(|items| {
                            items.iter().all(|item| {
                                ref_id(item).is_ok()
                                    && class(graph, item)
                                        == Ok(if key == "uniqueEnumerators" {
                                            "LimeEnumerator"
                                        } else {
                                            "LimeField"
                                        })
                            })
                        })
                    }
                    _ => false,
                };
                if !valid {
                    return Err(format!("invalid overlay value {kind}.{key}"));
                }
            }
        }
    }
    if let Some(absences) = &job.absent_properties {
        for (id, entries) in absences
            .as_object()
            .ok_or("absent_properties must be an object")?
        {
            let node = graph
                .nodes
                .get(id)
                .ok_or("absence references unknown node")?;
            let kind = node.class.rsplit('.').next().unwrap_or("");
            if !kind.starts_with("Lime")
                || matches!(
                    kind,
                    "LimeModel" | "LimePath" | "LimeAttributes" | "LimeComment"
                )
            {
                return Err(format!("unsupported absence class {kind}"));
            }
            for key in entries.as_array().ok_or("absence must be an array")? {
                let key = key.as_str().ok_or("absence must contain strings")?;
                if ![
                    "propertyElement",
                    "isVirtual",
                    "isConst",
                    "isAsyncHelper",
                    "internalNamespace",
                    "exportName",
                    "functionUsings",
                    "needsExport",
                    "storageQualifier",
                    "iter",
                    "constructorComment",
                    "struct",
                    "structElement",
                ]
                .contains(&key)
                {
                    return Err(format!("unsupported absent property {kind}.{key}"));
                }
            }
        }
    }
    let mut path_is_comment = BTreeMap::<String, bool>::new();
    for node in graph.nodes.values() {
        if let Some(path) = node.properties.get("path").and_then(|v| ref_id(v).ok()) {
            let is_comment = node.class.ends_with(".LimeComment");
            path_is_comment
                .entry(path.to_owned())
                .and_modify(|v| *v &= is_comment)
                .or_insert(is_comment);
        }
    }
    for (id, node) in &graph.nodes {
        let kind = node.class.rsplit('.').next().unwrap_or("");
        let v = json!({"$ref":id});
        if !matches!(
            kind,
            "LimeModel"
                | "LimePath"
                | "LimeAttributes"
                | "LimeComment"
                | "LimeClass"
                | "LimeInterface"
                | "LimeStruct"
                | "LimeEnumeration"
                | "LimeException"
                | "LimeThrownType"
                | "LimeEnumerator"
                | "LimeTypeAlias"
                | "LimeLambda"
                | "LimeLambdaParameter"
                | "LimeFunction"
                | "LimeParameter"
                | "LimeProperty"
                | "LimeField"
                | "LimeFieldConstructor"
                | "LimeConstant"
                | "LimeReturnType"
                | "LimeBasicType"
                | "LimeList"
                | "LimeMap"
                | "LimeSet"
                | "LimeBasicTypeRef"
                | "LimeDirectTypeRef"
                | "LimeAmbiguousTypeRef"
                | "LimeLazyTypeRef"
                | "LimeLazyFieldRef"
                | "LimeValue$Literal"
                | "LimeValue$Null"
                | "LimeValue$Special"
                | "LimeValue$Duration"
                | "LimeValue$Constant"
                | "LimeValue$InitializerList"
                | "LimeValue$StructInitializer"
                | "LimeValue$KeyValuePair"
                | "LimeExternalDescriptor"
                | "LimePositionalTypeRef"
                | "LimeAmbiguousConstantRef"
                | "LimePositionalEnumeratorRef"
                | "LimeLazyFunctionCall"
        ) {
            return Err(format!("unsupported snapshot class {kind}"));
        }
        for name in [
            "includes",
            "forwardDeclarations",
            "headerContext",
            "implementationContext",
            "contentTemplate",
            "functionUsings",
            "equatables",
            "errorEnums",
            "sortedOrder",
            "dependencies",
        ] {
            if node.properties.contains_key(name) {
                return Err(format!("generator projection {name} forbidden in snapshot"));
            }
        }
        if matches!(kind, "LimeException" | "LimeEnumeration")
            && job
                .property_overlays
                .as_ref()
                .and_then(|o| o.get(id))
                .and_then(|o| o.get("actualType"))
                .is_some_and(|actual| actual != &v)
        {
            return Err("contradictory actualType getter".into());
        }
        if kind == "LimeException" {
            if !all_references.contains(id) {
                return Err("unindexed exception".into());
            }
            let reference = field(graph, &v, "errorType")?;
            let target = field(graph, &reference, "type")?;
            if field(graph, &reference, "isNullable")? != json!(false)
                || (!target.is_null() && !is_type(class(graph, &target)?))
            {
                return Err("invalid exception payload".into());
            }
        }
        if kind == "LimeFunction" {
            let thrown = field(graph, &v, "thrownType")?;
            if !thrown.is_null() {
                let reference = field(graph, &thrown, "typeRef")?;
                let target = field(graph, &reference, "type")?;
                if field(graph, &reference, "isNullable")? != json!(false)
                    || (!target.is_null()
                        && (class(graph, &target)? != "LimeException"
                            || !all_references.contains(ref_id(&target)?)))
                {
                    return Err("unsupported throwing function".into());
                }
            }
            let expected = if thrown.is_null() {
                Value::Null
            } else {
                let reference = field(graph, &thrown, "typeRef")?;
                field(graph, &reference, "type")?
            };
            if job
                .property_overlays
                .as_ref()
                .and_then(|v| v.get(id))
                .and_then(|v| v.get("exception"))
                .is_some_and(|supplied| supplied != &expected)
            {
                return Err("contradictory function exception getter".into());
            }
        }
        if kind == "LimeAttributes" {
            let attrs = node
                .properties
                .get("attributes")
                .and_then(Value::as_object)
                .ok_or("invalid attributes")?;
            const GROUPS: &[&str] = &[
                "AFTER_CONSTRUCTION",
                "CPP",
                "JAVA",
                "KOTLIN",
                "SWIFT",
                "DART",
                "ASYNC",
                "ASYNC_DECORATOR",
                "ASYNC_TASK_HANDLE",
                "CACHED",
                "DEPRECATED",
                "ENABLE_IF",
                "EQUATABLE",
                "IMMUTABLE",
                "INTERNAL",
                "NO_CACHE",
                "OPTIMIZED",
                "OVERLOADED",
                "SERIALIZABLE",
                "SKIP",
            ];
            const KEYS: &[&str] = &[
                "NAME",
                "ACCESSORS",
                "ATTRIBUTE",
                "CALLBACK",
                "CONST",
                "DEFAULT",
                "ENABLE_IF",
                "ENUM_VALUES",
                "ERROR",
                "FULL_NAME",
                "FUNCTION_NAME",
                "FUNCTION",
                "INTERNAL",
                "LABEL",
                "MESSAGE",
                "NOEXCEPT",
                "OPTION_SET",
                "PARAMETER_DEFAULTS",
                "POSITIONAL_DEFAULTS",
                "PUBLIC",
                "REF",
                "RESULT",
                "SKIP",
                "TAG",
                "TYPE",
                "TO_STRING",
                "WEAK",
            ];
            for (group, value) in attrs {
                if !GROUPS.contains(&group.as_str()) {
                    return Err(format!("invalid attribute group {group}"));
                }
                let entries = value.as_object().ok_or("invalid attribute group")?;
                if let Some(key) = entries.keys().find(|k| !KEYS.contains(&k.as_str())) {
                    return Err(format!("invalid attribute key {key}"));
                }
            }
        }
        if job.version == 1
            && kind == "LimeComment"
            && (node.properties.get("isEmpty") != Some(&Value::Bool(true))
                || node.properties.get("isExcluded") != Some(&Value::Bool(false))
                || node
                    .properties
                    .get("placeholders")
                    .and_then(Value::as_object)
                    .is_none_or(|v| !v.is_empty()))
        {
            return Err("nonempty or unavailable documentation is unsupported".into());
        }
        if kind == "LimePath" {
            for part in array(graph, &v, "head")? {
                if !part.as_str().is_some_and(cpp_identifier) {
                    return Err("invalid package path".into());
                }
            }
            let tail = array(graph, &v, "tail")?;
            for (i, part) in tail.iter().enumerate() {
                let comment_only = job.version == 2 && path_is_comment.get(id) == Some(&true);
                if !part.as_str().is_some_and(|s| {
                    (!s.is_empty() && !s.chars().any(char::is_control))
                        || (s.is_empty() && (i + 1 == tail.len() || comment_only))
                }) {
                    return Err("invalid declaration path".into());
                }
            }
            let suffix = field(graph, &v, "disambiguator")?;
            if !suffix
                .as_str()
                .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err("invalid path disambiguator".into());
            }
        }
        for member in [
            "classes",
            "interfaces",
            "structs",
            "enumerations",
            "exceptions",
            "typeAliases",
            "lambdas",
            "constants",
            "fields",
            "functions",
            "properties",
            "enumerators",
            "fieldConstructors",
        ] {
            if kind == "LimeFieldConstructor" && member == "fields" {
                continue;
            }
            if let Some(items) = node.properties.get(member) {
                for child in items
                    .as_array()
                    .ok_or_else(|| format!("{kind}.{member} must be an array"))?
                {
                    if !all_references.contains(ref_id(child)?) {
                        return Err(format!("unindexed {kind}.{member} member"));
                    }
                    let parent_path = field(graph, &v, "path")?;
                    let child_path = field(graph, child, "path")?;
                    let parent_head = array(graph, &parent_path, "head")?;
                    let parent_tail = array(graph, &parent_path, "tail")?;
                    let child_head = array(graph, &child_path, "head")?;
                    let child_tail = array(graph, &child_path, "tail")?;
                    if parent_head != child_head
                        || child_tail.len() != parent_tail.len() + 1
                        || !child_tail.starts_with(&parent_tail)
                    {
                        return Err(format!("invalid owner of {kind}.{member} member"));
                    }
                }
            }
        }
    }
    Ok(())
}
fn ref_id(value: &Value) -> Result<&str, String> {
    value
        .as_object()
        .filter(|m| m.len() == 1)
        .and_then(|m| m.get("$ref"))
        .and_then(Value::as_str)
        .ok_or_else(|| "expected reference".into())
}

// Frontend getters that are functions of stored edges are recomputed here so a
// caller cannot freeze a stale declaration, constructor, or return-type view.
fn derived_overlays(graph: &Graph, job: &Job) -> Result<Value, String> {
    let mut result = job.property_overlays.clone().unwrap_or_else(|| json!({}));
    let map = result.as_object_mut().ok_or("invalid property overlays")?;
    let live = live_nodes(graph)?;
    for (id, node) in &graph.nodes {
        if !live.contains(id) {
            continue;
        }
        let kind = node.class.rsplit('.').next().unwrap_or("");
        let this = json!({"$ref":id});
        let mut updates = serde_json::Map::new();
        if node.properties.contains_key("path")
            && !matches!(
                kind,
                "LimeComment" | "LimeBasicType" | "LimeList" | "LimeMap" | "LimeSet"
            )
        {
            let path = field(graph, &this, "path")?;
            let head = array(graph, &path, "head")?;
            let tail = array(graph, &path, "tail")?;
            if let Some(name) = tail.last() {
                let suffix = field(graph, &path, "disambiguator")?;
                let suffix = suffix.as_str().ok_or("invalid disambiguator")?;
                let full = head
                    .iter()
                    .chain(&tail)
                    .map(|v| v.as_str().ok_or("invalid path"))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(".");
                updates.insert("name".into(), name.clone());
                updates.insert(
                    "fullName".into(),
                    json!(if suffix.is_empty() {
                        full
                    } else {
                        format!("{full}:{suffix}")
                    }),
                );
            }
        }
        if is_type(kind) {
            let mut target = this.clone();
            let mut seen = BTreeSet::new();
            while class(graph, &target)? == "LimeTypeAlias" {
                if !seen.insert(ref_id(&target)?.to_owned()) {
                    return Err("cyclic type alias".into());
                }
                let reference = field(graph, &target, "typeRef")?;
                target = field(graph, &reference, "type")?;
            }
            updates.insert("actualType".into(), target);
        }
        match kind {
            "LimeExternalDescriptor" => {
                let descriptors = node
                    .properties
                    .get("descriptors")
                    .and_then(Value::as_object)
                    .ok_or("invalid external descriptors")?;
                for platform in ["cpp", "java", "kotlin", "swift", "dart"] {
                    updates.insert(
                        platform.into(),
                        descriptors
                            .iter()
                            .find(|(name, _)| name.eq_ignore_ascii_case(platform))
                            .map(|(_, v)| v.clone())
                            .unwrap_or(Value::Null),
                    );
                }
            }
            "LimeEnumerator" => {
                if let Some(value) = node.properties.get("value") {
                    updates.insert("value".into(), value.clone());
                }
            }
            "LimeStruct" => {
                let fields = array(graph, &this, "fields")?;
                let mut uninitialized = Vec::new();
                for item in fields {
                    if field(graph, &item, "defaultValue")?.is_null() {
                        uninitialized.push(item);
                    }
                }
                updates.insert("uninitializedFields".into(), json!(uninitialized));
            }
            "LimeEnumeration" => {
                let mut unique = Vec::new();
                for item in array(graph, &this, "enumerators")? {
                    let explicit = field(graph, &item, "explicitValue")?;
                    if explicit.is_null() || class(graph, &explicit)? != "LimeValue$Constant" {
                        unique.push(item);
                    }
                }
                updates.insert("uniqueEnumerators".into(), json!(unique));
            }
            "LimeFieldConstructor" => {
                let struct_ref = field(graph, &this, "structRef")?;
                updates.insert("struct".into(), field(graph, &struct_ref, "type")?);
                let mut fields = Vec::new();
                for f in array(graph, &this, "fieldRefs")? {
                    fields.push(field(graph, &f, "element")?);
                }
                updates.insert("fields".into(), json!(fields));
            }
            "LimeFunction" => {
                let thrown = field(graph, &this, "thrownType")?;
                let exception = if thrown.is_null() {
                    Value::Null
                } else {
                    let reference = field(graph, &thrown, "typeRef")?;
                    field(graph, &reference, "type")?
                };
                updates.insert("exception".into(), exception);
            }
            "LimeReturnType" => {
                let reference = field(graph, &this, "typeRef")?;
                let nullable = field(graph, &reference, "isNullable")?
                    .as_bool()
                    .ok_or("invalid nullability")?;
                let mut ty = field(graph, &reference, "type")?;
                let mut seen = BTreeSet::new();
                while class(graph, &ty)? == "LimeTypeAlias" {
                    if !seen.insert(ref_id(&ty)?.to_owned()) {
                        return Err("cyclic type alias".into());
                    }
                    let target = field(graph, &ty, "typeRef")?;
                    ty = field(graph, &target, "type")?;
                }
                let is_void = !nullable
                    && class(graph, &ty)? == "LimeBasicType"
                    && field(graph, &ty, "typeId")?
                        .get("name")
                        .and_then(Value::as_str)
                        == Some("VOID");
                updates.insert("isVoid".into(), json!(is_void));
            }
            _ => (),
        }
        if !updates.is_empty() {
            let target = map
                .entry(id)
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or("invalid overlay")?;
            target.extend(updates);
        }
    }
    Ok(result)
}

// Reference-model snapshots expose stored Kotlin fields, not arbitrary object
// properties. Keep this closed so a field cannot shadow a generator local.
fn validate_snapshot_shape(snapshot: &Value) -> Result<(), String> {
    let snapshot = snapshot.as_object().ok_or("snapshot must be an object")?;
    if snapshot
        .keys()
        .any(|k| !["schema", "version", "root", "nodes"].contains(&k.as_str()))
    {
        return Err("unknown snapshot property".into());
    }
    for node in snapshot
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or("snapshot nodes must be an array")?
    {
        let node = node.as_object().ok_or("invalid snapshot node")?;
        if node
            .keys()
            .any(|k| !["id", "class", "properties"].contains(&k.as_str()))
        {
            return Err("unknown snapshot node property".into());
        }
        let name = node
            .get("class")
            .and_then(Value::as_str)
            .ok_or("invalid node class")?;
        let kind = name
            .strip_prefix("com.here.gluecodium.model.lime.")
            .ok_or("unsupported model package")?;
        let allowed = match kind {
            "LimeModel" => "auxiliaryElements fileNameMap referenceMap topElements",
            "LimePath" => "disambiguator head tail",
            "LimeAttributes" => "attributes",
            "LimeComment" => "isExcluded path placeholders",
            "LimeClass" => "attributes childTypes classes comment constants enumerations exceptions external functions interfaces isOpen lambdas parents path properties structs typeAliases",
            "LimeInterface" => "attributes childTypes classes comment constants enumerations exceptions external functions interfaces isNarrow isOpen lambdas parents path properties structs typeAliases",
            "LimeStruct" => "attributes childTypes classes comment constants constructorComment enumerations exceptions external fieldConstructors fields functions interfaces lambdas path properties structs typeAliases",
            "LimeEnumeration" => "attributes childTypes comment enumerators external path",
            "LimeException" => "attributes childTypes comment errorType external path",
            "LimeThrownType" => "comment typeRef",
            "LimeEnumerator" => "attributes comment explicitValue external path",
            "LimeTypeAlias" => "attributes childTypes comment external path typeRef",
            "LimeLambda" => "attributes childTypes comment external parameters path returnType",
            "LimeLambdaParameter" => "attributes comment external isNamedParameter path typeRef",
            "LimeFunction" => "attributes comment external isConstructor isStatic parameters path returnType thrownType",
            "LimeParameter" => "attributes comment external path typeRef",
            "LimeProperty" => "additionalDescriptionComment attributes comment external getter isStatic path setter typeRef valueComment",
            "LimeField" => "attributes comment defaultValue external path typeRef",
            "LimeFieldConstructor" => "attributes comment external fieldRefs path structRef",
            "LimeConstant" => "attributes comment external path typeRef value",
            "LimeReturnType" => "attributes comment typeRef",
            "LimeBasicType" => "attributes childTypes comment external path typeId",
            "LimeList" | "LimeSet" => "attributes childTypes comment elementType external path",
            "LimeMap" => "attributes childTypes comment external keyType path valueType",
            "LimeBasicTypeRef" | "LimeLazyTypeRef" => "attributes element elementFullName isNullable type",
            "LimeDirectTypeRef" | "LimeAmbiguousTypeRef" => "attributes element isNullable type",
            "LimeLazyFieldRef" => "attributes element",
            "LimeValue$Literal" => "attributes typeRef value",
            "LimeValue$Null" => "attributes typeRef",
            "LimeValue$Special" => "attributes typeRef value",
            "LimeValue$Duration" => "attributes timeUnit typeRef value",
            "LimeValue$Constant" => "attributes typeRef valueRef",
            "LimeValue$InitializerList" | "LimeValue$StructInitializer" => "attributes typeRef values",
            "LimeValue$KeyValuePair" => "attributes key typeRef value",
            "LimeExternalDescriptor" => "descriptors",
            "LimePositionalTypeRef" => "attributes element isNullable type",
            "LimeAmbiguousConstantRef" => "attributes element",
            "LimePositionalEnumeratorRef" => "attributes element index typeRef",
            "LimeLazyFunctionCall" => "element elementFullName parameters",
            _ => return Err(format!("unsupported snapshot class {kind}")),
        };
        let properties = node
            .get("properties")
            .and_then(Value::as_object)
            .ok_or("invalid node properties")?;
        let expected: BTreeSet<_> = allowed.split_whitespace().collect();
        let actual: BTreeSet<_> = properties.keys().map(String::as_str).collect();
        let extras: BTreeSet<_> =
            if matches!(kind, "LimeAmbiguousTypeRef" | "LimeAmbiguousConstantRef") {
                ["relativePath", "parentPaths", "imports"]
                    .into_iter()
                    .collect()
            } else if kind == "LimePositionalTypeRef" {
                ["parentTypeRef", "index"].into_iter().collect()
            } else if kind == "LimeLazyFieldRef" {
                ["structTypeRef", "fieldName"].into_iter().collect()
            } else {
                BTreeSet::new()
            };
        if !expected.is_subset(&actual) || !actual.difference(&expected).all(|p| extras.contains(p))
        {
            return Err(format!(
                "invalid stored properties on {kind}: missing {:?}, unknown {:?}",
                expected.difference(&actual).collect::<Vec<_>>(),
                actual.difference(&expected).collect::<Vec<_>>()
            ));
        }
        if (kind == "LimePositionalTypeRef"
            && actual.contains("parentTypeRef") != actual.contains("index"))
            || (kind == "LimeLazyFieldRef"
                && actual.contains("structTypeRef") != actual.contains("fieldName"))
        {
            return Err(format!("incomplete raw reference facts on {kind}"));
        }
    }
    Ok(())
}

fn is_type(kind: &str) -> bool {
    matches!(
        kind,
        "LimeBasicType"
            | "LimeList"
            | "LimeMap"
            | "LimeSet"
            | "LimeClass"
            | "LimeInterface"
            | "LimeStruct"
            | "LimeEnumeration"
            | "LimeException"
            | "LimeTypeAlias"
            | "LimeLambda"
    )
}
fn is_type_ref(kind: &str) -> bool {
    matches!(
        kind,
        "LimeBasicTypeRef"
            | "LimeDirectTypeRef"
            | "LimeAmbiguousTypeRef"
            | "LimeLazyTypeRef"
            | "LimePositionalTypeRef"
    )
}
fn validate_snapshot_values(graph: &Graph, snapshot: &Value) -> Result<(), String> {
    fn enum_value(value: &Value, class: &str, names: &[&str]) -> bool {
        value.as_object().is_some_and(|m| m.len() == 2)
            && value.get("enum").and_then(Value::as_str) == Some(class)
            && value
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| names.contains(&name))
    }
    let root = graph.root.as_ref().ok_or("missing model root")?;
    let references = field(graph, root, "referenceMap")?;
    let references = references.as_object().ok_or("invalid reference map")?;
    for raw in snapshot["nodes"].as_array().ok_or("invalid nodes")? {
        let kind = raw["class"].as_str().unwrap().rsplit('.').next().unwrap();
        let properties = raw["properties"].as_object().ok_or("invalid properties")?;
        for (key, value) in properties {
            let target = |v: &Value, expected: &str| -> bool {
                ref_id(v).is_ok()
                    && class(graph, v).is_ok_and(|actual| match expected {
                        "type" => is_type(actual),
                        "typeRef" => is_type_ref(actual),
                        "value" => actual.starts_with("LimeValue$"),
                        "root" => matches!(
                            actual,
                            "LimeClass"
                                | "LimeInterface"
                                | "LimeStruct"
                                | "LimeEnumeration"
                                | "LimeException"
                                | "LimeTypeAlias"
                                | "LimeLambda"
                        ),
                        other => actual == other,
                    })
            };
            let list = |v: &Value, expected: &str| {
                v.as_array()
                    .is_some_and(|a| a.iter().all(|v| target(v, expected)))
            };
            let valid = match key.as_str() {
                "isExcluded" | "isOpen" | "isNarrow" | "isConstructor" | "isStatic"
                | "isNamedParameter" | "isNullable" => value.is_boolean(),
                "disambiguator" | "elementFullName" => value.is_string(),
                "value" if kind == "LimeValue$Literal" => value.is_string(),
                "head" | "tail" | "relativePath" => value
                    .as_array()
                    .is_some_and(|a| a.iter().all(Value::is_string)),
                "fileNameMap" => value
                    .as_object()
                    .is_some_and(|m| m.values().all(Value::is_string)),
                "referenceMap" => value
                    .as_object()
                    .is_some_and(|m| m.values().all(|v| ref_id(v).is_ok())),
                "placeholders" | "attributes"
                    if kind == "LimeComment" || kind == "LimeAttributes" =>
                {
                    value.is_object()
                }
                "attributes" => target(value, "LimeAttributes"),
                "descriptors" if kind == "LimeExternalDescriptor" => {
                    value.as_object().is_some_and(|m| {
                        m.values().all(|v| {
                            v.as_object()
                                .is_some_and(|m| m.values().all(Value::is_string))
                        })
                    })
                }
                "index" if kind == "LimePositionalTypeRef" => {
                    value.as_u64().is_some_and(|v| v <= i32::MAX as u64)
                }
                "index" => value.as_i64().is_some_and(|v| i32::try_from(v).is_ok()),
                "fieldName" if kind == "LimeLazyFieldRef" => {
                    value.as_str().is_some_and(|v| !v.is_empty())
                }
                "path" => target(value, "LimePath"),
                "parentPaths" | "imports" => list(value, "LimePath"),
                "comment"
                | "constructorComment"
                | "valueComment"
                | "additionalDescriptionComment" => target(value, "LimeComment"),
                "topElements" | "auxiliaryElements" => list(value, "root"),
                "childTypes" => list(value, "typeRef"),
                "classes" => list(value, "LimeClass"),
                "interfaces" => list(value, "LimeInterface"),
                "structs" => list(value, "LimeStruct"),
                "enumerations" => list(value, "LimeEnumeration"),
                "typeAliases" => list(value, "LimeTypeAlias"),
                "lambdas" => list(value, "LimeLambda"),
                "constants" => list(value, "LimeConstant"),
                "fields" => list(value, "LimeField"),
                "fieldConstructors" => list(value, "LimeFieldConstructor"),
                "functions" => list(value, "LimeFunction"),
                "properties" => list(value, "LimeProperty"),
                "enumerators" => list(value, "LimeEnumerator"),
                "parameters" => list(
                    value,
                    if kind == "LimeLambda" {
                        "LimeLambdaParameter"
                    } else {
                        "LimeParameter"
                    },
                ),
                "fieldRefs" => list(value, "LimeLazyFieldRef"),
                "parents" => list(value, "typeRef"),
                "exceptions" => list(value, "LimeException"),
                "typeRef" | "errorType" | "structRef" | "elementType" | "keyType" | "valueType"
                | "parentTypeRef" | "structTypeRef" => target(value, "typeRef"),
                "returnType" => target(value, "LimeReturnType"),
                "type" if kind == "LimeAmbiguousTypeRef" && value.is_null() => {
                    properties.contains_key("relativePath")
                }
                "type" if kind == "LimePositionalTypeRef" && value.is_null() => {
                    properties.contains_key("parentTypeRef") && properties.contains_key("index")
                }
                "type" => target(
                    value,
                    if kind == "LimeBasicTypeRef" {
                        "LimeBasicType"
                    } else {
                        "type"
                    },
                ),
                "element"
                    if matches!(kind, "LimeAmbiguousTypeRef" | "LimeAmbiguousConstantRef")
                        && value.is_null() =>
                {
                    properties.contains_key("relativePath")
                }
                "element" if kind == "LimePositionalTypeRef" && value.is_null() => {
                    properties.contains_key("parentTypeRef") && properties.contains_key("index")
                }
                "element" if kind == "LimePositionalEnumeratorRef" && value.is_null() => true,
                "element" if kind == "LimeLazyFieldRef" && value.is_null() => {
                    properties.contains_key("structTypeRef") && properties.contains_key("fieldName")
                }
                "element" if kind == "LimeLazyFunctionCall" && value.is_null() => properties
                    .get("elementFullName")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty()),
                "element"
                    if matches!(
                        kind,
                        "LimeAmbiguousConstantRef" | "LimePositionalEnumeratorRef"
                    ) =>
                {
                    target(value, "LimeConstant") || target(value, "LimeEnumerator")
                }
                "element" if kind == "LimeLazyFunctionCall" => target(value, "LimeFunction"),
                "element" if kind == "LimeLazyFieldRef" => target(value, "LimeField"),
                "element" => target(
                    value,
                    if kind == "LimeBasicTypeRef" {
                        "LimeBasicType"
                    } else {
                        "type"
                    },
                ),
                "getter" | "setter" => value.is_null() || target(value, "LimeFunction"),
                "explicitValue" | "defaultValue" => value.is_null() || target(value, "value"),
                "value" if kind == "LimeConstant" => target(value, "value"),
                "external" => value.is_null() || target(value, "LimeExternalDescriptor"),
                "valueRef" => {
                    target(value, "LimeAmbiguousConstantRef")
                        || target(value, "LimePositionalEnumeratorRef")
                }
                "values" => list(value, "value"),
                "key" => target(value, "value"),
                "value" if kind == "LimeValue$KeyValuePair" => target(value, "value"),
                "value" if kind == "LimeValue$Duration" => value.is_string(),
                "value" if kind == "LimeValue$Special" => enum_value(
                    value,
                    "com.here.gluecodium.model.lime.LimeValue$Special$ValueId",
                    &["NAN", "INFINITY", "NEGATIVE_INFINITY"],
                ),
                "timeUnit" => enum_value(
                    value,
                    "com.here.gluecodium.model.lime.LimeValue$Duration$TimeUnit",
                    &[
                        "DAY",
                        "HOUR",
                        "MINUTE",
                        "SECOND",
                        "MILLISECOND",
                        "MICROSECOND",
                        "NANOSECOND",
                    ],
                ),
                "thrownType" => value.is_null() || target(value, "LimeThrownType"),
                "typeId" => {
                    value.get("enum").and_then(Value::as_str)
                        == Some("com.here.gluecodium.model.lime.LimeBasicType$TypeId")
                        && value.get("name").and_then(Value::as_str).is_some_and(|v| {
                            [
                                "VOID", "INT8", "UINT8", "INT16", "UINT16", "INT32", "UINT32",
                                "INT64", "UINT64", "FLOAT", "DOUBLE", "BOOLEAN", "STRING", "BLOB",
                                "DATE", "DURATION", "LOCALE",
                            ]
                            .contains(&v)
                        })
                        && value.as_object().is_some_and(|m| m.len() == 2)
                }
                _ => false,
            };
            if !valid {
                return Err(format!("invalid stored property {kind}.{key}"));
            }
        }
        if is_type_ref(kind) && properties.get("element") != properties.get("type") {
            return Err(format!("inconsistent {kind} type and element"));
        }
        if kind == "LimeLazyTypeRef" {
            let name = properties
                .get("elementFullName")
                .and_then(Value::as_str)
                .ok_or("invalid lazy type name")?;
            if references.get(name) != properties.get("element") {
                return Err(format!(
                    "lazy type reference {name} does not match referenceMap"
                ));
            }
        }
        if kind == "LimeBasicTypeRef" {
            let ty = properties.get("type").ok_or("missing type")?;
            let id = field(graph, ty, "typeId")?;
            if properties.get("elementFullName").and_then(Value::as_str)
                != id.get("name").and_then(Value::as_str)
            {
                return Err("inconsistent basic type reference name".into());
            }
        }
        if let Some(children) = properties.get("childTypes") {
            let expected = match kind {
                "LimeList" | "LimeSet" => Some(vec![properties["elementType"].clone()]),
                "LimeMap" => Some(vec![
                    properties["keyType"].clone(),
                    properties["valueType"].clone(),
                ]),
                "LimeStruct" => Some(
                    properties["fields"]
                        .as_array()
                        .ok_or("invalid fields")?
                        .iter()
                        .map(|v| field(graph, v, "typeRef"))
                        .collect::<Result<Vec<_>, _>>()?,
                ),
                "LimeBasicType" => None,
                _ => Some(vec![]),
            };
            if expected.is_some_and(|v| children.as_array() != Some(&v)) {
                return Err(format!("inconsistent {kind} childTypes"));
            }
            if kind == "LimeBasicType" {
                let items = children.as_array().ok_or("invalid childTypes")?;
                let blob = properties["typeId"]["name"] == "BLOB";
                if items.len() != usize::from(blob) {
                    return Err("inconsistent basic type children".into());
                }
                if blob {
                    let ty = field(graph, &items[0], "type")?;
                    if field(graph, &ty, "typeId")?["name"] != "UINT8" {
                        return Err("invalid blob element type".into());
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_method_names(graph: &Graph, options: &Options) -> Result<(), String> {
    let config = NativeCppConfig {
        root_namespace: options.root_namespace.clone(),
        internal_namespace: options.internal_namespace.clone(),
        predicates: true,
        sorters: true,
        name_rules: options.name_rules.clone(),
        werror_doc_links: options.werror.iter().any(|v| v == "DocLinks"),
    };
    let resolver = template::native_cpp::NativeCppResolver::new(graph, config.clone())?;
    let root = graph.root.as_ref().ok_or("missing root")?;
    let references = field(graph, root, "referenceMap")?;
    let indexed: BTreeSet<_> = references
        .as_object()
        .ok_or("invalid referenceMap")?
        .values()
        .filter_map(|v| ref_id(v).ok())
        .collect();
    for id in indexed {
        let node = graph.nodes.get(id).ok_or("missing indexed node")?;
        let kind = node.class.rsplit('.').next().unwrap_or("");
        if !matches!(kind, "LimeClass" | "LimeInterface" | "LimeStruct") {
            continue;
        }
        let this = json!({"$ref":id});
        let mut signatures = BTreeSet::new();
        for function in array(graph, &this, "functions")? {
            if !filter::retained_for_signature(graph, &function)? {
                continue;
            }
            let name = function_signature_name(graph, &config, &function)?;
            let signature = resolver.signature(graph, &function)?;
            if !signatures.insert((name.clone(), signature)) {
                return Err(format!("C++ conflicting overloads: {name}"));
            }
        }
        if kind == "LimeStruct" {
            let mut constructors = BTreeSet::new();
            let retained_fields = array(graph, &this, "fields")?;
            for constructor in array(graph, &this, "fieldConstructors")? {
                let struct_ref = field(graph, &constructor, "structRef")?;
                if field(graph, &struct_ref, "type")? != this {
                    return Err("field constructor has an unresolved struct reference".into());
                }
                let name = function_signature_name(graph, &config, &constructor)?;
                let mut signature = Vec::new();
                for reference in array(graph, &constructor, "fieldRefs")? {
                    let field_node = field(graph, &reference, "element")?;
                    if !retained_fields.contains(&field_node) {
                        return Err("field constructor references a filtered field".into());
                    }
                    signature.push(
                        resolver.signature_type(graph, &field(graph, &field_node, "typeRef")?)?,
                    );
                }
                if !constructors.insert(signature.clone()) {
                    return Err(format!("C++ conflicting constructor overloads: {name}"));
                }
                if filter::retained_for_signature(graph, &constructor)?
                    && !signatures.insert((name.clone(), signature))
                {
                    return Err(format!("C++ conflicting constructor overloads: {name}"));
                }
            }
        }
    }
    Ok(())
}

fn validate_type_cycles(graph: &Graph) -> Result<(), String> {
    fn visit(
        graph: &Graph,
        ty: &Value,
        active: &mut BTreeSet<String>,
        done: &mut BTreeSet<String>,
    ) -> Result<(), String> {
        let kind = class(graph, ty)?;
        if !matches!(kind, "LimeTypeAlias" | "LimeList" | "LimeSet" | "LimeMap") {
            return Ok(());
        }
        let id = ref_id(ty)?.to_owned();
        if done.contains(&id) {
            return Ok(());
        }
        if !active.insert(id.clone()) {
            return Err("cyclic alias or generic type".into());
        }
        if active.len() > 128 {
            return Err("type nesting limit exceeded".into());
        }
        let keys: &[&str] = match kind {
            "LimeTypeAlias" => &["typeRef"],
            "LimeList" | "LimeSet" => &["elementType"],
            "LimeMap" => &["keyType", "valueType"],
            _ => unreachable!(),
        };
        for key in keys {
            let reference = field(graph, ty, key)?;
            visit(graph, &field(graph, &reference, "type")?, active, done)?;
        }
        active.remove(&id);
        done.insert(id);
        Ok(())
    }
    let mut done = BTreeSet::new();
    let live = live_nodes(graph)?;
    for (id, node) in &graph.nodes {
        if live.contains(id)
            && matches!(
                node.class.rsplit('.').next().unwrap_or(""),
                "LimeTypeAlias" | "LimeList" | "LimeSet" | "LimeMap"
            )
        {
            visit(graph, &json!({"$ref":id}), &mut BTreeSet::new(), &mut done)?;
        }
    }
    Ok(())
}

fn validate_values(graph: &Graph) -> Result<(), String> {
    fn visit(graph: &Graph, value: &Value, active: &mut BTreeSet<String>) -> Result<(), String> {
        if value.is_null() {
            return Ok(());
        }
        let id = ref_id(value)?.to_owned();
        if !active.insert(id.clone()) || active.len() > 128 {
            return Err("cyclic value".into());
        }
        match class(graph, value)? {
            "LimeValue$Literal" => validate_literal(graph, value)?,
            "LimeValue$InitializerList" | "LimeValue$StructInitializer" => {
                for child in array(graph, value, "values")? {
                    visit(graph, &child, active)?;
                }
            }
            "LimeValue$KeyValuePair" => {
                visit(graph, &field(graph, value, "key")?, active)?;
                visit(graph, &field(graph, value, "value")?, active)?;
            }
            "LimeValue$Null" | "LimeValue$Special" | "LimeValue$Duration"
            | "LimeValue$Constant" => (),
            _ => return Err("invalid value class".into()),
        }
        active.remove(&id);
        Ok(())
    }
    let root = graph.root.as_ref().ok_or("missing model root")?;
    let references = field(graph, root, "referenceMap")?;
    for id in references
        .as_object()
        .ok_or("invalid reference map")?
        .values()
        .map(ref_id)
        .collect::<Result<BTreeSet<_>, _>>()?
    {
        let v = json!({"$ref":id});
        let key = match class(graph, &v)? {
            "LimeField" => "defaultValue",
            "LimeConstant" => "value",
            "LimeEnumerator" => "explicitValue",
            _ => continue,
        };
        visit(graph, &field(graph, &v, key)?, &mut BTreeSet::new())?;
    }
    Ok(())
}
fn validate_literal(graph: &Graph, literal: &Value) -> Result<(), String> {
    let reference = field(graph, literal, "typeRef")?;
    let mut ty = field(graph, &reference, "type")?;
    let mut seen = BTreeSet::new();
    while class(graph, &ty)? == "LimeTypeAlias" {
        if !seen.insert(ref_id(&ty)?.to_owned()) {
            return Err("cyclic literal type".into());
        }
        let reference = field(graph, &ty, "typeRef")?;
        ty = field(graph, &reference, "type")?;
    }
    if class(graph, &ty)? != "LimeBasicType" {
        return Err("unsupported nonbasic literal".into());
    }
    let id = field(graph, &ty, "typeId")?;
    let id = id["name"].as_str().ok_or("invalid literal type")?;
    let value = field(graph, literal, "value")?;
    let text = value.as_str().ok_or("invalid literal")?;
    // Kotlin retains digit separators in the model's literal token. Validate
    // the number without changing the token passed to the templates.
    let numeric = text.replace('_', "");
    if !matches!(id, "STRING" | "DATE" | "LOCALE")
        && text.contains('_')
        && !crate::valid_number(text.strip_prefix(['-', '+']).unwrap_or(text))
    {
        return Err("invalid numeric literal separators".into());
    }
    let valid = match id {
        "BOOLEAN" => ["true", "false"].contains(&text),
        "INT8" => numeric.parse::<i8>().is_ok(),
        "UINT8" => numeric.parse::<u8>().is_ok(),
        "INT16" => numeric.parse::<i16>().is_ok(),
        "UINT16" => numeric.parse::<u16>().is_ok(),
        "INT32" => numeric.parse::<i32>().is_ok(),
        "UINT32" => numeric.parse::<u32>().is_ok(),
        "INT64" => numeric.parse::<i64>().is_ok(),
        "UINT64" => numeric.parse::<u64>().is_ok(),
        "FLOAT" => numeric.parse::<f32>().is_ok_and(f32::is_finite),
        "DOUBLE" => numeric.parse::<f64>().is_ok_and(f64::is_finite),
        "STRING" => text
            .chars()
            .all(|c| !c.is_control() || ['\n', '\r', '\t', '\u{8}'].contains(&c)),
        "DATE" => template::native_cpp::epoch_seconds(text).is_some(),
        "LOCALE" => template::native_cpp::normalize_locale(text).is_some(),
        _ => false,
    };
    if !valid {
        return Err(format!("unsupported or invalid {id} literal"));
    }
    Ok(())
}

#[cfg(test)]
mod model_tests {
    use super::*;

    #[test]
    fn signature_names_follow_cpp_rules_even_for_external_functions() {
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/cpp-generation-goldens/default/job.json"),
        )
        .unwrap();
        let job: Value = serde_json::from_slice(&bytes).unwrap();
        let mut graph = Graph::import_with_absences(
            job.get("snapshot"),
            job.get("property_overlays"),
            job.get("absent_properties"),
        )
        .unwrap();
        let function = json!({"$ref":"n36"});
        let mut descriptor = graph.nodes["n94"].clone();
        descriptor.class = "com.here.gluecodium.model.lime.LimeExternalDescriptor".into();
        descriptor.properties = serde_json::Map::from_iter([(
            "descriptors".into(),
            json!({"cpp":{"name":"external_name"}}),
        )]);
        graph
            .nodes
            .insert("signature-test-descriptor".into(), descriptor);
        graph.nodes.get_mut("n36").unwrap().properties.insert(
            "external".into(),
            json!({"$ref":"signature-test-descriptor"}),
        );
        let config = NativeCppConfig::default();
        assert_eq!(
            function_signature_name(&graph, &config, &function).unwrap(),
            "run"
        );
        let attributes = field(&graph, &function, "attributes").unwrap();
        graph
            .nodes
            .get_mut(ref_id(&attributes).unwrap())
            .unwrap()
            .properties
            .insert("attributes".into(), json!({"CPP":{"NAME":"renamed"}}));
        assert_eq!(
            function_signature_name(&graph, &config, &function).unwrap(),
            "renamed"
        );
    }
}
