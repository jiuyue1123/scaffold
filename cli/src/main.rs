mod commands;
mod core;
mod tui;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "scaffold", about = "项目脚手架生成工具", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 列出所有可用模板
    List {
        #[arg(short, long, default_value = "templates")]
        templates: PathBuf,
    },
    /// 交互式生成项目（TUI）
    New {
        /// 模板 id，不传则从列表中选择
        template: Option<String>,
        /// 输出目录，不传则在 TUI 中询问
        output: Option<PathBuf>,
        #[arg(short, long, default_value = "templates")]
        templates: PathBuf,
    },
    /// 非交互式生成项目
    Generate {
        template: String,
        output: PathBuf,
        #[arg(short, long, default_value = "templates")]
        templates: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, default_value_t = false)]
        typescript: bool,
        #[arg(long, default_value = "pnpm")]
        pm: String,
        /// 启用的模块，逗号分隔，如 tailwind,router
        #[arg(long, default_value = "")]
        modules: String,
    },
    /// 同步模板仓库（首次自动 clone，后续 pull 更新）
    Sync {
        #[arg(short, long, default_value = "templates")]
        templates: PathBuf,
        /// 仓库地址，首次 clone 时使用；也可在 registry.json 中配置 repo 字段
        #[arg(long)]
        repo: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Sync { templates, repo } => commands::sync::run(&templates, repo),
        Commands::List { templates } => {
            ensure_templates(&templates)?;
            commands::list::run(&templates)
        }
        Commands::New {
            template,
            output,
            templates,
        } => {
            ensure_templates(&templates)?;
            commands::new::run(&templates, template, output)
        }
        Commands::Generate {
            template,
            output,
            templates,
            name,
            typescript,
            pm,
            modules,
        } => {
            ensure_templates(&templates)?;
            commands::generate::run(
                &templates, &template, &output, name, typescript, &pm, &modules,
            )
        }
    }
}

/// templates 目录不存在时，尝试从 registry.json 读取 repo 并自动 clone
fn ensure_templates(templates_dir: &PathBuf) -> Result<()> {
    if templates_dir.exists() {
        return Ok(());
    }

    // 尝试从同级 registry.json 读取 repo（用于首次运行前 registry 已存在的情况）
    // 更常见的情况：直接提示用户先运行 sync
    eprintln!(
        "模板目录 '{}' 不存在，正在尝试自动同步...",
        templates_dir.display()
    );

    // 尝试读取 registry.json（如果存在于当前目录）
    let registry_path = std::path::Path::new("registry.json");
    let repo = if registry_path.exists() {
        let content = std::fs::read_to_string(registry_path)?;
        let registry: core::types::Registry = serde_json::from_str(&content)?;
        registry.repo
    } else {
        None
    };

    commands::sync::run(templates_dir, repo)
}
