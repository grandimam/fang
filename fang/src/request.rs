//! What a handler gets: Flask's `request`, passed in as an argument.

use fang_core::request::{Head, Method};

use crate::text;

/// An HTTP request.
///
/// | Flask | Fang |
/// |---|---|
/// | `request.method` | `request.method()` |
/// | `request.path` | `request.path()` |
/// | a view's `id` argument | `request.param("id")` |
/// | `request.args.get("page")` | `request.query("page")` |
/// | `request.headers.get("Accept")` | `request.header("accept")` |
/// | `request.form.get("name")` | `request.form("name")` |
/// | `request.data` | `request.body()` |
/// | `request.get_data(as_text=True)` | `request.text()` |
/// | `request.remote_addr` | `request.remote_addr()` |
pub struct Request {
    pub(crate) method: Method,
    pub(crate) raw_path: Vec<u8>,
    pub(crate) path: String,
    pub(crate) query: Vec<(String, String)>,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) params: Vec<(String, String)>,
    pub(crate) body: Vec<u8>,
    pub(crate) remote: String,
}

impl Request {
    /// A request from its parsed head and its body. `None` if its path isn't UTF-8 once decoded.
    pub(crate) fn from_head(head: Head, body: Vec<u8>, remote: String) -> Option<Request> {
        let Head { method, target, fields, body_length: _ } = head;
        let (raw_path, query) = text::split_target(&target);
        let path = text::decode(raw_path, false)?;
        let mut headers = Vec::new();
        for field in fields {
            headers.push((text::lossy(&field.name), text::lossy(&field.value)));
        }
        Some(Request {
            method,
            raw_path: raw_path.to_vec(),
            path,
            query: text::parse_pairs(query),
            headers,
            params: Vec::new(),
            body,
            remote,
        })
    }

    /// A request made in code, for tests: `Request::new("GET", "/users/42?page=2")`.
    pub fn new(method: &str, target: &str) -> Request {
        let (raw_path, query) = text::split_target(target.as_bytes());
        Request {
            method: method_named(method).unwrap_or(Method::Get),
            raw_path: raw_path.to_vec(),
            path: text::decode(raw_path, false).unwrap_or_default(),
            query: text::parse_pairs(query),
            headers: Vec::new(),
            params: Vec::new(),
            body: Vec::new(),
            remote: String::from("127.0.0.1"),
        }
    }

    /// The same request with a header, for tests.
    pub fn with_header(mut self, name: &str, value: &str) -> Request {
        self.headers.push((name.to_ascii_lowercase(), value.to_string()));
        self
    }

    /// The same request with a body, for tests.
    pub fn with_body(mut self, body: &str) -> Request {
        self.body = body.as_bytes().to_vec();
        self
    }

    /// `GET`, `POST` and so on.
    pub fn method(&self) -> &'static str {
        method_name(self.method)
    }

    /// The path without the query, decoded: `/users/42`.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// A value from the route, decoded, such as `id` in `/users/{id}`.
    pub fn param(&self, name: &str) -> Option<&str> {
        text::find(&self.params, name)
    }

    /// The first value of a name in the query string, decoded.
    pub fn query(&self, name: &str) -> Option<&str> {
        text::find(&self.query, name)
    }

    /// A header, by its name in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        for (key, value) in &self.headers {
            if key.eq_ignore_ascii_case(name) {
                return Some(value.as_str());
            }
        }
        None
    }

    /// A field of a form that was posted as `application/x-www-form-urlencoded`.
    pub fn form(&self, name: &str) -> Option<String> {
        let kind = self.header("content-type").unwrap_or("");
        if !kind.starts_with("application/x-www-form-urlencoded") {
            return None;
        }
        text::find(&text::parse_pairs(&self.body), name).map(|value| value.to_string())
    }

    /// The body, as bytes.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body as text, or `""` if it isn't UTF-8.
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.body).unwrap_or("")
    }

    /// The client's IP address.
    pub fn remote_addr(&self) -> &str {
        &self.remote
    }
}

pub(crate) fn method_name(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Head => "HEAD",
        Method::Post => "POST",
        Method::Put => "PUT",
        Method::Patch => "PATCH",
        Method::Delete => "DELETE",
        Method::Options => "OPTIONS",
    }
}

pub(crate) fn method_named(name: &str) -> Option<Method> {
    match name {
        "GET" => Some(Method::Get),
        "HEAD" => Some(Method::Head),
        "POST" => Some(Method::Post),
        "PUT" => Some(Method::Put),
        "PATCH" => Some(Method::Patch),
        "DELETE" => Some(Method::Delete),
        "OPTIONS" => Some(Method::Options),
        _ => None,
    }
}
