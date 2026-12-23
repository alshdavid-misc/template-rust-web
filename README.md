# Template Server

A starter template for a Rust web server with a Preact front end, shipped as a single binary.

- `template-server serve` runs an HTTP API under `/api/*` and serves the web UI for every other path.
- `template-server upgrade` replaces the binary with the latest GitHub release.

## Run

```bash
export PATH="$PWD/bin:$PATH"
template-server serve           # http://localhost:8080
template-serverw serve          # restart on .rs changes (needs watchexec)
```

`serve` takes `--address` (default `0.0.0.0`) and `--port` (default `8080`).

```bash
curl http://localhost:8080/api/healthy/live
```

## Docs

- [AGENTS.md](AGENTS.md): project rules for coding agents.
- [.docs/rust.md](.docs/rust.md) and [.docs/web.md](.docs/web.md): architecture and conventions.
- [src/cmd/serve/web/docs/](src/cmd/serve/web/docs/README.md): docs for agents that use the server, served at `/docs/<name>.md`.
