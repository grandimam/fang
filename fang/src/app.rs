//! Routes, and the app that holds them: Flask's `app`.

use fang_core::request::Method;
use fang_core::route::{self, Piece};

use crate::request::{method_name, method_named, Request};
use crate::response::Response;
use crate::{server, text};

/// A handler: a plain function from a request to a response, as a Flask view is.
///
/// ```
/// fn hello(request: &Request) -> Response {
///     Response::text("Hello!")
/// }
/// ```
pub type Handler = fn(&Request) -> Response;

struct Route {
    method: Method,
    pieces: Vec<Piece>,
    names: Vec<String>,
    handler: Handler,
}

/// A web app: its routes, and a server to run them.
///
/// | Flask | Fang |
/// |---|---|
/// | `app = Flask(__name__)` | `let mut app = App::new();` |
/// | `@app.get("/users/<id>")` | `app.get("/users/{id}", show_user);` |
/// | `@app.route("/", methods=["PUT"])` | `app.route("PUT", "/", handler);` |
/// | `app.run(port=8000)` | `app.run("127.0.0.1:8000");` |
/// | `app.test_client().get("/")` | `app.handle(Request::new("GET", "/"))` |
pub struct App {
    routes: Vec<Route>,
}

impl App {
    pub fn new() -> App {
        App { routes: Vec::new() }
    }

    /// Routes GET requests for `path` to `handler`, and HEAD requests too.
    pub fn get(&mut self, path: &str, handler: Handler) -> &mut App {
        self.route("GET", path, handler)
    }

    pub fn post(&mut self, path: &str, handler: Handler) -> &mut App {
        self.route("POST", path, handler)
    }

    pub fn put(&mut self, path: &str, handler: Handler) -> &mut App {
        self.route("PUT", path, handler)
    }

    pub fn patch(&mut self, path: &str, handler: Handler) -> &mut App {
        self.route("PATCH", path, handler)
    }

    pub fn delete(&mut self, path: &str, handler: Handler) -> &mut App {
        self.route("DELETE", path, handler)
    }

    /// Routes requests with this method for `path` to `handler`. A path is like `/users/{id}`,
    /// where `{id}` takes any one segment, which `request.param("id")` gives back.
    ///
    /// Panics on a method that Fang doesn't know or a path that doesn't start with `/`, as
    /// Flask raises when it imports a bad route, before any request is served.
    pub fn route(&mut self, method: &str, path: &str, handler: Handler) -> &mut App {
        let method = match method_named(method) {
            Some(method) => method,
            None => panic!("fang: unknown method {method:?} for route {path:?}"),
        };
        let pieces = match route::compile(path.as_bytes()) {
            Some(pieces) => pieces,
            None => panic!("fang: route {path:?} must start with '/'"),
        };
        let mut names = Vec::new();
        for piece in &pieces {
            if let Piece::Param(name) = piece {
                names.push(text::lossy(name));
            }
        }
        self.routes.push(Route { method, pieces, names, handler });
        self
    }

    /// Serves the app until the process ends, answering each connection on a thread of its own.
    pub fn run(self, address: &str) {
        server::serve(self, address);
    }

    /// The response to a request, as the server would give it. Tests call this directly.
    pub fn handle(&self, mut request: Request) -> Response {
        self.dispatch(&mut request)
    }

    pub(crate) fn dispatch(&self, request: &mut Request) -> Response {
        let mut path_matched = false;
        for route in &self.routes {
            let values = match route::capture(&route.pieces, &request.raw_path) {
                Some(values) => values,
                None => continue,
            };
            path_matched = true;
            if !accepts(route.method, request.method) {
                continue;
            }
            let mut params = Vec::new();
            for (name, value) in route.names.iter().zip(values.iter()) {
                match text::decode(value, false) {
                    Some(value) => params.push((name.clone(), value)),
                    None => return Response::text("Bad Request").status(400),
                }
            }
            request.params = params;
            return (route.handler)(request);
        }
        if path_matched {
            Response::text("Method Not Allowed").status(405)
        } else {
            Response::not_found()
        }
    }
}

/// Whether a route for `route` takes a request with `request`. A GET route takes HEAD too.
fn accepts(route: Method, request: Method) -> bool {
    let (route, request) = (method_name(route), method_name(request));
    route == request || (route == "GET" && request == "HEAD")
}
