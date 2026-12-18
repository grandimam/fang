# Running Fang in production

This page sets up a Fang app the way you would set up a Flask app with gunicorn: several copies
of the app behind nginx, kept running by systemd.

> [!WARNING]
> Rattle, which Fang is written in, is a research preview. Its README says that it is not
> security audited and should not be used for deployment. Fang's own proofs don't change that.

## Why several copies

In Rattle a panic doesn't become a 500: it ends the process, with every request in it. So run
three or four copies of the app on different ports, and let nginx spread requests across them. If
one copy crashes, nginx sends its share to the others, and systemd starts it again within a
second. A Flask app under gunicorn works much the same way, with a worker process each.

Write handlers that don't panic: use `match`, `unwrap_or` or an early `return` in place of
`.unwrap()`, and `.get(i)` in place of `items[i]`. Integer overflow panics too, so use
`checked_add` and its kin on numbers that come from a request.

## The app

Read the port from the environment, so that each copy can listen on its own:

```rust
fn main() {
    let mut app = App::new();
    app.config.behind_proxy = true;
    app.get("/health", |_request| Response::text("ok"));
    // ... your routes ...
    let port = std::env::var("PORT").unwrap_or_else(|_| String::from("8000"));
    app.run(&format!("127.0.0.1:{port}"));
}
```

Listen on `127.0.0.1`, so that only nginx can reach the app. With `behind_proxy` on,
`request.remote_addr()` is the client's address, from the `X-Forwarded-For` header that nginx
adds below, in place of nginx's own.

Build it on the server, or on a machine like it:

```sh
bazel build //examples/notes   # Bazel prints the path of the binary
sudo install -D bazel-bin/examples/notes/notes /opt/notes/notes
```

## systemd

One template unit runs every copy. Save it as `/etc/systemd/system/notes@.service`:

```ini
[Unit]
Description=Notes, a Fang app, on port %i
After=network.target

[Service]
ExecStart=/opt/notes/notes
Environment=PORT=%i
Restart=always
RestartSec=1
# Fang finishes the requests in progress when it gets SIGTERM, for up to
# config.shutdown_seconds, which is 10 by default.
KillSignal=SIGTERM
TimeoutStopSec=15
LimitNOFILE=65536
DynamicUser=yes
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes

[Install]
WantedBy=multi-user.target
```

Then start three copies, and read their logs:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now notes@8001 notes@8002 notes@8003
journalctl -u 'notes@*' -f
```

To deploy a new build, restart the copies one at a time, so that the others keep serving:

```sh
for port in 8001 8002 8003; do sudo systemctl restart notes@$port; sleep 2; done
```

## nginx

nginx handles HTTPS and HTTP/2, which Fang doesn't, and it spreads requests across the copies.
It also reads each request whole before it passes it on, so a client that sends very slowly ties
up nginx, which is built for that, and not one of Fang's workers. It turns an upload sent in
chunks into one with a Content-Length, which Fang needs.

```nginx
upstream notes {
    server 127.0.0.1:8001;
    server 127.0.0.1:8002;
    server 127.0.0.1:8003;
    keepalive 32;
}

server {
    listen 443 ssl;
    http2 on;
    server_name notes.example.com;
    ssl_certificate     /etc/letsencrypt/live/notes.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/notes.example.com/privkey.pem;

    # Keep this at or below app.config.max_body, which is 16 MiB by default.
    client_max_body_size 16m;

    location / {
        proxy_pass http://notes;
        # Fang keeps these connections open, so nginx doesn't connect for each request.
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        proxy_set_header Host $host;
        # Fang takes the last address in this header, which is the one nginx adds.
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        # If a copy is down or busy, try another. nginx doesn't retry a POST or a PATCH
        # once it has sent one, since it might have run already.
        proxy_next_upstream error timeout http_502 http_503;
    }

    # Let nginx serve the static files, which it does faster than Fang.
    location /static/ {
        alias /opt/notes/static/;
        expires 1h;
    }
}
```

## Settings

Set these on `app.config` before `app.run`. The defaults suit most apps.

| Setting | Default | What it does |
|---|---|---|
| `workers` | 64 | Requests that one copy serves at once. Raise it if handlers wait on a database or another service. |
| `backlog` | 1024 | Connections that may wait for a worker. Any more get 503 at once, so nginx tries another copy. |
| `max_head` | 16 KiB | The largest request line and headers. Bigger ones get 431. |
| `max_body` | 16 MiB | The largest body. Bigger ones get 413, before Fang reads them. |
| `timeout_seconds` | 10 | How long a client may take to send its headers, and to send or take each part of a body or a response. |
| `keep_alive_seconds` | 5 | How long a connection may wait for its next request. 0 closes it after each response. |
| `max_requests_per_connection` | 1000 | After this many requests, Fang closes the connection. |
| `shutdown_seconds` | 10 | Once told to stop, how long Fang lets requests in progress finish. |
| `log_requests` | true | Whether to print a line for each request. |
| `behind_proxy` | false | Whether to take the client's address from `X-Forwarded-For`. Turn it on only behind a proxy you run. |

## Before you go live

- [ ] The app listens on `127.0.0.1`, and only nginx can reach it.
- [ ] `app.config.behind_proxy = true`, and nginx sets `X-Forwarded-For` as above.
- [ ] Cookies that hold secrets, such as a session, use `Cookie::new(..).secure()`.
- [ ] `client_max_body_size` in nginx is at most `app.config.max_body`.
- [ ] A `/health` route answers, for your load balancer or uptime check.
- [ ] Handlers have no `.unwrap()` on anything a client controls.
- [ ] Each copy restarts by itself: `sudo kill -9` one, and watch systemd start it again.
