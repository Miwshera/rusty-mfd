//! The embedded UI (`ui/dist`, built by `build.rs`).
//!
//! Debug builds read the files from disk at run time, so `npm run build` in `ui/` shows up
//! without recompiling Rust.

use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../ui/dist"]
struct Ui;

fn file(path: &str) -> Option<Response> {
    let asset = Ui::get(path)?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    // Vite puts a content hash in asset names, so those can be cached for good.
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    Some(
        (
            [
                (header::CONTENT_TYPE, mime.as_ref()),
                (header::CACHE_CONTROL, cache),
            ],
            asset.data,
        )
            .into_response(),
    )
}

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") || path == "ws" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let path = if path.is_empty() { "index.html" } else { path };
    file(path)
        // A path without a file extension is a client-side route: serve the app.
        .or_else(|| {
            (!path.rsplit('/').next().unwrap_or("").contains('.'))
                .then(|| file("index.html"))
                .flatten()
        })
        .unwrap_or_else(|| StatusCode::NOT_FOUND.into_response())
}
