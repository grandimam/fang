//! A small app that shows most of Fang. Run it with `bazel run //examples/hello`, then try:
//!
//!     curl localhost:8000/
//!     curl 'localhost:8000/greet?name=Ada'
//!     curl localhost:8000/users/42
//!     curl -d name=Grace localhost:8000/users
//!     curl -d 'any text' localhost:8000/echo

use fang::{App, Json, Request, Response};

fn index(_request: &Request) -> Response {
    Response::html("<h1>Hello from Fang!</h1>")
}

fn greet(request: &Request) -> Response {
    let name = request.query("name").unwrap_or("world");
    Response::text(format!("Hello, {name}!"))
}

fn show_user(request: &Request) -> Response {
    let id = request.param("id").unwrap_or("");
    let user = Json::object().set("id", id).set("name", "Ada Lovelace").set("admin", false);
    Response::json(user)
}

fn create_user(request: &Request) -> Response {
    match request.form("name") {
        Some(name) => Response::json(Json::object().set("name", name)).status(201),
        None => Response::text("Send a name, as in: curl -d name=Grace ...").status(400),
    }
}

fn echo(request: &Request) -> Response {
    Response::text(request.text())
}

fn main() {
    let mut app = App::new();
    app.get("/", index);
    app.get("/greet", greet);
    app.get("/users/{id}", show_user);
    app.post("/users", create_user);
    app.post("/echo", echo);
    app.run("127.0.0.1:8000");
}
