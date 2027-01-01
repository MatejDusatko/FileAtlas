use clap::Parser;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(version, about = "Create an interactive folder size report")]
struct Args {
    /// Folder to summarize
    directory: PathBuf,
    /// HTML report destination
    #[arg(short, long, default_value = "file-atlas.html")]
    output: PathBuf,
    /// Maximum depth shown in the report
    #[arg(long,default_value_t=4,value_parser=clap::value_parser!(u32).range(1..=20))]
    depth: u32,
}

#[derive(Serialize, Default)]
struct Node {
    name: String,
    path: String,
    parent: Option<String>,
    bytes: u64,
    directory: bool,
}

fn key(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
fn run(a: Args) -> Result<(), String> {
    let root = fs::canonicalize(&a.directory).map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Input must be a directory.".into());
    }
    let mut nodes: BTreeMap<String, Node> = BTreeMap::new();
    nodes.insert(
        String::new(),
        Node {
            name: root
                .file_name()
                .unwrap_or(root.as_os_str())
                .to_string_lossy()
                .into(),
            directory: true,
            ..Node::default()
        },
    );
    let mut skipped = 0u64;
    for entry in WalkDir::new(&root).follow_links(false) {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        if entry.depth() == 0 {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(&root)
            .map_err(|e| e.to_string())?;
        let kind = entry.file_type();
        if kind.is_symlink() {
            skipped += 1;
            continue;
        }
        if !kind.is_file() && !kind.is_dir() {
            skipped += 1;
            continue;
        }
        let size = if kind.is_file() {
            match entry.metadata() {
                Ok(m) => m.len(),
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            }
        } else {
            0
        };
        if entry.depth() <= a.depth as usize {
            let path = key(rel);
            nodes.insert(
                path.clone(),
                Node {
                    name: entry.file_name().to_string_lossy().into(),
                    path,
                    parent: Some(key(rel.parent().unwrap_or(Path::new("")))),
                    bytes: size,
                    directory: kind.is_dir(),
                },
            );
        }
        if size > 0 {
            let mut parent = rel.parent();
            while let Some(p) = parent {
                if let Some(n) = nodes.get_mut(&key(p)) {
                    n.bytes = n.bytes.saturating_add(size);
                }
                parent = p.parent();
            }
        }
    }
    let data = serde_json::to_string(&(nodes.values().collect::<Vec<_>>(), skipped))
        .map_err(|e| e.to_string())?
        .replace('<', "\\u003c");
    let html = include_str!("../assets/report.html").replace("/*REPORT_DATA*/", &data);
    fs::write(&a.output, html).map_err(|e| e.to_string())?;
    println!("Report written to {}", a.output.display());
    Ok(())
}
fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("FileAtlas: {e}");
            ExitCode::from(1)
        }
    }
}
