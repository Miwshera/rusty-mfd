fn main() {
    #[cfg(feature = "gui")]
    {
        third_party_placeholder();
        tauri_build::build();
    }
}

/// Release builds bundle `licenses/THIRD-PARTY-LICENSES.html`, which CI generates with
/// `cargo about`. Local builds get a short placeholder, so the bundle config stays valid.
#[cfg(feature = "gui")]
fn third_party_placeholder() {
    let path = std::path::Path::new("../licenses/THIRD-PARTY-LICENSES.html");
    println!("cargo:rerun-if-changed={}", path.display());
    if !path.exists() {
        let _ = std::fs::write(
            path,
            "<!DOCTYPE html><meta charset=utf-8><title>Third-party licences</title>\n\
             <p>Local build. Release builds list the third-party crates and npm packages \
             with their licence texts here (<code>cargo about generate about.hbs</code>).</p>\n",
        );
    }
}
