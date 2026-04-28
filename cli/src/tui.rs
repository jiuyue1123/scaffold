use crate::core::{
    loader,
    types::{FieldType, UserContext},
};
use anyhow::Result;
use inquire::{Confirm, MultiSelect, Select, Text};
use std::{collections::HashMap, path::Path};

/// 通过 TUI 交互收集用户输入，返回填充好的 UserContext
pub fn prompt(template_dir: &Path) -> Result<UserContext> {
    let schema = loader::load_schema(template_dir)?;
    let mut values: HashMap<String, serde_json::Value> = HashMap::new();

    for field in &schema.fields {
        // modules 字段特殊处理：从模板目录动态读取可用模块
        if field.name == "modules" {
            let available = loader::list_modules(template_dir, "modules")?;
            if available.is_empty() {
                values.insert(field.name.clone(), serde_json::Value::Array(vec![]));
                continue;
            }
            let label = field.label.as_deref().unwrap_or(&field.name);
            let selected = MultiSelect::new(label, available).prompt()?;
            let arr = selected
                .into_iter()
                .map(serde_json::Value::String)
                .collect();
            values.insert(field.name.clone(), serde_json::Value::Array(arr));
            continue;
        }

        let label = field.label.as_deref().unwrap_or(&field.name);

        let value = match field.field_type {
            FieldType::String => {
                let default_str = field
                    .default
                    .as_ref()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let validation = field.validation.clone();
                let required = field.required.unwrap_or(false);

                let answer = Text::new(label)
                    .with_default(&default_str)
                    .with_validator(move |input: &str| {
                        if required && input.is_empty() {
                            return Ok(inquire::validator::Validation::Invalid(
                                "此字段不能为空".into(),
                            ));
                        }
                        if let Some(v) = &validation {
                            if let Some(pattern) = &v.pattern {
                                let re = regex::Regex::new(pattern).unwrap();
                                if !input.is_empty() && !re.is_match(input) {
                                    let msg =
                                        v.message.clone().unwrap_or_else(|| "格式不正确".into());
                                    return Ok(inquire::validator::Validation::Invalid(msg.into()));
                                }
                            }
                        }
                        Ok(inquire::validator::Validation::Valid)
                    })
                    .prompt()?;
                serde_json::Value::String(answer)
            }

            FieldType::Boolean => {
                let default_bool = field
                    .default
                    .as_ref()
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let answer = Confirm::new(label).with_default(default_bool).prompt()?;
                serde_json::Value::Bool(answer)
            }

            FieldType::Enum => {
                let options = field.options.clone().unwrap_or_default();
                let default_idx = field
                    .default
                    .as_ref()
                    .and_then(|v| v.as_str())
                    .and_then(|d| options.iter().position(|o| o == d))
                    .unwrap_or(0);
                let mut select = Select::new(label, options);
                select.starting_cursor = default_idx;
                serde_json::Value::String(select.prompt()?)
            }

            FieldType::Multiselect => {
                let options = field.options.clone().unwrap_or_default();
                let selected = MultiSelect::new(label, options).prompt()?;
                let arr = selected
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect();
                serde_json::Value::Array(arr)
            }
        };

        values.insert(field.name.clone(), value);
    }

    Ok(UserContext { values })
}
