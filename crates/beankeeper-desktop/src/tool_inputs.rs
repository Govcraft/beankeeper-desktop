//! Every Desktop tool input says what it is and where its value comes from.
//!
//! An agent fills a tool call from the published schema alone, so each input
//! property, at the top level and inside objects, lists and union branches,
//! carries its own `description`. A description reached only through `$ref`
//! does not count: a client that reads the property sees none.

use std::collections::BTreeSet;

use rmcp::model::Tool;
use serde_json::{Map, Value};

/// `tool: path` for every property of `tools` that has no description.
///
/// A property pinned by `const` is the tag of one union branch: the branch
/// and the tag's own property describe the choice, so the tag is exempt.
pub(crate) fn undescribed(tools: impl IntoIterator<Item = Tool>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for tool in tools {
        let root = Value::Object((*tool.input_schema).clone());
        let mut paths = BTreeSet::new();
        Walk {
            defs: definitions(&root),
            found: &mut paths,
        }
        .schema(&root, "", &mut Vec::new());
        found.extend(
            paths
                .into_iter()
                .map(|path| format!("{}: {path}", tool.name)),
        );
    }
    found
}

fn definitions(root: &Value) -> Map<String, Value> {
    ["$defs", "definitions"]
        .into_iter()
        .filter_map(|key| root.get(key).and_then(Value::as_object))
        .flat_map(|defs| {
            defs.iter()
                .map(|(name, schema)| (name.clone(), schema.clone()))
        })
        .collect()
}

struct Walk<'a> {
    defs: Map<String, Value>,
    found: &'a mut BTreeSet<String>,
}

impl Walk<'_> {
    /// Walk `schema` at `path`, following `$ref` once per branch of the walk so
    /// that a recursive type ends.
    fn schema(&mut self, schema: &Value, path: &str, followed: &mut Vec<String>) {
        let Some(object) = schema.as_object() else {
            return;
        };
        if let Some(name) = object
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|reference| reference.rsplit('/').next())
            && !followed.iter().any(|seen| seen == name)
            && let Some(target) = self.defs.get(name).cloned()
        {
            followed.push(name.to_owned());
            self.schema(&target, path, followed);
            followed.pop();
        }
        if let Some(properties) = object.get("properties").and_then(Value::as_object) {
            for (name, property) in properties {
                let here = if path.is_empty() {
                    name.clone()
                } else {
                    format!("{path}.{name}")
                };
                if !described(property) && property.get("const").is_none() {
                    self.found.insert(here.clone());
                }
                self.schema(property, &here, followed);
            }
        }
        for keyword in ["anyOf", "oneOf", "allOf"] {
            for branch in object
                .get(keyword)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                self.schema(branch, path, followed);
            }
        }
        if let Some(items) = object.get("items") {
            self.schema(items, &format!("{path}[]"), followed);
        }
        if let Some(values) = object.get("additionalProperties") {
            self.schema(values, &format!("{path}{{}}"), followed);
        }
    }
}

fn described(property: &Value) -> bool {
    property
        .get("description")
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    fn tool(schema: Value) -> Tool {
        let Value::Object(schema) = schema else {
            unreachable!("fixtures are objects")
        };
        Tool::new("probe", "Probe.", Arc::new(schema))
    }

    #[test]
    fn references_lists_maps_and_union_branches_are_walked() {
        let schema = json!({
            "type": "object",
            "properties": {
                "company": {"type": "string", "description": "Book slug."},
                "blank": {"type": "string", "description": "  "},
                "state": {"$ref": "#/$defs/State"},
                "lines": {
                    "type": "array",
                    "description": "Lines.",
                    "items": {"type": "object", "properties": {"account": {"type": "string"}}}
                },
                "tags": {
                    "type": "object",
                    "description": "Labels.",
                    "additionalProperties": {"type": "object", "properties": {"note": {}}}
                }
            },
            "oneOf": [
                {"properties": {"kind": {"const": "a"}, "from": {"type": "string"}}},
                {"properties": {"kind": {"const": "b"}}}
            ],
            "$defs": {
                "State": {
                    "description": "Described only at its definition.",
                    "type": "object",
                    "properties": {"to": {"type": "string"}, "next": {"$ref": "#/$defs/State", "description": "Again."}}
                }
            }
        });
        let expected: BTreeSet<String> = [
            "blank",
            "from",
            "lines[].account",
            "state",
            "state.to",
            "tags{}.note",
        ]
        .into_iter()
        .map(|path| format!("probe: {path}"))
        .collect();
        assert_eq!(undescribed([tool(schema)]), expected);
    }
}
