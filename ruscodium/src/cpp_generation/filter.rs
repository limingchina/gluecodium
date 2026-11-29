//! Filter model declarations using Gluecodium's platform and tag predicates.
use super::{array, class, field, ref_id};
use crate::template::Graph;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn matches_tags(value: Option<&Value>, tags: &BTreeSet<&str>) -> Option<bool> {
    match value? {
        Value::Bool(true) => Some(true),
        Value::String(tag) => Some(tags.iter().any(|v| v.eq_ignore_ascii_case(tag))),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(Value::as_str)
                .any(|tag| tags.iter().any(|v| v.eq_ignore_ascii_case(tag))),
        ),
        _ => None,
    }
}
fn retain(
    graph: &Graph,
    element: &Value,
    tags: &BTreeSet<&str>,
    platform: bool,
) -> Result<bool, String> {
    let attrs = field(graph, element, "attributes")?;
    let attrs = graph
        .nodes
        .get(ref_id(&attrs)?)
        .and_then(|n| n.properties.get("attributes"))
        .and_then(Value::as_object)
        .ok_or("invalid attributes")?;
    for (group, enable, skip) in [
        ("ENABLE_IF", "TAG", None),
        ("SKIP", "", Some("TAG")),
        ("CPP", "ENABLE_IF", Some("SKIP")),
    ] {
        if group == "CPP" && !platform {
            continue;
        }
        let values = attrs.get(group).and_then(Value::as_object);
        if !enable.is_empty()
            && matches_tags(values.and_then(|v| v.get(enable)), tags) == Some(false)
        {
            return Ok(false);
        }
        if skip.is_some_and(|key| matches_tags(values.and_then(|v| v.get(key)), tags) == Some(true))
        {
            return Ok(false);
        }
    }
    Ok(true)
}
// CppSignatureResolver constructs its platform signature resolver with no
// active tags, even when generation itself was given a nonempty tag set.
pub(super) fn retained_for_signature(graph: &Graph, element: &Value) -> Result<bool, String> {
    retain(graph, element, &BTreeSet::new(), true)
}
const MEMBERS: &[&str] = &[
    "structs",
    "enumerations",
    "constants",
    "typeAliases",
    "functions",
    "properties",
    "exceptions",
    "classes",
    "interfaces",
    "lambdas",
    "fields",
    "fieldConstructors",
    "enumerators",
];
fn walk(
    graph: &Graph,
    element: &Value,
    tags: &BTreeSet<&str>,
    platform: bool,
    retained: &mut BTreeSet<String>,
    updates: &mut BTreeMap<String, BTreeMap<String, Value>>,
) -> Result<(), String> {
    let id = ref_id(element)?.to_owned();
    retained.insert(id.clone());
    let kind = class(graph, element)?;
    if kind == "LimeProperty" {
        let setter = field(graph, element, "setter")?;
        if !setter.is_null() && !retain(graph, &setter, tags, platform)? {
            updates
                .entry(id)
                .or_default()
                .insert("setter".into(), Value::Null);
        }
        return Ok(());
    }
    if !matches!(
        kind,
        "LimeClass" | "LimeInterface" | "LimeStruct" | "LimeEnumeration"
    ) {
        return Ok(());
    }
    for key in MEMBERS {
        if graph.nodes[&id].properties.contains_key(*key) {
            let mut members = Vec::new();
            for item in array(graph, element, key)? {
                if retain(graph, &item, tags, platform)? {
                    walk(graph, &item, tags, platform, retained, updates)?;
                    members.push(item);
                }
            }
            updates
                .entry(id.clone())
                .or_default()
                .insert((*key).into(), json!(members));
        }
    }
    Ok(())
}
pub(super) fn apply(
    graph: &mut Graph,
    active_tags: &[String],
    platform: bool,
) -> Result<(), String> {
    let tags = active_tags
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let root = graph.root.clone().ok_or("missing model root")?;
    let root_id = ref_id(&root)?.to_owned();
    let mut retained = BTreeSet::new();
    let mut updates = BTreeMap::<String, BTreeMap<String, Value>>::new();
    for key in ["topElements", "auxiliaryElements"] {
        let mut result = Vec::new();
        for element in array(graph, &root, key)? {
            if retain(graph, &element, &tags, platform)? {
                walk(
                    graph,
                    &element,
                    &tags,
                    platform,
                    &mut retained,
                    &mut updates,
                )?;
                result.push(element);
            }
        }
        updates
            .entry(root_id.clone())
            .or_default()
            .insert(key.into(), json!(result));
    }
    let refs = field(graph, &root, "referenceMap")?;
    let refs = refs.as_object().ok_or("invalid reference map")?;
    let mut filtered = serde_json::Map::new();
    let dropped = refs
        .iter()
        .filter_map(|(key, value)| {
            let id = ref_id(value).ok()?;
            let kind = graph.nodes.get(id)?.class.rsplit('.').next()?;
            (matches!(
                kind,
                "LimeClass"
                    | "LimeInterface"
                    | "LimeStruct"
                    | "LimeEnumeration"
                    | "LimeException"
                    | "LimeTypeAlias"
                    | "LimeLambda"
                    | "LimeConstant"
                    | "LimeField"
                    | "LimeFieldConstructor"
                    | "LimeFunction"
                    | "LimeProperty"
                    | "LimeEnumerator"
            ) && !retained.contains(id))
            .then(|| key.clone())
        })
        .collect::<BTreeSet<_>>();
    for (key, value) in refs {
        let node = graph
            .nodes
            .get(ref_id(value)?)
            .ok_or("invalid reference map node")?;
        if node.class.ends_with(".LimeParameter") {
            let path = field(graph, value, "path")?;
            let suffix = field(graph, &path, "disambiguator")?;
            let suffix = suffix.as_str().ok_or("invalid parameter disambiguator")?;
            if !suffix.is_empty() {
                let head = array(graph, &path, "head")?;
                let tail = array(graph, &path, "tail")?;
                let mut parent = head
                    .iter()
                    .chain(tail.iter().take(tail.len().saturating_sub(1)))
                    .map(|v| v.as_str().ok_or("invalid parameter path"))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(".");
                parent.push(':');
                parent.push_str(suffix);
                if dropped.contains(&parent) {
                    continue;
                }
            }
        }
        let path = field(graph, value, "path")?;
        let head = array(graph, &path, "head")?;
        let tail = array(graph, &path, "tail")?;
        let mut dropped_ancestor = dropped.contains(key);
        for count in 0..tail.len() {
            let parent = head
                .iter()
                .chain(tail.iter().take(count))
                .map(|v| v.as_str().ok_or("invalid declaration path"))
                .collect::<Result<Vec<_>, _>>()?
                .join(".");
            if dropped.contains(&parent) {
                dropped_ancestor = true;
                break;
            }
        }
        if dropped_ancestor {
            continue;
        }
        filtered.insert(key.clone(), value.clone());
    }
    let numbered: Vec<_> = filtered
        .iter()
        .filter_map(|(key, value)| {
            key.split_once(':')
                .map(|(base, _)| (base.to_owned(), value.clone()))
        })
        .collect();
    for (base, value) in numbered {
        filtered.entry(base).or_insert(value);
    }
    updates
        .entry(root_id)
        .or_default()
        .insert("referenceMap".into(), Value::Object(filtered));
    for (id, fields) in updates {
        graph
            .nodes
            .get_mut(&id)
            .ok_or("missing filtered node")?
            .properties
            .extend(fields);
    }
    let structs = graph
        .nodes
        .iter()
        .filter(|(_, n)| n.class.ends_with(".LimeStruct"))
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    for id in structs {
        let element = json!({"$ref":id});
        let children = array(graph, &element, "fields")?
            .iter()
            .map(|f| field(graph, f, "typeRef"))
            .collect::<Result<Vec<_>, _>>()?;
        graph
            .nodes
            .get_mut(&id)
            .unwrap()
            .properties
            .insert("childTypes".into(), json!(children));
    }
    Ok(())
}

/// LimeModelFilter remaps field-constructor references after it rebuilds the
/// declaration tree and reference map. Keep the original snapshot edges intact
/// and attach new, independently resolved references to the filtered owners.
pub(super) fn remap_field_constructors(graph: &mut Graph) -> Result<(), String> {
    let root = graph.root.clone().ok_or("missing model root")?;
    let references = field(graph, &root, "referenceMap")?;
    let references = references.as_object().ok_or("invalid reference map")?;
    let mut pending = array(graph, &root, "topElements")?;
    pending.extend(array(graph, &root, "auxiliaryElements")?);
    let mut visited = BTreeSet::new();
    while let Some(container) = pending.pop() {
        if !visited.insert(ref_id(&container)?.to_owned()) {
            return Err("duplicate nested container".into());
        }
        let kind = class(graph, &container)?;
        if !matches!(kind, "LimeClass" | "LimeInterface" | "LimeStruct") {
            continue;
        }
        for key in ["structs", "classes", "interfaces"] {
            pending.extend(array(graph, &container, key)?);
        }
        if kind != "LimeStruct" {
            continue;
        }
        let fields = array(graph, &container, "fields")?;
        for ctor in array(graph, &container, "fieldConstructors")? {
            let ctor_id = ref_id(&ctor)?.to_owned();
            let original_ref = field(graph, &ctor, "structRef")?;
            let target = if class(graph, &original_ref)? == "LimeLazyTypeRef" {
                let name = field(graph, &original_ref, "elementFullName")?;
                let name = name.as_str().ok_or("invalid constructor type name")?;
                references
                    .get(name)
                    .cloned()
                    .ok_or("field constructor struct not found after filtering")?
            } else {
                field(graph, &original_ref, "type")?
            };
            if target != container {
                return Err("field constructor has an unresolved struct reference".into());
            }
            let struct_id = format!("$ruscodium.filtered-struct-ref.{ctor_id}");
            if graph.nodes.contains_key(&struct_id) {
                return Err("reserved synthetic node id".into());
            }
            let mut remapped_struct = graph
                .nodes
                .get(ref_id(&original_ref)?)
                .ok_or("missing constructor struct reference")?
                .clone();
            remapped_struct
                .properties
                .insert("element".into(), target.clone());
            remapped_struct.properties.insert("type".into(), target);
            graph.nodes.insert(struct_id.clone(), remapped_struct);
            let new_struct_ref = json!({"$ref":struct_id});
            let mut new_fields = Vec::new();
            for (index, reference) in array(graph, &ctor, "fieldRefs")?.iter().enumerate() {
                let original = field(graph, reference, "element")?;
                let node = graph
                    .nodes
                    .get(ref_id(reference)?)
                    .ok_or("missing field reference")?;
                let witness = node.properties.get("fieldName").and_then(Value::as_str);
                let original_name = if original.is_null() {
                    None
                } else {
                    let path = field(graph, &original, "path")?;
                    let tail = array(graph, &path, "tail")?;
                    Some(
                        tail.last()
                            .and_then(Value::as_str)
                            .ok_or("invalid constructor field path")?
                            .to_owned(),
                    )
                };
                if witness
                    .zip(original_name.as_deref())
                    .is_some_and(|(a, b)| a != b)
                {
                    return Err("constructor field reference name mismatch".into());
                }
                let name = witness
                    .or(original_name.as_deref())
                    .ok_or("missing constructor field name")?;
                let mut matching = Vec::new();
                for candidate in &fields {
                    let path = field(graph, candidate, "path")?;
                    if array(graph, &path, "tail")?.last().and_then(Value::as_str) == Some(name) {
                        matching.push(candidate.clone());
                    }
                }
                let [target] = matching.as_slice() else {
                    return Err(format!(
                        "field constructor references missing or ambiguous field {name}"
                    ));
                };
                let id = format!("$ruscodium.filtered-field-ref.{ctor_id}.{index}");
                if graph.nodes.contains_key(&id) {
                    return Err("reserved synthetic node id".into());
                }
                let mut remapped = node.clone();
                remapped.properties.insert("element".into(), target.clone());
                if remapped.properties.contains_key("structTypeRef") {
                    remapped
                        .properties
                        .insert("structTypeRef".into(), new_struct_ref.clone());
                }
                graph.nodes.insert(id.clone(), remapped);
                new_fields.push(json!({"$ref":id}));
            }
            let node = graph.nodes.get_mut(&ctor_id).ok_or("missing constructor")?;
            node.properties.insert("structRef".into(), new_struct_ref);
            node.properties
                .insert("fieldRefs".into(), json!(new_fields));
        }
    }
    Ok(())
}

/// The JVM filter remaps inherited type references against the filtered map;
/// ordinary function and field type references keep their original bindings.
pub(super) fn remap_parents(graph: &mut Graph) -> Result<(), String> {
    fn strings(graph: &Graph, path: &Value) -> Result<(Vec<String>, String), String> {
        let head = array(graph, path, "head")?;
        let tail = array(graph, path, "tail")?;
        let parts = head
            .iter()
            .chain(&tail)
            .map(|v| v.as_str().map(str::to_owned).ok_or("invalid parent path"))
            .collect::<Result<Vec<_>, _>>()?;
        let suffix = field(graph, path, "disambiguator")?
            .as_str()
            .ok_or("invalid parent suffix")?
            .to_owned();
        Ok((parts, suffix))
    }
    fn key(parts: &[String], suffix: &str) -> String {
        let mut result = parts.join(".");
        if !suffix.is_empty() {
            result.push(':');
            result.push_str(suffix);
        }
        result
    }
    let root = graph.root.clone().ok_or("missing model root")?;
    let refs = field(graph, &root, "referenceMap")?;
    let refs = refs.as_object().ok_or("invalid reference map")?;
    let mut pending = array(graph, &root, "topElements")?;
    pending.extend(array(graph, &root, "auxiliaryElements")?);
    let mut seen = BTreeSet::new();
    while let Some(container) = pending.pop() {
        let owner_id = ref_id(&container)?.to_owned();
        if !seen.insert(owner_id.clone()) {
            return Err("duplicate nested container".into());
        }
        let kind = class(graph, &container)?;
        if !matches!(kind, "LimeClass" | "LimeInterface" | "LimeStruct") {
            continue;
        }
        for member in ["structs", "classes", "interfaces"] {
            pending.extend(array(graph, &container, member)?);
        }
        if kind == "LimeStruct" {
            continue;
        }
        let mut remapped = Vec::new();
        for (index, parent) in array(graph, &container, "parents")?.iter().enumerate() {
            let kind = class(graph, parent)?;
            let node = graph
                .nodes
                .get(ref_id(parent)?)
                .ok_or("missing parent reference")?;
            let target = match kind {
                "LimeLazyTypeRef" => {
                    let name = field(graph, parent, "elementFullName")?;
                    refs.get(name.as_str().ok_or("invalid parent name")?)
                        .cloned()
                        .ok_or("parent type not found after filtering")?
                }
                "LimeAmbiguousTypeRef" if node.properties.contains_key("relativePath") => {
                    let relative = node.properties["relativePath"]
                        .as_array()
                        .ok_or("invalid parent relative path")?
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_owned)
                                .ok_or("invalid parent relative path")
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let first = relative.first().ok_or("empty parent relative path")?;
                    let mut keys = BTreeSet::new();
                    for path in array(graph, parent, "imports")? {
                        let (mut parts, suffix) = strings(graph, &path)?;
                        if parts.last() == Some(first) {
                            parts.extend(relative.iter().skip(1).cloned());
                            keys.insert(key(&parts, &suffix));
                        }
                    }
                    for path in array(graph, parent, "parentPaths")? {
                        let (mut parts, suffix) = strings(graph, &path)?;
                        parts.extend(relative.iter().cloned());
                        keys.insert(key(&parts, &suffix));
                    }
                    let targets = keys
                        .iter()
                        .filter_map(|k| refs.get(k))
                        .filter(|v| class(graph, v).is_ok_and(super::is_type))
                        .cloned()
                        .collect::<Vec<_>>();
                    match targets.as_slice() {
                        [target] => target.clone(),
                        [] => return Err("parent type not found after filtering".into()),
                        _ => return Err("ambiguous parent type after filtering".into()),
                    }
                }
                "LimeAmbiguousTypeRef" => {
                    // Historical snapshots omitted ambiguity inputs. Rebind
                    // through the original resolved target's path if possible.
                    let old = field(graph, parent, "type")?;
                    let path = field(graph, &old, "path")?;
                    let (parts, suffix) = strings(graph, &path)?;
                    refs.get(&key(&parts, &suffix))
                        .cloned()
                        .ok_or("parent type not found after filtering")?
                }
                _ => {
                    remapped.push(parent.clone());
                    continue;
                }
            };
            let id = format!("$ruscodium.filtered-parent-ref.{owner_id}.{index}");
            if graph.nodes.contains_key(&id) {
                return Err("reserved synthetic node id".into());
            }
            let mut node = node.clone();
            node.properties.insert("element".into(), target.clone());
            node.properties.insert("type".into(), target);
            graph.nodes.insert(id.clone(), node);
            remapped.push(json!({"$ref":id}));
        }
        graph
            .nodes
            .get_mut(&owner_id)
            .ok_or("missing container")?
            .properties
            .insert("parents".into(), json!(remapped));
    }
    Ok(())
}
