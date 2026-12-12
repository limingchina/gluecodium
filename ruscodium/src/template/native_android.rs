//! Native name and predicate semantics reached by the guarded Android/Kotlin slice.
use super::{
    native_cpp::{self, NativeCppResolver},
    Graph,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Kotlin,
    Jni,
}
pub(crate) struct Resolver {
    pub target: Target,
    pub base_package: Vec<String>,
    name_rules: BTreeMap<String, String>,
    overloaded: BTreeSet<String>,
    accessors: BTreeMap<String, String>,
}
fn class<'a>(g: &'a Graph, v: &Value) -> Result<&'a str, String> {
    let id = v
        .get("$ref")
        .and_then(Value::as_str)
        .ok_or("expected graph reference")?;
    Ok(g.nodes
        .get(id)
        .ok_or("missing graph node")?
        .class
        .rsplit('.')
        .next()
        .unwrap_or(""))
}
fn get(g: &Graph, v: &Value, key: &str) -> Result<Value, String> {
    g.property(v, key)?
        .ok_or_else(|| format!("missing {key} on {}", class(g, v).unwrap_or("value")))
}
fn source_name(g: &Graph, v: &Value) -> Result<String, String> {
    let path = get(g, v, "path")?;
    let tail = get(g, &path, "tail")?;
    Ok(tail
        .as_array()
        .and_then(|v| v.last())
        .and_then(Value::as_str)
        .ok_or("missing source name")?
        .to_owned())
}
fn explicit_name(g: &Graph, v: &Value) -> Result<Option<String>, String> {
    let attrs = get(g, v, "attributes")?;
    let id = attrs
        .get("$ref")
        .and_then(Value::as_str)
        .ok_or("invalid attributes")?;
    let attrs = g
        .nodes
        .get(id)
        .and_then(|n| n.properties.get("attributes"))
        .ok_or("missing attributes")?;
    Ok(attrs
        .get("KOTLIN")
        .and_then(|v| v.get("NAME"))
        .and_then(Value::as_str)
        .map(str::to_owned))
}
pub(crate) fn effective_class_name(
    g: &Graph,
    v: &Value,
    rules: &BTreeMap<String, String>,
) -> Result<String, String> {
    match explicit_name(g, v)? {
        Some(name) => Ok(name),
        None => native_cpp::cpp_rule_name(rules, "type", &source_name(g, v)?, false),
    }
}
fn mangle(s: &str) -> String {
    s.replace('_', "_1")
        .replace(';', "_2")
        .replace('[', "_3")
        .replace('$', "_00024")
        .replace(['.', '/'], "_")
}
// Kotlin widens unsigned LIME primitives. The JNI descriptor is shared by
// signature validation and rendering so that overloads cannot differ only by
// types that become the same JVM type.
fn basic_descriptor(id: &str) -> Result<&'static str, String> {
    match id {
        "VOID" => Ok("V"),
        "INT8" => Ok("B"),
        "UINT8" | "INT16" => Ok("S"),
        "UINT16" | "INT32" => Ok("I"),
        "UINT32" | "INT64" | "UINT64" => Ok("J"),
        "BOOLEAN" => Ok("Z"),
        "FLOAT" => Ok("F"),
        "DOUBLE" => Ok("D"),
        "STRING" => Ok("Ljava/lang/String;"),
        "BLOB" => Ok("[B"),
        _ => Err(format!("unsupported Android/Kotlin basic type {id}")),
    }
}
pub(crate) fn lime_descriptor(name: &str, nullable: bool) -> Result<&'static str, String> {
    let id = match name {
        "Void" => "VOID",
        "Byte" => "INT8",
        "UByte" => "UINT8",
        "Short" => "INT16",
        "UShort" => "UINT16",
        "Int" => "INT32",
        "UInt" => "UINT32",
        "Long" => "INT64",
        "ULong" => "UINT64",
        "Boolean" => "BOOLEAN",
        "Float" => "FLOAT",
        "Double" => "DOUBLE",
        "String" => "STRING",
        "Blob" => "BLOB",
        _ => return Err(format!("unsupported Android/Kotlin type {name}")),
    };
    descriptor(id, nullable)
}

// Resolve actual JVM descriptors and JNI parameter types for both validation
// and rendering, including widened boxed primitives.
fn descriptor(id: &str, nullable: bool) -> Result<&'static str, String> {
    let basic = basic_descriptor(id)?;
    Ok(if nullable {
        match basic {
            "B" => "Ljava/lang/Byte;",
            "S" => "Ljava/lang/Short;",
            "I" => "Ljava/lang/Integer;",
            "J" => "Ljava/lang/Long;",
            "Z" => "Ljava/lang/Boolean;",
            "F" => "Ljava/lang/Float;",
            "D" => "Ljava/lang/Double;",
            other => other,
        }
    } else {
        basic
    })
}
pub(crate) fn basic_type_names(descriptor: &str) -> (&'static str, &'static str) {
    match descriptor {
        "V" => ("Unit", "void"),
        "B" => ("Byte", "jbyte"),
        "S" => ("Short", "jshort"),
        "I" => ("Int", "jint"),
        "J" => ("Long", "jlong"),
        "Z" => ("Boolean", "jboolean"),
        "F" => ("Float", "jfloat"),
        "D" => ("Double", "jdouble"),
        "Ljava/lang/String;" => ("String", "jstring"),
        "[B" => ("ByteArray", "jbyteArray"),
        _ => unreachable!("supported basic descriptors are exhaustive"),
    }
}
pub(crate) fn jni_type(descriptor: &str) -> &'static str {
    match descriptor {
        "Ljava/lang/Byte;"
        | "Ljava/lang/Short;"
        | "Ljava/lang/Integer;"
        | "Ljava/lang/Long;"
        | "Ljava/lang/Boolean;"
        | "Ljava/lang/Float;"
        | "Ljava/lang/Double;" => "jobject",
        _ => basic_type_names(descriptor).1,
    }
}
fn reference_descriptor(g: &Graph, v: &Value) -> Result<(&'static str, bool), String> {
    let typ = get(g, v, "type")?;
    let id = get(g, &typ, "typeId")?;
    let nullable = get(g, v, "isNullable")?
        .as_bool()
        .ok_or("invalid nullability")?;
    let desc = descriptor(
        id.get("name")
            .and_then(Value::as_str)
            .ok_or("invalid type id")?,
        nullable,
    )?;
    Ok((desc, nullable))
}
fn expanded_type(g: &Graph, reference: &Value) -> Result<Value, String> {
    let mut typ = get(g, reference, "type")?;
    if class(g, &typ)? == "LimeTypeAlias" {
        typ = get(g, &get(g, &typ, "typeRef")?, "type")?;
    }
    Ok(typ)
}
fn boolean_type(g: &Graph, reference: &Value) -> Result<bool, String> {
    let typ = expanded_type(g, reference)?;
    if class(g, &typ)? != "LimeBasicType" {
        return Ok(false);
    }
    Ok(get(g, &typ, "typeId")?.get("name").and_then(Value::as_str) == Some("BOOLEAN"))
}
impl Resolver {
    pub(crate) fn new(
        g: &Graph,
        target: Target,
        base_package: Vec<String>,
        name_rules: BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let mut result = Self {
            target,
            base_package,
            name_rules,
            overloaded: BTreeSet::new(),
            accessors: BTreeMap::new(),
        };
        for (id, node) in &g.nodes {
            if !node.class.ends_with(".LimeProperty") {
                continue;
            }
            let property = serde_json::json!({"$ref": id});
            for mode in ["getter", "setter"] {
                let function = get(g, &property, mode)?;
                if let Some(id) = function.get("$ref").and_then(Value::as_str) {
                    result
                        .accessors
                        .insert(id.to_owned(), result.accessor_name(g, &property, mode)?);
                }
            }
        }
        if matches!(target, Target::Jni) {
            for (id, node) in &g.nodes {
                if !node.class.ends_with(".LimeClass") {
                    continue;
                }
                let owner = serde_json::json!({"$ref": id});
                let functions = get(g, &owner, "functions")?;
                let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for function in functions.as_array().ok_or("invalid functions")? {
                    let function_id = function
                        .get("$ref")
                        .and_then(Value::as_str)
                        .ok_or("invalid function reference")?;
                    groups
                        .entry(result.default_name(g, function)?)
                        .or_default()
                        .push(function_id.to_owned());
                }
                for ids in groups.into_values().filter(|ids| ids.len() > 1) {
                    result.overloaded.extend(ids);
                }
            }
        }
        Ok(result)
    }
    fn accessor_name(&self, g: &Graph, v: &Value, mode: &str) -> Result<String, String> {
        let function = get(g, v, mode)?;
        if !function.is_null() {
            if let Some(name) = explicit_name(g, &function)? {
                return Ok(name);
            }
        }
        let boolean = boolean_type(g, &get(g, v, "typeRef")?)?;
        native_cpp::cpp_rule_name(
            &self.name_rules,
            mode,
            &source_name(g, v)?,
            boolean && mode == "getter",
        )
    }
    fn signature(&self, g: &Graph, v: &Value) -> Result<String, String> {
        match class(g, v)? {
            "LimeReturnType" => self.signature(g, &get(g, v, "typeRef")?),
            "LimeBasicTypeRef"
            | "LimeLazyTypeRef"
            | "LimeDirectTypeRef"
            | "LimeAmbiguousTypeRef"
            | "LimePositionalTypeRef" => {
                let typ = expanded_type(g, v)?;
                if matches!(class(g, &typ)?, "LimeEnumeration" | "LimeStruct") {
                    Ok(format!("L{};", self.jvm_type_name(g, &typ)?))
                } else {
                    let id = get(g, &typ, "typeId")?;
                    let nullable = get(g, v, "isNullable")?
                        .as_bool()
                        .ok_or("invalid nullability")?;
                    Ok(descriptor(
                        id.get("name")
                            .and_then(Value::as_str)
                            .ok_or("invalid type id")?,
                        nullable,
                    )?
                    .into())
                }
            }
            "LimeEnumeration" | "LimeStruct" => Ok(format!("L{};", self.jvm_type_name(g, v)?)),
            "LimeBasicType" => {
                let id = get(g, v, "typeId")?;
                Ok(basic_descriptor(
                    id.get("name")
                        .and_then(Value::as_str)
                        .ok_or("invalid type id")?,
                )?
                .into())
            }
            kind => Err(format!(
                "unsupported Android/Kotlin signature receiver {kind}"
            )),
        }
    }
    fn is_overloaded(&self, g: &Graph, v: &Value) -> Result<bool, String> {
        if class(g, v)? != "LimeFunction" {
            return Ok(false);
        }
        let id = v
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or("invalid function reference")?;
        Ok(self.overloaded.contains(id))
    }
    fn jvm_type_name(&self, g: &Graph, v: &Value) -> Result<String, String> {
        let path = get(g, v, "path")?;
        let head = get(g, &path, "head")?;
        let mut components = self.base_package.clone();
        components.extend(
            head.as_array()
                .ok_or("invalid type package")?
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_owned()),
        );
        components = components.into_iter().map(|v| v.replace('_', "")).collect();
        components.push(effective_class_name(g, v, &self.name_rules)?);
        Ok(components.join("/"))
    }
    fn basic(&self, id: &str) -> Result<&'static str, String> {
        let (k, j) = basic_type_names(basic_descriptor(id)?);
        Ok(match self.target {
            Target::Kotlin => k,
            Target::Jni => j,
        })
    }
    fn default_name(&self, g: &Graph, v: &Value) -> Result<String, String> {
        if let Some(s) = v.as_str() {
            return Ok(s.to_owned());
        }
        let kind = class(g, v)?;
        match kind {
            "LimeComment" => {
                let text = super::native_comments::selected_for(g, v, "Kotlin")?
                    .ok_or("missing raw Kotlin comment")?;
                // Flexmark removes paragraph continuation indentation and
                // preserves the spelling of the admitted inline spans.
                Ok(text
                    .lines()
                    .map(str::trim_start)
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            "LimeReturnType" => self.default_name(g, &get(g, v, "typeRef")?),
            "LimeBasicTypeRef" => {
                let (desc, nullable) = reference_descriptor(g, v)?;
                if matches!(self.target, Target::Kotlin) {
                    let basic = self.default_name(g, &get(g, v, "type")?)?;
                    Ok(format!("{basic}{}", if nullable { "?" } else { "" }))
                } else {
                    Ok(jni_type(desc).to_owned())
                }
            }
            "LimeDirectTypeRef"
            | "LimeLazyTypeRef"
            | "LimeAmbiguousTypeRef"
            | "LimePositionalTypeRef" => {
                let typ = expanded_type(g, v)?;
                let nullable = get(g, v, "isNullable")?
                    .as_bool()
                    .ok_or("invalid nullability")?;
                if matches!(self.target, Target::Jni) {
                    if matches!(class(g, &typ)?, "LimeEnumeration" | "LimeStruct") {
                        Ok("jobject".into())
                    } else {
                        let id = get(g, &typ, "typeId")?;
                        Ok(jni_type(descriptor(
                            id.get("name")
                                .and_then(Value::as_str)
                                .ok_or("invalid type id")?,
                            nullable,
                        )?)
                        .into())
                    }
                } else {
                    Ok(format!(
                        "{}{}",
                        self.default_name(g, &typ)?,
                        if nullable { "?" } else { "" }
                    ))
                }
            }
            "LimeBasicType" => {
                let id = get(g, v, "typeId")?;
                let id = id
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("invalid type id")?;
                Ok(self.basic(id)?.to_owned())
            }
            "LimeClass" | "LimeStruct" | "LimeEnumeration" | "LimeTypeAlias" => {
                if matches!(self.target, Target::Kotlin) {
                    effective_class_name(g, v, &self.name_rules)
                } else {
                    self.jvm_type_name(g, v)
                }
            }
            "LimeEnumerator" => match explicit_name(g, v)? {
                Some(n) => Ok(n),
                None => native_cpp::cpp_rule_name(
                    &self.name_rules,
                    "enumerator",
                    &source_name(g, v)?,
                    false,
                ),
            },
            "LimeFunction" => {
                if let Some(n) = v
                    .get("$ref")
                    .and_then(Value::as_str)
                    .and_then(|id| self.accessors.get(id))
                {
                    Ok(n.clone())
                } else {
                    match explicit_name(g, v)? {
                        Some(n) => Ok(n),
                        None => native_cpp::cpp_rule_name(
                            &self.name_rules,
                            "method",
                            &source_name(g, v)?,
                            false,
                        ),
                    }
                }
            }
            "LimeField" => match explicit_name(g, v)? {
                Some(n) => Ok(n),
                None => {
                    native_cpp::cpp_rule_name(&self.name_rules, "field", &source_name(g, v)?, false)
                }
            },
            "LimeParameter" => match explicit_name(g, v)? {
                Some(n) => Ok(n),
                None => native_cpp::cpp_rule_name(
                    &self.name_rules,
                    "parameter",
                    &source_name(g, v)?,
                    false,
                ),
            },
            "LimeProperty" => native_cpp::cpp_rule_name(
                &self.name_rules,
                "property",
                &source_name(g, v)?,
                boolean_type(g, &get(g, v, "typeRef")?)?,
            ),
            "LimeConstant" => match explicit_name(g, v)? {
                Some(n) => Ok(n),
                None => native_cpp::cpp_rule_name(
                    &self.name_rules,
                    "constant",
                    &source_name(g, v)?,
                    false,
                ),
            },
            "LimeValue$Null" => Ok("null".into()),
            "LimeValue$Special" => {
                let typ = get(g, &get(g, v, "typeRef")?, "type")?;
                let id = get(g, &typ, "typeId")?;
                let prefix = if id.get("name").and_then(Value::as_str) == Some("FLOAT") {
                    "Float"
                } else {
                    "Double"
                };
                let value = get(g, v, "value")?;
                let suffix = match value.get("name").and_then(Value::as_str) {
                    Some("NAN") => "NaN",
                    Some("INFINITY") => "POSITIVE_INFINITY",
                    Some("NEGATIVE_INFINITY") => "NEGATIVE_INFINITY",
                    _ => return Err("invalid special value".into()),
                };
                Ok(format!("{prefix}.{suffix}"))
            }
            "LimeValue$Literal" => {
                let typ = expanded_type(g, &get(g, v, "typeRef")?)?;
                let id = get(g, &typ, "typeId")?;
                let id = id
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("invalid literal type")?;
                let value = get(g, v, "value")?
                    .as_str()
                    .ok_or("invalid literal value")?
                    .to_owned();
                let suffix = match id {
                    "FLOAT" => "f",
                    "UINT32" | "UINT64" | "INT64" => "L",
                    _ => "",
                };
                if id == "STRING" {
                    Ok(format!("\"{value}\""))
                } else {
                    Ok(format!("{value}{suffix}"))
                }
            }
            _ => Err(format!("unsupported Android/Kotlin name receiver {kind}")),
        }
    }
    pub(crate) fn resolve(
        &self,
        g: &Graph,
        cpp: &NativeCppResolver,
        selector: &str,
        mode: &str,
        v: &Value,
    ) -> Result<Option<String>, String> {
        if selector == "C++" {
            return cpp.resolve(g, "", mode, v);
        }
        if selector == "C++ FQN" {
            return cpp.resolve(g, "FQN", mode, v);
        }
        if v.is_null() {
            return Ok(None);
        }
        if matches!(selector, "visibility" | "synthetic") && matches!(self.target, Target::Kotlin) {
            // The static slice admits public top-level classes and public functions.
            return Ok(Some(String::new()));
        }
        if ["getter", "setter"].contains(&mode) && class(g, v)? == "LimeProperty" {
            let result = self.accessor_name(g, v, mode)?;
            return Ok(Some(if selector == "mangled" {
                mangle(&result)
            } else {
                result
            }));
        }
        if mode != "name" && mode != "ref" {
            return Err(format!("unsupported Android/Kotlin name mode {mode}"));
        }
        match selector {
            "" => self.default_name(g, v).map(Some),
            "signature" if matches!(self.target, Target::Jni) => self.signature(g, v).map(Some),
            "mangled" if matches!(self.target, Target::Jni) => {
                Ok(Some(mangle(&self.default_name(g, v)?)))
            }
            _ => Err(format!("unsupported Android/Kotlin resolver {selector}")),
        }
    }
    pub(crate) fn predicate(&self, g: &Graph, name: &str, v: &Value) -> Result<bool, String> {
        match name {
            "shouldRetain" | "needsDisposer" => Ok(true),
            "needsCompanionObject" => Ok(class(g, v)? != "LimeStruct"),
            "needsAllFieldsConstructor" => {
                let attrs = get(g, v, "attributes")?;
                let immutable = g.property(&attrs, "immutable")?.is_some();
                if immutable {
                    Ok(get(g, v, "allFieldsConstructor")?.is_null())
                } else {
                    Ok(get(g, v, "fieldConstructors")?
                        .as_array()
                        .ok_or("invalid field constructors")?
                        .is_empty()
                        && get(g, v, "initializedFields")?
                            .as_array()
                            .ok_or("invalid initialized fields")?
                            .is_empty())
                }
            }
            "hasImmutableFields" => {
                let attrs = get(g, v, "attributes")?;
                Ok(g.property(&attrs, "immutable")?.is_some())
            }
            "isJniPrimitive" => {
                if !matches!(
                    class(g, v)?,
                    "LimeBasicTypeRef"
                        | "LimeLazyTypeRef"
                        | "LimeDirectTypeRef"
                        | "LimeAmbiguousTypeRef"
                        | "LimePositionalTypeRef"
                ) || get(g, v, "isNullable")?.as_bool() != Some(false)
                {
                    return Ok(false);
                }
                let typ = expanded_type(g, v)?;
                if class(g, &typ)? != "LimeBasicType" {
                    return Ok(false);
                }
                let id = get(g, &typ, "typeId")?;
                Ok(matches!(
                    id.get("name").and_then(Value::as_str),
                    Some(
                        "VOID"
                            | "INT8"
                            | "UINT8"
                            | "INT16"
                            | "UINT16"
                            | "INT32"
                            | "UINT32"
                            | "INT64"
                            | "UINT64"
                            | "BOOLEAN"
                            | "FLOAT"
                            | "DOUBLE"
                    )
                ))
            }
            "hasStaticProperties" => Ok(!get(g, v, "properties")?
                .as_array()
                .ok_or("invalid properties")?
                .is_empty()),
            "hasStaticFunctions" => Ok(!get(g, v, "functions")?
                .as_array()
                .ok_or("invalid functions")?
                .is_empty()),
            "isOverloaded" => self.is_overloaded(g, v),
            "hasAnyComment" => self.has_comment(g, v),
            "hidesFreeArgsConstructor"
            | "hidesAllArgsConstructor"
            | "hidesConstructor"
            | "hasExternalGetterName"
            | "hasExternalSetterName"
            | "hasCppGetter"
            | "hasCppSetter"
            | "isInternal"
            | "needsOrdinalConversion"
            | "hasFactoryOnlyCompanion"
            | "isExceptionSameForCtorAndHookFun"
            | "returnsOpaqueHandle"
            | "hasExternalConverter"
            | "hasConstructors"
            | "hasOverloadedLambda"
            | "hasTypeRepository" => Ok(false),
            _ => Err(format!("unsupported Android/Kotlin predicate {name}")),
        }
    }
    fn has_comment(&self, g: &Graph, v: &Value) -> Result<bool, String> {
        let kind = class(g, v)?;
        if !matches!(
            kind,
            "LimeClass"
                | "LimeStruct"
                | "LimeField"
                | "LimeFunction"
                | "LimeConstant"
                | "LimeEnumeration"
                | "LimeEnumerator"
                | "LimeTypeAlias"
                | "LimeFieldConstructor"
        ) {
            return Ok(false);
        }
        let nonempty = |comment: &Value| -> Result<bool, String> {
            Ok(!super::native_comments::selected_for(g, comment, "Kotlin")?
                .ok_or("missing raw Kotlin comment")?
                .is_empty())
        };
        if nonempty(&get(g, v, "comment")?)? {
            return Ok(true);
        }
        if kind == "LimeFieldConstructor" {
            let owner = get(g, v, "struct")?;
            if nonempty(&get(g, &owner, "constructorComment")?)? {
                return Ok(true);
            }
        }
        if kind == "LimeFunction" {
            let ret = get(g, v, "returnType")?;
            if nonempty(&get(g, &ret, "comment")?)? {
                return Ok(true);
            }
            let parameters = get(g, v, "parameters")?;
            for parameter in parameters.as_array().ok_or("invalid parameters")? {
                if nonempty(&get(g, parameter, "comment")?)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
    pub(crate) fn require_predicate(&self, name: &str) -> Result<(), String> {
        match name {
            "shouldRetain"
            | "needsDisposer"
            | "needsCompanionObject"
            | "needsAllFieldsConstructor"
            | "hidesFreeArgsConstructor"
            | "hidesAllArgsConstructor"
            | "hidesConstructor"
            | "hasImmutableFields"
            | "hasExternalGetterName"
            | "hasExternalSetterName"
            | "hasCppGetter"
            | "hasCppSetter"
            | "isJniPrimitive"
            | "hasStaticFunctions"
            | "hasAnyComment"
            | "isInternal"
            | "needsOrdinalConversion"
            | "hasFactoryOnlyCompanion"
            | "hasStaticProperties"
            | "isExceptionSameForCtorAndHookFun"
            | "returnsOpaqueHandle"
            | "isOverloaded"
            | "hasExternalConverter"
            | "hasConstructors"
            | "hasOverloadedLambda"
            | "hasTypeRepository" => Ok(()),
            _ => Err(format!("unsupported Android/Kotlin predicate {name}")),
        }
    }
}
