use anyhow::{bail, Context, Result};
use std::path::PathBuf;

/// clone 或 pull templates 仓库
pub fn run(templates_dir: &PathBuf, repo: Option<String>) -> Result<()> {
    if templates_dir.exists() {
        pull(templates_dir)
    } else {
        let repo_url = repo.ok_or_else(|| {
            anyhow::anyhow!(
                "templates 目录不存在，请通过 --repo 指定仓库地址，或在 registry.json 中配置 repo 字段"
            )
        })?;
        clone(&repo_url, templates_dir)
    }
}

fn clone(repo: &str, dest: &PathBuf) -> Result<()> {
    println!("正在克隆模板仓库: {}", repo);
    let status = std::process::Command::new("git")
        .args(["clone", repo, &dest.to_string_lossy()])
        .status()
        .context("执行 git clone 失败，请确认已安装 git")?;

    if !status.success() {
        bail!("git clone 失败");
    }
    println!("✓ 模板仓库克隆完成: {}", dest.display());
    Ok(())
}

fn pull(dir: &PathBuf) -> Result<()> {
    println!("正在更新模板仓库: {}", dir.display());
    let status = std::process::Command::new("git")
        .args(["pull"])
        .current_dir(dir)
        .status()
        .context("执行 git pull 失败，请确认已安装 git")?;

    if !status.success() {
        bail!("git pull 失败");
    }
    println!("✓ 模板仓库已更新");
    Ok(())
}
