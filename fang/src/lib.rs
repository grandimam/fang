//! Fang: a small web framework for Rattle, in the spirit of Flask.
//!
//! ```
//! use fang::{App, Request, Response};
//!
//! fn hello(_request: &Request) -> Response {
//!     Response::text("Hello, world!")
//! }
//!
//! fn main() {
//!     let mut app = App::new();
//!     app.get("/", hello);
//!     app.run("127.0.0.1:8000");
//! }
//! ```
//!
//! Every byte that a client sends is read by `fang_core`, which is proved to stop where the
//! request's head ends, to accept no request whose length is in doubt, and to give a handler no
//! header that holds CR, LF or NUL. It also writes every response, with one Content-Length that is
//! always the body's.

mod app;
mod json;
mod request;
mod response;
mod server;
mod text;

#[cfg(test)]
mod tests;

pub use app::{App, Handler};
pub use json::Json;
pub use request::Request;
pub use response::Response;
