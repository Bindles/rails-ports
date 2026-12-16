# rolify

Global and resource-scoped role assignments for Rust, shaped like the [`rolify`](https://github.com/RolifyCommunity/rolify) gem. Grant and revoke roles for string subjects, scope roles to typed resources, and query subjects, roles and resources from an in-memory store.

**Ports:** the `rolify` gem.

Part of `rails-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
rolify = { path = "crates/rolify" }
```

Dependencies: none.

## Quick start

```rust
use rolify::{Resource, RoleStore};

let mut store = RoleStore::new();
store.grant("alice", "Admin").unwrap();
let article = Resource::new("Article", "42").unwrap();
store.grant_on("alice", "editor", &article).unwrap();

assert!(store.has_role("alice", "admin"));
assert!(store.has_role_on("alice", "editor", &article));
assert!(store.has_role_anywhere("alice", "editor"));
assert_eq!(store.roles("alice"), vec!["admin"]);
assert_eq!(store.scoped_roles("alice", &article), vec!["editor"]);
assert_eq!(store.subjects_with_role("admin"), vec!["alice"]);
```

## API

| Item | Behaviour |
|---|---|
| `Resource { class, id }` | Public normalized class and id strings; equality, ordering and hashing use both fields. |
| `Resource::new(class, id)` | Trim and validate resource class (at most 200 chars) and id (at most 300 chars); both must be non-empty. |
| `grant(subject, role)` | Add a global role. Returns `true` when added, `false` if it already exists. |
| `grant_on(subject, role, &resource)` | Add a role on one resource. Returns `true` when added. |
| `revoke(subject, role)` | Remove a global role. Returns `true` when removed. |
| `revoke_on(subject, role, &resource)` | Remove a role from one resource. Returns `true` when removed. |
| `revoke_all(subject)` | Remove all global and scoped roles for a subject; returns the count removed. |
| `roles(subject)` | Sorted global roles for a subject. |
| `scoped_roles(subject, &resource)` | Sorted roles for a subject on exactly that resource. |
| `all_roles(subject)` | Sorted union of global and scoped roles for a subject. |
| `has_role(subject, role)` | True when the subject holds the global role. |
| `has_role_on(subject, role, &resource)` | True when the subject holds the role on exactly that resource. |
| `has_role_anywhere(subject, role)` | True for a global role or a role on any resource. |
| `subjects_with_role(role)` | Sorted subjects holding the role globally. |
| `subjects_with_role_on(role, &resource)` | Sorted subjects holding the role on exactly that resource. |
| `resources_for(subject, role)` | Sorted resources where the subject holds the role. |
| `resources_with_role(role)` | Sorted resources where any subject holds the role. |
| `len()`, `is_empty()`, `clear()` | Assignment count (each global or scoped grant is one), emptiness check and reset. |
| `RoleError` | `EmptySubject`, `InvalidSubject`, `EmptyRole`, `InvalidRole`, `EmptyResource`, `InvalidResource` (implements `Error` and `Display`). |

## Behaviour notes

- **Role normalisation.** Role names are trimmed, lowercased and limited to ASCII letters, digits, `_` and `-`, with a maximum of 100 bytes. `" Admin "` and `"ADMIN"` are the same role `admin`. Other characters return `InvalidRole`.
- **Subject normalisation.** Subjects are trimmed and limited to 200 characters. An empty subject returns `EmptySubject`.
- **Resource normalisation.** `Resource::new` trims class and id; either empty gives `EmptyResource`, and oversized values (over 200 class chars or 300 id chars) give `InvalidResource`. Resource class is case-sensitive.
- **Global and scoped roles are separate assignments.** `grant_on` never grants a global role. `has_role_on` checks only the exact resource, `has_role` checks only the global role, and `has_role_anywhere` matches either. A global role does not make `resources_for` return every resource.
- **Idempotent writes.** Granting an existing assignment returns `Ok(false)`; revoking a missing assignment returns `Ok(false)`. `revoke_all` returns how many assignments were removed.
- **Queries are total.** Query methods return an empty list or `false` for unknown/empty subjects, unknown roles or invalid role text instead of an error. Write operations return `Result` with `RoleError`.
- **Ordering and storage.** All role, subject and resource lists are sorted and deduplicated. Assignments live in sorted nested maps with sorted resource sets, so results are deterministic and equality is order-independent. Read-only lookups borrow normalised keys and do not clone resources; query results come out sorted without temporary sort or hash-set passes.
- **Limits and matching.** Valid boundaries are exact: a subject of 200 characters, a role of 100 ASCII bytes, a resource class of 200 characters and a resource id of 300 characters are accepted; one more character or byte returns the matching `RoleError`. Subjects are trimmed on every write and query, roles are trimmed and lowercased, and `Resource::new` trims both parts. Role, resource class and resource id matching is exact otherwise (resource class is case-sensitive).
- **Errors.** Write methods validate inputs and return `RoleError`; `all_roles` is the sorted union of global and scoped roles (a role held both ways appears once). After `clear()` the store is empty and can be reused.

## Error handling

```rust
use rolify::{Resource, RoleError, RoleStore};

let mut store = RoleStore::new();
assert_eq!(store.grant(" ", "admin"), Err(RoleError::EmptySubject));
assert_eq!(store.grant("alice", "bad role"), Err(RoleError::InvalidRole("bad role".to_string())));
let article = Resource::new("Article", "42").unwrap();
assert_eq!(store.grant_on("alice", "Editor", &article), Ok(true));
assert_eq!(store.scoped_roles(" alice ", &article), vec!["editor"]);
assert_eq!(store.revoke_on("alice", "EDITOR", &article), Ok(true));
assert_eq!(store.grant("alice", &"r".repeat(101)), Err(RoleError::InvalidRole("r".repeat(101))));
```

## Divergences and limits

- The store is in memory and generic over string keys. There is no ActiveRecord model, database schema, migration or Rails controller helper.
- Role names share one flat namespace per subject/resource. Rolify's polymorphic `Role` records, STI subclasses, role resources and class-level convenience methods are not modelled.
- Resource classes and ids are strings; object identity is `(class, id)` with no database lookup or foreign-key checks.
- No callbacks, observers, callbacks on role changes, or thread/process shared storage.
- Ruby symbols, `role.all_users` style relations and dynamic role query methods are not ported.

## Tests

```sh
cargo test -p rolify --all-features --locked --offline
```

The suite covers resource validation, normalisation and idempotency, invalid inputs, exact boundary lengths, trimmed queries, global versus scoped separation, deduplicated `all_roles`, revokes and `revoke_all`, `clear`, equality across insertion orders, sorted queries, invalid lookup arguments and every `RoleError` display message.

## License

MIT.

[port-repo]: https://github.com/Bindles/rolify
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rolify
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rolify-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
