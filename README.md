# iq-pmr

![iq-pmr](./assets/label.png)

A self-hosted web service for taking a test based on Raven's Progressive Matrices.

## What it is

`iq-pmr` lets a person take a 60-item matrix-reasoning test in the browser or from any
HTTP client. The server presents a sequence of visual puzzles, accepts answers, and
returns a result at the end. It is a single binary with no external services, no
database, and no third-party assets.

## Problem it solves

- It gives you a ready-to-run Raven-style test without building a client or hosting
  infrastructure.
- It removes the need for an external task bank, database, or image pipeline: tasks
  are generated deterministically and served as SVG.
- It lets the same test be taken interactively in a browser or programmatically
  through a REST API.
- It reports the outcome in a form people expect: number of correct answers,
  percentile, and an IQ estimate.

## Who it is for

- Anyone who wants to try a Raven-style test online.
- Developers who need a small, self-contained API for presenting matrix tasks.
- Educators and researchers who want a local demo tool.

The test follows the structure of Raven's Standard Progressive Matrices: 60 original
items in five sets (A-E) of twelve, with 6 or 8 answer options and growing difficulty.
It is not the official Raven's test, and the scoring is not clinically validated.

## Features

- Browser interface and REST API.
- 60 original items in five sets (A-E) of twelve with increasing difficulty.
- 6 or 8 answer options per item, one correct and the rest plausible distractors.
- Russian and English interface and API messages, switchable at runtime.
- Result with correct-answer count, percentile, and IQ estimate.
- Sessions are kept in memory.

## Run

```sh
cargo run
```

By default the server listens on `127.0.0.1:8080`. Open <http://127.0.0.1:8080/> in a
browser.

Configuration through environment variables:

- `PMR_BIND_ADDR` - listen address and port (default `127.0.0.1:8080`).
- `RUST_LOG` - `tracing` log level (default `info`).

Example:

```sh
PMR_BIND_ADDR=0.0.0.0:3000 RUST_LOG=debug cargo run
```

## API

### `GET /health`

Liveness check. Returns `200 OK`.

### `GET /api/i18n/{lang}`

Returns the language dictionary as flat JSON (`{"key": "text"}`).

```sh
curl -s http://127.0.0.1:8080/api/i18n/en
```

An unknown language falls back to `ru`.

### `POST /api/sessions`

Creates a session and returns the first task.

```sh
curl -s -X POST http://127.0.0.1:8080/api/sessions
```

Response:

```json
{
  "session_id": "6f1c2a7e-2a3b-4c55-9e2f-1e2c3d4a5b6c",
  "total": 60,
  "answered": 0,
  "finished": false,
  "item": {
    "number": 1,
    "set": 1,
    "matrix": ["<svg ...>", null, "<svg ...>"],
    "missing": 8,
    "options": ["<svg ...>", "<svg ...>", "<svg ...>", "<svg ...>"]
  }
}
```

`matrix` contains 9 elements; `null` is the missing cell (`missing`). `options` are
answer choices rendered as `SVG`.

### `GET /api/sessions/{id}`

Returns progress and the current task.

```sh
curl -s http://127.0.0.1:8080/api/sessions/{id}
```

### `POST /api/sessions/{id}/answers`

Accepts an answer to the current task and returns the next step.

```sh
curl -s -X POST http://127.0.0.1:8080/api/sessions/{id}/answers \
  -H 'content-type: application/json' \
  -d '{"number": 1, "option": 2}'
```

The response has the same shape as the session: `finished: true` and `item: null`
after the last task. The task number must match the current one, otherwise the server
returns `400 Bad Request`.

### `GET /api/sessions/{id}/result`

Returns the result of a finished session.

```sh
curl -s http://127.0.0.1:8080/api/sessions/{id}/result
```

```json
{
  "correct": 52,
  "total": 60,
  "percentile": 89,
  "iq": 129
}
```

Before the session is finished the endpoint returns `409 Conflict`.

## Errors

API errors are returned as JSON:

```json
{ "error": "Session not found" }
```

The error text follows the selected language. Status codes: `400` - bad request,
`404` - session not found, `409` - state conflict.

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

<p align="center">
  <a href="https://tonviewer.com/UQCcbp-mue-7HTjDNQ_ZrKtg-tUxIFu817APmItjXasiBGP3">
    <img src="https://img.shields.io/badge/Buy%20me%20a%20TON-0098EA?style=for-the-badge">
  </a>
</p>

<p align="center">
  If this tool helps you, consider buying me a coffee! ☕
</p>
