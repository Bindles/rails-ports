# axum-pystack

One Axum service that composes ten `python-ports` crates into a small JSON API:
slugs, signed sessions, password hashes, JWTs, TOTP codes, sanitized Markdown,
humanized numbers, an RSS feed and a text table.

**Ports:** composes the workspace crates `slugify` (python-slugify),
`itsdangerous` (itsdangerous), `passlib` (passlib), `jwt` (PyJWT), `pyotp`
(PyOTP), `bleach` (bleach), `markdown` (Python-Markdown), `humanize`
(python-humanize), `feedparser` (feedparser) and `tabulate` (tabulate).

## Install

This example is part of the local `python-ports` workspace and is not
published on crates.io. Build it from the workspace root with Cargo:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo build -p axum-pystack --locked --offline
```

Dependencies: `axum` 0.8, `tokio`, `serde`, `serde_json` and the ten path
dependencies above. Tests also use `tower` and `http-body-util`.

## Quick start

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo run -p axum-pystack --locked --offline
```

The server listens on `http://127.0.0.1:3000` and prints the address. It keeps
no state on disk. Sample calls:

```sh
curl http://127.0.0.1:3000/health
curl 'http://127.0.0.1:3000/slug/Hello%2C%20World%21'
curl 'http://127.0.0.1:3000/stats/1234567'
curl http://127.0.0.1:3000/feed
curl http://127.0.0.1:3000/feed/table

curl -X POST http://127.0.0.1:3000/session \
  -H 'content-type: application/json' -d '{"user":"ada"}'
curl -X POST http://127.0.0.1:3000/tokens \
  -H 'content-type: application/json' -d '{"sub":"ada","role":"admin"}'
curl http://127.0.0.1:3000/me -H "authorization: Bearer <token>"

curl -X POST http://127.0.0.1:3000/render \
  -H 'content-type: application/json' \
  -d '{"markdown":"# Title\n\nHello **world**"}'
```

## API

The library exposes `app()` (default demo keys), `app_with_state(AppState)`
and the constants `SESSION_KEY`, `SESSION_SALT`, `SESSION_MAX_AGE`,
`JWT_SECRET`, `JWT_ISSUER`, `TOKEN_TTL`, `MAX_VERIFY_ROUNDS` and `FEED_XML`.

| Method | Path | Request | Success result |
|---|---|---|---|
| `GET` | `/health` | — | `{"status":"ok","service":"axum-pystack"}` |
| `GET` | `/slug/{title}` | Path segment, URL-decoded | `{"input":"...","slug":"..."}`. Stopwords `the`, `a`, `an` are dropped; non-ASCII text is transliterated. |
| `POST` | `/session` | `{"user":"..."}` | `{"token":"..."}`. Timestamped `itsdangerous` token, valid for 3600 seconds. Blank users get `400`. |
| `GET` | `/session/{token}` | Path segment | `{"claims":{"user":"..."}}`, or `401` when the token is tampered, malformed or expired. |
| `POST` | `/passwords` | `{"password":"..."}` | `{"hash":"$pbkdf2-sha256$29000$..."}` with a fresh random salt. |
| `POST` | `/passwords/verify` | `{"password":"...","hash":"..."}` | `{"valid":true}` or `{"valid":false}`. Malformed hashes give `400` (`"malformed password hash"`); out-of-range rounds give `400` (`"invalid password hash"`); hashes above 1,000,000 rounds give `400` (`"password hash rounds too high"`) before any hashing work starts. |
| `POST` | `/tokens` | `{"sub":"...","role":"..."}`; `role` defaults to `"member"` | `{"token":"...","expires_at":<unix seconds>}`. HS256 JWT with `iss` `axum-pystack` and a 3600-second lifetime. Blank `sub` or `role` gives `400`. No authentication is checked, so any caller can request any role. |
| `GET` | `/me` | `Authorization: Bearer <jwt>` | `{"claims":{...},"algorithm":"HS256"}`. Requires a valid signature, issuer `axum-pystack`, `sub`, `exp`. Missing, invalid, expired or wrong-issuer tokens give `401`. |
| `POST` | `/totp` | `{"secret":"<base32>","at":<unix seconds optional>}` | `{"code":"324550","uri":"otpauth://totp/PyStack%3Ademo%40example.com?..."}`. `at` defaults to the current time. Invalid base32 gives `400`. |
| `POST` | `/totp/verify` | `{"secret":"<base32>","code":"...","at":<unix seconds optional>}` | `{"valid":true}` or `{"valid":false}`. There is no drift window. Invalid base32 gives `400`. |
| `POST` | `/render` | `{"markdown":"..."}` | `{"html":"..."}`. Pipe tables are enabled; the HTML is cleaned with an allow-list. |
| `GET` | `/stats/{n}` | Non-negative integer path segment | `{"value","comma","word","ordinal","size_decimal","duration"}` for `intcomma`, `intword`, `ordinal`, `naturalsize(n, false)` and `naturaldelta(n)`. Non-integers and negative values give `400`. |
| `GET` | `/feed` | — | Parsed RSS fixture: `feed_type`, `title`, `link`, `description`, `language`, `entry_count`, `entry_count_human` and `entries` with `title`, `link`, `published`, `authors`, `categories`. |
| `GET` | `/feed/table` | — | `text/plain; charset=utf-8` GitHub table with `Title`, `Link` and `Published` columns. |

Error responses are JSON: `{"error":"..."}`. Unknown paths give `404` with
`{"error":"not found"}`. Unsupported methods on a known path give `405` with
`{"error":"method not allowed"}`. JSON request failures keep the extractor
status and use an error message that starts with `invalid JSON body:`: `400`
for malformed JSON syntax, `422` for missing or wrongly typed fields, `415`
for a missing or non-JSON `Content-Type`, and `413` for a body over Axum's
2 MiB limit.

## Behaviour

- **Sessions:** tokens are signed with SHA-1 HMAC key derivation via
  `itsdangerous::URLSafeTimedSerializer` and the salt `pystack-session`.
  Verification checks `age <= 3600` seconds. A wrong key, a modified token or
  an expired token all return the same `401` message.
- **Passwords:** hashes use PBKDF2-HMAC-SHA256 with 29,000 rounds, passlib
  format and a 16-byte random salt. Hashing and verification run on Tokio's
  blocking thread pool so they do not stall async workers. Stored hashes above
  `MAX_VERIFY_ROUNDS` (1,000,000) are rejected with `400` before any hashing
  work starts. Wrong passwords return `200` with `{"valid":false}`, not an
  error.
- **JWTs:** tokens are HS256 only. `GET /me` allows only HS256, requires issuer
  `axum-pystack` and claims `sub` and `exp`, and applies zero leeway.
- **TOTP:** 6 digits, 30-second step and SHA-1, matching PyOTP defaults. The
  provisioning URI uses the label `demo@example.com` with issuer `PyStack`.
  Verification checks only the time step that contains `at` (or now).
- **Markdown:** the renderer enables GFM pipe tables. Raw HTML from Markdown
  passes through the renderer and is then cleaned by `bleach`: allowed tags
  are headings, paragraphs, line breaks, emphasis, quotes, lists, code blocks
  and tables; allowed attributes are `href` and `title` on links, and `align`
  on `th` and `td`. Script and other disallowed tags are escaped as text
  (not removed), and links with a disallowed scheme such as `javascript:`
  lose their `href`.
- **Stats:** `n` must be a non-negative 64-bit integer; negative values and
  non-integers return `400`. `ordinal` does not add thousands separators
  (`1234567th`). `naturalsize` uses decimal units (`1.2 MB`). `naturaldelta`
  reports `14 days` for 1,234,567 seconds.
- **Feed:** the RSS 2.0 fixture is embedded with `include_str!`. Dates are
  rendered as RFC 3339 in UTC (`+00:00`). The GitHub table has a header row,
  a separator row and one row per entry, with no trailing newline.
- **State:** `app()` uses the public demo constants. `app_with_state` lets a
  caller supply other session and JWT keys. The state is cloned into each
  request; no data is written anywhere.

## Limits

- The default keys are public demo values. Do not use them in production.
- Every route except `GET /me` is unauthenticated. In particular, `POST /tokens`
  signs any caller-supplied `sub` and `role` (including `admin`) and only checks
  that both are non-blank. Password hashing and TOTP routes are also open.
- There is no user store, database, rate limiting or request logging.
- There is no token revocation list, key rotation or refresh token flow.
- A TOTP code is valid only in its exact time step; the client must retry the
  previous or next step if it needs a drift window.
- The feed routes always serve the embedded fixture; they do not fetch URLs.
- The Markdown port has no reference links, footnotes, nested lists or syntax
  highlighting, and the sanitizer is token-based, not a full HTML5 parser.
- JSON request bodies are limited to Axum's default 2 MiB; larger bodies
  return `413` with a JSON error.
- Axum's default rejection for a path parameter that is not valid UTF-8 is
  plain text; the JSON error bodies cover the JSON extractor, handler checks,
  unknown routes and unsupported methods.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/axum-pystack cargo test -p axum-pystack --all-features --locked --offline
```

The integration suite in `tests/app.rs` uses `tower::ServiceExt::oneshot`
against the router in memory, so it needs no open port. It has eleven tests
that cover every route, tampered and expired credentials, JSON rejection
statuses (`400`, `413`, `415`, `422`), `405` responses, invalid JSON,
sanitizer output, TOTP test vectors, feed summaries and the table route. The
crate-level doctest builds the app and calls `/health`.

## License

MIT. See the workspace [LICENSE](../../LICENSE).
