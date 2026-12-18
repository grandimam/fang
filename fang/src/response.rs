//! What a handler returns.

use fang_core::request::Field;
use fang_core::response::render;

use crate::text;

/// An HTTP response, built in one expression as Flask's helpers would make it.
///
/// | Flask | Fang |
/// |---|---|
/// | `return "Hello"` | `Response::text("Hello")` |
/// | `return render_template_string(page)` | `Response::html(page)` |
/// | `return jsonify(data)` | `Response::json(text)`, or `Json::object()...` |
/// | `return "Created", 201` | `Response::text("Created").status(201)` |
/// | `resp.headers["X-Id"] = "7"` | `.header("X-Id", "7")` |
/// | `return redirect("/login")` | `Response::redirect("/login")` |
/// | `abort(404)` | `return Response::not_found()` |
pub struct Response {
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Vec<u8>,
}

impl Response {
    /// An empty response with this status.
    pub fn new(status: u16) -> Response {
        Response { status, headers: Vec::new(), body: Vec::new() }
    }

    /// Plain text, with status 200.
    pub fn text(body: impl Into<String>) -> Response {
        Response::with_type("text/plain; charset=utf-8", body.into().into_bytes())
    }

    /// An HTML page, with status 200.
    pub fn html(body: impl Into<String>) -> Response {
        Response::with_type("text/html; charset=utf-8", body.into().into_bytes())
    }

    /// JSON text, with status 200. `Json` builds such text.
    pub fn json(body: impl Into<String>) -> Response {
        Response::with_type("application/json", body.into().into_bytes())
    }

    /// Any bytes, of a given content type.
    pub fn bytes(content_type: &str, body: Vec<u8>) -> Response {
        Response::with_type(content_type, body)
    }

    /// Sends the client elsewhere, with status 302.
    pub fn redirect(location: &str) -> Response {
        Response::new(302).header("Location", location)
    }

    /// 404 Not Found.
    pub fn not_found() -> Response {
        Response::text("Not Found").status(404)
    }

    /// The same response with another status.
    pub fn status(mut self, status: u16) -> Response {
        self.status = status;
        self
    }

    /// The same response with one more header. A header that could break the response, such as
    /// one with a line break in its value, isn't sent. Fang sends Content-Length itself.
    pub fn header(mut self, name: &str, value: &str) -> Response {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    fn with_type(content_type: &str, body: Vec<u8>) -> Response {
        Response { status: 200, headers: Vec::new(), body }.header("Content-Type", content_type)
    }

    /// The status code.
    pub fn status_code(&self) -> u16 {
        self.status
    }

    /// A header that was set, by its name in any case.
    pub fn get_header(&self, name: &str) -> Option<&str> {
        for (key, value) in &self.headers {
            if key.eq_ignore_ascii_case(name) {
                return Some(value.as_str());
            }
        }
        None
    }

    /// The body, as bytes.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body as text, or `""` if it isn't UTF-8.
    pub fn text_body(&self) -> &str {
        std::str::from_utf8(&self.body).unwrap_or("")
    }

    /// The bytes to send. For a HEAD request, only the head, though its Content-Length is still
    /// the body's.
    pub(crate) fn to_bytes(&self, head_only: bool) -> Vec<u8> {
        let mut fields = Vec::new();
        for (name, value) in &self.headers {
            fields.push(Field { name: name.as_bytes().to_vec(), value: value.as_bytes().to_vec() });
        }
        fields.push(Field { name: b"Connection".to_vec(), value: b"close".to_vec() });
        let mut bytes = render(self.status, text::reason(self.status).as_bytes(), &fields, &self.body);
        if head_only {
            bytes.truncate(bytes.len() - self.body.len());
        }
        bytes
    }
}

impl From<&str> for Response {
    fn from(body: &str) -> Response {
        Response::text(body)
    }
}

impl From<String> for Response {
    fn from(body: String) -> Response {
        Response::text(body)
    }
}
