from pathlib import Path
import pprint, re, sys

ROOT = Path.cwd()

ORIGINAL_GEMS = {
    'omniauth': ('omniauth', 'https://github.com/omniauth/omniauth'),
    'doorkeeper': ('doorkeeper', 'https://github.com/doorkeeper-gem/doorkeeper'),
    'jbuilder': ('jbuilder', 'https://github.com/rails/jbuilder'),
    'httparty': ('httparty', 'https://github.com/jnunemaker/httparty'),
    'carrierwave': ('carrierwave', 'https://github.com/carrierwaveuploader/carrierwave'),
    'public-activity': ('public_activity', 'https://github.com/public-activity/public_activity'),
    'enumerize': ('enumerize', 'https://github.com/brainspec/enumerize'),
    'view-component': ('view_component', 'https://github.com/ViewComponent/view_component'),
    'rack-cors': ('rack-cors', 'https://github.com/cyu/rack-cors'),
    'impressionist': ('impressionist', 'https://github.com/charlotte-ruby/impressionist'),
    'useragent': ('useragent', 'https://github.com/gshutler/useragent'),
    'noticed': ('noticed', 'https://github.com/excid3/noticed'),
    'lograge': ('lograge', 'https://github.com/roidrage/lograge'),
    'meta-tags': ('meta-tags', 'https://github.com/kpumuk/meta-tags'),
    'strong-migrations': ('strong_migrations', 'https://github.com/ankane/strong_migrations'),
    'counter-cache': ('counter_culture', 'https://github.com/magnusvk/counter_culture'),
    'dry-types': ('dry-types', 'https://github.com/dry-rb/dry-types'),
    'mobility': ('mobility', 'https://github.com/shioyama/mobility'),
    'dry-monads': ('dry-monads', 'https://github.com/dry-rb/dry-monads'),
    'vcr': ('vcr', 'https://github.com/vcr/vcr'),
}

WHY = {
    'omniauth': "Rails apps plug many identity providers into one callback contract, so this crate ports that contract as a Provider trait with a strategy registry. It keeps state and nonce checks explicit and leaves HTTP redirects, sessions and token exchanges to the caller.",
    'doorkeeper': "OAuth 2 provider logic is mostly token and client state rules, so this crate isolates the grant flows from Rails controllers and ActiveRecord. It gives Rust services a typed provider core for clients, scopes, authorization codes, access and refresh tokens and revocation.",
    'jbuilder': "Rails uses jbuilder to build JSON views with a small DSL instead of hand-written maps. This crate keeps that builder shape over an in-memory JSON value, with deterministic ordering and correct string escaping, without pulling in a template engine.",
    'httparty': "httparty makes small HTTP integrations pleasant by bundling request options, headers, basic auth, redirects and JSON handling. This crate keeps that request-building core over a Transport trait so real network clients stay swappable and tests stay deterministic.",
    'carrierwave': "Upload flows need consistent filename handling, storage paths, URLs and version variants long before a file reaches object storage. This crate ports those rules with a Storage trait so filesystem, memory or cloud adapters can sit behind the same uploader core.",
    'public-activity': "Activity feeds record who did what to which object, and Rails apps often need that timeline without coupling it to a specific database. This crate models activity records and feed queries by owner, recipient and trackable with a simple in-memory store.",
    'enumerize': "Rails enums often need labels, validation, predicates and filtering beyond a raw string column. This crate ports that enumerize pattern with named values, labels and typed checks that fit naturally into Rust APIs.",
    'view-component': "Server-rendered UI becomes easier to test when components own their template, attributes, slots and escaping. This crate ports the view_component shape as a small server-side builder that renders HTML strings without a browser or JavaScript runtime.",
    'rack-cors': "CORS mistakes come from subtle rules for origins, paths, methods, headers and preflight, not from HTTP transport. This crate isolates those policy checks and returns the headers to attach, leaving request handling and middleware to the host framework.",
    'impressionist': "Product analytics often only needs view counts, unique visitors and a per-user has_seen check, not a full analytics pipeline. This crate ports impressionist's record and counter rules with resettable in-memory state.",
    'useragent': "User-agent parsing is messy but many apps only need browser, version, OS, device and bot signals. This crate provides a rule-driven parser with custom-rule support so routing, feature flags and logging can branch on stable fields.",
    'noticed': "Notifications cross recipients, channels, read state and grouping, and Rails apps often grow a tangle of callbacks around them. This crate ports the noticed pipeline into an in-memory notifier with explicit channels and an email outbox for deterministic tests.",
    'lograge': "Default multi-line request logs are hard to search, so lograge turns each request into one structured line. This crate ports that formatter with ordered base fields, parameter filtering, custom fields and status-to-level mapping.",
    'meta-tags': "Page titles, descriptions, canonicals and social cards should be consistent and escaped everywhere they are rendered. This crate ports meta-tags as a typed builder with fixed ordering, deterministic full_title rules and explicit removal.",
    'strong-migrations': "Database migrations that lock large tables or break deploys are easy to write and hard to spot in review. This crate ports strong_migrations' rules as a checker that classifies operations, explains dangerous ones, suggests alternatives and supports an allowlist.",
    'counter-cache': "Denormalized counters remove expensive joins but drift unless increment, decrement and rebuild rules are consistent. This crate ports counter_culture's configs, conditional counters and atomic rebuilds with checked underflow errors.",
    'dry-types': "Inputs from forms, query strings and config files arrive as text and need predictable coercion. This crate ports dry-types' core coercions and constraints for strings, integers, floats and booleans with typed errors.",
    'mobility': "Multilingual records need translated attributes per locale plus fallback chains when a translation is missing. This crate ports mobility's storage and fallback model over an injectable backend with explicit locale listing and deletion.",
    'dry-monads': "Result and Maybe chains keep error handling explicit, but Rust callers still want monadic helpers that match the dry-monads flow. This crate provides lightweight Result and Maybe types with map, and_then, or_else, unwrap, collection and lift helpers.",
    'vcr': "Tests that hit live HTTP services are slow and flaky, while hand-written mocks drift from real traffic. This crate ports vcr's cassette, matcher, record-mode and header-filtering rules so recordings can be replayed deterministically.",
}

TESTS = {
    'useragent': 'Tests cover Chrome, Edge, Safari and Firefox detection, iOS and Android devices, bot detection, unknown user agents and custom rules.',
    'noticed': 'Tests cover in-app and email delivery, read state, grouping, recipient isolation, email validation and rejection before state changes.',
    'lograge': 'Tests cover base field order, parameter filtering, status level mapping, custom fields, quoting and disabling base fields.',
    'meta-tags': 'Tests cover all tag groups, full title fallback rules, escaping, Open Graph updates, removal and empty output.',
    'strong-migrations': 'Tests cover column, index, reference and raw SQL checks, safer alternatives, allowlists and batch checks.',
    'counter-cache': 'Tests cover increment and decrement, underflow and unknown-column errors, conditional configs, orphan handling and atomic rebuilds.',
    'dry-types': 'Tests cover integer, float and boolean coercion, filled strings, length limits, integer bounds and error display.',
    'mobility': 'Tests cover per-locale storage, fallback order, deletion, locale listing, key validation and a custom memory backend.',
    'dry-monads': 'Tests cover Maybe and Result chaining, error mapping, fallbacks, collection of results and lifting standard results.',
    'vcr': 'Tests cover recording, replay, record modes, request matchers, header filtering and exhaustion errors.',
}

# ---- port_catalog.py ----
pc_path = ROOT / 'tools' / 'port_catalog.py'
text = pc_path.read_text()
anchor = ')\n\n\ndef repo_for(name: str) -> str:'
assert text.count(anchor) == 1, 'port_catalog anchor'
const = ')\n\nORIGINAL_GEMS = ' + pprint.pformat(ORIGINAL_GEMS, sort_dicts=False, width=100) + '\n\n\ndef repo_for(name: str) -> str:'
text = text.replace(anchor, const, 1)

old = '    ports_by_slug: dict[str, str] = {}\n'
new = old + '    extra_ports = {c["name"]: c.get("ports_html", "") for c in EXTRA_REMOTE_CRATES}\n'
assert text.count(old) == 1, 'ports_by_slug init'
text = text.replace(old, new, 1)

old = '        if len(cells) >= 2:\n            ports_by_slug[link.group(1)] = cells[1].strip()\n'
new = '        if len(cells) >= 5:\n            ports_by_slug[link.group(1)] = cells[2].strip()\n'
assert text.count(old) == 1, 'map cell index'
text = text.replace(old, new, 1)

old = '                    "ports_html": ports_by_slug.get(slug, ""),\n'
new = '                    "ports_html": extra_ports.get(slug) or ports_by_slug.get(slug, ""),\n'
assert text.count(old) == 1, 'extra ports html'
text = text.replace(old, new, 1)

m = re.search(r'^\s*ports_md = re\.sub\(.*#rustports.*$', text, re.M)
assert m, 'ports_md line'
block = '''
            orig = ORIGINAL_GEMS.get(name)
            if orig:
                gem, gem_url = orig
                ports_md = ports_md.replace(
                    f"the `{gem}` gem.",
                    f"the [`{gem}` gem]({gem_url}).",
                    1,
                )'''
text = text[:m.end()] + block + text[m.end():]
pc_path.write_text(text)

# ---- build_release.py ----
br_path = ROOT / 'tools' / 'build_release.py'
text = br_path.read_text()
anchor = '\n\ndef remote_extras(crates: list[dict]) -> list[dict]:'
assert text.count(anchor) == 1, 'build_release constants anchor'
const = '\n\nWHY_IT_EXISTS = ' + pprint.pformat(WHY, sort_dicts=False, width=100)
const += '\n\nTEST_SUMMARIES = ' + pprint.pformat(TESTS, sort_dicts=False, width=100)
const += anchor
text = text.replace(anchor, const, 1)

old = '\n    source = crate_repo_url(crate)\n    body = f"""  <article class="post">\n'
assert text.count(old) == 1, 'doc_page source anchor'
new = r'''
    if name in TEST_SUMMARIES and '<h2 id="tests">' in body_html:
        body_html = re.sub(
            r'(<h2 id="tests">.*?</pre>)(\s*<h2 id="license">)',
            lambda m: m.group(1) + "\n<p>" + html.escape(TEST_SUMMARIES[name]) + "</p>" + m.group(2),
            body_html,
            count=1,
            flags=re.S,
        )
    orig = pc.ORIGINAL_GEMS.get(name)
    orig_link = f'<a href="{orig[1]}">Original gem</a> \u00b7' if orig else ""
    source = crate_repo_url(crate)
    body = f"""  <article class="post">
'''
text = text.replace(old, new, 1)

old = '      <a href="{crate_readme_url(crate)}">README</a> \u00b7\n'
assert text.count(old) == 1, 'doc_page readme line'
new = old + '      {orig_link}\n'
text = text.replace(old, new, 1)

old = '''    parts.extend([
        "## Why it exists",
        "",
        f"{crate['description']} This port follows the original package's shape in Rust, "
        "keeps the API typed, and writes every divergence in the full guide.",
        "",
    ])
'''
assert text.count(old) == 1, 'blog why block'
new = '''    orig = pc.ORIGINAL_GEMS.get(name)
    why = WHY_IT_EXISTS.get(
        name,
        f"{crate['description']} This port follows the original package's shape in Rust, "
        "keeps the API typed, and writes every divergence in the full guide.",
    )
    parts.extend([
        "## Why it exists",
        "",
        why,
        "",
    ])
'''
text = text.replace(old, new, 1)

old = '        f"or the [source archive]({crate_archive_link(crate)}).",\n'
assert text.count(old) == 1, 'blog where next line'
new = '        f"or the [source archive]({crate_archive_link(crate)})." + (f" The original [{orig[0]} gem]({orig[1]}) is on GitHub." if orig else ""),\n'
text = text.replace(old, new, 1)

old = 'f\'<a href="{pc.blog_url(c["name"])}">how and why</a></td>\''
assert text.count(old) == 1, 'map blog href'
new = 'f\'<a href="{site_href(pc.blog_url(c["name"]))}">how and why</a></td>\''
text = text.replace(old, new, 1)

old = '    <h2 id="rails-gems">Rails gems \u00b7 {n[\'rails\']}</h2>\n{section(rails, "Rails gems", "rails-gems")}\n'
assert text.count(old) == 1, 'docs index duplicate heading'
new = '{section(rails, "Rails gems \u00b7 " + str(n[\'rails\']), "rails-gems")}\n'
text = text.replace(old, new, 1)
br_path.write_text(text)

# Remove temporary audit helpers from this branch.
for rel in ['.github/workflows/audit-temp.yml', '.github/scripts/audit_top20.py']:
    p = ROOT / rel
    if p.exists():
        p.unlink()

print('patched generator files')
