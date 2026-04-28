use crate::core::types::UserContext;
use anyhow::{Context, Result};
use handlebars::Handlebars;

/// 用 Handlebars 渲染模板字符串
pub fn render(template: &str, ctx: &UserContext) -> Result<String> {
    let mut hbs = Handlebars::new();
    hbs.set_strict_mode(false);
    hbs.render_template(template, &ctx.to_json())
        .context("模板变量渲染失败")
}

/// 渲染文件名（支持模板变量）
pub fn render_filename(name: &str, ctx: &UserContext) -> Result<String> {
    render(name, ctx)
}

/// 去掉 .tpl 后缀
pub fn strip_tpl_suffix(name: &str) -> &str {
    name.strip_suffix(".tpl").unwrap_or(name)
}
