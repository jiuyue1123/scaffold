use crate::core::{generator::Generator, loader, types::UserContext};
use anyhow::{bail, Result};
use std::{collections::HashMap, path::PathBuf};

pub fn run(
    templates_dir: &PathBuf,
    template_id: &str,
    output: &PathBuf,
    name: Option<String>,
    typescript: bool,
    pm: &str,
    modules_str: &str,
) -> Result<()> {
    let template_dir = templates_dir.join(template_id);
    if !template_dir.exists() {
        bail!("模板 '{}' 不存在: {}", template_id, template_dir.display());
    }

    let schema = loader::load_schema(&template_dir)?;

    let project_name = name.unwrap_or_else(|| {
        output
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("my-app")
            .to_string()
    });

    let modules: Vec<serde_json::Value> = if modules_str.is_empty() {
        vec![]
    } else {
        modules_str
            .split(',')
            .map(|s| serde_json::Value::String(s.trim().to_string()))
            .collect()
    };

    let mut values: HashMap<String, serde_json::Value> = HashMap::new();
    values.insert(
        "projectName".into(),
        serde_json::Value::String(project_name),
    );
    values.insert("useTypeScript".into(), serde_json::Value::Bool(typescript));
    values.insert(
        "packageManager".into(),
        serde_json::Value::String(pm.to_string()),
    );
    values.insert("modules".into(), serde_json::Value::Array(modules));

    // 填充 schema 中其余字段的默认值
    for field in &schema.fields {
        if !values.contains_key(&field.name) {
            if let Some(default) = &field.default {
                values.insert(field.name.clone(), default.clone());
            }
        }
    }

    Generator::new(template_dir, output.clone(), UserContext { values }).run()
}
