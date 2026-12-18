//! Tests that run an app without a network, as Flask's test client does.

use fang_core::request::Parser;

use crate::{App, Json, Request, Response};

fn index(_request: &Request) -> Response {
    Response::text("home")
}

fn show_user(request: &Request) -> Response {
    Response::text(format!("user {}", request.param("id").unwrap_or("?")))
}

fn search(request: &Request) -> Response {
    Response::text(request.query("q").unwrap_or("").to_string())
}

fn create(request: &Request) -> Response {
    Response::text(request.form("name").unwrap_or_default()).status(201)
}

fn app() -> App {
    let mut app = App::new();
    app.get("/", index);
    app.get("/users/{id}", show_user);
    app.get("/search", search);
    app.post("/users", create);
    app
}

fn bytes_of(response: &Response) -> String {
    String::from_utf8(response.to_bytes(false)).unwrap()
}

#[test]
fn routes_by_path() {
    let response = app().handle(Request::new("GET", "/"));
    assert_eq!(response.status_code(), 200);
    assert_eq!(response.text_body(), "home");
}

#[test]
fn passes_params_decoded() {
    let response = app().handle(Request::new("GET", "/users/ada%20l"));
    assert_eq!(response.text_body(), "user ada l");
}

#[test]
fn needs_every_segment() {
    assert_eq!(app().handle(Request::new("GET", "/users/")).status_code(), 404);
    assert_eq!(app().handle(Request::new("GET", "/users/1/posts")).status_code(), 404);
}

#[test]
fn refuses_other_methods() {
    assert_eq!(app().handle(Request::new("DELETE", "/users/1")).status_code(), 405);
}

#[test]
fn answers_head_with_get() {
    assert_eq!(app().handle(Request::new("HEAD", "/")).status_code(), 200);
}

#[test]
fn reads_queries() {
    let response = app().handle(Request::new("GET", "/search?q=rattle+snakes&page=2"));
    assert_eq!(response.text_body(), "rattle snakes");
}

#[test]
fn reads_forms() {
    let request = Request::new("POST", "/users")
        .with_header("Content-Type", "application/x-www-form-urlencoded")
        .with_body("name=Ada%21&role=admin");
    let response = app().handle(request);
    assert_eq!(response.status_code(), 201);
    assert_eq!(response.text_body(), "Ada!");
}

#[test]
fn writes_one_length() {
    let response = Response::text("hi").header("Content-Length", "999");
    assert_eq!(
        bytes_of(&response),
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\
         content-length: 2\r\n\r\nhi"
    );
}

#[test]
fn leaves_out_broken_headers() {
    let response = Response::text("").header("X-Evil", "a\r\nSet-Cookie: b").header("X-Ok", "c");
    let text = bytes_of(&response);
    assert!(!text.contains("Set-Cookie"));
    assert!(text.contains("X-Ok: c\r\n"));
}

#[test]
fn answers_head_without_a_body() {
    let bytes = Response::text("hello").to_bytes(true);
    assert!(String::from_utf8(bytes).unwrap().ends_with("content-length: 5\r\n\r\n"));
}

#[test]
fn escapes_json() {
    let json = Json::object().set("name", "A \"quoted\"\nline").set("ids", vec![1, 2]).set("none", None::<i32>);
    assert_eq!(json.to_text(), "{\"name\":\"A \\\"quoted\\\"\\nline\",\"ids\":[1,2],\"none\":null}");
}

#[test]
fn reads_a_request_from_bytes() {
    let raw = b"GET /users/7?x=1 HTTP/1.1\r\nHost: example.com\r\nContent-Length: 3\r\n\r\nabcEXTRA";
    let mut parser = Parser::new();
    let taken = parser.feed(raw);
    assert_eq!(&raw[taken..], b"abcEXTRA");
    let head = parser.finish().unwrap();
    assert_eq!(head.body_length, 3);
    let request = Request::from_head(head, b"abc".to_vec(), String::new()).unwrap();
    assert_eq!(request.path(), "/users/7");
    assert_eq!(request.query("x"), Some("1"));
    assert_eq!(request.header("HOST"), Some("example.com"));
    assert_eq!(app().handle(request).text_body(), "user 7");
}

#[test]
fn refuses_a_smuggled_request() {
    let raw = b"POST / HTTP/1.1\r\nContent-Length: 4\r\nTransfer-Encoding: chunked\r\n\r\n";
    let mut parser = Parser::new();
    parser.feed(raw);
    assert!(parser.finish().is_none());
}
