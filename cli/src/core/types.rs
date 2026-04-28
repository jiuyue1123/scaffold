use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── registry.json ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Registry {
    pub repo: Option<String>,
    pub bases: Vec<RegistryEntry>,
}

#[derive(Debug, Deserialize)]
pub struct RegistryEntry {
    pub id: String,
    pub name: String,
    pub repo: Option<String>,
    pub version: String,
    pub tags: Option<Vec<String>>,
}

// ── Hooks ──────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Clone)]
pub struct Hooks {
    #[serde(default, rename = "postGenerate")]
    pub post_generate: Vec<Hook>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Hook {
    #[serde(rename = "type")]
    pub hook_type: HookType,
    pub message: Option<String>,
    pub command: String,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HookType {
    Command,
    Prompt,
}

// ── <template>/meta.json ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct TemplateMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub tech: Option<Vec<String>>,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default = "default_modules_dir")]
    pub modules_dir: String,
    pub variants: Option<HashMap<String, HashMap<String, VariantRule>>>,
    pub hooks: Option<Hooks>,
}

fn default_entry() -> String {
    "files".into()
}
fn default_modules_dir() -> String {
    "modules".into()
}

// ── <template>/schema.json ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Schema {
    pub fields: Vec<SchemaField>,
}

#[derive(Debug, Deserialize)]
pub struct SchemaField {
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    pub label: Option<String>,
    pub required: Option<bool>,
    pub default: Option<serde_json::Value>,
    pub options: Option<Vec<String>>,
    pub validation: Option<Validation>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Boolean,
    Enum,
    Multiselect,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Validation {
    pub pattern: Option<String>,
    pub message: Option<String>,
}

// ── <module>/meta.json ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ModuleMeta {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub version: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    pub conditions: Option<HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub patches: Vec<Patch>,
    pub variants: Option<HashMap<String, HashMap<String, VariantRule>>>,
}

// ── Patch ──────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Clone)]
pub struct Patch {
    pub file: String,
    pub action: PatchAction,
    // merge
    pub path: Option<String>,
    pub content: Option<serde_json::Value>,
    // merge remove
    pub remove: Option<Vec<String>>,
    // replace
    pub search: Option<String>,
    pub replace: Option<String>,
    // insert
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PatchAction {
    Merge,
    Append,
    Prepend,
    Replace,
    Insert,
}

// ── Variant ────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Clone, Default)]
pub struct VariantRule {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub patches: Vec<Patch>,
    /// 文件重命名映射，key 为源文件名，value 为输出文件名
    #[serde(default)]
    pub rename: HashMap<String, String>,
}

// ── User context (collected from schema) ──────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct UserContext {
    #[serde(flatten)]
    pub values: HashMap<String, serde_json::Value>,
}

impl UserContext {
    pub fn get_modules(&self) -> Vec<String> {
        self.values
            .get("modules")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 将 context 转为 handlebars 可用的 JSON 对象
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(&self.values).unwrap_or_default()
    }
}
