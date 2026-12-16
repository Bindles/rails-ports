# Publication map

The publication set covers all 72 crates across the two workspaces, each
with README, LICENSE, CI workflow, source archive, full guide, how-and-why post
and a row in the Bindles map. As of 16 December 2026, 49 of the
72 standalone repositories are live on GitHub: all 37 Rails
crates plus Python `babel`, `bleach`, `dateutil`, `feedparser`, `itsdangerous`, `jsonschema`, `jwt`, `markdown`, `markupsafe`, `requests`, `tabulate`, `werkzeug`. The other 23 Python repositories are
pending GitHub's limit of 10 new repositories per UTC hour; the target URLs are
listed below. The Python crates in the first publication batch were selected
for broad utility and strong test coverage; `markupsafe` followed because the
published `markdown` crate installs it from Git.

- Live site: <https://bindles-rust-ports-7k5h3q.freebuff.site>
- Port map: <https://bindles-rust-ports-7k5h3q.freebuff.site/map>
- Docs index: <https://bindles-rust-ports-7k5h3q.freebuff.site/docs/>
- Blog index: <https://bindles-rust-ports-7k5h3q.freebuff.site/blog/>
- GitHub map: <https://github.com/Bindles/bindles#rust-ports-rustports>
- Freebuff Site: `bindles-rust-ports`, site ID `d7a8e6a1-4b5c-4d2e-9f10-2a3b4c5d6e7f`
- Preview URL: <https://bindles-rust-ports-7k5h3q-preview.freebuff.site>
- Old site copy (earlier pages only): <https://rust-ports-bnb0zs.freebuff.site>

## Naming notes

Three crate names collided with existing unrelated repositories, so their
standalone repositories use a suffix while the crate and docs pages keep the
original names:

- `interactor` -> `Bindles/interactor-rs`
- `wisper` -> `Bindles/wisper-rs`
- `dotenv` -> `Bindles/dotenv-rs`

`Bindles/wisper`, `Bindles/interactor` and `Bindles/dotenv` were not modified.

## Rails ports (37)

| Crate | Repository | Guide | How and why |
|---|---|---|---|
| `accept-language` | [accept-language](https://github.com/Bindles/accept-language) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/accept-language) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/accept-language-how-and-why) |
| `blueprinter` | [blueprinter](https://github.com/Bindles/blueprinter) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/blueprinter) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/blueprinter-how-and-why) |
| `cancan` | [cancan](https://github.com/Bindles/cancan) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/cancan) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/cancan-how-and-why) |
| `chronic-duration` | [chronic-duration](https://github.com/Bindles/chronic-duration) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/chronic-duration) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/chronic-duration-how-and-why) |
| `data-uri` | [data-uri](https://github.com/Bindles/data-uri) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/data-uri) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/data-uri-how-and-why) |
| `email-address` | [email-address](https://github.com/Bindles/email-address) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/email-address) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/email-address-how-and-why) |
| `fastimage` | [fastimage](https://github.com/Bindles/fastimage) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fastimage) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fastimage-how-and-why) |
| `friendly-id` | [friendly-id](https://github.com/Bindles/friendly-id) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/friendly-id) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/friendly-id-how-and-why) |
| `fugit` | [fugit](https://github.com/Bindles/fugit) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fugit) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fugit-how-and-why) |
| `hashid` | [hashid](https://github.com/Bindles/hashid) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/hashid) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/hashid-how-and-why) |
| `icalendar` | [icalendar](https://github.com/Bindles/icalendar) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/icalendar) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/icalendar-how-and-why) |
| `ice-cube` | [ice-cube](https://github.com/Bindles/ice-cube) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/ice-cube) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/ice-cube-how-and-why) |
| `inflector` | [inflector](https://github.com/Bindles/inflector) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/inflector) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/inflector-how-and-why) |
| `interactor` | [interactor-rs](https://github.com/Bindles/interactor-rs) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/interactor) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/interactor-how-and-why) |
| `jwt-auth` | [jwt-auth](https://github.com/Bindles/jwt-auth) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jwt-auth) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jwt-auth-how-and-why) |
| `lockbox` | [lockbox](https://github.com/Bindles/lockbox) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lockbox) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lockbox-how-and-why) |
| `mail` | [mail](https://github.com/Bindles/mail) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/mail) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/mail-how-and-why) |
| `marcel` | [marcel](https://github.com/Bindles/marcel) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/marcel) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/marcel-how-and-why) |
| `money` | [money](https://github.com/Bindles/money) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/money) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/money-how-and-why) |
| `pagy` | [pagy](https://github.com/Bindles/pagy) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pagy) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pagy-how-and-why) |
| `paper-trail` | [paper-trail](https://github.com/Bindles/paper-trail) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/paper-trail) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/paper-trail-how-and-why) |
| `public-suffix` | [public-suffix](https://github.com/Bindles/public-suffix) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-suffix) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-suffix-how-and-why) |
| `pundit` | [pundit](https://github.com/Bindles/pundit) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pundit) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pundit-how-and-why) |
| `ransack` | [ransack](https://github.com/Bindles/ransack) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/ransack) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/ransack-how-and-why) |
| `request-store` | [request-store](https://github.com/Bindles/request-store) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/request-store) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/request-store-how-and-why) |
| `rotp` | [rotp](https://github.com/Bindles/rotp) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rotp) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rotp-how-and-why) |
| `scientist` | [scientist](https://github.com/Bindles/scientist) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/scientist) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/scientist-how-and-why) |
| `secure-headers` | [secure-headers](https://github.com/Bindles/secure-headers) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/secure-headers) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/secure-headers-how-and-why) |
| `settings` | [settings](https://github.com/Bindles/settings) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/settings) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/settings-how-and-why) |
| `state-machine` | [state-machine](https://github.com/Bindles/state-machine) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/state-machine) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/state-machine-how-and-why) |
| `strong-password` | [strong-password](https://github.com/Bindles/strong-password) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/strong-password) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/strong-password-how-and-why) |
| `timecop` | [timecop](https://github.com/Bindles/timecop) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/timecop) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/timecop-how-and-why) |
| `turbo-rails` | [turbo-rails](https://github.com/Bindles/turbo-rails) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/turbo-rails) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/turbo-rails-how-and-why) |
| `validation` | [validation](https://github.com/Bindles/validation) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/validation) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/validation-how-and-why) |
| `vcard` | [vcard](https://github.com/Bindles/vcard) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/vcard) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/vcard-how-and-why) |
| `wisper` | [wisper-rs](https://github.com/Bindles/wisper-rs) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/wisper) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/wisper-how-and-why) |
| `working-hours` | [working-hours](https://github.com/Bindles/working-hours) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/working-hours) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/working-hours-how-and-why) |

## Top 20 Rails ports (in this workspace)

| Crate | Source | Guide | How and why |
|---|---|---|---|
| `omniauth` | [crates/omniauth](https://github.com/Bindles/rails-ports/tree/main/crates/omniauth) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/omniauth) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/omniauth-how-and-why) |
| `doorkeeper` | [crates/doorkeeper](https://github.com/Bindles/rails-ports/tree/main/crates/doorkeeper) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/doorkeeper) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/doorkeeper-how-and-why) |
| `jbuilder` | [crates/jbuilder](https://github.com/Bindles/rails-ports/tree/main/crates/jbuilder) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jbuilder) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jbuilder-how-and-why) |
| `httparty` | [crates/httparty](https://github.com/Bindles/rails-ports/tree/main/crates/httparty) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/httparty) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/httparty-how-and-why) |
| `carrierwave` | [crates/carrierwave](https://github.com/Bindles/rails-ports/tree/main/crates/carrierwave) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/carrierwave) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/carrierwave-how-and-why) |
| `public-activity` | [crates/public-activity](https://github.com/Bindles/rails-ports/tree/main/crates/public-activity) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-activity) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-activity-how-and-why) |
| `enumerize` | [crates/enumerize](https://github.com/Bindles/rails-ports/tree/main/crates/enumerize) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/enumerize) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/enumerize-how-and-why) |
| `view-component` | [crates/view-component](https://github.com/Bindles/rails-ports/tree/main/crates/view-component) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/view-component) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/view-component-how-and-why) |
| `rack-cors` | [crates/rack-cors](https://github.com/Bindles/rails-ports/tree/main/crates/rack-cors) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rack-cors) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rack-cors-how-and-why) |
| `impressionist` | [crates/impressionist](https://github.com/Bindles/rails-ports/tree/main/crates/impressionist) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/impressionist) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/impressionist-how-and-why) |
| `useragent` | [crates/useragent](https://github.com/Bindles/rails-ports/tree/main/crates/useragent) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/useragent) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/useragent-how-and-why) |
| `noticed` | [crates/noticed](https://github.com/Bindles/rails-ports/tree/main/crates/noticed) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/noticed) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/noticed-how-and-why) |
| `lograge` | [crates/lograge](https://github.com/Bindles/rails-ports/tree/main/crates/lograge) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lograge) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lograge-how-and-why) |
| `meta-tags` | [crates/meta-tags](https://github.com/Bindles/rails-ports/tree/main/crates/meta-tags) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/meta-tags) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/meta-tags-how-and-why) |
| `strong-migrations` | [crates/strong-migrations](https://github.com/Bindles/rails-ports/tree/main/crates/strong-migrations) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/strong-migrations) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/strong-migrations-how-and-why) |
| `counter-cache` | [crates/counter-cache](https://github.com/Bindles/rails-ports/tree/main/crates/counter-cache) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/counter-cache) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/counter-cache-how-and-why) |
| `dry-types` | [crates/dry-types](https://github.com/Bindles/rails-ports/tree/main/crates/dry-types) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-types) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-types-how-and-why) |
| `mobility` | [crates/mobility](https://github.com/Bindles/rails-ports/tree/main/crates/mobility) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/mobility) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/mobility-how-and-why) |
| `dry-monads` | [crates/dry-monads](https://github.com/Bindles/rails-ports/tree/main/crates/dry-monads) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-monads) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-monads-how-and-why) |
| `vcr` | [crates/vcr](https://github.com/Bindles/rails-ports/tree/main/crates/vcr) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/vcr) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/vcr-how-and-why) |

## Python ports (35)

Live: `babel`, `bleach`, `dateutil`, `feedparser`, `itsdangerous`, `jsonschema`, `jwt`, `markdown`, `markupsafe`, `requests`, `tabulate`, `werkzeug`. Pending (rate-limited; target URL): the other 23
crates; they are listed under [Pending Python repositories](#pending-python-repositories-23).

| Crate | Repository | Guide | How and why |
|---|---|---|---|
| `babel` | [babel](https://github.com/Bindles/babel) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/babel) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/babel-how-and-why) |
| `bleach` | [bleach](https://github.com/Bindles/bleach) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/bleach) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/bleach-how-and-why) |
| `cachetools` | [cachetools](https://github.com/Bindles/cachetools) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/cachetools) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/cachetools-how-and-why) |
| `configparser` | [configparser](https://github.com/Bindles/configparser) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/configparser) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/configparser-how-and-why) |
| `croniter` | [croniter](https://github.com/Bindles/croniter) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/croniter) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/croniter-how-and-why) |
| `dateutil` | [dateutil](https://github.com/Bindles/dateutil) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dateutil) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dateutil-how-and-why) |
| `deepdiff` | [deepdiff](https://github.com/Bindles/deepdiff) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/deepdiff) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/deepdiff-how-and-why) |
| `dotenv` | [dotenv-rs](https://github.com/Bindles/dotenv-rs) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dotenv) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dotenv-how-and-why) |
| `feedparser` | [feedparser](https://github.com/Bindles/feedparser) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/feedparser) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/feedparser-how-and-why) |
| `fernet` | [fernet](https://github.com/Bindles/fernet) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fernet) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fernet-how-and-why) |
| `filelock` | [filelock](https://github.com/Bindles/filelock) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/filelock) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/filelock-how-and-why) |
| `glom` | [glom](https://github.com/Bindles/glom) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/glom) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/glom-how-and-why) |
| `humanize` | [humanize](https://github.com/Bindles/humanize) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/humanize) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/humanize-how-and-why) |
| `inflect` | [inflect](https://github.com/Bindles/inflect) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/inflect) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/inflect-how-and-why) |
| `isodate` | [isodate](https://github.com/Bindles/isodate) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/isodate) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/isodate-how-and-why) |
| `itsdangerous` | [itsdangerous](https://github.com/Bindles/itsdangerous) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/itsdangerous) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/itsdangerous-how-and-why) |
| `jsonschema` | [jsonschema](https://github.com/Bindles/jsonschema) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jsonschema) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jsonschema-how-and-why) |
| `jwt` | [jwt](https://github.com/Bindles/jwt) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jwt) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jwt-how-and-why) |
| `markdown` | [markdown](https://github.com/Bindles/markdown) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/markdown) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/markdown-how-and-why) |
| `markupsafe` | [markupsafe](https://github.com/Bindles/markupsafe) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/markupsafe) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/markupsafe-how-and-why) |
| `more-itertools` | [more-itertools](https://github.com/Bindles/more-itertools) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/more-itertools) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/more-itertools-how-and-why) |
| `nanoid` | [nanoid](https://github.com/Bindles/nanoid) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/nanoid) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/nanoid-how-and-why) |
| `num2words` | [num2words](https://github.com/Bindles/num2words) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/num2words) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/num2words-how-and-why) |
| `passlib` | [passlib](https://github.com/Bindles/passlib) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/passlib) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/passlib-how-and-why) |
| `pyotp` | [pyotp](https://github.com/Bindles/pyotp) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pyotp) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pyotp-how-and-why) |
| `pyphen` | [pyphen](https://github.com/Bindles/pyphen) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pyphen) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pyphen-how-and-why) |
| `requests` | [requests](https://github.com/Bindles/requests) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/requests) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/requests-how-and-why) |
| `schedule` | [schedule](https://github.com/Bindles/schedule) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/schedule) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/schedule-how-and-why) |
| `shortuuid` | [shortuuid](https://github.com/Bindles/shortuuid) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/shortuuid) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/shortuuid-how-and-why) |
| `slugify` | [slugify](https://github.com/Bindles/slugify) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/slugify) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/slugify-how-and-why) |
| `tabulate` | [tabulate](https://github.com/Bindles/tabulate) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/tabulate) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/tabulate-how-and-why) |
| `tenacity` | [tenacity](https://github.com/Bindles/tenacity) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/tenacity) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/tenacity-how-and-why) |
| `titlecase` | [titlecase](https://github.com/Bindles/titlecase) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/titlecase) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/titlecase-how-and-why) |
| `transitions` | [transitions](https://github.com/Bindles/transitions) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/transitions) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/transitions-how-and-why) |
| `werkzeug` | [werkzeug](https://github.com/Bindles/werkzeug) | [docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/werkzeug) | [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/werkzeug-how-and-why) |

## Pending Python repositories (23)

These crates have a README, LICENSE, CI workflow, source archive, guide,
how-and-why post and map entry ready. Their standalone GitHub repository has
not been created yet because GitHub limits new repository creation per hour.
They are queued for a later window.

- `cachetools` — [cachetools](https://github.com/Bindles/cachetools)
- `configparser` — [configparser](https://github.com/Bindles/configparser)
- `croniter` — [croniter](https://github.com/Bindles/croniter)
- `deepdiff` — [deepdiff](https://github.com/Bindles/deepdiff)
- `dotenv` — [dotenv-rs](https://github.com/Bindles/dotenv-rs)
- `fernet` — [fernet](https://github.com/Bindles/fernet)
- `filelock` — [filelock](https://github.com/Bindles/filelock)
- `glom` — [glom](https://github.com/Bindles/glom)
- `humanize` — [humanize](https://github.com/Bindles/humanize)
- `inflect` — [inflect](https://github.com/Bindles/inflect)
- `isodate` — [isodate](https://github.com/Bindles/isodate)
- `more-itertools` — [more-itertools](https://github.com/Bindles/more-itertools)
- `nanoid` — [nanoid](https://github.com/Bindles/nanoid)
- `num2words` — [num2words](https://github.com/Bindles/num2words)
- `passlib` — [passlib](https://github.com/Bindles/passlib)
- `pyotp` — [pyotp](https://github.com/Bindles/pyotp)
- `pyphen` — [pyphen](https://github.com/Bindles/pyphen)
- `schedule` — [schedule](https://github.com/Bindles/schedule)
- `shortuuid` — [shortuuid](https://github.com/Bindles/shortuuid)
- `slugify` — [slugify](https://github.com/Bindles/slugify)
- `tenacity` — [tenacity](https://github.com/Bindles/tenacity)
- `titlecase` — [titlecase](https://github.com/Bindles/titlecase)
- `transitions` — [transitions](https://github.com/Bindles/transitions)

## Site and map sync

- `Bindles/rust-ports` is synced from <https://bindles-rust-ports-7k5h3q.freebuff.site/packages/site-repo.tar.gz.base64.txt>.
  It holds the 214-page static site, tests, link checker, deploy manifest and
  the base64 source archives under `public/packages/`.
- `Bindles/bindles` is synced from <https://bindles-rust-ports-7k5h3q.freebuff.site/packages/bindles-repo.tar.gz.base64.txt>.
  It holds the updated README map, `RELEASE.md` and `QUALITY.md`.
- Each crate repository syncs from
  `https://bindles-rust-ports-7k5h3q.freebuff.site/packages/<repo>.tar.gz.base64.txt` on push to `main` or a
  manual workflow dispatch. The archive is a deterministic tar of the
  standalone repository tree, base64 encoded because the Sites asset host
  accepts text files only.
- Every crate repository contains `.github/workflows/ci.yml` (fmt, clippy,
  test, docs) and `.github/workflows/sync.yml` (the sync workflow, which keeps
  non-workflow files in step with the archive and then runs the same fmt,
  clippy, test and docs checks on the synced tree).
- Workspace crate READMEs keep their workspace path install line and add
  Online reference links to the GitHub repo, docs page, how-and-why post and
  map. Standalone READMEs use a git dependency install line.
- Source archives on the GitHub repos are served by GitHub at
  `https://github.com/Bindles/<repo>/archive/refs/heads/main.tar.gz`.

## Earlier ports

The earlier four crates and the Go auth port remain on the site and map:

- `active-job` — <https://bindles-rust-ports-7k5h3q.freebuff.site/docs/active-job> — <https://github.com/Bindles/active-job>
- `toggles` — <https://bindles-rust-ports-7k5h3q.freebuff.site/docs/toggles> — <https://github.com/Bindles/toggles>
- `inbound-email` — <https://bindles-rust-ports-7k5h3q.freebuff.site/docs/inbound-email> — <https://github.com/Bindles/inbound-email>
- `fictory` — <https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fictory> — <https://github.com/Bindles/fictory>
- `ironauth` (Go auth port) — <https://bindles-rust-ports-7k5h3q.freebuff.site/blog/go-auth-port> — <https://github.com/Bindles/ironauth>

## Additional Rails ports on the same site (26)

These Rails ports share the same site, map and format. They are separate
repositories (or workspace crates in `rails-ports`) outside the workspace counts
above:

- `acts-as-list` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/acts-as-list) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/acts-as-list-how-and-why) · [source](https://github.com/Bindles/acts-as-list)
- `ancestry` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/ancestry) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/ancestry-how-and-why) · [source](https://github.com/Bindles/ancestry)
- `carrierwave` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/carrierwave) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/carrierwave-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/carrierwave)
- `counter-cache` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/counter-cache) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/counter-cache-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/counter-cache)
- `doorkeeper` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/doorkeeper) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/doorkeeper-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/doorkeeper)
- `double-entry` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/double-entry) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/double-entry-how-and-why) · [source](https://github.com/Bindles/double-entry)
- `dry-monads` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-monads) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-monads-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/dry-monads)
- `dry-types` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-types) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-types-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/dry-types)
- `enumerize` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/enumerize) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/enumerize-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/enumerize)
- `httparty` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/httparty) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/httparty-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/httparty)
- `impressionist` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/impressionist) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/impressionist-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/impressionist)
- `interactor (hooks)` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/interactor-hooks) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/interactor-hooks-how-and-why) · [source](https://github.com/Bindles/interactor)
- `jbuilder` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jbuilder) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jbuilder-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/jbuilder)
- `lograge` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lograge) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lograge-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/lograge)
- `meta-tags` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/meta-tags) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/meta-tags-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/meta-tags)
- `mobility` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/mobility) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/mobility-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/mobility)
- `noticed` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/noticed) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/noticed-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/noticed)
- `omniauth` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/omniauth) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/omniauth-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/omniauth)
- `public-activity` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-activity) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-activity-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/public-activity)
- `rack-cors` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rack-cors) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rack-cors-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/rack-cors)
- `strong-migrations` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/strong-migrations) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/strong-migrations-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/strong-migrations)
- `taggable` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/taggable) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/taggable-how-and-why) · [source](https://github.com/Bindles/taggable)
- `useragent` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/useragent) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/useragent-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/useragent)
- `vcr` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/vcr) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/vcr-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/vcr)
- `view-component` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/view-component) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/view-component-how-and-why) · [source](https://github.com/Bindles/rails-ports/tree/main/crates/view-component)
- `wisper (listeners)` — [guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/wisper-listeners) · [how and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/wisper-listeners-how-and-why) · [source](https://github.com/Bindles/wisper)

## Local checks

- `python3 tools/build_release.py` clones or refreshes `Bindles/rust-ports` and
  `Bindles/bindles` in `/tmp/ref-rust-ports` and `/tmp/ref-bindles`, then rebuilds
  the 72 workspace crates, their standalone repositories and archives,
  the merged 214-page site repository, map repository and deploy folder
  in `/tmp/railspy-export`.
- `cd /tmp/railspy-export/site-repo && bun test && bun check-links.mjs` checks
  all 214 pages and internal links.
- `cd /tmp/railspy-export/verify && cargo test --workspace --all-features --offline`
  compiles and tests all 72 standalone crates together (path deps substituted
  for the two git deps).
