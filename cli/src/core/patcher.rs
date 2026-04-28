use crate::core::types::{Patch, PatchAction};
use anyhow::{bail, Context, Result};
use serde_json::Value;

/// 对内存中的文件内容执行 patch 操作
pub fn apply_patch(original: &str, patch: &Patch) -> Result<String> {
    match patch.action {
        PatchAction::Append => {
            let content = patch
                .content
                .as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Ok(format!("{}{}", original, content))
        }

        PatchAction::Prepend => {
            let content = patch
                .content
                .as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Ok(format!("{}{}", content, original))
        }

        PatchAction::Replace => {
            let search = patch
                .search
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("replace patch 缺少 'search' 字段"))?;
            let replace = patch.replace.as_deref().unwrap_or("");
            if !original.contains(search) {
                bail!("replace patch: 在文件中找不到 '{}'", search);
            }
            Ok(original.replacen(search, replace, 1))
        }

        PatchAction::Insert => {
            let content = patch
                .content
                .as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(after) = &patch.after {
                if !original.contains(after.as_str()) {
                    bail!("insert patch: 在文件中找不到 after 锚点 '{}'", after);
                }
                Ok(original.replacen(after.as_str(), &format!("{}{}", after, content), 1))
            } else if let Some(before) = &patch.before {
                if !original.contains(before.as_str()) {
                    bail!("insert patch: 在文件中找不到 before 锚点 '{}'", before);
                }
                Ok(original.replacen(before.as_str(), &format!("{}{}", content, before), 1))
            } else {
                bail!("insert patch 需要 'after' 或 'before' 字段");
            }
        }

        PatchAction::Merge => apply_json_merge(original, patch),
    }
}

fn apply_json_merge(original: &str, patch: &Patch) -> Result<String> {
    let mut json: Value =
        serde_json::from_str(original).context("merge patch: 目标文件不是合法的 JSON")?;

    let json_path = patch.path.as_deref().unwrap_or("");
    let target = if json_path.is_empty() {
        &mut json
    } else {
        navigate_mut(&mut json, json_path)?
    };

    if let Some(content) = &patch.content {
        if let (Some(target_obj), Some(content_obj)) = (target.as_object_mut(), content.as_object())
        {
            for (k, v) in content_obj {
                target_obj.insert(k.clone(), v.clone());
            }
        }
    }

    if let Some(remove_keys) = &patch.remove {
        if let Some(target_obj) = target.as_object_mut() {
            for key in remove_keys {
                target_obj.remove(key);
            }
        }
    }

    serde_json::to_string_pretty(&json).context("序列化 JSON 失败")
}

fn navigate_mut<'a>(json: &'a mut Value, path: &str) -> Result<&'a mut Value> {
    let mut current = json;
    for key in path.split('.') {
        current = current
            .as_object_mut()
            .ok_or_else(|| anyhow::anyhow!("路径 '{}' 中的节点不是对象", path))?
            .get_mut(key)
            .ok_or_else(|| anyhow::anyhow!("路径 '{}' 中找不到键 '{}'", path, key))?;
    }
    Ok(current)
}
