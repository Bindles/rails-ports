# axum-gemstack

Example Axum app that composes the `rails-ports` crates in one router. All
state is in memory: four posts (post 4 is unpublished and hidden from reads)
and a fixed demo profile. Likes and title edits last until the process exits.

## What it shows

| Route | Crates |
|---|---|
| `GET /health` | `secure-headers` middleware, `request-store` middleware (echoes `x-request-id`) |
| `GET /posts?page=1&per=2&q[title_cont]=Rust&q[s]=likes desc` | `cancan` readable filter, `ransack` parsing/filtering/sorting, `pagy` pagination + `Link` header, `blueprinter` summary view, `hashid` public ids, `accept-language` |
| `GET /posts/{id}` | `hashid` decode, `cancan` read rule, `blueprinter` full view with `post` root, JSON errors (400/403/404) |
| `POST /posts/{id}` | `cancan` update rule, form-urlencoded `title` update; Turbo Stream response when `Accept` asks for it, else 303 redirect |
| `GET /posts/{id}/edit` | `turbo-rails` frame detection + `turbo-frame` edit form |
| `POST /posts/{id}/like` | `cancan` like rule, in-memory like counter, `turbo-rails` stream `replace` or 303 redirect |
| `GET /profile` | `accept-language`, `request-store`, `email-address`, `money` + exchange rates, `inflector`, `data-uri`, `hashid` |
| `GET /admin` | `cancan` conditional rule (`x-admin: true` required, else 403) |

The middleware stack adds the `secure-headers` policy to every response and
stores `method`, `path` and `request_id` for the duration of each request.

## Run

From the workspace root:

```sh
cargo run -p axum-gemstack
```

Then call it:

```sh
curl -i -H 'x-request-id: demo-1' http://127.0.0.1:3000/health
curl -i 'http://127.0.0.1:3000/posts?page=1&per=2&q%5Bs%5D=likes%20desc'
curl -s -H 'accept-language: de-DE,de;q=0.9' http://127.0.0.1:3000/profile
curl -i -X POST -H 'accept: text/vnd.turbo-stream.html' \
  http://127.0.0.1:3000/posts/k5/like
curl -i -X POST -H 'content-type: application/x-www-form-urlencoded' \
  --data 'title=New+title' http://127.0.0.1:3000/posts/k5
```

The exact hashid in `/posts/{id}` comes from the `id` field in the `GET /posts`
response (the default hashids codec, so ids look like `jR`, `k5`, `9x`).
`GEMSTACK_ADDR` overrides the listen address (default `127.0.0.1:3000`).

## Check

```sh
cargo test -p axum-gemstack --locked --offline
```

Nine integration tests cover the security headers, request-id echo, pagination,
filtering/sorting, error responses, hashid lookup, Turbo Stream and redirect
replies, title update, Turbo Frame edit form, profile negotiation and the
CanCan admin rule.
