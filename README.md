<p align="center">
  <img src="docs/logo.svg" width="150" alt="Fang's logo: a viper's head with two fangs and a drop of venom">
</p>

<h1 align="center">Fang</h1>

<p align="center">
  <strong>A web framework that feels like Flask, built on a request parser that is proved safe.</strong>
</p>

<p align="center">
  Written in <a href="https://github.com/anthropics/rattle">Rattle</a>, Anthropic's language for programs that come with proofs.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-experimental-orange" alt="Status: experimental">
  <a href="https://github.com/anthropics/rattle"><img src="https://img.shields.io/badge/written_in-Rattle-1D4032" alt="Written in Rattle"></a>
  <img src="https://img.shields.io/badge/license-MIT-84CC16" alt="License: MIT">
</p>

<p align="center">
  <a href="#a-quick-look">Quick look</a> ·
  <a href="#why-proofs">Why proofs?</a> ·
  <a href="#where-fang-stands">Status</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="docs/python.md">Guide for Python developers</a>
</p>

---

## A quick look

If you've written this in Flask:

```python
@app.get("/users/<id>")
def show_user(id):
    return jsonify(id=id, name="Ada")
```

then you can already read Fang:

```rust
fn show_user(request: &Request) -> Response {
    let id = request.param("id").unwrap_or("");
    Response::json(Json::object().set("id", id).set("name", "Ada"))
}

fn main() {
    let mut app = App::new();
    app.get("/users/{id}", show_user);
    app.run("127.0.0.1:8000");
}
```

You write a plain function for each page, tell the app which URL it answers, and run it. No
decorators and no magic, and **you never write a proof**. The proofs are Fang's job.

## Why proofs?

Before a web framework can call your code, it has to read raw bytes off the network and work out
what they mean: where a request starts, where it ends, and what its headers say. That part is small
and boring, and it is exactly where attackers look.

**Request smuggling.** Your app usually sits behind a proxy. Suppose the proxy and your server
disagree about where a request ends, because the request gives its length in two conflicting ways.
An attacker can then hide a second request inside the first. The proxy checks only the outer one,
and your server runs both. Bugs of this kind have been found in many popular servers and proxies.

**Header injection.** If a header can contain a line break, someone who controls part of it can
start a new header of their own, such as one that sets a cookie.

Tests catch the cases that someone thought of. A **proof** covers every input there could ever be,
however strange or hostile. Fang's rules for reading requests are written down precisely, a
proof checker has verified the guarantees below, and Rattle has checked that Fang's code follows
those rules exactly. So:

| | Guarantee | In plain words |
|---|---|---|
| 🔒 | **No request smuggling** | Fang never accepts a request whose length is in doubt: no `Transfer-Encoding`, and at most one `Content-Length`, which must be digits only. |
| 🧼 | **No hidden line breaks** | No header that your code sees contains a line break or a NUL byte, so echoing a header back can't inject a new one. |

Fang is also strict by design. It refuses requests with a bare line break, a space before a
colon, a header folded onto two lines, or an unknown method. It writes the `Content-Length` of
every response itself, so that it always matches the body, and it leaves out any header your code
sets that could break the response. Checked examples cover all of these.

## How it fits together

```mermaid
flowchart LR
    A([Bytes from the client]) --> B[Read the request]
    B --> C[Match the route]
    C --> D[Your function]
    D --> E[Write the response]
    E --> F([Bytes to the client])
    classDef core fill:#84CC16,stroke:#3F6212,color:#0A1611
    classDef yours fill:#F3F4F6,stroke:#9CA3AF,color:#111827
    class B,C,E core
    class D yours
```

The green steps are **Fang's core**. It does no networking, and each of its functions comes with a
precise description of what it computes, which the proofs check against. The grey step is **your
code**, which is ordinary code. Everything else, such as accepting connections, is plain code too.

## Where Fang stands

Fang is new. Here is exactly how much has been checked:

| | Part | State |
|---|---|---|
| ✅ | The rules for reading requests, and the two guarantees above | Proved, and checked by a proof checker |
| ✅ | 18 examples of requests, routes and responses, including the attacks above | Checked against those rules |
| ✅ | The core's code, which follows those rules | Compiled, and proved to follow them exactly |
| ✅ | The framework: `App`, `Request`, `Response` and the server | Compiled, proved memory safe, and its tests pass |
| ⏳ | The production features: a worker pool, keep-alive, JSON input, hooks, cookies and static files | Written, with tests, but **not compiled yet** |

The proofs cover the core, not your handlers, and Fang is still young. Rattle itself is a
research preview that [its README](https://github.com/anthropics/rattle) says is not security audited and should not be used for
deployment. Read the [limits](#limits) before you put Fang in front of real users.

## Getting started

You need:

1. **An x86-64 Linux machine.** A cloud VM is fine.
2. **Rattle**, from [github.com/anthropics/rattle](https://github.com/anthropics/rattle), checked out next to this repository
   as `../rattle` and built from source as its README explains. This takes a few hours, once.

Then:

```sh
git clone https://github.com/anthropics/rattle       # then build its compiler, as its README explains
git clone https://github.com/grandimam/fang
cd fang
bazel run //examples/hello:hello_unproved   # runs the example app at localhost:8000
```

`_unproved` skips the proofs, so it builds in seconds. Leave it off to check every proof as well.

```sh
curl 'localhost:8000/greet?name=Ada'      # Hello, Ada!
curl localhost:8000/users/42              # {"id":"42","name":"Ada Lovelace","admin":false}
curl -d name=Grace localhost:8000/users   # {"name":"Grace"}
```

New to Rattle? [docs/python.md](docs/python.md) maps each Flask habit to Fang, and covers
the few things that will surprise you.

## The API at a glance

| Flask | Fang |
|---|---|
| `@app.get("/users/<id>")` | `app.get("/users/{id}", show_user);` |
| `request.args.get("page")` | `request.query("page")` |
| `request.form.get("name")` | `request.form("name")` |
| `request.headers.get("Accept")` | `request.header("accept")` |
| `return "Hi"` | `Response::text("Hi")` |
| `return jsonify(id=1)` | `Response::json(Json::object().set("id", 1))` |
| `return "Created", 201` | `Response::text("Created").status(201)` |
| `return redirect("/login")` | `Response::redirect("/login")` |
| `request.get_json()` | `request.json()` |
| `request.cookies.get("session")` | `request.cookie("session")` |
| `resp.set_cookie("theme", "dark")` | `.cookie("theme", "dark")` |
| `@app.before_request` | `app.before_request(check_token);` |
| `@app.errorhandler(404)` | `app.error_handler(404, not_found_page);` |
| `Flask(static_folder="static")` | `app.static_files("/static", "static");` |
| `app.config["MAX_CONTENT_LENGTH"]` | `app.config.max_body` |
| `app.test_client().get("/")` | `app.handle(Request::new("GET", "/"))` |

[examples/notes](examples/notes/src/main.rt) is a JSON API that uses most of these, with a store
that its handlers share.

## Running in production

[docs/deploy.md](docs/deploy.md) sets Fang up as you would set up Flask under gunicorn: several
copies behind nginx, kept running by systemd, with a checklist for going live. Each copy has a
fixed pool of workers, keeps connections open between requests, answers 503 at once when it is
full, and finishes its requests in progress when systemd stops it.

## Questions

<details>
<summary><strong>Do I need to know Rust?</strong></summary>

It helps, but no. Fang apps use a small part of the language, and
[the Python guide](docs/python.md) covers it.
</details>

<details>
<summary><strong>Why does the code look like Rust?</strong></summary>

Because Rattle does: its syntax is Rust's, and it has two ways to write a file, both built by
Rattle's own compiler. No Rust compiler or Cargo is involved.

- **Plain Rattle** has contracts and proofs. Fang's core, under `core/src`, is written this way.
- **Rattle's Rust dialect**, which a file turns on with `#![dialect(Rust)]`, needs no contracts,
  and Rattle still proves it memory safe. The framework under `fang/src` and your apps are written
  this way, so app code reads like ordinary code.

Every source file ends in `.rt`, Rattle's extension.
</details>

<details>
<summary><strong>Do I need to write proofs?</strong></summary>

No. The proofs cover Fang's core, and your code is ordinary code. You get the guarantees above
without doing anything.
</details>

<details>
<summary><strong>What is Rattle?</strong></summary>

[Rattle](https://github.com/anthropics/rattle) is a programming language from Anthropic that looks like Rust. Its compiler
can also check mathematical proofs that are written next to the code, so that a promise such as
"this function never reads out of bounds" is checked, not just hoped for. It is a research
preview, and runs only on x86-64 Linux.
</details>

<details>
<summary><strong>What does "proved" actually promise?</strong></summary>

A proof checker, a program that accepts only valid proofs, has verified that each guarantee holds
for every possible input. It can't promise that the rules say what you meant, and it says nothing
about code outside the core. That is why the table above says exactly what is covered.
</details>

<details>
<summary><strong>Can I use it in production?</strong></summary>

Not yet. Fang now has what a production server needs, and [docs/deploy.md](docs/deploy.md)
shows how to run it. But those parts have yet to be built and load tested, and Rattle is a
research preview, which [its README](https://github.com/anthropics/rattle) says is not security audited and should not be used for
deployment.
</details>

## Limits

- **HTTP/1.1 and 1.0 only, without HTTPS or HTTP/2.** Put Fang behind nginx or Caddy, which
  handle both.
- **No uploads sent in chunks.** A request with `Transfer-Encoding` gets 400. Behind nginx this
  doesn't matter, since nginx gives Fang each upload with a Content-Length.
- **No streamed responses.** A response is built whole before it is sent.
- **A crash stops the process.** In Rattle a panic ends the process instead of becoming a 500.
  Avoid `.unwrap()` in handlers, and run several copies, as
  [docs/deploy.md](docs/deploy.md) explains.

## For the curious: where the proofs live

| Path | What's there |
|---|---|
| [core/specs/Wire.antt](core/specs/Wire.antt) | The rules: exactly how bytes become a request, and a response becomes bytes |
| [core/specs/Lib.antt](core/specs/Lib.antt) | The proofs of the guarantees: `accepted_is_framed` and `accepted_is_clean` |
| [logic/examples/Lib.antt](logic/examples/Lib.antt) | The 18 checked examples |
| [core/src](core/src) | The core's code. Each function promises to follow the rules exactly. |
| [core/proofs](core/proofs) | What the compiler needs to check those promises |
| [fang/src](fang/src) | The framework that apps use |
| [examples/hello](examples/hello) | An example app |

The rules and proofs are written in AnTT, the proof language that Rattle uses. You can check them on
any machine where Cargo runs, Linux or not:

```sh
(cd ../rattle/antt && cargo build --release -p antt)
ANTT=../rattle/antt/target/release/antt
(cd logic && $ANTT check ../core/specs)
(cd logic/examples && $ANTT check Lib.antt)
```

## License

[MIT](LICENSE)
