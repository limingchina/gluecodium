//! Native name and predicate semantics reached by the guarded scalar slice.
use super::{
    native_cpp::{self, NativeCppResolver},
    Graph,
};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Kotlin,
    Jni,
}
pub(crate) struct Resolver {
    pub target: Target,
    pub base_package: Vec<String>,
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
fn rule(s: &str, upper: bool) -> Result<String, String> {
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
    native_cpp::cpp_rule_name(&rules, key, s, false)
}
fn mangle(s: &str) -> String {
    s.replace('_', "_1")
        .replace(';', "_2")
        .replace('[', "_3")
        .replace('$', "_00024")
        .replace(['.', '/'], "_")
}
impl Resolver {
    fn basic(&self, id: &str) -> Result<&'static str, String> {
        let (k, j) = match id {
            "VOID" => ("Unit", "void"),
            "INT8" => ("Byte", "jbyte"),
            "UINT8" | "INT16" => ("Short", "jshort"),
            "UINT16" | "INT32" => ("Int", "jint"),
            "UINT32" | "INT64" | "UINT64" => ("Long", "jlong"),
            "BOOLEAN" => ("Boolean", "jboolean"),
            "FLOAT" => ("Float", "jfloat"),
            "DOUBLE" => ("Double", "jdouble"),
            _ => return Err(format!("unsupported Android/Kotlin basic type {id}")),
        };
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
            "LimeComment" => Ok(String::new()),
            "LimeReturnType" => self.default_name(g, &get(g, v, "typeRef")?),
            "LimeBasicTypeRef"
            | "LimeDirectTypeRef"
            | "LimeLazyTypeRef"
            | "LimeAmbiguousTypeRef"
            | "LimePositionalTypeRef" => self.default_name(g, &get(g, v, "type")?),
            "LimeBasicType" => {
                let id = get(g, v, "typeId")?;
                let id = id
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("invalid type id")?;
                Ok(self.basic(id)?.to_owned())
            }
            "LimeClass" => {
                let n = rule(&source_name(g, v)?, true)?;
                if matches!(self.target, Target::Kotlin) {
                    return Ok(n);
                }
                let path = get(g, v, "path")?;
                let head = get(g, &path, "head")?;
                let mut components = self.base_package.clone();
                components.extend(
                    head.as_array()
                        .ok_or("invalid class package")?
                        .iter()
                        .map(|v| v.as_str().unwrap_or("").to_owned()),
                );
                components = components.into_iter().map(|v| v.replace('_', "")).collect();
                components.push(n);
                Ok(components.join("/"))
            }
            "LimeFunction" | "LimeParameter" => rule(&source_name(g, v)?, false),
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
        if mode != "name" {
            return Err(format!("unsupported Android/Kotlin name mode {mode}"));
        }
        match selector {
            "" => self.default_name(g, v).map(Some),
            "mangled" if matches!(self.target, Target::Jni) => {
                Ok(Some(mangle(&self.default_name(g, v)?)))
            }
            _ => Err(format!("unsupported Android/Kotlin resolver {selector}")),
        }
    }
    pub(crate) fn predicate(&self, g: &Graph, name: &str, v: &Value) -> Result<bool, String> {
        match name {
            "shouldRetain" | "needsDisposer" | "needsCompanionObject" | "isJniPrimitive" => {
                Ok(true)
            }
            "hasStaticFunctions" => Ok(!get(g, v, "functions")?
                .as_array()
                .ok_or("invalid functions")?
                .is_empty()),
            "hasAnyComment"
            | "isInternal"
            | "hasFactoryOnlyCompanion"
            | "hasStaticProperties"
            | "isExceptionSameForCtorAndHookFun"
            | "returnsOpaqueHandle"
            | "isOverloaded"
            | "hasExternalConverter"
            | "hasConstructors"
            | "hasOverloadedLambda"
            | "hasTypeRepository" => Ok(false),
            _ => Err(format!("unsupported Android/Kotlin predicate {name}")),
        }
    }
    pub(crate) fn require_predicate(&self, name: &str) -> Result<(), String> {
        match name {
            "shouldRetain"
            | "needsDisposer"
            | "needsCompanionObject"
            | "isJniPrimitive"
            | "hasStaticFunctions"
            | "hasAnyComment"
            | "isInternal"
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
