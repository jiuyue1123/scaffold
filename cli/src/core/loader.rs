use crate::core::types::*;
use anyhow::{Context, Result};
use std::path::Path;

pub fn load_registry(templates_dir: &Path) -> Result<Registry> {
    let path = templates_dir.join("registry.json");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("读取 registry.json 失败: {}", path.display()))?;
    serde_json::from_str(&content).context("解析 registry.json 失败")
}

pub fn load_template_meta(template_dir: &Path) -> Result<TemplateMeta> {
    let path = template_dir.join("meta.json");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("读取模板 meta.json 失败: {}", path.display()))?;
    serde_json::from_str(&content).context("解析模板 meta.json 失败")
}

pub fn load_schema(template_dir: &Path) -> Result<Schema> {
    let path = template_dir.join("schema.json");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("读取 schema.json 失败: {}", path.display()))?;
    serde_json::from_str(&content).context("解析 schema.json 失败")
}

pub fn load_module_meta(module_dir: &Path) -> Result<ModuleMeta> {
    let path = module_dir.join("meta.json");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("读取模块 meta.json 失败: {}", path.display()))?;
    serde_json::from_str(&content).context("解析模块 meta.json 失败")
}

/// 列出模板下所有可用的模块 id
pub fn list_modules(template_dir: &Path, modules_dir: &str) -> Result<Vec<String>> {
    let dir = template_dir.join(modules_dir);
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut ids = vec![];
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                ids.push(name.to_string());
            }
        }
    }
    Ok(ids)
}
