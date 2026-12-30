// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::{env, fs, path::PathBuf};

fn main() {
    let crate_root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let rules_dir = crate_root.join("../rules").canonicalize().unwrap();
    let rule_shims_rs = PathBuf::from(env::var("OUT_DIR").unwrap()).join("rule_shims.rs");

    // Collect all rules/<dir>/shim_refcount.rs and shim_unsafe.rs files
    let mut rule_dirs = Vec::new();
    for e in fs::read_dir(&rules_dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if p.is_dir() && !matches!(name, "target" | "src" | ".git") {
            rule_dirs.push(p);
        }
    }
    rule_dirs.sort();

    // Rebuild when a rule directory changes, so newly added shim files are picked up
    for d in &rule_dirs {
        println!("cargo:rerun-if-changed={}", d.display());
    }
    println!("cargo:rerun-if-changed=build.rs");

    let mut buf = String::new();
    for d in rule_dirs {
        for model in ["refcount", "unsafe"] {
            let shim = d.join(format!("shim_{model}.rs"));
            if !shim.is_file() {
                continue;
            }

            let module_name = format!(
                "rule_{}_{}",
                d.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .replace(['.', '-'], "_"),
                model
            );

            buf.push_str(&format!(
                "#[path = r#\"{}\"#]\nmod {};\n#[allow(unused_imports)]\npub use {}::*;\n",
                shim.display(),
                module_name,
                module_name
            ));
        }
    }

    // Collect all rules/requirements/<section>.rs files
    let requirements_dir = rules_dir.join("requirements");
    println!("cargo:rerun-if-changed={}", requirements_dir.display());
    let mut requirements = Vec::new();
    for e in fs::read_dir(&requirements_dir).unwrap().flatten() {
        let p = e.path();
        if p.is_file() && p.extension().is_some_and(|ext| ext == "rs") {
            requirements.push(p);
        }
    }
    requirements.sort();

    for requirement in requirements {
        let module_name = format!(
            "requirement_{}",
            requirement
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .replace(['.', '-'], "_")
        );

        buf.push_str(&format!(
            "#[path = r#\"{}\"#]\nmod {};\n#[allow(unused_imports)]\npub use {}::*;\n",
            requirement.display(),
            module_name,
            module_name
        ));
    }

    fs::write(&rule_shims_rs, buf).unwrap();
}
