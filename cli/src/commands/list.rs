use crate::core::loader;
use anyhow::Result;
use std::path::PathBuf;

pub fn run(templates_dir: &PathBuf) -> Result<()> {
    let registry = loader::load_registry(templates_dir)?;
    println!("可用模板:");
    for base in &registry.bases {
        println!("  {} - {} (v{})", base.id, base.name, base.version);
        if let Some(tags) = &base.tags {
            println!("    标签: {}", tags.join(", "));
        }
    }
    Ok(())
}
