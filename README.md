# Fang

A web framework for [Rattle](../rattle) in the spirit of Flask, whose HTTP parser comes with proofs.

```rust
use fang::{App, Json, Request, Response};

fn hello(request: &Request) -> Response {
    let name = request.query("name").unwrap_or("world");
    Response::text(format!("Hello, {name}!"))
}

fn show_user(request: &Request) -> Response {
    let id = request.param("id").unwrap_or("");
    Response::json(Json::object().set("id", id).set("name", "Ada"))
}

fn main() {
    let mut app = App::new();
    app.get("/", hello);
    app.get("/users/{id}", show_user);
    app.run("127.0.0.1:8000");
}
```

If you know Flask, [docs/python.md](docs/python.md) maps what you know onto Fang.

## What is proved

Fang has two crates. `fang_core` reads every byte that a client sends and writes every byte of each
response, does no IO, and has a contract on each function. `fang` is the part that apps use, and it is
written in Rattle's Rust dialect, so it reads like ordinary code.

| Claim | Where | Status |
|---|---|---|
| An accepted request has no Transfer-Encoding, and at most one Content-Length, whose digits are the body's length. This rules out request smuggling. | `accepted_is_framed` in [core/specs/Lib.antt](core/specs/Lib.antt) | Proved, and checked by AnTT |
| No header that a handler sees holds CR, LF or NUL, and every name is a lowercase token. | `accepted_is_clean`, same file | Proved, and checked by AnTT |
| The spec reads 18 sample requests and responses as it should, including the usual attacks. | [logic/examples/Lib.antt](logic/examples/Lib.antt) | Checked by AnTT |
| `fang_core`'s code computes that spec exactly: the parser, routes and response writer. Every function is total, so on any input it returns, and never panics or reads out of bounds. | The contracts in [core/src](core/src) | Stated, but not checked yet: see below |
| `fang` is memory safe. | Rattle proves it of any crate in the dialect | Not checked yet |
| `fang` never panics. | | Not claimed. A panic aborts the process, as Rattle has no unwinding. |

Fang was written on a machine that can't run Rattle, which needs x86-64 Linux. So the AnTT checker
was built on its own, and it checked the spec and the theorems above. The Rattle code and its
contracts have never been compiled. The first build will print open goals, which are the next work.

## Building

You need x86-64 Linux, a checkout of Rattle beside this one (as `../rattle`), and its compiler
[built from source](../rattle/rattle/README.md#building-from-source).

```sh
bazel run //examples/hello:hello_unproved   # the example app, with no proofs checked
bazel test //fang:fang_test                  # the framework's tests
bazel build //examples/hello                 # the app with every proof checked
bazel run //core:fang_core.dev               # the core's open goals, as you work on them
```

The spec and its theorems need only AnTT, which builds anywhere that Rust does:

```sh
(cd ../rattle/antt && cargo build --release -p antt)
ANTT=../rattle/antt/target/release/antt
(cd logic && $ANTT check ../core/specs)
(cd logic/examples && $ANTT check Lib.antt)
```

## Layout

| Path | Contents |
|---|---|
| `core/src` | `fang_core`: the parser, routes and response writer, with contracts |
| `core/specs/Wire.antt` | What that code computes, as functions on bytes |
| `core/specs/Lib.antt` | Theorems about those functions |
| `core/proofs` | Loop invariants and the default tactic for the code's proofs |
| `fang/src` | `fang`: `App`, `Request`, `Response`, `Json` and the server |
| `examples/hello` | An app that uses most of Fang |
| `logic` | AnTT projects that check the spec without Rattle |

## Limits

- HTTP/1.1 and 1.0 only, without TLS. Put Fang behind a proxy such as nginx or Caddy.
- One request on each connection, which Fang then closes. There is no keep-alive yet.
- No chunked request bodies: a request with Transfer-Encoding gets 400.
- A thread for each connection, with no limit on their number.
- Heads up to 16 KiB and bodies up to 16 MiB.
- A panic in a handler stops the whole server. Run it under a supervisor such as systemd.
