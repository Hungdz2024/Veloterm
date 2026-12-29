use wry::http::{header::CONTENT_TYPE, Request, Response};

const INDEX_HTML: &[u8] = include_bytes!("../assets/index.html");
const STYLE_CSS: &[u8] = include_bytes!("../assets/style.css");
const APP_JS: &[u8] = include_bytes!("../assets/app.js");
const XTERM_JS: &[u8] = include_bytes!("../assets/vendor/xterm.js");
const XTERM_CSS: &[u8] = include_bytes!("../assets/vendor/xterm.css");
const ADDON_FIT_JS: &[u8] = include_bytes!("../assets/vendor/addon-fit.js");
const ADDON_LINKS_JS: &[u8] = include_bytes!("../assets/vendor/addon-web-links.js");
const ADDON_UNICODE_JS: &[u8] = include_bytes!("../assets/vendor/addon-unicode11.js");

pub fn handle_protocol(request: Request<Vec<u8>>) -> Response<std::borrow::Cow<'static, [u8]>> {
    let path = request.uri().path().trim_start_matches('/');
    let (body, mime): (&'static [u8], &'static str) = match path {
        "" | "index.html" => (INDEX_HTML, "text/html; charset=utf-8"),
        "style.css" => (STYLE_CSS, "text/css; charset=utf-8"),
        "app.js" => (APP_JS, "application/javascript; charset=utf-8"),
        "vendor/xterm.js" => (XTERM_JS, "application/javascript; charset=utf-8"),
        "vendor/xterm.css" => (XTERM_CSS, "text/css; charset=utf-8"),
        "vendor/addon-fit.js" => (ADDON_FIT_JS, "application/javascript; charset=utf-8"),
        "vendor/addon-web-links.js" => (ADDON_LINKS_JS, "application/javascript; charset=utf-8"),
        "vendor/addon-unicode11.js" => (ADDON_UNICODE_JS, "application/javascript; charset=utf-8"),
        _ => (b"Not Found", "text/plain; charset=utf-8"),
    };

    Response::builder()
        .header(CONTENT_TYPE, mime)
        .body(std::borrow::Cow::Borrowed(body))
        .unwrap()
}
