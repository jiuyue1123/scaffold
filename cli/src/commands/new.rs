use crate::{
    core::{generator::Generator, loader},
    tui,
};
use anyhow::{bail, Result};
use std::path::PathBuf;

pub fn run(
    templates_dir: &PathBuf,
    template: Option<String>,
    output: Option<PathBuf>,
) -> Result<()> {
    let template_id = match template {
        Some(t) => t,
        None => {
            let registry = loader::load_registry(templates_dir)?;
            let choices: Vec<String> = registry
                .bases
                .iter()
                .map(|b| format!("{} - {}", b.id, b.name))
                .collect();
            let answer = inquire::Select::new("选择模板", choices).prompt()?;
            answer.split(" - ").next().unwrap_or("").to_string()
        }
    };

    let template_dir = templates_dir.join(&template_id);
    if !template_dir.exists() {
        bail!("模板 '{}' 不存在", template_id);
    }

    let output_dir = match output {
        Some(p) => p,
        None => {
            let answer = inquire::Text::new("输出目录")
                .with_default(&format!("./{}", template_id))
                .prompt()?;
            PathBuf::from(answer)
        }
    };

    let ctx = tui::prompt(&template_dir)?;
    Generator::new(template_dir, output_dir, ctx).run()
}
