//! Bundles the Mermaid helper and its libraries into one file, which the
//! binary embeds. Needs the repository's `node_modules` (`npm install`).
use std::{env, path::Path, process::Command};

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let repo = Path::new(&here).parent().unwrap();
    let helper = Path::new(&here).join("assets/mermaid-helper.mjs");
    let esbuild = repo.join("node_modules/.bin/esbuild");
    println!("cargo:rerun-if-changed={}", helper.display());
    println!("cargo:rerun-if-changed={}", repo.join("package.json").display());
    println!("cargo:rerun-if-changed={}", repo.join("node_modules/beautiful-mermaid/package.json").display());

    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("mermaid-helper.cjs");
    let status = Command::new(&esbuild)
        .arg(&helper)
        .args(["--bundle", "--minify", "--platform=node", "--format=cjs", "--log-level=warning"])
        .arg(format!("--outfile={}", out.display()))
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => panic!("esbuild failed ({s}) while bundling the Mermaid helper"),
        Err(e) => panic!("cannot run {}: {e}. Run `npm install` in the repository first.", esbuild.display()),
    }
}
