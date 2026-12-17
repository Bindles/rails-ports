#!/usr/bin/env python3
"""Shared metadata, README adaptation and Markdown rendering for the ports publication."""
from __future__ import annotations

import html
import json
import re
import tomllib
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_REF_SITE = Path("/tmp/ref-rust-ports")
SITE_URL = "https://bindles-rust-ports-7k5h3q.freebuff.site"
GITHUB_ORG = "https://github.com/Bindles"
MAP_URL = f"{GITHUB_ORG}/bindles#rust-ports-rustports"
MAP_ANCHOR_URL = MAP_URL
DATE = "2026-12-16"

REPO_OVERRIDES = {
    "wisper": "wisper-rs",
    "interactor": "interactor-rs",
    "dotenv": "dotenv-rs",
    "jbuilder": "jbuilder-rs",
}

EARLIER_RUST_PORTS = 5
GO_AUTH_PORTS = 1
EARLIER_BLOG_POSTS = 6

TOPICS = {
    "rails": ["rustports", "rails", "ruby", "rust"],
    "python": ["rustports", "python", "rust", "port"],
}

LIVE_PYTHON_REPOS = (
    "babel",
    "base58",
    "bleach",
    "cachetools",
    "configparser",
    "croniter",
    "dateutil",
    "deepdiff",
    "dotenv",
    "feedparser",
    "fernet",
    "filelock",
    "glom",
    "humanize",
    "inflect",
    "isodate",
    "itsdangerous",
    "jsonpatch",
    "jsonpointer",
    "jsonschema",
    "jwt",
    "markdown",
    "markupsafe",
    "more-itertools",
    "nanoid",
    "num2words",
    "passlib",
    "pyotp",
    "pyphen",
    "requests",
    "schedule",
    "semver-lite",
    "shortuuid",
    "slugify",
    "tabulate",
    "tenacity",
    "titlecase",
    "transitions",
    "werkzeug",
)

# Top-20 Rails ports live in the rails-ports workspace and the shared site.
# Live members have standalone repositories; the rest stay site-only extras
# with rails-ports source links until their repositories are created.
TOP20_RAILS_CRATES = {
    "omniauth",
    "doorkeeper",
    "jbuilder",
    "httparty",
    "carrierwave",
    "public-activity",
    "enumerize",
    "view-component",
    "rack-cors",
    "impressionist",
    "useragent",
    "noticed",
    "lograge",
    "meta-tags",
    "strong-migrations",
    "counter-cache",
    "dry-types",
    "mobility",
    "dry-monads",
    "vcr",
}

LIVE_TOP20_RAILS_REPOS = {
    "carrierwave",
    "counter-cache",
    "doorkeeper",
    "dry-monads",
    "dry-types",
    "enumerize",
    "httparty",
    "impressionist",
    "jbuilder",
    "lograge",
    "meta-tags",
    "mobility",
    "noticed",
    "omniauth",
    "public-activity",
    "rack-cors",
    "strong-migrations",
    "useragent",
    "vcr",
    "view-component",
}
PENDING_TOP20_RAILS_CRATES = TOP20_RAILS_CRATES - LIVE_TOP20_RAILS_REPOS

# Six extra Rails ports that live on the shared rust-ports site and map, with
# their own repositories and archives. They are not in the workspace crate
# catalogs, so site generators read their display data here to keep the map,
# landing page, doc index, blog index and Bindles README complete.
EXTRA_REMOTE_CRATES = (
    {
        "name": "acts-as-list",
        "label": "acts-as-list",
        "repo": "acts-as-list",
        "description": "Dense ordered lists with move operations and scoped lists shaped like the acts_as_list gem.",
        "ports_html": '<a href="https://github.com/brendon/acts_as_list"><code>acts_as_list</code></a> gem (dense 1-based positions, move operations, scopes).',
    },
    {
        "name": "ancestry",
        "label": "ancestry",
        "repo": "ancestry",
        "description": "Materialized-path ids and an in-memory tree with orphan strategies shaped like the ancestry gem.",
        "ports_html": '<a href="https://github.com/stefankroes/ancestry"><code>ancestry</code></a> gem: materialized paths, tree navigation, reparenting and orphan strategies.',
    },
    {
        "name": "double-entry",
        "label": "double-entry",
        "repo": "double-entry",
        "description": "An in-memory double-entry ledger with accounts, transfers, lines and running balances shaped like the double_entry gem.",
        "ports_html": '<a href="https://github.com/envato/double_entry"><code>double_entry</code></a> gem: accounts, transfers, two-line postings and running balances.',
    },
    {
        "name": "interactor-hooks",
        "label": "interactor (hooks)",
        "repo": "interactor",
        "description": "Service objects with typed state, before/after/around hooks, organizers and reverse rollback, with zero dependencies.",
        "ports_html": '<code>interactor</code> gem: typed state, hooks, organizers and rollback. A second crate for the same gem, next to <code>interactor-rs</code> above.',
    },
    {
        "name": "taggable",
        "label": "taggable",
        "repo": "taggable",
        "description": "Tag list parsing, in-memory taggings, counts and tag queries shaped like the acts-as-taggable-on gem.",
        "ports_html": '<a href="https://github.com/mbleigh/acts-as-taggable-on"><code>acts-as-taggable-on</code></a> gem: tag lists, counts, queries and options.',
    },
    {
        "name": "wisper-listeners",
        "label": "wisper (listeners)",
        "repo": "wisper",
        "description": "Typed publish-subscribe with local, global and temporary listeners, with zero dependencies.",
        "ports_html": '<a href="https://github.com/krisleech/wisper"><code>wisper</code></a> gem: local, global and temporary listeners. A second crate for the same gem, next to <code>wisper-rs</code> above.',
    },
)

ORIGINAL_GEMS = {'omniauth': ('omniauth', 'https://github.com/omniauth/omniauth'),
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
 'vcr': ('vcr', 'https://github.com/vcr/vcr')}


def repo_for(name: str) -> str:
    return REPO_OVERRIDES.get(name, name)


def docs_url(name: str) -> str:
    return f"{SITE_URL}/docs/{name}"


def blog_url(name: str) -> str:
    return f"{SITE_URL}/blog/{name}-how-and-why"


def repo_url(name: str) -> str:
    return f"{GITHUB_ORG}/{repo_for(name)}"


def is_built_crate(name: str, group: str) -> bool:
    """Return True when a workspace crate is not a pending top-20 Rails crate."""
    return not (group == "rails" and name in PENDING_TOP20_RAILS_CRATES)


def standalone_live(name: str, group: str) -> bool:
    """Return True when the standalone GitHub repository already exists."""
    if group == "rails":
        if name in TOP20_RAILS_CRATES:
            return name in LIVE_TOP20_RAILS_REPOS
        return True
    if group == "python":
        return name in LIVE_PYTHON_REPOS
    raise ValueError(f"unknown catalog group: {group}")


def crate_live(crate: dict) -> bool:
    """Return standalone status for any crate or extra catalog record."""
    if "standalone_live" in crate:
        return bool(crate["standalone_live"])
    if "status" in crate:
        return crate["status"] == "live"
    if "repo" in crate:
        return bool(crate["repo"])
    return standalone_live(crate["name"], crate["group"])


def source_url(name: str, group: str) -> str:
    """Best current source link: the standalone repo or the workspace tree."""
    if standalone_live(name, group):
        return repo_url(name)
    if group == "rails":
        return f"{GITHUB_ORG}/rails-ports/tree/main/crates/{name}"
    return f"{GITHUB_ORG}/rails-ports/tree/main/python-ports/crates/{name}"


def archive_url(name: str) -> str:
    return f"{SITE_URL}/packages/{repo_for(name)}.tar.gz.base64.txt"


def github_archive_url(name: str) -> str:
    return f"{GITHUB_ORG}/{repo_for(name)}/archive/refs/heads/main.tar.gz"


def summarize_records(records: list[dict]) -> dict[str, int]:
    """Summarize catalog records by group, layer and standalone status."""
    rails = [r for r in records if r["group"] == "rails"]
    python = [r for r in records if r["group"] == "python"]
    earlier = [r for r in records if r.get("is_earlier") and not r.get("is_go_auth")]
    go_auth = [r for r in records if r.get("is_go_auth")]
    workspace = [r for r in records if r.get("is_workspace")]
    new = len(rails) + len(python)
    guides = new + len(earlier)
    posts = new + EARLIER_BLOG_POSTS
    return {
        "total": len(records),
        "rails": len(rails),
        "python": len(python),
        "earlier": len(earlier),
        "go_auth": len(go_auth),
        "live": sum(1 for r in records if r["status"] == "live"),
        "pending": sum(1 for r in records if r["status"] == "pending"),
        "pending_rails": sum(1 for r in rails if r["status"] == "pending"),
        "pending_python": sum(1 for r in python if r["status"] == "pending"),
        "live_rails": sum(1 for r in rails if r["status"] == "live"),
        "live_python": sum(1 for r in python if r["status"] == "live"),
        "workspace": len(workspace),
        "workspace_rails": sum(1 for r in workspace if r["group"] == "rails"),
        "workspace_python": sum(1 for r in workspace if r["group"] == "python"),
        "workspace_live_rails": sum(
            1 for r in workspace if r["group"] == "rails" and r["status"] == "live"
        ),
        "workspace_pending_rails": sum(
            1 for r in workspace if r["group"] == "rails" and r["status"] == "pending"
        ),
        "workspace_live_python": sum(
            1 for r in workspace if r["group"] == "python" and r["status"] == "live"
        ),
        "workspace_pending_python": sum(
            1 for r in workspace if r["group"] == "python" and r["status"] == "pending"
        ),
        "catalog": sum(1 for r in records if r.get("is_catalog")),
        "top20": sum(1 for r in records if r.get("is_top20")),
        "top20_live": sum(
            1 for r in records if r.get("is_top20") and r["status"] == "live"
        ),
        "top20_pending": sum(
            1 for r in records if r.get("is_top20") and r["status"] == "pending"
        ),
        "remote_extra": sum(1 for r in records if r.get("is_extra_remote")),
        "new": new,
        "guides": guides,
        "posts": posts,
        "crates": guides,
        "pages": guides + posts + 9,
        "repos": new + len(earlier) + len(go_auth),
    }


def publication_counts(
    crates: list[dict], extras: list[dict] | None = None
) -> dict[str, int]:
    """Count all workspace crates, extra standalone ports and earlier ports.

    ``crates`` contains the workspace crate records. ``extras`` contains
    non-workspace catalog records, such as additional standalone Rails ports.
    """
    entries: list[dict] = []
    for c in crates:
        name, group = c["name"], c["group"]
        is_top20 = group == "rails" and name in TOP20_RAILS_CRATES
        entries.append(
            {
                "group": group,
                "status": "live" if crate_live(c) else "pending",
                "is_workspace": True,
                "is_catalog": not is_top20,
                "is_top20": is_top20,
                "is_extra_remote": False,
                "is_earlier": False,
                "is_go_auth": False,
            }
        )
    for c in extras or []:
        entries.append(
            {
                "group": c.get("group", "rails"),
                "status": "live" if crate_live(c) else "pending",
                "is_workspace": False,
                "is_catalog": False,
                "is_top20": False,
                "is_extra_remote": True,
                "is_earlier": False,
                "is_go_auth": False,
            }
        )
    for _ in range(EARLIER_RUST_PORTS):
        entries.append(
            {
                "group": "earlier",
                "status": "live",
                "is_workspace": False,
                "is_catalog": False,
                "is_top20": False,
                "is_extra_remote": False,
                "is_earlier": True,
                "is_go_auth": False,
            }
        )
    for _ in range(GO_AUTH_PORTS):
        entries.append(
            {
                "group": "earlier",
                "status": "live",
                "is_workspace": False,
                "is_catalog": False,
                "is_top20": False,
                "is_extra_remote": False,
                "is_earlier": False,
                "is_go_auth": True,
            }
        )
    return summarize_records(entries)


def publication_counts_for(
    crates: list[dict], ref_site: Path | None = None
) -> dict[str, int]:
    """Count workspace crates plus any extra ports found on the shared site."""
    extras = load_remote_extra_crates(
        ref_site or DEFAULT_REF_SITE,
        {c["name"] for c in crates},
    )
    return publication_counts(crates, extras)


def load_remote_extra_crates(ref_site: Path, known_names: set[str]) -> list[dict]:
    """Read ports that exist only on the shared site, from its docs index and map."""
    return [
        dict(c)
        for c in _load_remote_extra_crates_cached(ref_site, frozenset(known_names))
    ]


@lru_cache(maxsize=16)
def _load_remote_extra_crates_cached(
    ref_site: Path, known_names: frozenset[str]
) -> tuple[dict, ...]:
    """Parse extra site ports once per site path and known-name set."""
    docs_path = ref_site / "public" / "docs" / "index.html"
    if not docs_path.exists():
        return tuple(
            dict(
                c,
                group="rails",
                repo_url=f"{GITHUB_ORG}/{c['repo']}",
                standalone_live=bool(c.get("repo")),
            )
            for c in EXTRA_REMOTE_CRATES
            if c["name"] not in known_names
        )
    docs_html = docs_path.read_text()
    map_path = ref_site / "public" / "map.html"
    map_html = map_path.read_text() if map_path.exists() else ""
    ports_by_slug: dict[str, str] = {}
    extra_ports = {c["name"]: c.get("ports_html", "") for c in EXTRA_REMOTE_CRATES}
    for row in re.findall(r"<tr>(.*?)</tr>", map_html, re.S):
        link = re.search(r'href="/docs/([^"/]+)"', row)
        if not link:
            continue
        cells = re.findall(r"<td>(.*?)</td>", row, re.S)
        if len(cells) >= 5:
            ports_by_slug[link.group(1)] = cells[2].strip()

    def plain(fragment: str) -> str:
        return html.unescape(re.sub(r"<[^>]+>", "", fragment)).strip()

    if 'id="python-packages"' in docs_html:
        rails_part, rest = docs_html.split('id="python-packages"', 1)
        python_part = rest.split('id="earlier-guides"', 1)[0]
    else:
        rails_part, python_part = docs_html, ""
    extras: list[dict] = []
    seen: set[str] = set()
    for group, part in (("rails", rails_part), ("python", python_part)):
        for row in re.findall(r"<tr>(.*?)</tr>", part, re.S):
            label_m = re.search(r'<a href="/docs/([^"/]+)"><code>(.*?)</code></a>', row, re.S)
            if not label_m:
                continue
            slug = label_m.group(1)
            if slug in known_names or slug in seen:
                continue
            cells = re.findall(r"<td>(.*?)</td>", row, re.S)
            if len(cells) < 3:
                continue
            repo_m = re.search(r'<a href="(https://github\.com/Bindles/[^"]+)"', cells[2])
            repo_url = html.unescape(repo_m.group(1)) if repo_m else ""
            repo = ""
            standalone = re.fullmatch(r"https://github\.com/Bindles/([^/]+)(?:#.*)?", repo_url)
            if standalone:
                repo = standalone.group(1)
            extras.append(
                {
                    "name": slug,
                    "label": plain(label_m.group(2)),
                    "group": group,
                    "description": plain(cells[1]),
                    "repo": repo,
                    "repo_url": repo_url,
                    "standalone_live": bool(repo),
                    "ports_html": extra_ports.get(slug) or ports_by_slug.get(slug, ""),
                }
            )
            seen.add(slug)
    for c in EXTRA_REMOTE_CRATES:
        if c["name"] not in known_names and c["name"] not in seen:
            extras.append(
                dict(
                    c,
                    group="rails",
                    repo_url=f"{GITHUB_ORG}/{c['repo']}",
                    standalone_live=bool(c.get("repo")),
                )
            )
    extras.sort(key=lambda c: c["name"])
    return tuple(extras)


def _split_h2(text: str):
    lines = text.splitlines()
    header: list[str] = []
    sections: list[dict] = []
    current = None
    fence = False
    for line in lines:
        if line.lstrip().startswith("```"):
            fence = not fence
        if not fence and line.startswith("## "):
            if current is not None:
                sections.append(current)
            current = {"heading": line[3:].strip(), "lines": []}
            continue
        if current is None:
            header.append(line)
        else:
            current["lines"].append(line)
    if current is not None:
        sections.append(current)
    for sec in sections:
        sec["md"] = "\n".join(sec["lines"]).strip("\n")
    return header, sections


def fix_links(md: str) -> str:
    md = md.replace("](../../README.md)", f"]({MAP_URL})")
    md = md.replace("](../../LICENSE)", "](LICENSE)")
    md = md.replace("](https://github.com/Bindles/bindles#rust-ports)", f"]({MAP_URL})")
    md = md.replace("](https://github.com/Bindles/bindles#rustports)", f"]({MAP_URL})")
    return md


def fix_paths(md: str, crate: dict) -> str:
    """Replace workspace path dependencies with the standalone git dependency."""
    url = f"{GITHUB_ORG}/{crate['repo']}"
    pattern = r'path\s*=\s*"[^"]*crates/' + re.escape(crate["name"]) + r'"'
    return re.sub(pattern, f'git = "{url}"', md)


def _runtime_deps(manifest: dict) -> list[str]:
    deps = manifest.get("dependencies", {}) or {}
    names = []
    for key, val in deps.items():
        if isinstance(val, dict) and val.get("optional"):
            continue
        names.append(key)
    return names


def _install_section(crate: dict, orig_md: str) -> str:
    name = crate["name"]
    repo = crate["repo"]
    yaml_url = f"{GITHUB_ORG}/{repo}"
    prose = re.sub(r"```.*?```", "", orig_md, flags=re.S)
    paras = [p.strip() for p in re.split(r"\n\s*\n", prose) if p.strip()]
    keep = []
    for para in paras:
        low = para.lower()
        if "part of the local" in low and "workspace" in low:
            continue
        if "path dependency" in low:
            continue
        if low.startswith("not on crates.io yet") or low.startswith("not published on crates.io"):
            continue
        if para.endswith(":"):
            continue
        para = re.sub(r'path\s*=\s*"[^"]+"', f'git = "{yaml_url}"', para)
        keep.append(para)
    deps = _runtime_deps(crate["manifest"])
    has_dep_note = any(
        re.search(r"\bdependencies\b", p, re.I) or "zero dependencies" in p.lower()
        for p in keep
    )
    if not has_dep_note:
        if deps:
            dep_list = ", ".join(f"`{d}`" for d in deps)
            keep.append(f"Default dependencies: {dep_list}.")
        else:
            keep.append("Zero dependencies.")
    out = ["Not on crates.io yet. Use a git dependency:", "", "```toml", "[dependencies]"]
    out.append(f'{name} = {{ git = "{yaml_url}" }}')
    out.append("```")
    for para in keep:
        out.extend(["", para])
    return "\n".join(out) + "\n"


def _tests_section(orig_md: str) -> str:
    prose = re.sub(r"```.*?```", "", orig_md, flags=re.S)
    paras = [p.strip() for p in re.split(r"\n\s*\n", prose) if p.strip()]
    keep = []
    for para in paras:
        low = para.lower()
        if "repository root" in low or "workspace root" in low:
            continue
        if para.startswith("cd ") or "export path" in low:
            continue
        keep.append(para)
    out = [
        "```sh",
        "cargo fmt --all -- --check",
        "cargo clippy --all-targets --all-features -- -D warnings",
        "cargo test --all-features",
        "```",
    ]
    for para in keep:
        out.extend(["", para])
    return "\n".join(out) + "\n"


def online_refs_block(crate: dict) -> str:
    name = crate["name"]
    return (
        "Online: [GitHub][port-repo] · [Docs][port-docs] ·\n"
        "[How and why][port-blog] · [Map][port-map].\n\n"
        f"[port-repo]: {source_url(name, crate['group'])}\n"
        f"[port-docs]: {docs_url(name)}\n"
        f"[port-blog]: {blog_url(name)}\n"
        f"[port-map]: {MAP_URL}"
    )


def standalone_readme(crate: dict) -> str:
    name = crate["name"]
    repo = crate["repo"]
    lines = [f"# {name}", ""]
    lines.append(
        f"[![CI](https://github.com/Bindles/{repo}/actions/workflows/ci.yml/badge.svg)]"
        f"(https://github.com/Bindles/{repo}/actions/workflows/ci.yml)"
    )
    lines.append("")
    if crate["intro_md"]:
        lines.append(fix_links(crate["intro_md"]))
        lines.append("")
    lines.append(fix_links(crate["ports_md"]))
    lines.append("")
    lines.append("Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).")
    lines.append("")
    lines.extend([online_refs_block(crate), ""])
    for sec in crate["sections"]:
        heading = sec["heading"]
        low = heading.lower()
        if low == "install":
            body = _install_section(crate, sec["md"])
        elif low == "tests":
            body = _tests_section(sec["md"])
        elif low == "license":
            body = "MIT. See [LICENSE](LICENSE).\n"
        else:
            body = fix_paths(fix_links(sec["md"]), crate).rstrip() + "\n"
        lines.append(f"## {heading}")
        lines.append("")
        lines.append(body.rstrip())
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def standalone_cargo_toml(crate: dict) -> str:
    name = crate["name"]
    repo = crate["repo"]
    manifest = crate["manifest"]
    ws_deps = crate["ws_deps"]
    out = [
        "[package]",
        f'name = "{name}"',
        'version = "0.1.0"',
        'edition = "2021"',
        f'rust-version = "{crate["msrv"]}"',
        'license = "MIT"',
        'authors = ["Bindles"]',
        f"description = {json.dumps(crate['description'])}",
        f'repository = "{GITHUB_ORG}/{repo}"',
        f'homepage = "{docs_url(name)}"',
        'readme = "README.md"',
        'keywords = ["rustports", "rust", "' + ("rails" if crate["group"] == "rails" else "python") + '"]',
        'categories = ["development-tools"]',
        "",
    ]

    def format_value(val) -> str:
        if isinstance(val, bool):
            return "true" if val else "false"
        if isinstance(val, (int, float)):
            return str(val)
        if isinstance(val, str):
            return json.dumps(val)
        if isinstance(val, list):
            return "[" + ", ".join(format_value(v) for v in val) + "]"
        if isinstance(val, dict):
            return "{ " + ", ".join(f"{fmt_key(k)} = {format_value(v)}" for k, v in val.items()) + " }"
        raise TypeError(type(val))

    def fmt_key(key: str) -> str:
        return key if re.fullmatch(r"[A-Za-z0-9_-]+", key) else json.dumps(key)

    def resolve(depname: str, val) -> dict:
        if isinstance(val, str):
            entry = {"version": val}
        elif isinstance(val, dict):
            entry = dict(val)
        else:
            raise TypeError(val)
        if entry.pop("workspace", False):
            base = ws_deps[depname]
            base = {"version": base} if isinstance(base, str) else dict(base)
            override = dict(entry)
            merged = dict(base)
            if "features" in override:
                features = list(merged.get("features", [])) + list(override["features"])
                merged["features"] = list(dict.fromkeys(features))
            for key, value in override.items():
                if key != "features":
                    merged[key] = value
            entry = merged
        if "path" in entry:
            target = Path(entry["path"]).name
            entry.pop("path", None)
            entry.pop("version", None)
            entry["git"] = f"{GITHUB_ORG}/{repo_for(target)}"
        return entry

    deps = manifest.get("dependencies") or {}
    if deps:
        out.append("[dependencies]")
        for depname, val in deps.items():
            entry = resolve(depname, val)
            out.append(f"{fmt_key(depname)} = {format_value(entry)}")
        out.append("")
    devdeps = manifest.get("dev-dependencies") or {}
    if devdeps:
        out.append("[dev-dependencies]")
        for depname, val in devdeps.items():
            entry = resolve(depname, val)
            out.append(f"{fmt_key(depname)} = {format_value(entry)}")
        out.append("")
    features = manifest.get("features") or {}
    if features:
        out.append("[features]")
        for feat, items in features.items():
            out.append(f"{fmt_key(feat)} = {format_value(items)}")
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def load_crates(include_top20: bool = False) -> list[dict]:
    crates: list[dict] = []
    specs = [
        ("rails", ROOT / "crates", "1.85"),
        ("python", ROOT / "python-ports" / "crates", "1.89"),
    ]
    for group, base, default_msrv in specs:
        ws_dir = ROOT if group == "rails" else ROOT / "python-ports"
        ws = tomllib.loads((ws_dir / "Cargo.toml").read_text())["workspace"]
        ws_deps = ws.get("dependencies", {})
        ws_pkg = ws.get("package", {})
        for d in sorted(base.iterdir()):
            if not d.is_dir() or not (d / "Cargo.toml").exists():
                continue
            if group == "rails" and not include_top20 and not is_built_crate(d.name, group):
                continue
            manifest = tomllib.loads((d / "Cargo.toml").read_text())
            pkg = manifest["package"]
            name = pkg["name"]
            repo = repo_for(name)
            raw_readme = (d / "README.md").read_text()
            header_lines, sections = _split_h2(raw_readme)
            title = header_lines[0].strip() if header_lines else f"# {name}"
            if not title.startswith("# "):
                raise ValueError(f"{name}: README does not start with H1")
            header_rest = "\n".join(header_lines[1:]).strip("\n")
            paras = [p.strip() for p in re.split(r"\n\s*\n", header_rest) if p.strip()]
            ports_paras = [p for p in paras if p.lstrip().startswith("**Ports:**")]
            if not ports_paras:
                raise ValueError(f"{name}: missing Ports paragraph")
            ports_parts = []
            for p in ports_paras:
                kept = [ln for ln in p.splitlines() if not ln.strip().startswith("Part of")]
                ports_parts.append("\n".join(kept).strip())
            ports_md = "\n\n".join(ports_parts)
            ports_md = re.sub(r"\s+Part of \[#rustports\]\([^)]*\)\.?", "", ports_md).strip()
            orig = ORIGINAL_GEMS.get(name)
            if orig:
                gem, gem_url = orig
                ports_md = ports_md.replace(
                    f"the `{gem}` gem.",
                    f"the [`{gem}` gem]({gem_url}).",
                    1,
                )
            intro_paras = [
                p for p in paras
                if not p.lstrip().startswith("**Ports:**")
                and not p.lstrip().startswith("Part of")
                and not p.lstrip().startswith("Online:")
                and not p.lstrip().startswith("**Online:**")
            ]
            intro_md = "\n\n".join(intro_paras)
            msrv = pkg.get("rust-version") or pkg.get("rust-version", {}).get("workspace")
            if not isinstance(msrv, str):
                msrv = ws_pkg.get("rust-version", default_msrv)
            version = pkg.get("version")
            if not isinstance(version, str):
                version = ws_pkg.get("version", "0.1.0")
            crate = {
                "name": name,
                "group": group,
                "kind_label": "Rails gem port" if group == "rails" else "Python package port",
                "repo": repo,
                "repo_url": source_url(name, group),
                "standalone_url": repo_url(name),
                "standalone_live": standalone_live(name, group),
                "description": pkg.get("description", ""),
                "title": title[2:].strip(),
                "version": version,
                "msrv": msrv,
                "manifest": manifest,
                "ws_deps": ws_deps,
                "src_dir": d,
                "raw_readme": raw_readme,
                "header": header_lines,
                "intro_md": intro_md,
                "intro_paras": intro_paras,
                "ports_md": ports_md,
                "sections": sections,
            }
            crate["standalone_readme"] = standalone_readme(crate)
            crate["cargo_toml"] = standalone_cargo_toml(crate)
            crates.append(crate)
    return crates


# ----------------------------- Markdown -> HTML -----------------------------

def esc(text: str) -> str:
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def slugify(text: str) -> str:
    plain = re.sub(r"`([^`]+)`", r"\1", text)
    plain = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", plain)
    plain = re.sub(r"[*_~]", "", plain)
    slug = re.sub(r"[^a-z0-9]+", "-", plain.lower()).strip("-")
    return slug or "section"


def render_inline(text: str) -> str:
    tokens: list[str] = []
    out: list[str] = []
    i = 0
    while i < len(text):
        if text[i] == "`":
            j = i
            while j < len(text) and text[j] == "`":
                j += 1
            ticks = text[i:j]
            end = text.find(ticks, j)
            if end != -1:
                code = text[j:end]
                if len(code) >= 2 and code.startswith(" ") and code.endswith(" ") and code.strip():
                    code = code[1:-1]
                idx = len(tokens)
                tokens.append(f"<code>{esc(code)}</code>")
                out.append(f"\x00{idx}\x00")
                i = end + len(ticks)
                continue
            else:
                out.append(text[i:j])
                i = j
                continue
        out.append(text[i])
        i += 1
    raw = esc("".join(out))

    def restore(value: str) -> str:
        return re.sub(r"\x00(\d+)\x00", lambda m: tokens[int(m.group(1))], value)

    def link_repl(match: re.Match) -> str:
        label = match.group(1)
        url = match.group(2).strip()
        url = re.sub(r'\s+"[^"]*"$', "", url)
        url = url.replace("../../README.md", MAP_URL)
        url = url.replace("../../LICENSE", "LICENSE")
        if url == "LICENSE" and _CURRENT_REPO:
            url = f"{GITHUB_ORG}/{_CURRENT_REPO}/blob/main/LICENSE"
        if url.startswith("https://github.com/Bindles/bindles#rust-ports") or url.endswith("#rustports"):
            url = MAP_URL
        url = restore(url)
        return f'<a href="{url}">{label}</a>'

    global _CURRENT_REPO
    raw = re.sub(r"\[([^\]]+)\]\(([^)\s]+(?:\s+\"[^\"]*\")?)\)", link_repl, raw)
    raw = re.sub(r"&lt;(https?://[^&\s]+)&gt;", r'<a href="\1">\1</a>', raw)
    raw = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", raw)
    raw = re.sub(r"(?<!\*)\*([^*\n]+)\*(?!\*)", r"<em>\1</em>", raw)
    raw = restore(raw)
    return raw


def _set_repo_context(repo: str | None):
    # render_inline uses a tiny context list to resolve relative LICENSE links.
    global _CURRENT_REPO
    _CURRENT_REPO = repo


_CURRENT_REPO: str | None = None


def _split_table_row(line: str) -> list[str]:
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|") and not s.endswith("\\|"):
        s = s[:-1]
    cells: list[str] = []
    cur: list[str] = []
    backticks = 0
    i = 0
    while i < len(s):
        c = s[i]
        if c == "\\" and i + 1 < len(s) and s[i + 1] == "|" and backticks == 0:
            cur.append("|")
            i += 2
            continue
        if c == "`":
            j = i
            while j < len(s) and s[j] == "`":
                j += 1
            run = s[i:j]
            if backticks == 0:
                backticks = len(run)
            elif backticks == len(run):
                backticks = 0
            cur.append(run)
            i = j
            continue
        if c == "|" and backticks == 0:
            cells.append("".join(cur).strip())
            cur = []
            i += 1
            continue
        cur.append(c)
        i += 1
    cells.append("".join(cur).strip())
    return cells


def render_blocks(md: str, repo_for_links: str | None = None, drop_h1: bool = True):
    """Render README Markdown to simple HTML. Returns (html, headings)."""
    _set_repo_context(repo_for_links)
    # Monkey-free relative license handling: inline replacer reads _CURRENT_REPO via closure above.
    lines = md.splitlines()
    out: list[str] = []
    headings: list[tuple[str, str]] = []
    used_ids: dict[str, int] = {}
    i = 0
    n = len(lines)

    def add_heading(level: int, raw: str):
        slug = slugify(raw)
        if slug in used_ids:
            used_ids[slug] += 1
            slug = f"{slug}-{used_ids[slug]}"
        else:
            used_ids[slug] = 0
        title_html = render_inline(raw)
        headings.append((slug, re.sub(r"<[^>]+>", "", title_html)))
        out.append(f'<h{level} id="{slug}">{title_html}</h{level}>')

    while i < n:
        line = lines[i]
        if not line.strip():
            i += 1
            continue
        if line.lstrip().startswith("```"):
            i += 1
            code_lines = []
            while i < n and not lines[i].lstrip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1
            out.append(f"<pre><code>{esc(chr(10).join(code_lines))}</code></pre>")
            continue
        m = re.match(r"^(#{1,4})\s+(.*)$", line)
        if m:
            level = len(m.group(1))
            if level == 1 and drop_h1:
                i += 1
                continue
            level = max(2, min(4, level))
            add_heading(level, m.group(2).strip())
            i += 1
            continue
        if line.lstrip().startswith("|"):
            rows = []
            while i < n and lines[i].strip().startswith("|"):
                row_line = lines[i].strip()
                if re.fullmatch(r"\|?[\s:\-|]+\|?", row_line):
                    i += 1
                    continue
                rows.append(_split_table_row(row_line))
                i += 1
            if rows:
                header, body = rows[0], rows[1:]
                parts = ['<div class="table-wrap"><table><thead><tr>']
                parts.extend(f"<th>{render_inline(c)}</th>" for c in header)
                parts.append("</tr></thead><tbody>")
                for row in body:
                    parts.append("<tr>")
                    for c in row:
                        parts.append(f"<td>{render_inline(c)}</td>")
                    parts.append("</tr>")
                parts.append("</tbody></table></div>")
                out.append("".join(parts))
            continue
        if re.match(r"^\s*(?:[-*]|\d+\.)\s+", line):
            items: list[tuple[int, bool, str]] = []
            base_indent = len(line) - len(line.lstrip())
            while i < n:
                l = lines[i]
                if not l.strip():
                    if i + 1 < n and re.match(r"^\s*(?:[-*]|\d+\.)\s+", lines[i + 1]):
                        i += 1
                        continue
                    break
                lm = re.match(r"^(\s*)([-*]|\d+\.)\s+(.*)$", l)
                if lm:
                    indent = len(lm.group(1))
                    ordered = lm.group(2).endswith(".")
                    text = lm.group(3)
                    i += 1
                    cont = []
                    while (
                        i < n
                        and lines[i].strip()
                        and not re.match(r"^\s*(?:[-*]|\d+\.)\s+", lines[i])
                        and not lines[i].lstrip().startswith("```")
                        and not re.match(r"^#{1,4}\s+", lines[i])
                        and not lines[i].strip().startswith("|")
                    ):
                        cont.append(lines[i].strip())
                        i += 1
                    if cont:
                        text += " " + " ".join(cont)
                    items.append((indent, ordered, text))
                elif l.startswith(" ") and items:
                    indent, ordered, text = items[-1]
                    items[-1] = (indent, ordered, text + " " + l.strip())
                    i += 1
                else:
                    break
            # Build nested lists by indentation.
            html_parts: list[str] = []
            stack: list[tuple[int, str]] = []  # (indent, tag)
            for indent, ordered, text in items:
                tag = "ol" if ordered else "ul"
                if not stack:
                    html_parts.append(f"<{tag}><li>{render_inline(text)}")
                    stack.append((indent, tag))
                elif indent > stack[-1][0]:
                    html_parts.append(f"<{tag}><li>{render_inline(text)}")
                    stack.append((indent, tag))
                else:
                    while stack and indent < stack[-1][0]:
                        _, old_tag = stack.pop()
                        html_parts.append(f"</li></{old_tag}>")
                    if not stack:
                        html_parts.append(f"<{tag}><li>{render_inline(text)}")
                        stack.append((indent, tag))
                    else:
                        html_parts.append("</li>")
                        if stack[-1][1] != tag:
                            _, old_tag = stack.pop()
                            html_parts.append(f"</{old_tag}><{tag}>")
                            stack.append((indent, tag))
                        html_parts.append(f"<li>{render_inline(text)}")
            while stack:
                _, old_tag = stack.pop()
                html_parts.append(f"</li></{old_tag}>")
            out.append("".join(html_parts))
            continue
        if line.startswith(">"):
            quote = []
            while i < n and lines[i].strip().startswith(">"):
                quote.append(re.sub(r"^\s*>\s?", "", lines[i]).strip())
                i += 1
            out.append(f"<blockquote><p>{render_inline(' '.join(quote))}</p></blockquote>")
            continue
        # paragraph
        para = []
        while (
            i < n
            and lines[i].strip()
            and not lines[i].lstrip().startswith("```")
            and not re.match(r"^#{1,4}\s+", lines[i])
            and not lines[i].strip().startswith("|")
            and not re.match(r"^\s*(?:[-*]|\d+\.)\s+", lines[i])
            and not lines[i].startswith(">")
        ):
            para.append(lines[i].strip())
            i += 1
        if para:
            text = " ".join(para)
            text = text.replace("**Ports:**", "**Ports:**")
            out.append(f"<p>{render_inline(text)}</p>")
    return "\n".join(out), headings


def clean_for_docs(md: str) -> str:
    lines = []
    for ln in md.splitlines():
        if ln.startswith("[![CI]"):
            continue
        if ln.startswith("Online: [GitHub][port-repo]"):
            continue
        if ln.startswith("[How and why][port-blog]"):
            continue
        if re.match(r"^\[port-(repo|docs|blog|map)\]:", ln):
            continue
        lines.append(ln)
    return "\n".join(lines)
