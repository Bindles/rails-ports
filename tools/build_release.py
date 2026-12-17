#!/usr/bin/env python3
"""Build all standalone crate repos, archives, the website, and the map updates.

Outputs to /tmp/railspy-export:
  repos/<repo>/              complete standalone repository tree for built crates
  archives/<repo>.tar.gz     source archive for every workspace crate
  site-repo/                 updated Bindles/rust-ports repository
  bindles-repo/              updated Bindles/bindles repository docs
  deploy/                    Freebuff Sites deployment manifest + assets
  repo-manifest.json         repo metadata for upload workers
"""
from __future__ import annotations

import base64
import gzip
import hashlib
import html
import io
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import port_catalog as pc  # noqa: E402
import unified_catalog as uc  # noqa: E402

OUT = Path("/tmp/railspy-export")
REF_SITE = pc.DEFAULT_REF_SITE
REF_BINDLES = Path("/tmp/ref-bindles")
SITE_ID = "d7a8e6a1-4b5c-4d2e-9f10-2a3b4c5d6e7f"
PROD_URL = pc.SITE_URL
PREVIEW_URL = "https://bindles-rust-ports-7k5h3q-preview.freebuff.site"

OLD_DOCS = ["active-job", "toggles", "inbound-email", "fictory"]
EARLIER_GUIDE_SLUGS = [*OLD_DOCS, "iron"]
OLD_BLOG = [
    "rust-ports-launch",
    "why-rust-ports",
    "sidekiq-wire-format",
    "flags-without-a-service",
    "webhook-to-inbox",
    "go-auth-port",
]


WHY_IT_EXISTS = {'omniauth': 'Rails apps plug many identity providers into one callback contract, so this crate '
             'ports that contract as a Provider trait with a strategy registry. It keeps state and '
             'nonce checks explicit and leaves HTTP redirects, sessions and token exchanges to the '
             'caller.',
 'doorkeeper': 'OAuth 2 provider logic is mostly token and client state rules, so this crate '
               'isolates the grant flows from Rails controllers and ActiveRecord. It gives Rust '
               'services a typed provider core for clients, scopes, authorization codes, access '
               'and refresh tokens and revocation.',
 'jbuilder': 'Rails uses jbuilder to build JSON views with a small DSL instead of hand-written '
             'maps. This crate keeps that builder shape over an in-memory JSON value, with '
             'deterministic ordering and correct string escaping, without pulling in a template '
             'engine.',
 'httparty': 'httparty makes small HTTP integrations pleasant by bundling request options, '
             'headers, basic auth, redirects and JSON handling. This crate keeps that '
             'request-building core over a Transport trait so real network clients stay swappable '
             'and tests stay deterministic.',
 'carrierwave': 'Upload flows need consistent filename handling, storage paths, URLs and version '
                'variants long before a file reaches object storage. This crate ports those rules '
                'with a Storage trait so filesystem, memory or cloud adapters can sit behind the '
                'same uploader core.',
 'public-activity': 'Activity feeds record who did what to which object, and Rails apps often need '
                    'that timeline without coupling it to a specific database. This crate models '
                    'activity records and feed queries by owner, recipient and trackable with a '
                    'simple in-memory store.',
 'enumerize': 'Rails enums often need labels, validation, predicates and filtering beyond a raw '
              'string column. This crate ports that enumerize pattern with named values, labels '
              'and typed checks that fit naturally into Rust APIs.',
 'view-component': 'Server-rendered UI becomes easier to test when components own their template, '
                   'attributes, slots and escaping. This crate ports the view_component shape as a '
                   'small server-side builder that renders HTML strings without a browser or '
                   'JavaScript runtime.',
 'rack-cors': 'CORS mistakes come from subtle rules for origins, paths, methods, headers and '
              'preflight, not from HTTP transport. This crate isolates those policy checks and '
              'returns the headers to attach, leaving request handling and middleware to the host '
              'framework.',
 'impressionist': 'Product analytics often only needs view counts, unique visitors and a per-user '
                  "has_seen check, not a full analytics pipeline. This crate ports impressionist's "
                  'record and counter rules with resettable in-memory state.',
 'useragent': 'User-agent parsing is messy but many apps only need browser, version, OS, device '
              'and bot signals. This crate provides a rule-driven parser with custom-rule support '
              'so routing, feature flags and logging can branch on stable fields.',
 'noticed': 'Notifications cross recipients, channels, read state and grouping, and Rails apps '
            'often grow a tangle of callbacks around them. This crate ports the noticed pipeline '
            'into an in-memory notifier with explicit channels and an email outbox for '
            'deterministic tests.',
 'lograge': 'Default multi-line request logs are hard to search, so lograge turns each request '
            'into one structured line. This crate ports that formatter with ordered base fields, '
            'parameter filtering, custom fields and status-to-level mapping.',
 'meta-tags': 'Page titles, descriptions, canonicals and social cards should be consistent and '
              'escaped everywhere they are rendered. This crate ports meta-tags as a typed builder '
              'with fixed ordering, deterministic full_title rules and explicit removal.',
 'strong-migrations': 'Database migrations that lock large tables or break deploys are easy to '
                      "write and hard to spot in review. This crate ports strong_migrations' rules "
                      'as a checker that classifies operations, explains dangerous ones, suggests '
                      'alternatives and supports an allowlist.',
 'counter-cache': 'Denormalized counters remove expensive joins but drift unless increment, '
                  "decrement and rebuild rules are consistent. This crate ports counter_culture's "
                  'configs, conditional counters and atomic rebuilds with checked underflow '
                  'errors.',
 'dry-types': 'Inputs from forms, query strings and config files arrive as text and need '
              "predictable coercion. This crate ports dry-types' core coercions and constraints "
              'for strings, integers, floats and booleans with typed errors.',
 'mobility': 'Multilingual records need translated attributes per locale plus fallback chains when '
             "a translation is missing. This crate ports mobility's storage and fallback model "
             'over an injectable backend with explicit locale listing and deletion.',
 'dry-monads': 'Result and Maybe chains keep error handling explicit, but Rust callers still want '
               'monadic helpers that match the dry-monads flow. This crate provides lightweight '
               'Result and Maybe types with map, and_then, or_else, unwrap, collection and lift '
               'helpers.',
 'vcr': 'Tests that hit live HTTP services are slow and flaky, while hand-written mocks drift from '
        "real traffic. This crate ports vcr's cassette, matcher, record-mode and header-filtering "
        'rules so recordings can be replayed deterministically.'}

TEST_SUMMARIES = {'useragent': 'Tests cover Chrome, Edge, Safari and Firefox detection, iOS and Android devices, '
              'bot detection, unknown user agents and custom rules.',
 'noticed': 'Tests cover in-app and email delivery, read state, grouping, recipient isolation, '
            'email validation and rejection before state changes.',
 'lograge': 'Tests cover base field order, parameter filtering, status level mapping, custom '
            'fields, quoting and disabling base fields.',
 'meta-tags': 'Tests cover all tag groups, full title fallback rules, escaping, Open Graph '
              'updates, removal and empty output.',
 'strong-migrations': 'Tests cover column, index, reference and raw SQL checks, safer '
                      'alternatives, allowlists and batch checks.',
 'counter-cache': 'Tests cover increment and decrement, underflow and unknown-column errors, '
                  'conditional configs, orphan handling and atomic rebuilds.',
 'dry-types': 'Tests cover integer, float and boolean coercion, filled strings, length limits, '
              'integer bounds and error display.',
 'mobility': 'Tests cover per-locale storage, fallback order, deletion, locale listing, key '
             'validation and a custom memory backend.',
 'dry-monads': 'Tests cover Maybe and Result chaining, error mapping, fallbacks, collection of '
               'results and lifting standard results.',
 'vcr': 'Tests cover recording, replay, record modes, request matchers, header filtering and '
        'exhaustion errors.'}

def remote_extras(crates: list[dict]) -> list[dict]:
    return pc.load_remote_extra_crates(REF_SITE, {c["name"] for c in crates})


def site_groups(crates: list[dict]) -> tuple[list[dict], list[dict]]:
    extras = remote_extras(crates)
    rails = [c for c in crates if c["group"] == "rails"]
    rails += [c for c in extras if c["group"] == "rails"]
    rails.sort(key=lambda c: c["name"])
    python = [c for c in crates if c["group"] == "python"]
    python += [c for c in extras if c["group"] == "python"]
    python.sort(key=lambda c: c["name"])
    return rails, python


def crate_label(crate: dict) -> str:
    return crate.get("label", crate["name"])


def crate_repo_url(crate: dict) -> str:
    return crate.get("repo_url") or f"{pc.GITHUB_ORG}/{crate.get('repo', pc.repo_for(crate['name']))}"


def crate_readme_url(crate: dict) -> str:
    url = crate_repo_url(crate)
    if "/tree/main/" in url:
        return url.replace("/tree/main/", "/blob/main/") + "/README.md"
    return f"{url}#readme"


def crate_archive_link(crate: dict) -> str:
    if pc.crate_live(crate):
        return pc.github_archive_url(crate["name"])
    return pc.archive_url(crate["name"])


def ensure_refs():
    """Clone or refresh the earlier site/map repositories."""
    for path, name in ((REF_SITE, "rust-ports"), (REF_BINDLES, "bindles")):
        if not path.exists():
            subprocess.run(
                [
                    "git",
                    "clone",
                    "--depth",
                    "1",
                    f"https://github.com/Bindles/{name}.git",
                    str(path),
                ],
                check=True,
            )
        else:
            subprocess.run(
                ["git", "-C", str(path), "fetch", "--depth", "1", "origin", "main"],
                check=True,
            )
            subprocess.run(
                ["git", "-C", str(path), "reset", "--hard", "FETCH_HEAD"],
                check=True,
            )

CI_YML = """# CI for the standalone crate: format, lint, test and docs.
name: CI

on:
  push:
    branches: [main]
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Check crate files exist
        id: crate
        run: |
          if [ -f Cargo.toml ]; then
            echo "present=true" >> "$GITHUB_OUTPUT"
          else
            echo "present=false" >> "$GITHUB_OUTPUT"
          fi
      - uses: dtolnay/rust-toolchain@stable
        if: steps.crate.outputs.present == 'true'
        with:
          components: rustfmt, clippy
      - name: Format
        if: steps.crate.outputs.present == 'true'
        run: cargo fmt --all -- --check
      - name: Clippy
        if: steps.crate.outputs.present == 'true'
        run: cargo clippy --all-targets --all-features -- -D warnings
      - name: Test
        if: steps.crate.outputs.present == 'true'
        run: cargo test --all-features
      - name: Docs
        if: steps.crate.outputs.present == 'true'
        run: RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
"""


def sync_workflow() -> str:
    return """name: Sync published files

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: write

jobs:
  sync:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - name: Fetch published files
        run: |
          set -euo pipefail
          repo="${GITHUB_REPOSITORY#*/}"
          curl -fsSL "https://bindles-rust-ports-7k5h3q.freebuff.site/packages/${repo}.tar.gz.base64.txt" -o /tmp/sync.tar.gz.b64
          base64 -d /tmp/sync.tar.gz.b64 > /tmp/sync.tar.gz
      - name: Replace published files
        run: |
          set -euo pipefail
          find . -mindepth 1 -maxdepth 1 ! -name .git ! -name .github -exec rm -rf {} +
          tar -xzf /tmp/sync.tar.gz -C . --exclude='.github/workflows/*'
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - name: Format
        run: cargo fmt --all -- --check
      - name: Clippy
        run: cargo clippy --all-targets --all-features -- -D warnings
      - name: Test
        run: cargo test --all-features
      - name: Docs
        run: RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
      - name: Commit synced files
        run: |
          set -euo pipefail
          git config user.name "Bindles"
          git config user.email "bindlez@gmail.com"
          git add -A
          if git diff --cached --quiet; then
            echo "Already in sync"
            exit 0
          fi
          git commit -m "Sync published files"
          git push
"""


def reset_dir(path: Path):
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True)


def write_text(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def copy_crate_sources(crate: dict, dest: Path):
    src = crate["src_dir"]

    def ignore(_dir, names):
        ignored = []
        for name in names:
            if name in {"target", ".git", "Cargo.lock", "README.md", "Cargo.toml"}:
                ignored.append(name)
        return ignored

    shutil.copytree(src, dest, ignore=ignore, dirs_exist_ok=True)


def make_tarball(src: Path, dst: Path, exclude: set[str] | None = None):
    exclude = exclude or set()
    dst.parent.mkdir(parents=True, exist_ok=True)
    files = []
    for path in sorted(src.rglob("*")):
        rel = path.relative_to(src).as_posix()
        if rel in exclude or any(rel.startswith(e.rstrip("/") + "/") for e in exclude):
            continue
        if path.is_file():
            files.append((path, rel))
    with dst.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as gz:
            with tarfile.open(fileobj=gz, mode="w") as tar:
                for path, rel in files:
                    data = path.read_bytes()
                    info = tarfile.TarInfo(rel)
                    info.size = len(data)
                    info.mode = 0o755 if rel.endswith(".sh") else 0o644
                    info.mtime = 1765843200
                    info.uid = 0
                    info.gid = 0
                    info.uname = "root"
                    info.gname = "root"
                    tar.addfile(info, io.BytesIO(data))


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


# ------------------------------- repo export --------------------------------

def write_crate_tree(crate: dict, dest: Path, license_text: str):
    dest.mkdir(parents=True)
    copy_crate_sources(crate, dest)
    write_text(dest / "Cargo.toml", crate["cargo_toml"])
    write_text(dest / "README.md", crate["standalone_readme"])
    write_text(dest / "LICENSE", license_text)
    write_text(dest / ".gitignore", "/target\n")
    write_text(dest / ".github/workflows/ci.yml", CI_YML)
    write_text(dest / ".github/workflows/sync.yml", sync_workflow())


def build_repos(crates: list[dict]) -> list[dict]:
    repos_dir = OUT / "repos"
    archives_dir = OUT / "archives"
    reset_dir(repos_dir)
    reset_dir(archives_dir)
    manifest = []
    license_text = (pc.ROOT / "LICENSE").read_text()
    for crate in crates:
        repo = crate["repo"]
        dest = repos_dir / repo
        write_crate_tree(crate, dest, license_text)
        archive = archives_dir / f"{repo}.tar.gz"
        make_tarball(dest, archive)
        files = sorted(p.relative_to(dest).as_posix() for p in dest.rglob("*") if p.is_file())
        entry = {
            "repo": repo,
            "crate": crate["name"],
            "group": crate["group"],
            "description": crate["description"],
            "homepage": pc.docs_url(crate["name"]),
            "topics": pc.TOPICS[crate["group"]],
            "archive_url": pc.archive_url(crate["name"]),
            "archive_sha256": sha256_file(archive),
            "files": files,
            "sync_workflow": sync_workflow(),
        }
        manifest.append(entry)
    write_text(OUT / "repo-manifest.json", json.dumps(manifest, indent=2) + "\n")
    return manifest


def build_pending_archives(crates: list[dict]):
    """Build site archives for pending crates without adding upload trees."""
    license_text = (pc.ROOT / "LICENSE").read_text()
    for crate in crates:
        with tempfile.TemporaryDirectory(prefix="archive-", dir=OUT) as tmp:
            dest = Path(tmp) / crate["repo"]
            write_crate_tree(crate, dest, license_text)
            make_tarball(dest, OUT / "archives" / f"{crate['repo']}.tar.gz")


def build_remote_extra_archives() -> list[Path]:
    """Rebuild archives for the extra standalone Rails crates from remote-ports/."""
    extra_dir = pc.ROOT / "remote-ports"
    archives: list[Path] = []
    if not extra_dir.exists():
        return archives
    for crate_dir in sorted(p for p in extra_dir.iterdir() if p.is_dir()):
        archive = OUT / "archives" / f"{crate_dir.name}.tar.gz"
        make_tarball(crate_dir, archive, exclude={"target", ".git"})
        archives.append(archive)
    return archives


def build_verify_workspace(crates: list[dict]):
    verify = OUT / "verify"
    reset_dir(verify)
    members = []
    for crate in crates:
        dst = verify / crate["repo"]
        shutil.copytree(OUT / "repos" / crate["repo"], dst)
        toml = dst / "Cargo.toml"
        text = toml.read_text()
        text = text.replace('git = "https://github.com/Bindles/inflector"', 'path = "../inflector"')
        text = text.replace('git = "https://github.com/Bindles/markupsafe"', 'path = "../markupsafe"')
        toml.write_text(text)
        members.append(f'"{crate["repo"]}"')
    ws = "[workspace]\nresolver = \"2\"\nmembers = [\n  " + ",\n  ".join(members) + ",\n]\n"
    write_text(verify / "Cargo.toml", ws)


# --------------------------------- website ----------------------------------

def page_shell(title: str, desc: str, body: str, active: str = "", github: str | None = None) -> str:
    nav_items = [
        ("/map", "Map", "map"),
        ("/docs/", "Docs", "docs"),
        ("/blog/", "Blog", "blog"),
    ]
    nav_lines = []
    for href, label, key in nav_items:
        current = ' aria-current="page"' if active == key else ""
        nav_lines.append(f'      <a href="{href}"{current}>{label}</a>')
    gh = github or pc.GITHUB_ORG
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{html.escape(title)}</title>
  <meta name="description" content="{html.escape(desc, quote=True)}">
  <meta name="theme-color" content="#0b0d10">
  <link rel="icon" href="/favicon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="/style.css">
</head>
<body>
<a class="skip" href="#main">Skip to content</a>
<header class="site-header">
  <div class="wrap row">
    <a class="wordmark" href="/" aria-label="Bindles Rust home">
      <svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M5 9c4-3 8-3 11 0s7 3 11 0M5 16c4-3 8-3 11 0s7 3 11 0M5 23c4-3 8-3 11 0s7 3 11 0"/>
      </svg>
      <span>Bindles&nbsp;Rust</span>
    </a>
    <nav class="top" aria-label="Main">
{chr(10).join(nav_lines)}
      <a class="btn small" href="{gh}">GitHub</a>
    </nav>
  </div>
</header>

<main id="main">
{body}
</main>

<footer class="site-footer">
  <div class="wrap row">
    <p>© 2026 Bindles. MIT licensed. <a href="/map">Map</a> · <a href="/docs/">Docs</a> · <a href="/blog/">Blog</a></p>
    <p><a href="https://github.com/Bindles/rust-ports">Source</a> · <a href="https://github.com/Bindles/bindles#rust-ports-rustports">Bindles map</a></p>
  </div>
</footer>
</body>
</html>
"""


def strip_tags(text: str) -> str:
    return re.sub(r"<[^>]+>", "", text)


def toc_html(body_html: str) -> str:
    matches = re.findall(r'<h2 id="([^"]+)">(.*?)</h2>', body_html)
    links = " · ".join(f'<a href="#{slug}">{strip_tags(title)}</a>' for slug, title in matches)
    return f'<p class="toc"><strong>On this page:</strong> {links}</p>'


def doc_page(crate: dict) -> str:
    name = crate["name"]
    repo = crate["repo"]
    md = pc.clean_for_docs(crate["standalone_readme"])
    if pc.crate_live(crate):
        body_html, _ = pc.render_blocks(md, repo_for_links=repo)
    else:
        body_html, _ = pc.render_blocks(md, repo_for_links=None)
        workspace_license = (
            "https://github.com/Bindles/rails-ports/blob/main/LICENSE"
            if crate["group"] == "rails"
            else "https://github.com/Bindles/rails-ports/blob/main/python-ports/LICENSE"
        )
        body_html = body_html.replace('href="LICENSE"', f'href="{workspace_license}"')
    desc = crate["description"]
    title = f"{name} guide — {crate['kind_label'].lower()} — Bindles Rust"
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
    <p class="meta">Guide · {name} {crate['version']} · MIT · MSRV {crate['msrv']} · {crate['kind_label']}</p>
    <h1>{html.escape(name)}</h1>
    <p class="sub">{html.escape(desc)}</p>
    <p class="sub" style="font-size:.95rem">
      <a href="{source}">GitHub</a> ·
      <a href="{crate_readme_url(crate)}">README</a> ·
      {orig_link}
      <a href="{pc.blog_url(name)}">How and why</a> ·
      <a href="{crate_archive_link(crate)}">Source archive</a> ·
      <a href="/map">Map</a>
    </p>
    {toc_html(body_html)}
{body_html}
    <p class="back"><a href="/docs/">← All guides</a> · <a href="/map">Port map</a> · <a href="{source}">Source on GitHub</a></p>
  </article>"""
    return page_shell(title, desc, body, active="docs", github=source)


def _render_ports_line(crate: dict) -> str:
    if "ports_html" in crate:
        return crate["ports_html"]
    md = crate["ports_md"]
    md = re.sub(r"^\*\*Ports:\*\*\s*", "", md)
    return pc.render_inline(md)


def blog_page(crate: dict) -> str:
    name = crate["name"]
    repo = crate["repo"]
    selected = [
        sec for sec in crate["sections"]
        if sec["heading"].lower() not in {"install", "quick start", "api", "tests", "license"}
    ]
    if not selected:
        selected = [sec for sec in crate["sections"] if sec["heading"].lower() == "api"]
    quick = next((sec for sec in crate["sections"] if sec["heading"].lower() == "quick start"), None)
    parts = []
    if crate["intro_md"]:
        parts.extend([crate["intro_md"], ""])
    parts.extend(["**Ports:** " + re.sub(r"^\*\*Ports:\*\*\s*", "", crate["ports_md"]), ""])
    orig = pc.ORIGINAL_GEMS.get(name)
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
    if quick is not None:
        parts.extend(["## Quick start", "", pc.fix_paths(pc.fix_links(quick["md"]), crate).strip(), ""])
    for sec in selected:
        heading = sec["heading"]
        parts.extend([f"## {heading}", "", pc.fix_paths(pc.fix_links(sec["md"]), crate).strip(), ""])
    parts.extend([
        "## Where to go next",
        "",
        f"Read the [{name} guide]({pc.docs_url(name)}) for install steps, the API table and tests. "
        f"Browse the [port map]({PROD_URL}/map), the [source on GitHub]({crate_repo_url(crate)}), "
        f"or the [source archive]({crate_archive_link(crate)})." + (f" The original [{orig[0]} gem]({orig[1]}) is on GitHub." if orig else ""),
        "",
    ])
    blog_md = "\n".join(parts)
    body_html, _ = pc.render_blocks(blog_md, repo_for_links=repo)
    words = len(re.sub(r"<[^>]+>", " ", body_html).split())
    read_time = max(2, round(words / 180))
    desc = crate["description"]
    title = f"{name}: how it works, and why — Bindles Rust"
    body = f"""  <article class="post">
    <p class="meta">{pc.DATE} · {read_time} min read · {crate['kind_label']}</p>
    <h1>{html.escape(name)}: how it works, and why</h1>
    <p class="sub">{html.escape(desc)}</p>
{body_html}
    <p class="back"><a href="/blog/">← All posts</a> · <a href="/docs/{name}">Read the {name} guide</a> · <a href="{crate_repo_url(crate)}">Source on GitHub</a></p>
  </article>"""
    return page_shell(title, desc, body, active="blog", github=crate_repo_url(crate))


def old_page_meta(path: Path) -> dict:
    text = path.read_text()
    title = re.search(r"<title>(.*?)</title>", text, re.S)
    desc = re.search(r'<meta name="description" content="([^"]*)"', text)
    h1 = re.search(r"<h1[^>]*>(.*?)</h1>", text, re.S)
    meta = re.search(r'<p class="meta">(.*?)</p>', text, re.S)
    return {
        "title": html.unescape(title.group(1)).strip() if title else path.stem,
        "desc": html.unescape(desc.group(1)).strip() if desc else "",
        "h1": html.unescape(re.sub(r"<[^>]+>", "", h1.group(1))).strip() if h1 else path.stem,
        "meta": html.unescape(re.sub(r"<[^>]+>", "", meta.group(1))).strip() if meta else "",
    }


def map_page(crates: list[dict]) -> str:
    rails, python = site_groups(crates)
    n = pc.publication_counts_for(crates)
    catalog_records = uc.collect(REF_SITE)
    catalog_by_name = {r["name"]: r for r in catalog_records}

    def table(items: list[dict]) -> str:
        rows = []
        for c in items:
            label = crate_label(c)
            rec = catalog_by_name.get(c["name"])
            status = rec["status_label"] if rec else ("Live" if pc.crate_live(c) else "Pending")
            rows.append(
                "<tr>"
                f'<td><a href="/docs/{c["name"]}"><code>{html.escape(label)}</code></a></td>'
                f'<td>{status}</td>'
                f'<td>{_render_ports_line(c)}</td>'
                f'<td>{html.escape(c["description"])}</td>'
                f'<td><a href="{crate_repo_url(c)}">GitHub</a> · '
                f'<a href="/catalog#{c["name"]}">catalog</a> · '
                f'<a href="/docs/{c["name"]}">docs</a> · '
                f'<a href="{site_href(pc.blog_url(c["name"]))}">how and why</a></td>'
                "</tr>"
            )
        return (
            '<div class="table-wrap"><table><thead><tr>'
            "<th>Package</th><th>Standalone</th><th>Original package</th><th>What it is</th><th>Links</th>"
            "</tr></thead><tbody>" + "".join(rows) + "</tbody></table></div>"
        )

    def site_href(url: str) -> str:
        return url.removeprefix(pc.SITE_URL) if url.startswith(pc.SITE_URL) else url

    earlier_rows = []
    for rec in [r for r in catalog_records if r["is_earlier"]]:
        links = [f'<a href="{rec["repo_url"]}">GitHub</a>', f'<a href="/catalog#{rec["name"]}">catalog</a>']
        if rec["docs_url"]:
            links.append(f'<a href="{site_href(rec["docs_url"])}">docs</a>')
        if rec["overview_url"]:
            links.append(f'<a href="{site_href(rec["overview_url"])}">overview</a>')
        if rec["blog_url"]:
            links.append(f'<a href="{site_href(rec["blog_url"])}">how and why</a>')
        earlier_rows.append(
            f'<tr><td><a href="/catalog#{rec["name"]}"><code>{rec["name"]}</code></a></td>'
            f'<td>{rec["status_label"]}</td><td>{html.escape(rec["description"])}</td>'
            f'<td>{" · ".join(links)}</td></tr>'
        )
    earlier_html = "".join(earlier_rows)
    pending_total = n["pending_rails"] + n["pending_python"]
    meta_pending = f" · {n['pending']} pending standalone" if n["pending"] else ""
    map_sub = (
        "One map for the whole set, pending stragglers included."
        if pending_total
        else "One map for the whole set."
    )
    if pending_total:
        map_callout = f"""{n['live_rails']} of {n['rails']} Rails ports
      and {n['live_python']} of {n['python']} Python ports have live standalone
      repositories. The other {pending_total} standalone
      repositories are pending GitHub's repository creation limit; their source lives in
      <code>rails-ports</code>, and links below go to the workspace source when a standalone
      repository is still queued. The pending list is in
      <a href="https://github.com/Bindles/rails-ports/blob/main/docs/PUBLICATION.md">docs/PUBLICATION.md</a>."""
        catalog_callout_note = ",\n      pending stragglers included: "
    else:
        map_callout = f"""All {n['rails']} Rails ports and {n['python']} Python ports have live
      standalone repositories with MIT licenses and CI/sync workflows. Their source
      lives on GitHub, and the release checklist is in
      <a href="https://github.com/Bindles/rails-ports/blob/main/docs/PUBLICATION.md">docs/PUBLICATION.md</a>."""
        catalog_callout_note = ": "
    catalog_card_note = (
        "Every port on one list, with status, source, metadata, tests, docs and archives; pending stragglers included."
        if pending_total
        else "Every port on one list, with status, source, metadata, tests, docs and archives."
    )
    rails_source_note = (
        "Each row links to its source repository (standalone, or in <code>rails-ports</code> for the newest batch);"
        if n["pending_rails"]
        else "Each row links to its standalone source repository;"
    )
    body = f"""  <article class="post">
    <p class="meta">Port map · {pc.DATE} · {n['crates']} Rust ports · {n['rails']} Rails gems · {n['python']} Python packages · {n['earlier']} earlier crates · 1 Go auth port{meta_pending}</p>
    <h1>Every port in one place.</h1>
    <p class="sub">{map_sub} Each crate links to its source, its detailed catalog record, its guide and the how-and-why post that explains its design and limits.</p>
    <div class="callout">
      <strong>Start with a guide.</strong> Every package has a README, MIT license,
      CI workflow, a full guide and a how-and-why post. {map_callout}
      The <a href="/catalog">unified catalog</a> has a detailed record for every port{catalog_callout_note}source, status, metadata, tests, docs and archives.
      The <a href="https://github.com/Bindles/bindles#rust-ports-rustports">Bindles map README</a>
      mirrors this list, and the <a href="/docs/">guide index</a> and <a href="/blog/">blog index</a>
      link every page.
    </div>
    <div class="cards">
      <div class="card"><span class="kicker">Rails gems</span><strong>{n['rails']} crates</strong><p>Original Ruby gem APIs, ported to small Rust crates.</p></div>
      <div class="card"><span class="kicker">Python packages</span><strong>{n['python']} crates</strong><p>Python package behaviour, ported with Rust types and errors.</p></div>
      <div class="card"><span class="kicker">Earlier ports</span><strong>{n['earlier']} crates + ironauth</strong><p>The first ports, iron and the Go auth module, kept on the same map.</p></div>
      <a class="card" href="/catalog"><span class="kicker">Unified catalog</span><strong>{n['crates'] + 1} detailed records</strong><p>{catalog_card_note}</p></a>
    </div>
    <h2 id="rails-gems">Rails gems</h2>
    <p>{n['rails']} ports of Ruby and Rails gems. {rails_source_note} the only cross-crate dependencies are <code>friendly-id</code> on <code>inflector</code>.</p>
    {table(rails)}
    <h2 id="python-packages">Python packages</h2>
    <p>{n['python']} ports of Python packages. The only cross-crate dependency is <code>markdown</code> on <code>markupsafe</code>.</p>
    {table(python)}
    <h2 id="earlier-ports">Earlier ports</h2>
    <div class="table-wrap"><table><thead><tr><th>Package</th><th>Standalone</th><th>What it is</th><th>Links</th></tr></thead><tbody>{earlier_html}</tbody></table></div>
    <p class="back"><a href="/catalog">Unified detailed catalog</a> · <a href="/docs/">All guides</a> · <a href="/blog/">All posts</a> · <a href="/">Home</a></p>
  </article>"""
    return page_shell("Port map — every port — Bindles Rust", f"Map of all {n['crates']} Rust ports and the ironauth Go port: {n['rails']} Rails gems, {n['python']} Python packages, {n['earlier']} earlier crates and ironauth, with status, details, code, guides and design posts.", body, active="map")


def catalog_page(crates: list[dict]) -> str:
    records = uc.collect(REF_SITE)
    s = uc.summary(records)
    body = uc.render_body_html(records)
    title = (
        "Unified port catalog — every port and straggler — Bindles Rust"
        if s["pending"]
        else "Unified port catalog — every port — Bindles Rust"
    )
    desc = (
        f"Detailed catalog of all {s['total']} ports: {s['rails']} Rails gems, {s['python']} Python packages, {s['earlier']} earlier Rust crates and ironauth, with status, workspace source, metadata, tests, docs, archives and pending list."
        if s["pending"]
        else f"Detailed catalog of all {s['total']} ports: {s['rails']} Rails gems, {s['python']} Python packages, {s['earlier']} earlier Rust crates and ironauth, with status, workspace source, metadata, tests, docs and archives."
    )
    return page_shell(title, desc, body, active="catalog")


def landing_page(crates: list[dict]) -> str:
    rails, python = site_groups(crates)
    n = pc.publication_counts_for(crates)

    def summary_table(items):
        rows = []
        for c in items:
            label = crate_label(c)
            rows.append(
                "<tr>"
                f'<td><a href="/docs/{c["name"]}"><code>{html.escape(label)}</code></a></td>'
                f'<td>{html.escape(c["description"])}</td>'
                f'<td><a href="{pc.blog_url(c["name"])}">how and why</a> · '
                f'<a href="{crate_repo_url(c)}">GitHub</a></td>'
                "</tr>"
            )
        return (
            '<div class="table-wrap"><table><thead><tr><th>Package</th><th>What it is</th><th>Links</th></tr></thead><tbody>'
            + "".join(rows) + "</tbody></table></div>"
        )

    pending_total = n["pending_rails"] + n["pending_python"]
    if pending_total:
        landing_title = "All packages are documented; repositories are live in stages."
        landing_repos = f"""{n['live_rails']} Rails ports and {n['live_python']} Python ports have live standalone repositories with MIT licenses and CI/sync workflows; the other {pending_total} standalone repositories are queued behind GitHub's limit of 10 new repositories per UTC hour. Their source lives in <code>rails-ports</code> and this site links the workspace source while a repository is pending. The pending list is in <a href="https://github.com/Bindles/rails-ports/blob/main/docs/PUBLICATION.md">docs/PUBLICATION.md</a>."""
        catalog_card_note = "One list with status, metadata, tests, docs and archives; pending stragglers included."
        catalog_link_note = " (pending stragglers included)"
    else:
        landing_title = "All packages are documented; every repository is live."
        landing_repos = f"""All {n['rails']} Rails ports and {n['python']} Python ports have live standalone repositories with MIT licenses and CI/sync workflows. Their source lives on GitHub, and the release checklist is in <a href="https://github.com/Bindles/rails-ports/blob/main/docs/PUBLICATION.md">docs/PUBLICATION.md</a>."""
        catalog_card_note = "One list with status, metadata, tests, docs and archives."
        catalog_link_note = ""
    body = f"""  <section class="hero">
    <div class="wrap">
      <p class="kicker">{n['crates']} Rust ports · {n['new']} new crates · MIT</p>
      <h1>Rails and Python shapes.<br><em>Rust guarantees.</em></h1>
      <p class="lede">Small, focused Rust crates that keep the useful shape of Rails gems and Python packages: typed APIs, explicit errors, no runtime surprise, and a written record of every limit.</p>
      <p>
        <a class="btn" href="/map">Open the port map</a>
        <a class="btn ghost" href="/docs/">Read the guides</a>
        <a class="btn ghost" href="/blog/why-rust-ports">Why port these?</a>
      </p>
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <div class="callout">
        <strong>{landing_title}</strong>
All {n['new']} new crates ({n['rails']} Rails gems and {n['python']} Python packages, including the extra Rails ports) have READMEs, full docs guides, how-and-why posts, source archives and map entries. {landing_repos} The site is still static HTML and CSS only: no JavaScript, no tracking and no external assets.
      </div>
      <div class="cards">
        <a class="card" href="/map"><span class="kicker">Map</span><strong>{n['crates']} Rust ports · 1 Go port</strong><p>Every repository, guide and post in one table.</p></a>
        <a class="card" href="/catalog"><span class="kicker">Unified catalog</span><strong>{n['crates'] + 1} detailed records</strong><p>{catalog_card_note}</p></a>
        <a class="card" href="/docs/"><span class="kicker">Guides</span><strong>{n['guides']} full guides</strong><p>Install, quick start, API, behaviour and limits.</p></a>
        <a class="card" href="/blog/"><span class="kicker">Blog</span><strong>{n['posts']} how-and-why posts</strong><p>The design of each port and the lines it does not cross.</p></a>
        <a class="card" href="https://github.com/Bindles/bindles#rust-ports-rustports"><span class="kicker">Map README</span><strong>Bindles/bindles</strong><p>The single index of the whole #rustports set.</p></a>
      </div>
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <p class="kicker">New this week · Rails gems</p>
      <h2>{n['rails']} Rails gems, rebuilt small.</h2>
      <p class="lede">Text, web, mail, time, money, formats and safety helpers, each in its own crate and repository.</p>
      {summary_table(rails)}
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <p class="kicker">New this week · Python packages</p>
      <h2>{n['python']} Python packages, rebuilt with Rust types.</h2>
      <p class="lede">Parsing, security, text, dates, scheduling, HTTP and data helpers, each in its own crate and repository.</p>
      {summary_table(python)}
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <p class="kicker">Earlier ports</p>
      <h2>The first set is still here.</h2>
      <div class="cards">
        <a class="card" href="/active-job"><span class="kicker">active-job</span><strong>Jobs</strong><p>Sidekiq wire format, retries, dead set and dashboard.</p></a>
        <a class="card" href="/toggles"><span class="kicker">toggles</span><strong>Flags</strong><p>Boolean, actor and percentage gates with pluggable stores.</p></a>
        <a class="card" href="/inbound-email"><span class="kicker">inbound-email</span><strong>Email</strong><p>Webhook to mailbox, with MIME parsing and store.</p></a>
        <a class="card" href="/fictory"><span class="kicker">fictory</span><strong>Factories</strong><p>Typed factories, fixtures and deterministic fake values.</p></a>
        <a class="card" href="/docs/iron"><span class="kicker">iron</span><strong>Framework</strong><p>Rails-shaped web framework on tokio and axum.</p></a>
        <a class="card" href="/blog/go-auth-port"><span class="kicker">ironauth</span><strong>Go auth</strong><p>Devise-shaped authentication layer for Go's net/http.</p></a>
        <a class="card" href="/blog/rust-ports-launch"><span class="kicker">Launch post</span><strong>The first finished set</strong><p>How the first four crates set the rhythm.</p></a>
      </div>
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <p class="kicker">What stays, what stops</p>
      <h2>Useful shape. Honest edges.</h2>
      <div class="cards">
        <div class="card"><span class="kicker">Same shape</span><strong>Names that help</strong><p>Public types and methods follow the original package where it makes the port easier to learn.</p></div>
        <div class="card"><span class="kicker">Rust first</span><strong>Types at the boundary</strong><p>Inputs are parsed into typed values, errors are values, and runtime services stay out of the core crate.</p></div>
        <div class="card"><span class="kicker">Written limits</span><strong>No silent gaps</strong><p>Every guide and how-and-why post lists the parts that were left out and the places where behaviour differs.</p></div>
        <div class="card"><span class="kicker">Small surface</span><strong>One package, one job</strong><p>Dependencies stay few. Optional framework glue sits behind a feature flag.</p></div>
      </div>
    </div>
  </section>
  <section class="band">
    <div class="wrap">
      <p class="kicker">Install</p>
      <h2>Git dependencies today.</h2>
      <p class="lede">Nothing is on crates.io yet. Use a git dependency directly from GitHub; each guide has the exact package line.</p>
      <pre><code>[dependencies]
slugify = {{ git = "https://github.com/Bindles/slugify" }}
money = {{ git = "https://github.com/Bindles/money" }}
markdown = {{ git = "https://github.com/Bindles/markdown" }}</code></pre>
      <p>Pick any crate on the <a href="/map">port map</a>, read the <a href="/catalog">unified catalog</a> for detailed records of every port{catalog_link_note}, or read the <a href="/blog/why-rust-ports">case for porting Rails gems and Python packages</a>.</p>
    </div>
  </section>"""
    return page_shell("Bindles Rust — Rails and Python ports in Rust", f"{n['crates']} small Rust ports of Rails gems and Python packages: every crate has a README, CI, docs guide and how-and-why post, with live repository links.", body, active="home")


def iron_guide_page(rec: dict) -> str:
    repo = rec["repo_url"]
    archive = rec["github_archive_url"]
    members = len(rec.get("workspace_members", []))
    rust_test_files = sum(1 for path in rec.get("test_files", []) if path.endswith(".rs"))
    test_count = rec.get("test_count", 0)
    body = f"""  <article class="post">
    <p class="meta">Earlier port · Rust framework · version {html.escape(rec['version'] or '0.1.0')} · MIT · {pc.DATE}</p>
    <h1>iron: a Rails-shaped web framework for Rust</h1>
    <p class="sub">{html.escape(rec['description'])}</p>
    <p class="toc">On this page: <a href="#overview">Overview</a> · <a href="#batteries">Batteries</a> · <a href="#workspace">Workspace</a> · <a href="#tests">Tests and checks</a> · <a href="#limits">Status and limits</a> · <a href="#links">Links</a></p>
    <h2 id="overview">Overview</h2>
    <p><code>iron</code> keeps the parts of Rails that make an application quick to
    build and expresses them in Rust on <code>tokio</code> and <code>axum</code>:
    <code>resources</code> routing, controllers with filters, an ActiveRecord-shaped
    ORM, timestamped migrations, ERB templates, flash, sessions, CSRF, authentication,
    jobs, caching, mail, policies, admin pages and a CLI. It is an independent project
    with its own manual at <a href="https://iron.freebuff.site/docs/readme">iron.freebuff.site</a>.</p>
    <h2 id="batteries">Batteries</h2>
    <ul>
      <li>Routing and controllers: resource routes, nested routes, namespaces, filters, streaming, CORS and typed API errors.</li>
      <li>Models and storage: associations, callbacks, dirty tracking, optimistic locking, validations, migrations, transactions and SQLite/Postgres/MySQL adapters.</li>
      <li>Views and front end: ERB templates, helpers, nested forms, assets, i18n, sessions, flash, CSRF and cable updates.</li>
      <li>Platform pieces: Devise-shaped auth, pagination, caching, authorization, admin, mail, jobs, throttling, audit, webhooks, storage, search, slugs and soft delete.</li>
      <li>Tooling: a project generator and CLI, hot reload crates and a demo application used by the test suite.</li>
    </ul>
    <h2 id="workspace">Workspace</h2>
    <p>The standalone repository is a {members}-member Cargo workspace with the
    framework crate, extracted hot-reload crates, auth core and HTTP adapters, ORM,
    view, jobs, cache, admin, policy, mail, media and other batteries, plus examples,
    the demo blog and conformance fixtures. The README documents every layer,
    including the Rails-to-<code>iron</code> mapping and the measured performance model.</p>
    <h2 id="tests">Tests and checks</h2>
    <p>The README records 3,971 passing tests and doc examples in 145 suites on
    2026-12-14. The catalog snapshot counts {test_count} Rust test functions across
    {rust_test_files} Rust test files (static scan, doctests excluded). The repository runs
    format, clippy, workspace tests, docs, auth-core, browser, site-link, deep-check,
    bench and supply-chain workflows.</p>
    <h2 id="limits">Status and limits</h2>
    <p>Status 0.1.0: a working framework and demo application, not a drop-in Rails
    replacement. The README has a promise ledger, a list of what is not implemented
    and a roadmap; read those before adopting it. The crates.io package name is
    <code>iron-framework</code> because the unrelated 2014-2019 Iron framework owns
    the name <code>iron</code>.</p>
    <h2 id="links">Links</h2>
    <ul>
      <li><a href="{repo}">Source and README on GitHub</a> · <a href="{archive}">Source archive</a></li>
      <li><a href="https://iron.freebuff.site">Website</a> · <a href="https://iron.freebuff.site/docs/readme">Manual</a> · <a href="https://iron.freebuff.site/docs/auth">Authentication guide</a></li>
      <li><a href="https://ironauth.freebuff.site/">Go auth port (ironauth)</a> · <a href="/catalog#iron">Catalog record</a> · <a href="/map">Port map</a> · <a href="/docs/">All guides</a></li>
    </ul>
    <p class="back"><a href="/docs/">← All guides</a> · <a href="/map">Port map</a> · <a href="/catalog#iron">Catalog record</a> · <a href="{repo}">Source on GitHub</a></p>
  </article>"""
    return page_shell(
        "iron — Rails-shaped web framework in Rust — Bindles Rust",
        "iron is a Rails-shaped web framework for Rust on tokio and axum with routing, controllers, ORM, migrations, ERB views, sessions, auth, jobs, caching and admin.",
        body,
        active="docs",
        github=repo,
    )


def docs_index_page(crates: list[dict], old_docs: dict) -> str:
    def section(items, title, slug):
        rows = []
        for c in items:
            label = crate_label(c)
            rows.append(
                "<tr>"
                f'<td><a href="/docs/{c["name"]}"><code>{html.escape(label)}</code></a></td>'
                f'<td>{html.escape(c["description"])}</td>'
                f'<td><a href="/docs/{c["name"]}">Guide</a> · '
                f'<a href="/blog/{c["name"]}-how-and-why">How and why</a> · '
                f'<a href="{crate_repo_url(c)}">GitHub</a></td>'
                "</tr>"
            )
        return f"""    <h2 id="{slug}">{title}</h2>
    <div class="table-wrap"><table><thead><tr><th>Package</th><th>What it is</th><th>Links</th></tr></thead><tbody>{"".join(rows)}</tbody></table></div>"""

    old_rows = []
    for slug in EARLIER_GUIDE_SLUGS:
        meta = old_docs[slug]
        extra_link = (
            '<a href="https://iron.freebuff.site">Website</a>'
            if slug == "iron"
            else f'<a href="/{slug}">Overview</a>'
        )
        old_rows.append(
            f'<tr><td><a href="/docs/{slug}"><code>{slug}</code></a></td>'
            f'<td>{html.escape(meta["desc"])}</td>'
            f'<td><a href="/docs/{slug}">Guide</a> · {extra_link}</td></tr>'
        )
    rails, python = site_groups(crates)
    n = pc.publication_counts_for(crates)
    body = f"""  <article class="post">
    <p class="meta">Docs · {n['guides']} guides · {n['new']} new guides · {pc.DATE}</p>
    <h1>Guides for every port.</h1>
    <p class="sub">Install, quick start, API tables, behaviour, divergences and tests. Every guide is generated from the crate README, so the repo and the site say the same thing.</p>
    <p class="sub" style="font-size:.95rem"><a href="/map">Port map</a> · <a href="/catalog">Unified catalog</a> · <a href="/blog/">How-and-why posts</a> · <a href="https://github.com/Bindles/bindles#rust-ports-rustports">Bindles map</a></p>
{section(rails, "Rails gems · " + str(n['rails']), "rails-gems")}
{section(python, "Python packages · " + str(n['python']), "python-packages")}
    <h2 id="earlier-guides">Earlier guides</h2>
    <div class="table-wrap"><table><thead><tr><th>Package</th><th>What it is</th><th>Links</th></tr></thead><tbody>{"".join(old_rows)}</tbody></table></div>
    <p class="back"><a href="/">Home</a> · <a href="/blog/">All posts</a> · <a href="/map">Port map</a></p>
  </article>"""
    return page_shell("Docs — guides for all Rust ports — Bindles Rust", f"Guides for {n['guides']} Rust ports: Rails gems and Python packages with install, quick start, API, behaviour, limits and tests.", body, active="docs")


def blog_index_page(crates: list[dict], old_blog: dict) -> str:
    old_items = []
    for slug in OLD_BLOG:
        meta = old_blog[slug]
        date = meta["meta"].split("·")[0].strip() if meta["meta"] else "2026-12-11"
        old_items.append(
            f'<li><time datetime="{html.escape(date)}">{html.escape(date)}</time>'
            f'<p><a class="title" href="/blog/{slug}">{html.escape(meta["h1"])}</a></p>'
            f'<p>{html.escape(meta["desc"])}</p></li>'
        )

    def items_html(items):
        out = []
        for c in items:
            label = crate_label(c)
            out.append(
                f'<li><time datetime="{pc.DATE}">{pc.DATE}</time>'
                f'<p><a class="title" href="/blog/{c["name"]}-how-and-why">{html.escape(label)}: how it works, and why</a></p>'
                f'<p>{html.escape(c["description"])} '
                f'<a href="/docs/{c["name"]}">Guide</a> · <a href="{crate_repo_url(c)}">GitHub</a></p></li>'
            )
        return "".join(out)

    rails, python = site_groups(crates)
    n = pc.publication_counts_for(crates)
    body = f"""  <article class="post">
    <p class="meta">Blog · {n['posts']} posts · {n['new']} new how-and-why posts · {pc.DATE}</p>
    <h1>How it works, and why.</h1>
    <p class="sub">The design behind each port: the original package's shape, what the Rust crate keeps, where it stops, and how to use it.</p>
    <p class="sub" style="font-size:.95rem"><a href="/map">Port map</a> · <a href="/catalog">Unified catalog</a> · <a href="/docs/">All guides</a> · <a href="/blog/why-rust-ports">Why port these?</a></p>
    <h2 id="earlier-posts">Earlier posts</h2>
    <ul class="post-list">{"".join(old_items)}</ul>
    <h2 id="rails-gems">Rails gems · {n['rails']} new posts</h2>
    <ul class="post-list">{items_html(rails)}</ul>
    <h2 id="python-packages">Python packages · {n['python']} new posts</h2>
    <ul class="post-list">{items_html(python)}</ul>
    <p class="back"><a href="/">Home</a> · <a href="/docs/">All guides</a> · <a href="/map">Port map</a></p>
  </article>"""
    return page_shell("Blog — how it works, and why — Bindles Rust", f"{n['posts']} posts on the design of the Rust ports: {n['rails']} Rails gems, {n['python']} Python packages and 6 earlier posts, with source, guides and limits.", body, active="blog")


SITE_TEST_JS = """// Every page must exist, have a title, the shared stylesheet and a footer.
import { expect, test } from "bun:test";
import { readdir, readFile } from "node:fs/promises";
import { extname, join, relative } from "node:path";

const publicDir = new URL("../public/", import.meta.url).pathname;
const rel = (path) => relative(publicDir, path).split("\\\\").join("/");

async function walk(dir) {
  const out = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...await walk(path));
    else if (extname(entry.name) === ".html") out.push(path);
  }
  return out.sort();
}

const files = await walk(publicDir);
const pages = files.map(rel);

test("the site has every expected page", () => {
  expect(pages.length).toBe(__PAGES__);
  expect(pages).toContain("map.html");
  expect(pages).toContain("docs/index.html");
  expect(pages).toContain("blog/index.html");
});

for (const page of pages) {
  test(`${page} is a complete page`, async () => {
    const html = await readFile(join(publicDir, page), "utf8");
    expect(html).toContain("<title>");
    expect(html).toContain('href="/style.css"');
    expect(html).toContain('class="site-footer"');
    expect(html).toContain('href="/docs/"');
    expect(html).toContain('href="/map"');
  });
}

test("guides keep their table of contents", async () => {
  const guides = pages.filter((p) => p.startsWith("docs/") && p !== "docs/index.html");
  expect(guides.length).toBe(__GUIDES__);
  for (const page of guides) {
    const html = await readFile(join(publicDir, page), "utf8");
    expect(html).toContain("On this page:");
  }
});

test("the map links every guide and index links every post", async () => {
  const map = await readFile(join(publicDir, "map.html"), "utf8");
  const docsIndex = await readFile(join(publicDir, "docs/index.html"), "utf8");
  const blogIndex = await readFile(join(publicDir, "blog/index.html"), "utf8");
  const guides = pages.filter((p) => p.startsWith("docs/") && p !== "docs/index.html").map((p) => p.slice(5, -5));
  for (const slug of guides) {
    expect(map).toContain(`/docs/${slug}`);
    expect(docsIndex).toContain(`/docs/${slug}`);
  }
  const posts = pages.filter((p) => p.startsWith("blog/") && p !== "blog/index.html").map((p) => p.slice(5, -5));
  expect(posts.length).toBe(__POSTS__);
  for (const slug of posts) expect(blogIndex).toContain(`/blog/${slug}`);
});

test("the unified catalog has one detailed record per port", async () => {
  const catalog = await readFile(join(publicDir, "catalog.html"), "utf8");
  expect((catalog.match(/<h3 id="/g) || []).length).toBe(__CATALOG_RECORDS__);
  expect(catalog).toContain('id="ironauth"');
  expect(catalog).toContain("Pending standalone repositories (__PENDING__)");
  const guides = pages
    .filter((p) => p.startsWith("docs/") && p !== "docs/index.html")
    .map((p) => p.slice(5, -5));
  for (const slug of guides) expect(catalog).toContain(`id="${slug}"`);
});

test("pages stay static and self-contained", async () => {
  for (const page of pages) {
    const html = await readFile(join(publicDir, page), "utf8");
    expect(html).not.toContain("<script");
    expect(html).not.toMatch(/<(?:link|img|script)[^>]+(?:href|src)="http:/);
  }
});
"""


def workload_board(crates: list[dict]) -> str:
    n = pc.publication_counts_for(crates)
    extras = remote_extras(crates)
    workspace_rails = sum(1 for c in crates if c["group"] == "rails")
    rows: list[tuple[str, str, str, str]] = [
        ("GEM-01", "`interactor_rs`", "done", "[Bindles/interactor](https://github.com/Bindles/interactor) — published separately; the workspace `interactor` crate is the core for the board"),
        ("GEM-02", "`wisper_rs`", "done", "[Bindles/wisper](https://github.com/Bindles/wisper) — published separately; the workspace `wisper` crate is the core for the board"),
        ("GEM-03", "`double-entry`", "done", "[Bindles/double-entry](https://github.com/Bindles/double-entry)"),
        ("GEM-04", "`acts-as-list`", "done", "[Bindles/acts-as-list](https://github.com/Bindles/acts-as-list)"),
        ("GEM-05", "`ancestry`", "done", "[Bindles/ancestry](https://github.com/Bindles/ancestry)"),
        ("GEM-06", "`taggable`", "done", "[Bindles/taggable](https://github.com/Bindles/taggable)"),
        ("GEM-07", "`event-store`", "planned", "Not on the current board."),
        ("GEM-08", "`blueprinter`", "done", "[crates/blueprinter](https://github.com/Bindles/rails-ports/tree/main/crates/blueprinter)"),
        ("GEM-09", "`counter-cache`", "done", "[crates/counter-cache](https://github.com/Bindles/rails-ports/tree/main/crates/counter-cache)"),
        ("GEM-10", "`strong-migrations`", "done", "[crates/strong-migrations](https://github.com/Bindles/rails-ports/tree/main/crates/strong-migrations)"),
        ("GEM-11", "`votable`", "planned", "Not on the current board."),
        ("GEM-12", "`hashid`", "done", "[crates/hashid](https://github.com/Bindles/rails-ports/tree/main/crates/hashid) (renamed from `hashids`)"),
        ("GEM-13", "`request-store`", "done", "[crates/request-store](https://github.com/Bindles/rails-ports/tree/main/crates/request-store)"),
        ("GEM-14", "`lograge`", "done", "[crates/lograge](https://github.com/Bindles/rails-ports/tree/main/crates/lograge)"),
        ("GEM-15", "`split`", "planned", "Not on the current board."),
        ("GEM-16", "`inertia`", "planned", "Not on the current board."),
        ("GEM-17", "`email-address`", "done", "[crates/email-address](https://github.com/Bindles/rails-ports/tree/main/crates/email-address)"),
        ("GEM-18", "`meta-tags`", "done", "[crates/meta-tags](https://github.com/Bindles/rails-ports/tree/main/crates/meta-tags)"),
        ("GEM-19", "`turbo-rails`", "done", "[crates/turbo-rails](https://github.com/Bindles/rails-ports/tree/main/crates/turbo-rails)"),
        ("GEM-20", "`accept-language`", "done", "[crates/accept-language](https://github.com/Bindles/rails-ports/tree/main/crates/accept-language)"),
        ("GEM-21", "`ahoy`", "planned", "Not on the current board."),
        ("GEM-22", "`noticed`", "done", "[crates/noticed](https://github.com/Bindles/rails-ports/tree/main/crates/noticed)"),
        ("GEM-23", "`wizard`", "done", "[crates/wizard](https://github.com/Bindles/rails-ports/tree/main/crates/wizard) — Wave 7, ports `wicked`"),
        ("GEM-24", "`cancan`", "done", "[crates/cancan](https://github.com/Bindles/rails-ports/tree/main/crates/cancan)"),
        ("GEM-25", "`ice-cube`", "done", "[crates/ice-cube](https://github.com/Bindles/rails-ports/tree/main/crates/ice-cube)"),
        ("GEM-26", "`fugit`", "done", "[crates/fugit](https://github.com/Bindles/rails-ports/tree/main/crates/fugit)"),
        ("GEM-27", "`business-time`", "planned", "Not on the current board."),
        ("GEM-28", "`groupdate`", "planned", "Not on the current board."),
        ("GEM-29", "`timecop`", "done", "[crates/timecop](https://github.com/Bindles/rails-ports/tree/main/crates/timecop)"),
        ("GEM-30", "`vcr`", "done", "[crates/vcr](https://github.com/Bindles/rails-ports/tree/main/crates/vcr)"),
        ("GEM-31", "`liquid`", "planned", "Not on the current board."),
        ("GEM-32", "`sanitize`", "planned", "Rails HTML sanitizer is not on the current board."),
        ("GEM-33", "`jsonapi`", "planned", "Not on the current board."),
        ("GEM-34", "`html-pipeline`", "planned", "Not on the current board."),
        ("GEM-35", "`terminal-table`", "planned", "Not on the current board."),
        ("GEM-36", "`mime-types`", "planned", "Not on the current board."),
        ("GEM-37", "`rack-attack` fix + adapters", "planned", "Private repository; unchanged."),
        ("GEM-38", "Axum adapter batch", "partial", "Several workspace crates expose their own `axum` feature; a separate adapter batch is not tracked."),
        ("GEM-39", "Iron adapter shims", "planned", "Not tracked on the current board."),
        ("GEM-40", "`larevl-rs` adapters", "blocked", "`Bindles/larevl-rs` returns 404."),
        ("GEM-41", "Site pages and tests", "done", f"The site now has {n['pages']} pages with tests and a link checker."),
        ("GEM-42", "Release and Bindles map", "partial", "Checklist, map README, scorecard and publication docs are updated; crates.io publish waits for owner credentials."),
    ]
    table = "\n".join(
        f"| {card} | {name} | {status} | {detail} |" for card, name, status, detail in rows
    )
    if n["pending"]:
        not_done_repos = f"""Standalone repository creation for the
  {n['pending']} pending standalone repositories ({n['pending_rails']} Rails,
  {n['pending_python']} Python) waits behind GitHub's repository creation limit;
  their source lives in `rails-ports` and all links point there until the
  repositories exist."""
    else:
        not_done_repos = f"""All {n['new']} new port records have live standalone
  repositories on GitHub; their source lives on GitHub and the workspace crates
  also live in `rails-ports`."""
    return f"""# Rails gems to Rust — workload board (original GEM plan)

This was the first 42-card plan for the Rails-to-Rust site. The day-to-day
boards now live in the two workspaces:

- `Bindles/rails-ports/TASKS.md` — **{workspace_rails} Rails workspace crates** plus the
  earlier waves, backlog and delivery logs.
- `Bindles/python-ports/TASKS.md` — **{n['python']} Python catalog crates** with
  their contracts, card briefs and backlog.
- `Bindles/rust-ports/TOP20.md` — the top 20 Rails wave that supplied many of
  the original GEM crates.
- `docs/PUBLICATION.md` in `rails-ports` — every published repository,
  guide and how-and-why post.

Current site totals (16 December 2026): **{n['new']} new port records**
({n['rails']} Rails gems including {len(extras)} extra Rails ports, and {n['python']} Python
packages), plus the {n['earlier']} earlier Rust ports and the Go auth port; **{n['guides']} guides**
(including the earlier guides), **{n['posts']} posts**, **{n['pages']} pages** and
**{n['new']} source archives**.

## Original GEM cards mapped to the current work

Of the 42 original cards, 24 are done, 2 are partial (GEM-38 and GEM-42), 1 is
blocked (GEM-40) and 15 remain planned. The six Wave 2 crates were published
first; the later crates landed in the `rails-ports` catalog under their final
crate names and have guides, how-and-why posts and source archives on this
site.

| Card | Original target | Status | Where it lives now |
|---|---|---|---|
{table}

## Ground rules kept from this plan

1. Contracts first: types, operations, error cases and tests are written down
   before or with the code (`docs/CONTRACTS.md` in each workspace).
2. One card owns its exact paths; shared files are updated by the integrator.
3. Flat waves of at most six cards, each file-disjoint.
4. Definition of done: source, doc comments with a runnable doctest,
   integration tests, README with install and limits, and offline fmt, clippy
   (`-D warnings`), test and doc checks.
5. No silent weakening: failures are fixed, not hidden.

## What is not done

- No crate is published to crates.io. {not_done_repos}
- Separate Axum, Iron and `larevl-rs` adapter crates are not part of the current
  board; web-aware crates expose their own optional `axum` feature.
- `Bindles/rack-attack` remains private and unchanged.
- The 15 planned GEM cards above are still open and can be scheduled later.
"""


def site_readme(crates: list[dict]) -> str:
    n = pc.publication_counts_for(crates)
    catalog_intro = (
        "The single detailed list of every port, pending stragglers included, is the unified catalog"
        if n["pending"]
        else "The single detailed list of every port is the unified catalog"
    )
    if n["pending"]:
        repo_status = f"""{n['live_rails']} of {n['rails']} Rails ports and {n['live_python']} of
{n['python']} Python ports have live standalone repositories; the other
{n['pending']} are queued behind GitHub's repository limit and listed in
`docs/PUBLICATION.md`. Every crate has a README, guide, how-and-why post and
source archive, and links use the workspace source when a standalone repository
is still pending."""
        catalog_row_note = "pending stragglers, "
    else:
        repo_status = f"""All {n['rails']} Rails ports and {n['python']} Python ports have live
standalone repositories. Every crate has a README, guide, how-and-why post and
source archive, and links go to the standalone GitHub repositories."""
        catalog_row_note = ""
    return f"""# Bindles Rust ports — website

[![CI](https://github.com/Bindles/rust-ports/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Bindles/rust-ports/actions/workflows/ci.yml)

The public site for {n['crates']} Rust ports: {n['rails']} Rails gems, {n['python']} Python packages, {n['earlier']}
earlier crates (`active-job`, `toggles`, `inbound-email`, `fictory`, `iron`) and one
Go authentication port (`ironauth`). Static HTML and CSS only. No build step,
no JavaScript, no tracking, no external assets, no client-side routing.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

The original GEM workload plan and its mapping to the current boards live in
[WORKLOAD.md](WORKLOAD.md). {catalog_intro}: <{pc.SITE_URL}/catalog>
(also linked from the map, docs index and blog index).

## Live site

<https://bindles-rust-ports-7k5h3q.freebuff.site>

The earlier copies, <https://rust-ports-bnb0zs.freebuff.site> and
<https://bindles-rust-ports-qr8ppo.freebuff.site>, remain online with the
older pages. The current site includes all earlier pages plus the new map,
{n['guides']} guides, {n['posts']} how-and-why posts and {n['new']} source archives.
{repo_status}

## Pages

| Path | Page |
|---|---|
| `/` | Landing page: the full set, count cards, all {n['new']} new crates, earlier ports, choices, install. |
| `/map` | Port map: {n['crates']} crates and ironauth with status and links to source, guide and post. |
| `/catalog` | Unified catalog: all {n['crates'] + 1} ports on one list with detailed records, {catalog_row_note}manifest metadata, tests and docs. |
| `/docs/` | Guide index: {n['guides']} guides, grouped by Rails, Python and earlier ports. |
| `/docs/<crate>` | Full guide generated from the crate README: install to tests. {n['new']} new pages. |
| `/docs/active-job`, `/docs/toggles`, `/docs/inbound-email`, `/docs/fictory`, `/docs/iron` | Earlier guides, including the framework guide for iron. |
| `/blog/` | Post index: {n['posts']} posts. |
| `/blog/<crate>-how-and-why` | How-and-why post for each new crate. {n['new']} new pages. |
| `/blog/rust-ports-launch` and the other five earlier posts | Earlier writing, kept as written. |
| `/active-job`, `/toggles`, `/inbound-email`, `/fictory` | Earlier product pages. |
| `/packages/<repo>.tar.gz.base64.txt` | Base64 source archive for each of the {n['new']} new crate ports (standalone repositories and workspace crates in `rails-ports`; used by GitHub sync workflows). |
| `/packages/site-repo.tar.gz.base64.txt` | Archive used to sync this repository after publication. |
| `/packages/bindles-repo.tar.gz.base64.txt` | Archive used to sync the map README, release checklist and scorecard. |

{n['pages']} HTML pages. Every page links to the docs index, the map and the footer.
Every guide has an “On this page” table of contents. Every page is static and
self-contained.

## Run it

There is no dev server and no build. Open a file, or serve the folder:

```sh
cd public
python -m http.server 8000
```

Then open <http://127.0.0.1:8000>. Absolute paths (`/style.css`) need a server;
a direct `file://` open will miss the stylesheet.

## Checks

```sh
bun test
bun check-links.mjs
```

`bun test` walks every HTML page and checks each one for:

- a `<title>`;
- the shared `/style.css`;
- a `site-footer`;
- a `/docs/` link and a `/map` link;
- no `<script>` tag and no external stylesheet or image;
- guides include an “On this page” table of contents ({n['guides']} guides);
- the map and docs index link every guide, and the blog index links every post;
- the site has all {n['pages']} expected pages.

`check-links.mjs` walks `public/`, reads every `href` and `src`, and fails on a
missing internal page, anchor target or asset. External links are not fetched.
CI runs both on every push to `main` and on every pull request.

## Deploy

The site is hosted on Freebuff Sites. Site name `bindles-rust-ports`, site ID
`{SITE_ID}`. `deploy.json` names the entrypoint and the asset directory:

```json
{{
  "entrypoint": "worker.js",
  "compatibilityDate": "2026-12-11",
  "modules": [{{ "name": "worker.js", "type": "esm", "path": "./worker.js" }}],
  "assetsDirectory": "./public"
}}
```

`worker.js` falls back to `index.html` for a page that is not in `public/`.

After a change:

1. Run `bun test` and `bun check-links.mjs`.
2. Commit and push `main`.
3. Deploy the same commit to production.
4. Open the changed page on the live URL and check it at 1280 px and 390 px.

## Structure

```text
public/
  index.html              landing
  map.html                full map
  active-job.html         earlier product pages
  toggles.html
  inbound-email.html
  fictory.html
  style.css               one stylesheet, all pages
  favicon.svg
  packages/               base64 source archives (.tar.gz.base64.txt)
  blog/
    index.html
    *.html                one file per post
  docs/
    index.html
    *.html                one file per guide
tests/site.test.mjs
check-links.mjs
deploy.json
worker.js
.github/workflows/ci.yml
```

## Editing rules

- **One change, one page.** Do not reformat another page in the same commit.
- **Match the head.** Copy the `<head>` from a sibling page, then change the
  title and description.
- **Escape code.** `<` is `&lt;`, `>` is `&gt;`, `&` is `&amp;`.
- **No external requests.** No CDN font, no analytics, no image host. A page
  must work offline after the first load.
- **No JavaScript.** If an interaction needs JS, it does not belong here yet.
- **Keep the footer.** It carries the license and the docs link.
- **Update the lists.** A new page needs a link from `/map`, the section index
  (`/blog/` or `/docs/`) and the page tests.

## Limits

- Hand-written HTML. A shared header change touches every page.
- No RSS feed and no sitemap.
- No search, comments or translated pages.
- The site describes the crates; it does not serve their APIs.
- Nothing is published on crates.io yet; the text archives under `/packages/`
  are base64-encoded tarballs of the exact standalone repository trees.

## License

MIT. See [LICENSE](LICENSE). The content is © 2026 Bindles.
"""


def _extra_remote_metadata(name: str) -> dict:
    data = json.loads((pc.ROOT / "tools" / "remote_ports_metadata.json").read_text())
    if name not in data:
        raise KeyError(f"remote_ports_metadata.json has no entry for {name}")
    return data[name]


def _clean_extra_readme(text: str) -> str:
    text = re.sub(r"^\[!\[CI\][^\n]*\n+", "", text, count=1, flags=re.M)
    text = re.sub(r"\nOnline:.*?(?=\n## )", "", text, count=1, flags=re.S)
    return text.strip() + "\n"


def _extra_readme_parts(rec: dict) -> tuple[dict, str, list[dict]]:
    meta = _extra_remote_metadata(rec["name"])
    path = pc.ROOT / "remote-ports" / meta["source_repo"] / "README.md"
    md = _clean_extra_readme(path.read_text())
    chunks = re.split(r"(?m)^## (.+)$", md)
    intro_md = re.sub(r"(?m)^# [^\n]*\n+", "", chunks[0], count=1).strip()
    sections = [
        {"heading": chunks[i].strip(), "md": chunks[i + 1].strip()}
        for i in range(1, len(chunks), 2)
    ]
    return meta, intro_md, sections


def _extra_archive_url(rec: dict) -> str:
    return f"{pc.GITHUB_ORG}/{rec['repo']}/archive/refs/heads/main.tar.gz"


def extra_doc_page(rec: dict) -> str:
    meta = _extra_remote_metadata(rec["name"])
    path = pc.ROOT / "remote-ports" / meta["source_repo"] / "README.md"
    md = _clean_extra_readme(path.read_text())
    body_html, _ = pc.render_blocks(md, repo_for_links=rec["repo"])
    name = rec["name"]
    label = rec.get("label", name)
    desc = rec["description"]
    kind = "Rails gem port"
    source = rec["source_url"]
    archive = _extra_archive_url(rec)
    title = f"{label} guide — {kind.lower()} — Bindles Rust"
    body = f"""  <article class="post">
    <p class="meta">Guide · {html.escape(label)} {meta['version']} · MIT · MSRV {meta['msrv']} · {kind}</p>
    <h1>{html.escape(label)}</h1>
    <p class="sub">{html.escape(desc)}</p>
    <p class="sub" style="font-size:.95rem">
      <a href="{source}">GitHub</a> ·
      <a href="{rec['readme_url']}">README</a> ·
      <a href="{rec['blog_url']}">How and why</a> ·
      <a href="{archive}">Source archive</a> ·
      <a href="/map">Map</a>
    </p>
    {toc_html(body_html)}
{body_html}
    <p class="back"><a href="/docs/">← All guides</a> · <a href="/map">Port map</a> · <a href="{source}">Source on GitHub</a></p>
  </article>"""
    return page_shell(title, desc, body, active="docs", github=source)


def extra_blog_page(rec: dict) -> str:
    meta, intro_md, sections = _extra_readme_parts(rec)
    name = rec["name"]
    label = rec.get("label", name)
    desc = rec["description"]
    kind = "Rails gem port"
    archive = _extra_archive_url(rec)
    quick = next((sec for sec in sections if sec["heading"].lower() == "quick start"), None)
    selected = [
        sec for sec in sections
        if sec["heading"].lower() not in {"install", "quick start", "api", "tests", "license"}
    ]
    parts = [
        "## Why it exists",
        "",
        f"{desc} This port follows the original package's shape in Rust, keeps the API "
        "typed, and writes every divergence in the full guide.",
        "",
    ]
    if quick is not None:
        parts.extend(["## Quick start", "", quick["md"], ""])
    for sec in selected:
        parts.extend([f"## {sec['heading']}", "", sec["md"], ""])
    parts.extend([
        "## Where to go next",
        "",
        f"Read the [{label} guide]({rec['docs_url']}) for install steps, the API table and tests. "
        f"Browse the [port map]({PROD_URL}/map), the [source on GitHub]({rec['source_url']}), "
        f"or the [source archive]({archive}).",
        "",
    ])
    intro_html, _ = pc.render_blocks(intro_md, repo_for_links=rec["repo"])
    rest_html, _ = pc.render_blocks("\n".join(parts), repo_for_links=rec["repo"])
    ports_html = next(
        (item["ports_html"] for item in pc.EXTRA_REMOTE_CRATES if item["name"] == name),
        desc,
    )
    body_html = f"{intro_html}\n<p><strong>Ports:</strong> {ports_html}</p>\n{rest_html}"
    words = len(re.sub(r"<[^>]+>", " ", body_html).split())
    read_time = max(2, round(words / 180))
    title = f"{label}: how it works, and why — Bindles Rust"
    body = f"""  <article class="post">
    <p class="meta">{pc.DATE} · {read_time} min read · {kind}</p>
    <h1>{html.escape(label)}: how it works, and why</h1>
    <p class="sub">{html.escape(desc)}</p>
{body_html}
    <p class="back"><a href="/blog/">← All posts</a> · <a href="/docs/{name}">Read the {html.escape(label)} guide</a> · <a href="{rec['source_url']}">Source on GitHub</a></p>
  </article>"""
    return page_shell(title, desc, body, active="blog", github=rec["source_url"])


def build_site(crates: list[dict], archives: list[Path]) -> Path:
    site_repo = OUT / "site-repo"
    reset_dir(site_repo)
    shutil.copytree(REF_SITE, site_repo, ignore=shutil.ignore_patterns(".git"), dirs_exist_ok=True)
    public = site_repo / "public"
    catalog_records = uc.collect(REF_SITE)
    iron_record = next(r for r in catalog_records if r["name"] == "iron")
    extra_records = [r for r in catalog_records if r["is_extra_remote"]]
    write_text(public / "docs" / "iron.html", iron_guide_page(iron_record))
    for rec in extra_records:
        write_text(public / "docs" / f"{rec['name']}.html", extra_doc_page(rec))
        write_text(public / "blog" / f"{rec['name']}-how-and-why.html", extra_blog_page(rec))
    old_docs = {slug: old_page_meta(public / "docs" / f"{slug}.html") for slug in EARLIER_GUIDE_SLUGS}
    old_blog = {slug: old_page_meta(public / "blog" / f"{slug}.html") for slug in OLD_BLOG}

    packages = public / "packages"
    packages.mkdir(exist_ok=True)
    expected_archives = (
        {c["repo"] for c in crates}
        | {c["repo"] for c in remote_extras(crates)}
        | {"site-repo", "bindles-repo"}
    )
    for path in packages.glob("*.tar.gz.base64.txt"):
        stem = path.name.removesuffix(".tar.gz.base64.txt")
        if stem not in expected_archives:
            path.unlink()
    for archive in archives:
        write_text(packages / f"{archive.name}.base64.txt", base64.b64encode(archive.read_bytes()).decode("ascii") + "\n")

    for crate in crates:
        write_text(public / "docs" / f"{crate['name']}.html", doc_page(crate))
        write_text(public / "blog" / f"{crate['name']}-how-and-why.html", blog_page(crate))
    write_text(public / "map.html", map_page(crates))
    write_text(public / "catalog.html", catalog_page(crates))
    write_text(public / "index.html", landing_page(crates))
    write_text(public / "docs" / "index.html", docs_index_page(crates, old_docs))
    write_text(public / "blog" / "index.html", blog_index_page(crates, old_blog))

    # Keep every earlier hand-written page, with the map link added to its nav.
    overwritten = {
        "index.html", "map.html", "catalog.html", "docs/index.html", "blog/index.html",
        "docs/iron.html",
        *{"docs/" + c["name"] + ".html" for c in crates},
        *{"blog/" + c["name"] + "-how-and-why.html" for c in crates},
        *{"docs/" + r["name"] + ".html" for r in extra_records},
        *{"blog/" + r["name"] + "-how-and-why.html" for r in extra_records},
    }
    for path in public.rglob("*.html"):
        rel = path.relative_to(public).as_posix()
        if rel in overwritten:
            continue
        text = path.read_text()
        if '<a href="/map">' not in text:
            text = text.replace('<a href="/blog/">', '<a href="/map">Map</a>\n      <a href="/blog/">', 1)
            path.write_text(text)

    n = pc.publication_counts_for(crates)
    test_js = (
        SITE_TEST_JS.replace("__PAGES__", str(n["pages"]))
        .replace("__GUIDES__", str(n["guides"]))
        .replace("__POSTS__", str(n["posts"]))
        .replace("__CATALOG_RECORDS__", str(n["crates"] + 1))
        .replace("__PENDING__", str(n["pending_rails"] + n["pending_python"]))
    )
    write_text(site_repo / "tests/site.test.mjs", test_js)
    check_links = (REF_SITE / "check-links.mjs").read_text()
    old_refs = 'const refs = [...html.matchAll(/(?:href|src)="([^"]+)"/g)].map((m) => m[1]);'
    new_refs = 'const refs = [...html.matchAll(/<[a-zA-Z][^>]*?\\s(?:href|src)="([^"]+)"/g)].map((m) => m[1]);'
    if old_refs in check_links:
        check_links = check_links.replace(old_refs, new_refs, 1)
    elif new_refs not in check_links:
        raise ValueError("check-links refs pattern changed")
    write_text(site_repo / "check-links.mjs", check_links)
    write_text(site_repo / "README.md", site_readme(crates))
    write_text(site_repo / "WORKLOAD.md", workload_board(crates))
    # Source archive list is ready; the map/site repo sync tarballs are added by build_all.
    return site_repo


# ------------------------------- bindles map -------------------------------

def build_bindles(crates: list[dict]) -> Path:
    bindles = OUT / "bindles-repo"
    reset_dir(bindles)
    shutil.copytree(REF_BINDLES, bindles, ignore=shutil.ignore_patterns(".git"), dirs_exist_ok=True)
    readme_path = bindles / "README.md"
    readme = readme_path.read_text()
    readme = readme.replace(
        "2,088 tests and doc examples pass on CI.",
        "Tests and doc examples cover the framework, ORM, auth, jobs and admin "
        "(the README records 3,971 tests and doc examples in 145 suites on 2026-12-14).",
    )
    rails, python = site_groups(crates)
    n = pc.publication_counts_for(crates)

    def rows(items):
        out = []
        for c in items:
            label = crate_label(c)
            url = crate_repo_url(c)
            readme_link = crate_readme_url(c)
            out.append(
                f"| [{label}]({url}) | 0.1.0 | {c['description']} | "
                f"[README]({readme_link}) · [docs]({pc.docs_url(c['name'])}) · "
                f"[how and why]({pc.blog_url(c['name'])}) |"
            )
        return "\n".join(out)

    live_rails_repos = n["live_rails"]
    tree_rails = len(rails) - live_rails_repos
    live_python = n["live_python"]
    pending_python = n["pending_python"]
    pending_workspace_rails = tree_rails
    tagged_repos = live_rails_repos + live_python + n["earlier"] + 1 + 1
    layout_sentence = (
        "Each crate is a standalone repository."
        if tree_rails == 0
        else f"{live_rails_repos} Rails crates have live standalone repositories; {tree_rails} Rails crates live in `rails-ports` under `crates/` until their standalone repositories are created."
    )
    pending_note = ""
    if pending_python or tree_rails:
        pieces = []
        if pending_python:
            pieces.append(
                f"the other {pending_python} Python standalone repositories await GitHub's limit of 10 new repositories per UTC hour (see `docs/PUBLICATION.md` in `rails-ports`)"
            )
        if tree_rails:
            pieces.append(f"{pending_workspace_rails} Rails crates live in `rails-ports` under `crates/`")
        joined = "; and ".join(pieces)
        pending_note = " " + joined[0].upper() + joined[1:] + "."

    catalog_records = uc.collect(REF_SITE)
    earlier_lines = []
    for rec in [r for r in catalog_records if r["is_earlier"]]:
        links = [f"[README]({rec['readme_url']})"]
        if rec["docs_url"]:
            links.append(f"[guide]({rec['docs_url']})")
        if rec["overview_url"]:
            links.append(f"[overview]({rec['overview_url']})")
        if rec["blog_url"]:
            links.append(f"[how and why]({rec['blog_url']})")
        earlier_lines.append(
            f"| [{rec['label']}]({rec['repo_url']}) | {rec['version'] or '—'} | "
            f"{rec['description']} | {' · '.join(links)} |"
        )
    earlier_lines.append(
        f"| [rust-ports](https://github.com/Bindles/rust-ports) | — | The site: landing page, port map, {n['guides']} guides, {n['posts']} posts, tests and CI. | [live site]({PROD_URL}) · [map]({PROD_URL}/map) · [docs]({PROD_URL}/docs/) |"
    )
    earlier_table = "\n".join(earlier_lines)

    new_section = f"""## Rust ports (#rustports)

Tag: `#rustports`. This section belongs to the map (`bindles#map`). Rails and
Python shapes, rebuilt as small Rust crates, with a README, MIT license, tests,
CI, a full docs guide, a how-and-why post and a map entry. {layout_sentence}

Site: <{PROD_URL}> · [port map]({PROD_URL}/map) ·
[unified catalog]({PROD_URL}/catalog) ·
[catalog Markdown](https://github.com/Bindles/rails-ports/blob/main/docs/PORT_CATALOG.md) ·
[docs]({PROD_URL}/docs/) · [blog]({PROD_URL}/blog/) · [Bindles map]({PROD_URL}/map).

### Earlier ports

| Project | Version | What it is | Links |
|---|---|---|---|
{earlier_table}

Blog posts: [the first finished set]({PROD_URL}/blog/rust-ports-launch),
[why port Rails gems]({PROD_URL}/blog/why-rust-ports),
[Sidekiq's wire format]({PROD_URL}/blog/sidekiq-wire-format),
[toggles]({PROD_URL}/blog/flags-without-a-service),
[inbound-email]({PROD_URL}/blog/webhook-to-inbox),
[the Go auth port]({PROD_URL}/blog/go-auth-port), plus the {n['new']} new
how-and-why posts listed below.

### Rails gems — {n['rails']} new ports

| Project | Version | What it is | Links |
|---|---|---|---|
{rows(rails)}

### Python packages — {n['python']} new ports

| Project | Version | What it is | Links |
|---|---|---|---|
{rows(python)}

The {tagged_repos} repositories carry the `rustports` topic:
the {live_rails_repos} Rails crate repositories, the {live_python} live Python
crate repositories, the {n['earlier']} earlier Rust repositories, `ironauth` and
`rust-ports`. Each
crate has tests and CI, and each README, guide and post links back to this
section.{pending_note}

**Not on crates.io yet.** The install docs use git dependencies. The metadata
is ready, and the publish steps are in the [release checklist](RELEASE.md):
name checks, one dry run per crate, publish order, the version-dependency
switch and the map and site updates.

"""
    pattern = re.compile(r"## Rust ports \(#rustports\)\n.*?(?=^## Websites and writing)", re.S | re.M)
    if not pattern.search(readme):
        raise ValueError("bindles README: Rust ports section not found")
    readme = pattern.sub(lambda _m: new_section, readme, count=1)
    readme_path.write_text(readme)

    # Release checklist: regenerate the catalog repositories and the extra Rails ports.
    release_path = bindles / "RELEASE.md"
    release = release_path.read_text()
    catalogue_live = sum(1 for c in crates if pc.crate_live(c))
    catalogue_pending = len(crates) - catalogue_live
    catalogue_rails = sum(1 for c in crates if c["group"] == "rails")
    catalogue_python = sum(1 for c in crates if c["group"] == "python")
    if catalogue_pending:
        catalogue_status = (
            f"{catalogue_live} standalone repositories are live and {catalogue_pending} are pending GitHub's repository "
            "creation limit; pending entries link their workspace source below."
        )
    else:
        catalogue_status = f"All {catalogue_live} standalone repositories are live."
    main_lines = [
        f"## Publication crate repositories ({len(crates)})",
        "",
        f"The {catalogue_rails} Rails gems and {catalogue_python} Python packages in the publication catalog",
        f"are each a single-crate repository. {catalogue_status} All are",
        "0.1.0, none has `publish = false`, and each README and guide installs from git",
        "until a crates.io release. Publish `inflector` before `friendly-id`, and",
        "`markupsafe` before `markdown`; replace the git dependency with a version",
        "dependency at that point. The source archives on",
        f"<{PROD_URL}/packages/> match the repository contents.",
        "",
        "| Order | Crate | Repository | Version now | Notes |",
        "|---|---|---|---|---|",
    ]
    for c in crates:
        crate_name = c["name"]
        full_name = pc.repo_url(crate_name)
        if pc.crate_live(c):
            repo_cell = f"[{full_name}]({full_name})"
            note = "Independent. No path dependencies."
        else:
            source = crate_repo_url(c)
            repo_cell = f"[workspace source]({source}) (pending; target `{full_name}`)"
            note = "Workspace crate; standalone repository pending GitHub limit."
        order = 1
        if crate_name == "friendly-id":
            order = 2
            if pc.crate_live(c):
                note = "Publish `inflector` first; git dependency becomes a version pin."
            else:
                note += " Publish `inflector` first."
        elif crate_name == "markdown":
            order = 2
            if pc.crate_live(c):
                note = "Publish `markupsafe` first; git dependency becomes a version pin."
            else:
                note += " Publish `markupsafe` first."
        elif c["group"] == "python" and "serde_json" in (c["manifest"].get("dependencies") or {}):
            serde_note = "Uses `serde_json` from crates.io."
            note = (
                f"Independent. {serde_note}"
                if pc.crate_live(c)
                else f"Workspace crate; standalone repository pending GitHub limit. {serde_note}"
            )
        main_lines.append(
            f"| {order} | `{crate_name}` | {repo_cell} | {c['version']} | {note} |"
        )
    main_section = "\n".join(main_lines) + "\n\n"
    main_pattern = re.compile(
        r"## (?:New standalone crates|Publication crate repositories) \(\d+\)\n.*?(?=## Additional Rails ports \(\d+\)\n)",
        re.S,
    )
    if main_pattern.search(release):
        release = main_pattern.sub(lambda _m: main_section, release, count=1)
    else:
        extra_marker = "## Additional Rails ports"
        if extra_marker in release:
            release = release.replace(extra_marker, main_section + extra_marker, 1)
        else:
            marker = "## Before the first release (once)"
            if marker in release:
                release = release.replace(marker, main_section + marker, 1)
            else:
                release = release.rstrip() + "\n\n" + main_section
    extras = remote_extras(crates)
    standalone_extras = [c for c in extras if pc.crate_live(c)]
    workspace_extras = [c for c in extras if not pc.crate_live(c)]
    extra_lines = [
        f"## Additional Rails ports ({len(extras)})",
        "",
        "These Rails ports share the same site, map and documentation set. They",
        "stay at 0.1.0 and install from git until a later crates.io release.",
        "",
        f"### Standalone Rails repositories ({len(standalone_extras)})",
        "",
        "| Crate | Repository | Version now | Notes |",
        "|---|---|---|---|",
    ]
    for c in standalone_extras:
        url = crate_repo_url(c)
        extra_lines.append(
            f"| `{c['label']}` | [{url}]({url}) | 0.1.0 | Single-crate repository, independent. |"
        )
    if workspace_extras:
        extra_lines.extend([
            "",
            f"### Top-20 Rails workspace crates ({len(workspace_extras)})",
            "",
            "These crates live in the `rails-ports` workspace under `crates/<name>` with",
            "README, tests, guide, how-and-why post and source archive. Standalone",
            "repositories are pending GitHub's repository creation limit.",
            "",
            "| Crate | Source | Version now | Notes |",
            "|---|---|---|---|",
        ])
        for c in workspace_extras:
            url = crate_repo_url(c)
            extra_lines.append(
                f"| `{c['name']}` | [{url}]({url}) | 0.1.0 | Workspace crate in `rails-ports`; standalone repository pending. |"
            )
    extra_lines.extend([
        "",
        f"Each crate has a README, tests, CI or workspace tests, a guide, a how-and-why",
        f"post and a source archive on <{PROD_URL}/packages/>. "
        + (
            "Every port, pending straggler included, is also on the unified detailed catalog:\n"
            if workspace_extras or n["pending"]
            else "Every port is also on the unified detailed catalog:\n"
        )
        + f"<{PROD_URL}/catalog> and\n"
        f"<https://github.com/Bindles/rails-ports/blob/main/docs/PORT_CATALOG.md>.",
        "",
    ])
    extra_section = "\n".join(extra_lines) + "\n"
    erpattern = re.compile(
        r"## Additional Rails ports \(\d+\)\n.*?(?=## Before the first release \(once\))",
        re.S,
    )
    if erpattern.search(release):
        release = erpattern.sub(lambda _m: extra_section, release, count=1)
    else:
        rmarker = "## Before the first release (once)"
        if rmarker in release:
            release = release.replace(rmarker, extra_section + rmarker, 1)
        else:
            release = release.rstrip() + "\n\n" + extra_section
    release_path.write_text(release)

    # Quality scorecard: record this pass.
    quality_path = bindles / "QUALITY.md"
    quality = quality_path.read_text()
    quality = re.sub(
        r"1\. \*\*`iron` and `ironauth` have no live site\.\*\*.*?points to each\.",
        "1. **`iron` and `ironauth` score 75 because the scorecard only counts GitHub "
        "Pages.** Both are live servers with their own sites (`iron.freebuff.site` and "
        "`ironauth.freebuff.site`); the 25-point check does not see those domains.",
        quality,
        count=1,
        flags=re.S,
    )
    if n["pending"]:
        quality_repos = f"""{n['live_rails']} Rails ports and
  {n['live_python']} Python ports have live standalone repositories; the other
  {n['pending_rails'] + n['pending_python']} standalone repositories await
  GitHub's repository creation limit and link their workspace source."""
        quality_catalog = "including every pending straggler, "
    else:
        quality_repos = f"""All {n['rails']} Rails ports and {n['python']} Python ports
  have live standalone repositories."""
        quality_catalog = ""
    note = f"""- **Publication pass (16 December 2026)**: {n['new']} newly documented Rust
  ports ({n['rails']} Rails gems including {len(extras)} extra Rails ports, and {n['python']}
  Python packages), plus the {n['earlier']} earlier Rust ports and the Go auth port,
  with README, guide, map entry, archive and a how-and-why post where one exists.
  {quality_repos} Live
  standalone repositories carry MIT licenses and CI/sync workflows (see
  `docs/PUBLICATION.md` in the `rails-ports` workspace). All {n['crates'] + 1} ports
  {quality_catalog}are on the unified catalog
  (`docs/PORT_CATALOG.md` and {PROD_URL}/catalog). The `rust-ports` site has
  {n['pages']} pages including `/map` and `/catalog`, and the README map has a row
  for every crate plus the site. Name overlaps with unrelated newer repos use
  `wisper-rs`, `interactor-rs`, `dotenv-rs` and `jbuilder-rs`.
"""
    qpattern = re.compile(r"- \*\*Publication pass \(16 December 2026\)\*\*:.*?(?=\n\n|\Z)", re.S)
    if qpattern.search(quality):
        quality = qpattern.sub(lambda _m: note.rstrip("\n"), quality, count=1)
    else:
        marker = "## The five biggest gaps, in order"
        if marker in quality:
            quality = quality.replace(marker, note + "\n" + marker, 1)
        else:
            quality = quality.rstrip() + "\n\n" + note
    quality_path.write_text(quality)
    return bindles


# ------------------------------- deployment ---------------------------------

def build_deploy(site_repo: Path, bindles: Path):
    deploy = OUT / "deploy"
    reset_dir(deploy)
    # Bindles tarball first so the site repo archive can include it.
    bindles_archive = OUT / "bindles-repo.tar.gz"
    tmp_bindles = OUT / "bindles-tar"
    reset_dir(tmp_bindles)
    for name in ("README.md", "RELEASE.md", "QUALITY.md"):
        shutil.copy2(bindles / name, tmp_bindles / name)
    make_tarball(tmp_bindles, bindles_archive)
    write_text(
        site_repo / "public/packages/bindles-repo.tar.gz.base64.txt",
        base64.b64encode(bindles_archive.read_bytes()).decode("ascii") + "\n",
    )

    # Site repo archive (no self archive; keeps crate + bindles archives as text).
    site_archive = OUT / "site-repo.tar.gz"
    make_tarball(site_repo, site_archive, exclude={"public/packages/site-repo.tar.gz.base64.txt"})

    # Deploy assets = site repo public + the self archive for the repo sync workflow.
    shutil.copytree(site_repo / "public", deploy / "public")
    write_text(
        deploy / "public/packages/site-repo.tar.gz.base64.txt",
        base64.b64encode(site_archive.read_bytes()).decode("ascii") + "\n",
    )
    for name in ("deploy.json", "worker.js"):
        shutil.copy2(site_repo / name, deploy / name)
    # Ensure the deploy manifest points at the copied public folder.
    manifest = json.loads((deploy / "deploy.json").read_text())
    manifest["assetsDirectory"] = "./public"
    write_text(deploy / "deploy.json", json.dumps(manifest, indent=2) + "\n")
    return deploy


def build_publication_manifest(crates: list[dict], manifest: list[dict]):
    data = {
        "site_id": SITE_ID,
        "site_name": "bindles-rust-ports",
        "production_url": PROD_URL,
        "preview_url": PREVIEW_URL,
        "site_repo_archive": f"{PROD_URL}/packages/site-repo.tar.gz.base64.txt",
        "bindles_repo_archive": f"{PROD_URL}/packages/bindles-repo.tar.gz.base64.txt",
        "crates": [
            {
                "name": c["name"],
                "group": c["group"],
                "repo": c["repo"],
                "repo_url": pc.repo_url(c["name"]),
                "docs_url": pc.docs_url(c["name"]),
                "blog_url": pc.blog_url(c["name"]),
                "archive_url": pc.archive_url(c["name"]),
                "description": c["description"],
            }
            for c in crates
        ],
        "repos": manifest,
    }
    write_text(OUT / "publication-manifest.json", json.dumps(data, indent=2) + "\n")


def main():
    reset_dir(OUT)
    ensure_refs()
    all_crates = pc.load_crates(include_top20=True)
    crates = [c for c in all_crates if pc.is_built_crate(c["name"], c["group"])]
    pending_crates = [c for c in all_crates if not pc.is_built_crate(c["name"], c["group"])]
    manifest = build_repos(crates)
    build_pending_archives(pending_crates)
    build_verify_workspace(crates)
    archives = [OUT / "archives" / f"{c['repo']}.tar.gz" for c in all_crates]
    archives += build_remote_extra_archives()
    site_repo = build_site(all_crates, archives)
    bindles = build_bindles(all_crates)
    deploy = build_deploy(site_repo, bindles)
    build_publication_manifest(crates, manifest)
    print(f"crates: {len(crates)}")
    print(f"repos: {len(manifest)}")
    print(f"site-repo: {site_repo}")
    print(f"deploy: {deploy}")
    print(f"archives: {len(archives)} + site/bindles archives")


if __name__ == "__main__":
    main()
