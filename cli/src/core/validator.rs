use crate::core::types::*;
use anyhow::{bail, Context, Result};
use regex::Regex;

/// 验证用户输入是否符合 schema 规则
pub fn validate(schema: &Schema, ctx: &UserContext) -> Result<()> {
    for field in &schema.fields {
        let value = ctx.values.get(&field.name);

        if field.required.unwrap_or(false) {
            match value {
                None => bail!("字段 '{}' 是必填项", field.name),
                Some(v) if v.is_null() => bail!("字段 '{}' 是必填项", field.name),
                Some(v) if v.as_str().map(|s| s.is_empty()).unwrap_or(false) => {
                    bail!("字段 '{}' 不能为空", field.name)
                }
                _ => {}
            }
        }

        if let Some(v) = value {
            match field.field_type {
                FieldType::Boolean => {
                    if !v.is_boolean() {
                        bail!("字段 '{}' 必须是布尔值", field.name);
                    }
                }
                FieldType::Enum => {
                    let s = v
                        .as_str()
                        .ok_or_else(|| anyhow::anyhow!("字段 '{}' 必须是字符串", field.name))?;
                    if let Some(opts) = &field.options {
                        if !opts.iter().any(|o| o == s) {
                            bail!(
                                "字段 '{}' 的值 '{}' 不在可选项 {:?} 中",
                                field.name,
                                s,
                                opts
                            );
                        }
                    }
                }
                FieldType::Multiselect => {
                    let arr = v
                        .as_array()
                        .ok_or_else(|| anyhow::anyhow!("字段 '{}' 必须是数组", field.name))?;
                    if let Some(opts) = &field.options {
                        for item in arr {
                            let s = item.as_str().ok_or_else(|| {
                                anyhow::anyhow!("字段 '{}' 的数组元素必须是字符串", field.name)
                            })?;
                            if !opts.iter().any(|o| o == s) {
                                bail!(
                                    "字段 '{}' 的值 '{}' 不在可选项 {:?} 中",
                                    field.name,
                                    s,
                                    opts
                                );
                            }
                        }
                    }
                }
                FieldType::String => {
                    let s = v
                        .as_str()
                        .ok_or_else(|| anyhow::anyhow!("字段 '{}' 必须是字符串", field.name))?;
                    if let Some(validation) = &field.validation {
                        if let Some(pattern) = &validation.pattern {
                            let re = Regex::new(pattern).with_context(|| {
                                format!("字段 '{}' 的正则表达式无效", field.name)
                            })?;
                            if !re.is_match(s) {
                                let msg = validation.message.as_deref().unwrap_or("格式不正确");
                                bail!("字段 '{}': {}", field.name, msg);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// 检查模块依赖和冲突
pub fn check_modules(modules: &[ModuleMeta], selected: &[String]) -> Result<()> {
    for module in modules {
        if !selected.contains(&module.id) {
            continue;
        }
        for conflict in &module.conflicts {
            if selected.contains(conflict) {
                bail!("模块 '{}' 与 '{}' 冲突，不能同时选择", module.id, conflict);
            }
        }
        for dep in &module.dependencies {
            if !selected.contains(dep) {
                bail!("模块 '{}' 依赖 '{}'，请同时选择该模块", module.id, dep);
            }
        }
    }
    Ok(())
}
