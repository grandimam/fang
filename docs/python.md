# Fang for Python developers

Fang is shaped like Flask, so most of what you know carries over. This page maps Flask onto Fang,
and then covers the parts of Rattle that will surprise you.

## A Flask app, and the same app in Fang

```python
from flask import Flask, request, jsonify

app = Flask(__name__)

@app.get("/")
def index():
    return "Hello!"

@app.get("/users/<id>")
def show_user(id):
    return jsonify(id=id, name="Ada")

@app.post("/users")
def create_user():
    name = request.form.get("name")
    if name is None:
        return "Send a name", 400
    return jsonify(name=name), 201

app.run(port=8000)
```

```rust
use fang::{App, Json, Request, Response};

fn index(_request: &Request) -> Response {
    Response::text("Hello!")
}

fn show_user(request: &Request) -> Response {
    let id = request.param("id").unwrap_or("");
    Response::json(Json::object().set("id", id).set("name", "Ada"))
}

fn create_user(request: &Request) -> Response {
    match request.form("name") {
        Some(name) => Response::json(Json::object().set("name", name)).status(201),
        None => Response::text("Send a name").status(400),
    }
}

fn main() {
    let mut app = App::new();
    app.get("/", index);
    app.get("/users/{id}", show_user);
    app.post("/users", create_user);
    app.run("127.0.0.1:8000");
}
```

There are no decorators, so routes are listed in `main`. A handler gets the request as its argument
instead of importing a global `request`, and route parameters come from `request.param` instead of
the function's arguments.

## The app

| Flask | Fang |
|---|---|
| `app = Flask(__name__)` | `let mut app = App::new();` |
| `@app.get("/path")` | `app.get("/path", handler);` |
| `@app.post`, `put`, `patch`, `delete` | `app.post`, `put`, `patch`, `delete` |
| `@app.route("/path", methods=["OPTIONS"])` | `app.route("OPTIONS", "/path", handler);` |
| `"/users/<id>"` | `"/users/{id}"` |
| `@app.before_request` | `app.before_request(check_token);` |
| `@app.after_request` | `app.after_request(add_headers);` |
| `@app.errorhandler(404)` | `app.error_handler(404, not_found_page);` |
| `Flask(static_folder="static")` | `app.static_files("/static", "static");` |
| `app.config["MAX_CONTENT_LENGTH"] = n` | `app.config.max_body = n;` |
| `app.run(port=8000)` | `app.run("127.0.0.1:8000");` |
| `app.test_client().get("/users/1")` | `app.handle(Request::new("GET", "/users/1"))` |

Like Flask, a GET route also answers HEAD, a path that matches with the wrong method gets 405, and
any other path gets 404.

A `before_request` hook returns `Option<Response>`: `None` to go on to the route, or
`Some(response)` to answer at once, such as with a 401:

```rust
fn check_token(request: &Request) -> Option<Response> {
    match request.header("authorization") {
        Some("Bearer secret") => None,
        _ => Some(Response::text("Unauthorized").status(401)),
    }
}
```

## The request

| Flask | Fang | Gives |
|---|---|---|
| `request.method` | `request.method()` | `"GET"` |
| `request.path` | `request.path()` | `"/users/42"` |
| `def view(id)` | `request.param("id")` | `Some("42")` |
| `request.args.get("page")` | `request.query("page")` | `Some("2")` or `None` |
| `request.headers.get("Accept")` | `request.header("accept")` | Any case works |
| `request.form.get("name")` | `request.form("name")` | `Some(String)` or `None` |
| `request.data` | `request.body()` | Bytes |
| `request.get_data(as_text=True)` | `request.text()` | `""` if it isn't UTF-8 |
| `request.get_json()` | `request.json()` | `Some(Json)`, or `None` if it isn't JSON |
| `request.cookies.get("session")` | `request.cookie("session")` | `Some("abc")` or `None` |
| `request.remote_addr` | `request.remote_addr()` | `"127.0.0.1"` |

`request.json()` gives a `Json`, which you read as you would a dict:

```rust
let data = match request.json() {
    Some(data) => data,
    None => return Response::text("Send JSON").status(400),
};
let name = data.get_str("name").unwrap_or("anonymous");   // data.get("name", "anonymous")
let age = data.get_i64("age");                            // Some(36), or None
let tags = data.get("tags").and_then(|tags| tags.as_list());
```

## The response

| Flask | Fang |
|---|---|
| `return "Hello"` | `Response::text("Hello")` |
| `return "<h1>Hi</h1>"` | `Response::html("<h1>Hi</h1>")` |
| `return jsonify(id=1, tags=["a"])` | `Response::json(Json::object().set("id", 1).set("tags", vec!["a"]))` |
| `return "Created", 201` | `Response::text("Created").status(201)` |
| `resp.headers["X-Id"] = "7"` | `Response::text("...").header("X-Id", "7")` |
| `return redirect("/login")` | `Response::redirect("/login")` |
| `abort(404)` | `return Response::not_found();` |
| `resp.set_cookie("theme", "dark")` | `.cookie("theme", "dark")` |
| `resp.set_cookie("sid", v, max_age=3600, secure=True)` | `.set_cookie(Cookie::new("sid", v).max_age(3600).secure())` |
| `resp.delete_cookie("theme")` | `.delete_cookie("theme")` |

Fang writes `Content-Length` itself and ignores yours. A header with a line break in it, or any
other character that could break the response, is left out.

## What will surprise you

**`Option` instead of `None` checks.** `request.query("page")` gives `Some("2")` or `None`, and the
compiler makes you decide what `None` means before you can use the value:

```rust
let page = request.query("page").unwrap_or("1");   // like args.get("page", "1")
match request.param("id") {
    Some(id) => ...,
    None => return Response::not_found(),
}
```

**Two kinds of string.** `&str` is borrowed text, like a view into a string, and `String` is text
that you own. Most of Fang takes either. To build text, use `format!`, which works like an f-string:
`format!("Hello, {name}!")`.

**Numbers have sizes, and text isn't a number.** To read `?page=2` as a number:

```rust
let page: u32 = match request.query("page").unwrap_or("1").parse() {
    Ok(page) => page,
    Err(_) => return Response::text("page must be a number").status(400),
};
```

**There are no exceptions.** A handler always returns a `Response`, including for errors. Don't
call `.unwrap()` on a value that might be missing: in Rattle a panic doesn't become a 500, it stops
the whole process. Use `match`, `unwrap_or` or an early `return` instead.

**Shared state goes in a closure.** A handler can be a closure, which takes what it needs with
`move`. To share something between handlers and the threads that run them, wrap it in an `Arc`,
and anything that changes in a `Mutex` too:

```rust
let visits = Arc::new(Mutex::new(0));
let counter = Arc::clone(&visits);
app.get("/visits", move |_request| {
    let mut count = counter.lock().unwrap();   // never fails in Rattle
    *count += 1;
    Response::text(format!("{count} visits"))
});
```

Each handler runs on one of many threads at once, as in a threaded Flask app, which is why Rattle
asks for the `Arc` and the `Mutex`.

**It compiles first.** `bazel run //examples/hello:hello_unproved` builds and runs an app in
seconds. Leave off `_unproved` to check every proof as well, which takes longer.
