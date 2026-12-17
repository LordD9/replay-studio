use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

/// `ui/dist` (after6b) as built by `npm run build`. The folder is empty until then, see `build.rs`.
#[derive(RustEmbed)]
#[folder = "../../ui/dist"]
struct Assets;

const INDEX: &str = "index.html";
const HASHED_ASSETS: &str = "assets/";
const NOT_BUILT: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Replay Studio</title></head>\
<body><p>The UI is not built. Run <code>npm run build</code> in <code>ui/</code> and rebuild the server.</p></body></html>";

/// Routes the token guards: the API and MCP. Everything else is the UI, which needs no token.
pub(crate) fn is_guarded(path: &str) -> bool {
    matches!(path.trim_start_matches('/').split('/').next(), Some("api" | "mcp"))
}

/// Serves a built file, or the app shell for any other path so the client-side router can take it.
/// The API and MCP paths are not found here.
pub async fn serve(method: Method, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if is_guarded(uri.path()) || !matches!(method, Method::GET | Method::HEAD) {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !path.is_empty()
        && let Some(file) = Assets::get(path)
    {
        return asset(path, file);
    }
    if path.starts_with(HASHED_ASSETS) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match Assets::get(INDEX) {
        Some(file) => asset(INDEX, file),
        None => ([(header::CONTENT_TYPE, "text/html")], NOT_BUILT).into_response(),
    }
}

fn asset(path: &str, file: rust_embed::EmbeddedFile) -> Response {
    let mime = file.metadata.mimetype().to_owned();
    let cache = if path.starts_with(HASHED_ASSETS) { "public, max-age=31536000, immutable" } else { "no-cache" };
    let mut response = file.data.into_owned().into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(&mime) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    response
}
