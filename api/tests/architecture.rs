//! Architecture fitness tests: enforce the inward-only dependency rule.

use std::fs;
use std::path::{Path, PathBuf};

fn source_files(dir: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::from(dir)];
    while let Some(path) = stack.pop() {
        if let Ok(entries) = fs::read_dir(&path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn contents(dir: &str) -> String {
    source_files(dir)
        .into_iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .flat_map(|s| {
            s.lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn domain_has_no_outward_dependencies() {
    let src = contents("src/domain");
    for forbidden in [
        "sqlx",
        "axum",
        "tokio",
        "reqwest",
        "infrastructure",
        "interfaces",
    ] {
        assert!(
            !src.contains(forbidden),
            "domain/ must not depend on {forbidden}"
        );
    }
}

#[test]
fn application_has_no_adapter_dependencies() {
    let src = contents("src/application");
    for forbidden in [
        "sqlx",
        "axum",
        "tokio",
        "reqwest",
        "crate::infrastructure",
        "crate::interfaces",
    ] {
        assert!(
            !src.contains(forbidden),
            "application/ must not depend on {forbidden}"
        );
    }
}

#[test]
fn forbidden_folders_exist() {
    for dir in [
        "src/domain",
        "src/application",
        "src/infrastructure",
        "src/interfaces",
    ] {
        assert!(Path::new(dir).is_dir(), "missing layer directory {dir}");
    }
}
