//! Builds the Svelte UI in `ui/` with npm, so that a plain `cargo build` produces a binary with
//! the UI embedded. Set `RUSTY_MFD_SKIP_UI_BUILD=1` to use the existing `ui/dist` as is (for
//! example while `npm run dev` runs, or on a machine without Node.js).

use std::path::{Path, PathBuf};
use std::process::Command;

fn npm() -> &'static str {
    if cfg!(windows) { "npm.cmd" } else { "npm" }
}

fn run(ui: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new(npm())
        .args(args)
        .current_dir(ui)
        .status()
        .map_err(|e| format!("cannot run `npm {}`: {e}", args.join(" ")))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`npm {}` failed with {status}", args.join(" ")))
    }
}

fn placeholder(dist: &Path, reason: &str) {
    std::fs::create_dir_all(dist).expect("create ui/dist");
    std::fs::write(
        dist.join("index.html"),
        format!(
            "<!doctype html><meta charset=utf-8><title>RustyMFD</title>\
             <body style=\"font-family:sans-serif;background:#111;color:#eee;padding:2em\">\
             <h1>RustyMFD</h1><p>The UI was not built: {reason}</p>\
             <p>Install Node.js and rebuild, or run <code>npm run build</code> in <code>ui/</code>.</p>"
        ),
    )
    .expect("write placeholder UI");
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let ui = manifest.join("../../ui");
    let dist = ui.join("dist");

    println!("cargo:rerun-if-env-changed=RUSTY_MFD_SKIP_UI_BUILD");
    for path in [
        "src",
        "public",
        "index.html",
        "package.json",
        "package-lock.json",
        "vite.config.ts",
        "tsconfig.json",
    ] {
        println!("cargo:rerun-if-changed={}", ui.join(path).display());
    }

    let skip = std::env::var_os("RUSTY_MFD_SKIP_UI_BUILD").is_some_and(|v| v != "0");
    if skip || !ui.join("package.json").exists() {
        if !dist.join("index.html").exists() {
            placeholder(&dist, "the UI build was skipped");
        }
        return;
    }

    let result = (|| {
        if !ui.join("node_modules").exists() {
            let install = if ui.join("package-lock.json").exists() {
                "ci"
            } else {
                "install"
            };
            run(&ui, &[install, "--no-audit", "--no-fund"])?;
        }
        run(&ui, &["run", "build"])
    })();

    if let Err(e) = result {
        if dist.join("index.html").exists() {
            println!("cargo:warning=UI build failed, embedding the previous ui/dist: {e}");
        } else {
            println!("cargo:warning=UI build failed, embedding a placeholder: {e}");
            placeholder(&dist, &e);
        }
    }
}
