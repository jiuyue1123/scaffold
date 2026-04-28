use crate::core::{
    loader,
    patcher::apply_patch,
    renderer::{render, render_filename, strip_tpl_suffix},
    types::*,
    validator,
};
use anyhow::{Context, Result};
use globset::{Glob, GlobSetBuilder};
use inquire::Confirm;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub struct Generator {
    pub template_dir: PathBuf,
    pub output_dir: PathBuf,
    pub ctx: UserContext,
}

impl Generator {
    pub fn new(template_dir: PathBuf, output_dir: PathBuf, ctx: UserContext) -> Self {
        Self {
            template_dir,
            output_dir,
            ctx,
        }
    }

    pub fn run(&self) -> Result<()> {
        let meta = loader::load_template_meta(&self.template_dir)?;
        let schema = loader::load_schema(&self.template_dir)?;

        validator::validate(&schema, &self.ctx)?;

        let selected_modules = self.ctx.get_modules();
        let modules = self.load_modules(&meta, &selected_modules)?;
        validator::check_modules(&modules, &selected_modules)?;

        // 收集文件，模块文件覆盖基础文件
        let mut file_map: HashMap<String, FileEntry> = self.collect_base_files(&meta)?;
        file_map.extend(self.collect_module_files(&modules)?);

        // 收集 rename 映射
        let rename_map = self.build_variant_renames(&meta.variants);

        // 收集所有 patches
        let mut all_patches: Vec<(String, Patch)> = vec![];

        if let Some(variants) = &meta.variants {
            for (field, rules) in variants {
                if let Some(rule) = rules.get(&self.variant_key(field)) {
                    for patch in &rule.patches {
                        all_patches.push((patch.file.clone(), patch.clone()));
                    }
                }
            }
        }

        for module in &modules {
            for patch in &module.patches {
                all_patches.push((patch.file.clone(), patch.clone()));
            }
        }

        std::fs::create_dir_all(&self.output_dir).context("创建输出目录失败")?;

        for (rel_path, entry) in &file_map {
            // rename 映射优先，否则渲染文件名模板变量
            let effective_name = rename_map
                .get(rel_path.as_str())
                .cloned()
                .unwrap_or_else(|| {
                    render_filename(rel_path, &self.ctx).unwrap_or(rel_path.clone())
                });
            let final_name = strip_tpl_suffix(&effective_name);
            let dest = self.output_dir.join(final_name);

            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }

            match &entry.kind {
                FileKind::Text(content) => {
                    let match_key = strip_tpl_suffix(rel_path).to_string();
                    let mut patched = content.clone();

                    for (patch_file, patch) in &all_patches {
                        let rendered_patch_file = render(patch_file, &self.ctx)?;
                        if strip_tpl_suffix(&rendered_patch_file) == match_key {
                            patched = apply_patch(&patched, patch).with_context(|| {
                                format!("对文件 '{}' 应用 patch 失败", rel_path)
                            })?;
                        }
                    }

                    let rendered = render(&patched, &self.ctx)?;
                    std::fs::write(&dest, rendered)
                        .with_context(|| format!("写入文件失败: {}", dest.display()))?;
                }
                FileKind::Binary(bytes) => {
                    std::fs::write(&dest, bytes)
                        .with_context(|| format!("写入二进制文件失败: {}", dest.display()))?;
                }
            }
        }

        println!("✓ 项目生成完成: {}", self.output_dir.display());

        // 执行 postGenerate hooks
        if let Some(hooks) = &meta.hooks {
            self.run_hooks(&hooks.post_generate)?;
        }

        Ok(())
    }

    fn load_modules(&self, meta: &TemplateMeta, selected: &[String]) -> Result<Vec<ModuleMeta>> {
        let modules_dir = self.template_dir.join(&meta.modules_dir);
        let mut result = vec![];
        for id in selected {
            let module_dir = modules_dir.join(id);
            let module_meta = loader::load_module_meta(&module_dir)
                .with_context(|| format!("加载模块 '{}' 失败", id))?;

            if let Some(conditions) = &module_meta.conditions {
                let satisfied = conditions.iter().all(|(field, expected)| {
                    let ok = self.ctx.values.get(field) == Some(expected);
                    if !ok {
                        eprintln!(
                            "警告: 模块 '{}' 的条件 {}={} 不满足，已跳过",
                            id, field, expected
                        );
                    }
                    ok
                });
                if !satisfied {
                    continue;
                }
            }

            result.push(module_meta);
        }
        Ok(result)
    }

    fn collect_base_files(&self, meta: &TemplateMeta) -> Result<HashMap<String, FileEntry>> {
        let files_dir = self.template_dir.join(&meta.entry);
        let excludes = self.build_variant_excludes(&meta.variants);
        self.collect_files(&files_dir, &excludes)
    }

    fn collect_module_files(&self, modules: &[ModuleMeta]) -> Result<HashMap<String, FileEntry>> {
        let mut result = HashMap::new();
        for module in modules {
            let module_dir = self
                .template_dir
                .join("modules")
                .join(&module.id)
                .join("files");
            if !module_dir.exists() {
                continue;
            }
            let excludes = self.build_variant_excludes(&module.variants);
            result.extend(self.collect_files(&module_dir, &excludes)?);
        }
        Ok(result)
    }

    fn collect_files(
        &self,
        dir: &Path,
        exclude_globs: &[String],
    ) -> Result<HashMap<String, FileEntry>> {
        let mut map = HashMap::new();
        if !dir.exists() {
            return Ok(map);
        }

        let mut builder = GlobSetBuilder::new();
        for pattern in exclude_globs {
            builder.add(Glob::new(pattern)?);
        }
        let globset = builder.build()?;

        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let rel = entry
                .path()
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");

            if globset.is_match(&rel) {
                continue;
            }

            map.insert(rel, read_file_entry(entry.path())?);
        }
        Ok(map)
    }

    fn build_variant_renames(
        &self,
        variants: &Option<HashMap<String, HashMap<String, VariantRule>>>,
    ) -> HashMap<String, String> {
        let mut renames = HashMap::new();
        if let Some(variants) = variants {
            for (field, rules) in variants {
                let key = self.variant_key(field);
                if let Some(rule) = rules.get(&key) {
                    renames.extend(rule.rename.clone());
                }
            }
        }
        renames
    }

    fn build_variant_excludes(
        &self,
        variants: &Option<HashMap<String, HashMap<String, VariantRule>>>,
    ) -> Vec<String> {
        let mut excludes = vec![];
        if let Some(variants) = variants {
            for (field, rules) in variants {
                let key = self.variant_key(field);

                // 当前 variant 包含的文件集合
                let current_includes: std::collections::HashSet<&str> = rules
                    .get(&key)
                    .map(|r| r.include.iter().map(|s| s.as_str()).collect())
                    .unwrap_or_default();

                // 其他 variant 的 include 中，不在当前 include 里的才排除
                for (rule_key, rule) in rules {
                    if rule_key != &key {
                        for f in &rule.include {
                            if !current_includes.contains(f.as_str()) {
                                excludes.push(f.clone());
                            }
                        }
                    }
                }

                // 当前 variant 显式 exclude 的也排除
                if let Some(rule) = rules.get(&key) {
                    excludes.extend(rule.exclude.clone());
                }
            }
        }
        excludes
    }

    fn variant_key(&self, field: &str) -> String {
        match self.ctx.values.get(field) {
            Some(serde_json::Value::Bool(b)) => b.to_string(),
            Some(v) => v.as_str().unwrap_or("").to_string(),
            None => String::new(),
        }
    }

    fn run_hooks(&self, hooks: &[crate::core::types::Hook]) -> Result<()> {
        use crate::core::types::HookType;

        for hook in hooks {
            let command = render(&hook.command, &self.ctx)?;

            let should_run = match hook.hook_type {
                HookType::Command => true,
                HookType::Prompt => {
                    let msg = hook.message.as_deref().unwrap_or("是否执行此命令？");
                    Confirm::new(msg).with_default(true).prompt()?
                }
            };

            if should_run {
                self.exec_command(&command)?;
            }
        }
        Ok(())
    }

    fn exec_command(&self, command: &str) -> Result<()> {
        #[cfg(target_os = "windows")]
        let status = std::process::Command::new("cmd")
            .args(["/C", command])
            .current_dir(&self.output_dir)
            .status()
            .with_context(|| format!("执行命令失败: {}", command))?;

        #[cfg(not(target_os = "windows"))]
        let status = std::process::Command::new("sh")
            .args(["-c", command])
            .current_dir(&self.output_dir)
            .status()
            .with_context(|| format!("执行命令失败: {}", command))?;

        if !status.success() {
            anyhow::bail!(
                "命令执行失败 (exit {}): {}",
                status.code().unwrap_or(-1),
                command
            );
        }
        Ok(())
    }
}

// ── 文件读取 ────────────────────────────────────────────────────────────────

pub enum FileKind {
    Text(String),
    Binary(Vec<u8>),
}

pub struct FileEntry {
    pub kind: FileKind,
}

fn read_file_entry(path: &Path) -> Result<FileEntry> {
    let bytes = std::fs::read(path).with_context(|| format!("读取文件失败: {}", path.display()))?;
    match String::from_utf8(bytes.clone()) {
        Ok(text) => Ok(FileEntry {
            kind: FileKind::Text(text),
        }),
        Err(_) => Ok(FileEntry {
            kind: FileKind::Binary(bytes),
        }),
    }
}
