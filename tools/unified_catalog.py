#!/usr/bin/env python3
"""Build the unified catalog of every port.

The catalog combines:
  - 41 Rails catalog crates and 39 Python catalog crates from the publication catalog;
  - 20 top-20 Rails crates in the workspace with standalone repositories;
  - 6 additional Rails ports with standalone repositories;
  - 5 earlier Rust ports (including iron) and the ironauth Go auth port.

It is the single source for docs/PORT_CATALOG.md and the site's /catalog page.
"""
from __future__ import annotations

import html
import json
import re
from pathlib import Path

import port_catalog as pc

CATALOG_PATH = "docs/PORT_CATALOG.md"
CATALOG_URL = f"{pc.SITE_URL}/catalog"
CATALOG_REPO_URL = f"{pc.GITHUB_ORG}/rails-ports/blob/main/{CATALOG_PATH}"

# Snapshot of standalone repository metadata (manifests, tests and README
# outlines) captured on 16 December 2026 for the ports whose source is outside
# this workspace.
REMOTE_METADATA = json.loads(Path(__file__).with_name("remote_ports_metadata.json").read_text())

EARLIER_PORTS = [
    {
        "name": "active-job",
        "label": "active-job",
        "group": "earlier",
        "layer": "Earlier Rust port",
        "kind": "Earlier Rust port",
        "language": "Rust",
        "description": "ActiveJob-shaped jobs on Sidekiq's Redis wire format: retries, a dead set and a dashboard.",
        "upstream": "Rails Active Job, using Sidekiq's Redis wire format.",
        "repo": "active-job",
        "repo_url": f"{pc.GITHUB_ORG}/active-job",
        "docs_url": f"{pc.SITE_URL}/docs/active-job",
        "blog_url": f"{pc.SITE_URL}/blog/sidekiq-wire-format",
        "overview_url": f"{pc.SITE_URL}/active-job",
        "version": "0.1.0",
        "is_go_auth": False,
        "publication_note": "Earlier standalone repository, kept on the shared site and map with a full guide, overview page and design post.",
    },
    {
        "name": "toggles",
        "label": "toggles",
        "group": "earlier",
        "layer": "Earlier Rust port",
        "kind": "Earlier Rust port",
        "language": "Rust",
        "description": "Flipper-shaped feature flags with boolean, actor and percentage gates and pluggable stores.",
        "upstream": "Flipper feature flags: boolean, actor and percentage gates.",
        "repo": "toggles",
        "repo_url": f"{pc.GITHUB_ORG}/toggles",
        "docs_url": f"{pc.SITE_URL}/docs/toggles",
        "blog_url": f"{pc.SITE_URL}/blog/flags-without-a-service",
        "overview_url": f"{pc.SITE_URL}/toggles",
        "version": "0.2.0",
        "is_go_auth": False,
        "publication_note": "Earlier standalone repository, kept on the shared site and map with a full guide, overview page and design post.",
    },
    {
        "name": "inbound-email",
        "label": "inbound-email",
        "group": "earlier",
        "layer": "Earlier Rust port",
        "kind": "Earlier Rust port",
        "language": "Rust",
        "description": "Action Mailbox-shaped inbound mail webhooks, MIME parsing, address routes and storage.",
        "upstream": "Rails Action Mailbox inbound mail webhooks.",
        "repo": "inbound-email",
        "repo_url": f"{pc.GITHUB_ORG}/inbound-email",
        "docs_url": f"{pc.SITE_URL}/docs/inbound-email",
        "blog_url": f"{pc.SITE_URL}/blog/webhook-to-inbox",
        "overview_url": f"{pc.SITE_URL}/inbound-email",
        "version": "0.1.0",
        "is_go_auth": False,
        "publication_note": "Earlier standalone repository, kept on the shared site and map with a full guide, overview page and design post.",
    },
    {
        "name": "fictory",
        "label": "fictory",
        "group": "earlier",
        "layer": "Earlier Rust port",
        "kind": "Earlier Rust port",
        "language": "Rust",
        "description": "FactoryBot, fixtures and faker for Rust: typed factories, TOML fixtures and deterministic fake values.",
        "upstream": "Ruby FactoryBot factories, fixtures and faker data.",
        "repo": "fictory",
        "repo_url": f"{pc.GITHUB_ORG}/fictory",
        "docs_url": f"{pc.SITE_URL}/docs/fictory",
        "blog_url": None,
        "overview_url": f"{pc.SITE_URL}/fictory",
        "version": "0.1.0",
        "is_go_auth": False,
        "publication_note": "Earlier standalone repository, kept on the shared site and map with a full guide and overview page.",
    },
    {
        "name": "iron",
        "label": "iron",
        "group": "earlier",
        "layer": "Earlier Rust framework",
        "kind": "Earlier Rust framework",
        "language": "Rust",
        "description": "Rails-shaped web framework on tokio and axum: resources routing, controllers, an ORM, migrations, ERB views, sessions, CSRF, auth, jobs, caching and admin.",
        "upstream": "Rails conventions and batteries (Action Controller, ActiveRecord, Action View, Active Job, Action Mailer and Devise-shaped auth) for Rust.",
        "repo": "iron",
        "repo_url": f"{pc.GITHUB_ORG}/iron",
        "docs_url": f"{pc.SITE_URL}/docs/iron",
        "blog_url": None,
        "overview_url": "https://iron.freebuff.site",
        "version": "0.1.0",
        "is_go_auth": False,
        "publication_note": "Earlier standalone Rust framework repository with its own manual and site at iron.freebuff.site, kept on the shared map, guide index and unified catalog.",
    },
    {
        "name": "ironauth",
        "label": "ironauth",
        "group": "earlier",
        "layer": "Go auth port",
        "kind": "Go auth port",
        "language": "Go",
        "description": "Devise-shaped authentication layer for Go's net/http: registration, Argon2id passwords, sessions, CSRF, recovery, 2FA, API tokens and optional Google auth.",
        "upstream": "Go authentication layer; shares its route and security contract with the Rust iron::auth original.",
        "repo": "ironauth",
        "repo_url": f"{pc.GITHUB_ORG}/ironauth",
        "docs_url": None,
        "blog_url": f"{pc.SITE_URL}/blog/go-auth-port",
        "overview_url": None,
        "version": "v0.2.2",
        "is_go_auth": True,
        "publication_note": "Earlier Go module and design post on the shared site and map; version v0.2.2 targets Go 1.23.",
    },
]

_EARLIER_RUST_COUNT = sum(1 for p in EARLIER_PORTS if not p.get("is_go_auth"))
_GO_AUTH_COUNT = sum(1 for p in EARLIER_PORTS if p.get("is_go_auth"))
if _EARLIER_RUST_COUNT != pc.EARLIER_RUST_PORTS or _GO_AUTH_COUNT != pc.GO_AUTH_PORTS:
    raise ValueError("EARLIER_PORTS does not match port_catalog earlier-port counts")


WORKSPACE_EXAMPLES = [
    {
        "name": "axum-gemstack",
        "path": "examples/axum-gemstack",
        "description": "Example Axum app that composes the Rails-port crates in one router: CanCan rules, Ransack queries, Pagy pagination, Blueprinter views, Hashid ids, secure headers, request IDs, Turbo Streams and more.",
        "command": "cargo run -p axum-gemstack",
    },
    {
        "name": "axum-pystack",
        "path": "python-ports/examples/axum-pystack",
        "description": "One Axum service that composes ten Python-port crates into a small JSON API: slugs, signed sessions, password hashes, JWTs, TOTP codes, sanitized Markdown, humanized numbers, an RSS feed and a text table.",
        "command": "cd python-ports && cargo run -p axum-pystack",
    },
]


def _strip_md(text: str) -> str:
    plain = re.sub(r"`([^`]+)`", r"\1", text or "")
    plain = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", plain)
    plain = re.sub(r"\*\*(.+?)\*\*", r"\1", plain)
    plain = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"\1", plain)
    return re.sub(r"\s+", " ", plain).strip()


def _clean_upstream(text: str) -> str:
    cleaned = re.sub(r"^\*\*Ports:\*\*\s*", "", text or "")
    cleaned = re.sub(r"\s*Part of \[#rustports\]\([^)]*\)\.?", "", cleaned)
    return cleaned.strip()


def _html_to_md(text: str) -> str:
    out = re.sub(
        r'<a href="([^"]+)">(.*?)</a>',
        lambda m: f"[{_strip_html(m.group(2))}]({m.group(1)})",
        text,
    )
    out = re.sub(r"<code>(.*?)</code>", lambda m: f"`{html.unescape(m.group(1))}`", out)
    return _strip_html(out)


def _strip_html(text: str) -> str:
    return html.unescape(re.sub(r"<[^>]+>", "", text)).strip()


def _resolve_dep(dep: str, val, ws_deps: dict) -> str:
    optional = False
    if isinstance(val, str):
        ver = val
    elif isinstance(val, dict):
        optional = bool(val.get("optional"))
        if "workspace" in val:
            base = ws_deps.get(dep)
            if isinstance(base, str):
                ver = base
            elif isinstance(base, dict):
                ver = base.get("version", "workspace")
            else:
                ver = "workspace"
        elif "version" in val:
            ver = val["version"]
        elif "path" in val:
            ver = "path dependency"
        elif "git" in val:
            ver = "git dependency"
        else:
            ver = "*"
    else:
        ver = "*"
    return f"{dep} {ver}" + (" (optional)" if optional else "")


def _test_stats(src_dir: Path) -> tuple[int, list[str]]:
    count = 0
    patterns = [
        re.compile(r"#\[\s*(?:[A-Za-z_][\w]*::)*test\s*\]"),
        re.compile(r"#\[\s*(?:[A-Za-z_][\w]*::)*test\s*\("),
    ]
    for path in sorted(src_dir.rglob("*.rs")):
        if "target" in path.parts:
            continue
        text = path.read_text(errors="replace")
        count += sum(len(p.findall(text)) for p in patterns)
    test_dir = src_dir / "tests"
    files = []
    if test_dir.exists():
        files = sorted(
            p.relative_to(src_dir).as_posix()
            for p in test_dir.rglob("*.rs")
            if p.is_file()
        )
    return count, files


def _workspace_record(crate: dict) -> dict:
    name = crate["name"]
    group = crate["group"]
    is_top20 = group == "rails" and name in pc.TOP20_RAILS_CRATES
    src_dir = crate["src_dir"]
    rel_path = src_dir.relative_to(pc.ROOT).as_posix()
    manifest = crate["manifest"]
    deps = manifest.get("dependencies") or {}
    dev_deps = manifest.get("dev-dependencies") or {}
    features = manifest.get("features") or {}
    ws_deps = crate["ws_deps"]
    test_count, test_files = _test_stats(src_dir)
    sections = [sec["heading"] for sec in crate["sections"]]
    repo = crate["repo"]

    live = pc.standalone_live(name, group)
    source_url = pc.source_url(name, group)
    if is_top20:
        if live:
            layer = "Top-20 Rails port (standalone repository)"
            note = (
                "Live standalone GitHub repository with MIT license, CI workflow, "
                "sync workflow and GitHub source archive."
            )
        else:
            layer = "Top-20 Rails port (workspace crate)"
            note = (
                "Top-20 Rails workspace crate. README, tests, guide, how-and-why post, "
                "source archive and workspace tests are ready; standalone repository "
                f"creation waits for GitHub's repository limit. Target: `{pc.repo_url(name)}`."
            )
    elif group == "rails":
        layer = "Rails catalog crate"
        note = (
            "Live standalone GitHub repository with MIT license, CI workflow, sync workflow and GitHub source archive."
            if live
            else "Standalone repository tree, MIT license, CI workflow, sync workflow and source archive are prepared; repository creation waits for GitHub's limit of 10 new repositories per UTC hour."
        )
    else:
        layer = "Python catalog crate"
        note = (
            "Live standalone GitHub repository with MIT license, CI workflow, sync workflow and GitHub source archive."
            if live
            else "Standalone repository tree, MIT license, CI workflow, sync workflow and source archive are prepared; repository creation waits for GitHub's limit of 10 new repositories per UTC hour."
        )

    target_repo_url = pc.repo_url(name)
    readme_url = (
        f"{target_repo_url}#readme"
        if live
        else f"{pc.GITHUB_ORG}/rails-ports/blob/main/{rel_path}/README.md"
    )
    if group == "rails":
        test_command = f"cargo test -p {name} --all-features --locked --offline"
    else:
        test_command = f"cd python-ports && cargo test -p {name} --all-features --locked --offline"
    workspace_repo_url = f"{pc.GITHUB_ORG}/rails-ports/tree/main/{rel_path}"

    upstream_md = _clean_upstream(crate["ports_md"])
    return {
        "name": name,
        "label": crate.get("label", name),
        "language": "Rust",
        "group": group,
        "layer": layer,
        "kind": "Rails gem port" if group == "rails" else "Python package port",
        "description": crate["description"],
        "upstream_md": upstream_md,
        "upstream_plain": _strip_md(upstream_md),
        "status": "live" if live else "pending",
        "status_label": "Live" if live else "Pending",
        "workspace_path": rel_path,
        "workspace_repo_url": workspace_repo_url,
        "repo": repo,
        "repo_url": target_repo_url if live else source_url,
        "source_url": source_url,
        "target_repo_url": target_repo_url,
        "readme_url": readme_url,
        "docs_url": pc.docs_url(name),
        "blog_url": pc.blog_url(name),
        "archive_url": pc.archive_url(name),
        "github_archive_url": pc.github_archive_url(name) if live else None,
        "overview_url": None,
        "version": crate["version"],
        "msrv": crate["msrv"],
        "license": "MIT",
        "dependencies": sorted(_resolve_dep(d, v, ws_deps) for d, v in deps.items()),
        "dev_dependencies": sorted(dev_deps),
        "features": sorted(features),
        "test_count": test_count,
        "test_files": test_files,
        "readme_sections": sections,
        "test_command": test_command,
        "publication_note": note,
        "is_workspace": True,
        "is_catalog": not is_top20,
        "is_top20": is_top20,
        "is_extra_remote": False,
        "is_earlier": False,
        "is_go_auth": False,
    }


def _remote_extra_record(crate: dict) -> dict:
    name = crate["name"]
    repo = crate["repo"]
    repo_url = crate.get("repo_url") or f"{pc.GITHUB_ORG}/{repo}"
    live = pc.crate_live(crate)
    meta = REMOTE_METADATA.get(name, {})
    return {
        "name": name,
        "label": crate.get("label", name),
        "language": "Rust",
        "group": crate.get("group", "rails"),
        "layer": (
            "Additional Rails port (standalone repository)"
            if live
            else "Additional Rails port (workspace crate)"
        ),
        "kind": "Rails gem port",
        "description": crate["description"],
        "upstream_md": _html_to_md(crate.get("ports_html", "")),
        "upstream_plain": _strip_html(crate.get("ports_html", "")),
        "upstream_html": crate.get("ports_html", ""),
        "status": "live" if live else "pending",
        "status_label": "Live" if live else "Pending",
        "workspace_path": None,
        "workspace_repo_url": None,
        "repo": repo,
        "repo_url": repo_url,
        "source_url": repo_url,
        "target_repo_url": repo_url,
        "readme_url": f"{repo_url}#readme",
        "docs_url": pc.docs_url(name),
        "blog_url": pc.blog_url(name),
        "archive_url": f"{pc.SITE_URL}/packages/{repo}.tar.gz.base64.txt",
        "github_archive_url": f"{pc.GITHUB_ORG}/{repo}/archive/refs/heads/main.tar.gz" if live else None,
        "overview_url": None,
        "version": meta.get("version"),
        "msrv": meta.get("msrv"),
        "license": meta.get("license"),
        "dependencies": meta.get("dependencies", []),
        "dev_dependencies": meta.get("dev_dependencies", []),
        "features": meta.get("features", []),
        "test_count": meta.get("test_count"),
        "test_files": meta.get("test_files", []),
        "readme_sections": meta.get("readme_sections", []),
        "manifest_kind": meta.get("kind"),
        "workspace_members": meta.get("members", []),
        "go_version": None,
        "module": None,
        "test_command": "cargo test --all-features",
        "publication_note": (
            "Additional standalone Rails repository on the shared site and map; the README, guide, how-and-why post and source archive are published."
            if live
            else "Additional Rails workspace port on the shared site and map; standalone repository creation is pending."
        ),
        "is_workspace": False,
        "is_catalog": False,
        "is_top20": False,
        "is_extra_remote": True,
        "is_earlier": False,
        "is_go_auth": False,
    }


def _earlier_record(item: dict) -> dict:
    repo = item["repo"]
    repo_url = item["repo_url"]
    meta = REMOTE_METADATA.get(item["name"], {})
    kind = meta.get("kind")
    if kind == "go":
        test_command = "go test ./... && go test -race ./..."
    elif kind == "workspace":
        test_command = "cargo test --workspace --all-features"
    else:
        test_command = "cargo test --all-features"
    return {
        "name": item["name"],
        "label": item["label"],
        "language": item["language"],
        "group": "earlier",
        "layer": item["layer"],
        "kind": item["kind"],
        "description": item["description"],
        "upstream_md": item["upstream"],
        "upstream_plain": item["upstream"],
        "status": "live",
        "status_label": "Live",
        "workspace_path": None,
        "workspace_repo_url": None,
        "repo": repo,
        "repo_url": repo_url,
        "source_url": repo_url,
        "target_repo_url": repo_url,
        "readme_url": f"{repo_url}#readme",
        "docs_url": item.get("docs_url"),
        "blog_url": item.get("blog_url"),
        "archive_url": None,
        "github_archive_url": f"{pc.GITHUB_ORG}/{repo}/archive/refs/heads/main.tar.gz",
        "overview_url": item.get("overview_url"),
        "version": meta.get("version") or item.get("version"),
        "msrv": meta.get("msrv"),
        "license": meta.get("license"),
        "dependencies": meta.get("dependencies", []),
        "dev_dependencies": meta.get("dev_dependencies", []),
        "features": meta.get("features", []),
        "test_count": meta.get("test_count"),
        "test_note": meta.get("test_note"),
        "test_files": meta.get("test_files", []),
        "readme_sections": meta.get("readme_sections", []),
        "manifest_kind": kind,
        "workspace_members": meta.get("members", []),
        "go_version": meta.get("go_version"),
        "module": meta.get("module"),
        "test_command": test_command,
        "publication_note": item["publication_note"],
        "is_workspace": False,
        "is_catalog": False,
        "is_top20": False,
        "is_extra_remote": False,
        "is_earlier": True,
        "is_go_auth": item.get("is_go_auth", False),
    }


def collect(ref_site: Path | None = None) -> list[dict]:
    """Return every catalog port record, sorted by name."""
    workspace = pc.load_crates(include_top20=True)
    known = {c["name"] for c in workspace}
    remote = pc.load_remote_extra_crates(ref_site or pc.DEFAULT_REF_SITE, known)
    records = [_workspace_record(c) for c in workspace]
    records += [_remote_extra_record(c) for c in remote]
    records += [_earlier_record(c) for c in EARLIER_PORTS]
    records.sort(key=lambda r: r["name"])
    names = [r["name"] for r in records]
    if len(names) != len(set(names)):
        dupes = sorted({n for n in names if names.count(n) > 1})
        raise ValueError(f"duplicate catalog names: {dupes}")
    return records


def summary(records: list[dict]) -> dict[str, int]:
    return pc.summarize_records(records)


def _md_escape(text: str) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def _links_text(rec: dict) -> str:
    parts = [f"[source]({rec['repo_url']})"]
    if rec["docs_url"]:
        parts.append(f"[guide]({rec['docs_url']})")
    elif rec["blog_url"]:
        parts.append(f"[post]({rec['blog_url']})")
    if rec["blog_url"] and rec["docs_url"]:
        parts.append(f"[how and why]({rec['blog_url']})")
    if rec["overview_url"]:
        parts.append(f"[overview]({rec['overview_url']})")
    if rec["archive_url"]:
        parts.append(f"[archive]({rec['archive_url']})")
    elif rec["github_archive_url"]:
        parts.append(f"[archive]({rec['github_archive_url']})")
    return " · ".join(parts)


def _kind_line(r: dict) -> str:
    return r["kind"] if r["kind"] == r["layer"] else f"{r['kind']} — {r['layer']}"


def _facts(r: dict, as_html: bool) -> list[tuple[str, str]]:
    def esc(value) -> str:
        return html.escape(str(value)) if as_html else str(value)

    def code(value) -> str:
        return f"<code>{html.escape(str(value))}</code>" if as_html else f"`{value}`"

    def code_list(items: list[str]) -> str:
        if not items:
            return "none"
        return ", ".join(code(item) for item in items)

    facts: list[tuple[str, str]] = []
    mk = r.get("manifest_kind")
    if r["is_workspace"] or mk == "crate":
        facts.append(("Manifest", f"version {code(r['version'])} · MSRV {code(r['msrv'])} · license {esc(r['license'])}."))
        facts.append(("Runtime dependencies", (code_list(r["dependencies"]) if r["dependencies"] else "none") + "."))
        facts.append(("Dev dependencies", (code_list(r["dev_dependencies"]) if r["dev_dependencies"] else "none") + "."))
        facts.append(("Features", (code_list(r["features"]) if r["features"] else "none") + "."))
        if r["test_files"]:
            files = code_list(r["test_files"])
        else:
            files = f"no separate integration test files (unit tests live in {code('src/')})"
        where = "workspace command" if r["is_workspace"] else "command"
        facts.append(("Tests", f"{r['test_count']} test functions across {code('src/')} and {code('tests/')}; files: {files}; {where}: {code(r['test_command'])}."))
        outline = " · ".join(esc(h) for h in r["readme_sections"]) if r["readme_sections"] else "README sections linked above"
        facts.append(("README outline", outline + "."))
        if r["is_workspace"]:
            facts.append(
                (
                    "Rustdoc coverage",
                    "every public item documented; "
                    + code("#![warn(missing_docs)]")
                    + " enabled; strict "
                    + code("cargo doc")
                    + " passes."
                )
            )
    elif mk == "workspace":
        facts.append(("Manifest", f"version {code(r['version'])} · MSRV {code(r['msrv'])} · license {esc(r['license'])}."))
        members = code_list(r["workspace_members"])
        facts.append(("Workspace members", members + "."))
        facts.append(("Runtime dependencies", (code_list(r["dependencies"]) if r["dependencies"] else "none") + " (unique external crates across the workspace)."))
        facts.append(("Dev dependencies", (code_list(r["dev_dependencies"]) if r["dev_dependencies"] else "none") + "."))
        facts.append(("Features", (code_list(r["features"]) if r["features"] else "none") + "."))
        files = code_list(r["test_files"]) if r["test_files"] else "none"
        test_line = f"{r['test_count']} repository test functions; files: {files}; command: {code(r['test_command'])}."
        if r.get("test_note"):
            test_line += " " + esc(r["test_note"])
        facts.append(("Tests", test_line))
        outline = " · ".join(esc(h) for h in r["readme_sections"]) if r["readme_sections"] else "README sections linked above"
        facts.append(("README outline", outline + "."))
    elif mk == "go":
        facts.append(("Manifest", f"version {code(r['version'])} · Go {code(r['go_version'])} · module {code(r['module'])} · license {esc(r['license'])}."))
        facts.append(("Runtime dependencies", (code_list(r["dependencies"]) if r["dependencies"] else "none") + "."))
        facts.append(("Tests", f"{r['test_count']} test functions across {len(r['test_files'])} test files; files: {code_list(r['test_files'])}; command: {code(r['test_command'])}."))
        outline = " · ".join(esc(h) for h in r["readme_sections"]) if r["readme_sections"] else "README sections linked above"
        facts.append(("README outline", outline + "."))
    else:
        if r["version"] and r["version"] != "—":
            facts.append(("Version on the shared map", code(r["version"]) + "."))
        facts.append(("Manifest and tests", "maintained in the standalone repository; its CI runs format, lint, test and docs checks."))
    return facts


def render_markdown(records: list[dict]) -> str:
    s = summary(records)
    pending = [r for r in records if r["status"] == "pending"]
    intro = (
        "This is the single, detailed list of every port in the `#rustports` set, "
        "including the pending standalone repositories (the stragglers) and the "
        "earlier crates that sit outside the main publication catalog."
        if pending
        else "This is the single, detailed list of every port in the `#rustports` set, "
        "including the earlier crates that sit outside the main publication catalog."
    )
    pending_bullet = (
        f"- **Pending standalone repositories:** {s['pending']} entries "
        f"({s['pending_rails']} Rails, {s['pending_python']} Python). Their guides, posts, "
        "archives and workspace sources are ready; repository creation waits for GitHub's "
        "limit of 10 new repositories per UTC hour."
        if pending
        else "- **Pending standalone repositories:** 0 entries. Every port has a live standalone repository."
    )
    standalone_note = (
        "`Standalone` says whether its own GitHub repository is live or still pending. "
        if pending
        else "`Standalone` shows the live repository status. "
    )
    lines = [
        "# Unified port catalog",
        "",
        intro,
        "",
        "Generated by `tools/unified_catalog.py` from workspace manifests, crate "
        "READMEs, `tools/port_catalog.py` and the shared site metadata. Run "
        "`python3 tools/sync_workspace.py` to regenerate it. The same records "
        f"render on the site at <{CATALOG_URL}>; the concise table view is at "
        f"<{pc.SITE_URL}/map>. Completeness evidence and backlog gaps are in "
        "[`docs/PORT_READINESS.md`](PORT_READINESS.md).",
        "",
        f"All {s['workspace']} workspace crates document every public item with Rust doc "
        "comments, enable `#![warn(missing_docs)]`, and pass strict rustdoc checks "
        "(`RUSTDOCFLAGS=\"-D warnings\" cargo doc --no-deps --workspace "
        "--all-features --locked --offline`) in both workspaces.",
        "",
        "## Summary",
        "",
        "| Group | Entries | Live standalone | Pending standalone |",
        "|---|---:|---:|---:|",
        f"| Rails gems | {s['rails']} | {s['live_rails']} | {s['pending_rails']} |",
        f"| Python packages | {s['python']} | {s['live_python']} | {s['pending_python']} |",
        f"| Earlier Rust ports | {s['earlier']} | {s['earlier']} | 0 |",
        f"| Go auth port | {s['go_auth']} | {s['go_auth']} | 0 |",
        f"| **Total** | **{s['total']}** | **{s['live']}** | **{s['pending']}** |",
        "",
        f"- **Workspace sources:** {s['workspace']} crates ({s['workspace_rails']} Rails, "
        f"including the {s['top20']} top-20 Rails workspace ports, and {s['workspace_python']} Python).",
        f"- **Additional standalone Rails ports:** {s['remote_extra']} (already live, outside the workspace catalogs).",
        f"- **Earlier ports:** {s['earlier']} Rust crates plus the ironauth Go auth port.",
        pending_bullet,
        f"- **Publication layers:** {s['catalog']} catalog crates, {s['top20']} top-20 Rails "
        f"workspace crates, {s['remote_extra']} additional standalone Rails ports, "
        f"{s['earlier']} earlier Rust ports and 1 Go auth port.",
        "",
    ]
    lines.extend([
        "## Unified list",
        "",
        "All entries in one alphabetical table. `Layer` says where the port lives; "
        + standalone_note
        + "Every entry has a detailed record below the list, and the site version of "
        f"this catalog is at <{CATALOG_URL}>.",
        "",
        "| Port | Group | Layer | Standalone | What it is | Links |",
        "|---|---|---|---|---|---|",
    ])
    for r in records:
        lines.append(
            f"| [`{r['name']}`](#{r['name']}) | {r['group']} | {_md_escape(r['layer'])} | "
            f"{r['status_label']} | {_md_escape(r['description'])} | {_links_text(r)} |"
        )
    if pending:
        lines.extend([
            "",
            "## Pending standalone repositories",
            "",
            f"{s['pending']} ports have no standalone GitHub repository yet. They stay on the "
            "same unified list and detail records above and below; this table shows the "
            "workspace source, target repository name, documentation and ready pieces. "
            "The current names include "
            + ", ".join(f"`{r['name']}`" for r in pending)
            + ".",
            "",
            "| Port | Group | Target repository | Workspace source | Documentation | Ready pieces |",
            "|---|---|---|---|---|---|",
        ])
        for r in pending:
            docs = []
            if r["docs_url"]:
                docs.append(f"[guide]({r['docs_url']})")
            if r["blog_url"]:
                docs.append(f"[how and why]({r['blog_url']})")
            if r["archive_url"]:
                docs.append(f"[archive]({r['archive_url']})")
            if r["readme_url"]:
                docs.append(f"[README]({r['readme_url']})")
            ready = "README, tests, guide, post, source archive"
            if r["is_top20"] and r["status"] == "pending":
                ready += ", workspace tests, target repository name"
            else:
                ready += ", standalone repository tree, MIT license, CI and sync workflows"
            lines.append(
                f"| [`{r['name']}`](#{r['name']}) | {r['group']} | `{r['repo']}` | "
                f"[workspace source]({r['workspace_repo_url']}) | {' · '.join(docs)} | {ready} |"
            )
    else:
        lines.extend([
            "",
            "## Pending standalone repositories",
            "",
            "None. Every port has a live standalone GitHub repository.",
        ])
    lines.extend([
        "",
        "## Detailed records",
        "",
        "Each record lists the upstream package, publication layer, workspace source, "
        "standalone repository status, every documentation link, manifest metadata, "
        "test coverage and README outline where available.",
        "",
    ])
    for r in records:
        lines.append(f"### {r['name']}")
        lines.append("")
        if r["label"] != r["name"]:
            lines.append(f"- **Display label:** {r['label']}")
        lines.append(f"- **Kind:** {_kind_line(r)}.")
        upstream = r["upstream_md"] or r["upstream_plain"]
        if upstream:
            lines.append(f"- **Upstream package:** {upstream}")
        lines.append(f"- **What it does:** {r['description']}")
        if r["workspace_path"]:
            lines.append(
                f"- **Workspace source:** [`{r['workspace_path']}`]({r['workspace_repo_url']}) "
                "in the `rails-ports` workspace."
            )
        else:
            lines.append("- **Workspace source:** Not in the workspace; the source is the standalone repository.")
        if r["status"] == "live":
            standalone = f"[{r['repo']}]({r['target_repo_url']}) — **Live standalone repository**."
        else:
            standalone = (
                f"Target name [`{r['repo']}`]({r['target_repo_url']}) — **Pending standalone repository** "
                "(the target GitHub repository is not created yet; the workspace source is live above)."
            )
        lines.append(f"- **Standalone repository:** {standalone}")
        doc_links = []
        if r["readme_url"]:
            doc_links.append(f"[README]({r['readme_url']})")
        if r["docs_url"]:
            doc_links.append(f"[full guide]({r['docs_url']})")
        if r["blog_url"]:
            doc_links.append(f"[how and why]({r['blog_url']})")
        if r["overview_url"]:
            doc_links.append(f"[overview]({r['overview_url']})")
        if r["archive_url"]:
            doc_links.append(f"[source archive]({r['archive_url']})")
        if r["github_archive_url"]:
            doc_links.append(f"[GitHub archive]({r['github_archive_url']})")
        doc_links.append(f"[port map]({pc.SITE_URL}/map)")
        doc_links.append(f"[web catalog]({CATALOG_URL})")
        lines.append(f"- **Documentation:** {' · '.join(doc_links)}")
        for label, value in _facts(r, False):
            lines.append(f"- **{label}:** {value}")
        lines.append(f"- **Publication status:** {r['publication_note']}")
        lines.append("")
    lines.extend([
        "## Supporting workspace examples (not ports)",
        "",
        "These example apps compose workspace ports and are listed here so no "
        "related workspace item is left out of the unified documentation. They "
        "are not counted in the port totals above.",
        "",
    ])
    for ex in WORKSPACE_EXAMPLES:
        url = f"{pc.GITHUB_ORG}/rails-ports/tree/main/{ex['path']}"
        lines.append(f"- **`{ex['name']}`** — [{ex['path']}]({url}): {ex['description']} Run: `{ex['command']}`.")
    lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def _site_href(url: str | None) -> str:
    if not url:
        return ""
    if url.startswith(pc.SITE_URL):
        rest = url[len(pc.SITE_URL):]
        return rest or "/"
    return url


def _html_link(label: str, url: str | None) -> str:
    if not url:
        return ""
    return f'<a href="{html.escape(_site_href(url), quote=True)}">{html.escape(label)}</a>'


def _record_html(r: dict) -> str:
    parts = []
    docs = []
    if r["readme_url"]:
        docs.append(_html_link("README", r["readme_url"]))
    if r["docs_url"]:
        docs.append(_html_link("full guide", r["docs_url"]))
    if r["blog_url"]:
        docs.append(_html_link("how and why", r["blog_url"]))
    if r["overview_url"]:
        docs.append(_html_link("overview", r["overview_url"]))
    if r["archive_url"]:
        docs.append(_html_link("source archive", r["archive_url"]))
    if r["github_archive_url"]:
        docs.append(_html_link("GitHub archive", r["github_archive_url"]))
    docs.append(_html_link("port map", f"{pc.SITE_URL}/map"))
    docs.append(_html_link("web catalog", CATALOG_URL))

    if r["status"] == "live":
        standalone = (
            f'{_html_link(r["repo"], r["target_repo_url"])} — <strong>Live standalone repository</strong>.'
        )
    else:
        standalone = (
            f'Target name {_html_link(r["repo"], r["target_repo_url"])} — '
            "<strong>Pending standalone repository</strong> (the target GitHub repository is not "
            "created yet; the workspace source is live)."
        )
    if r["is_workspace"]:
        workspace = (
            f'{_html_link(r["workspace_path"], r["workspace_repo_url"])} in the '
            "<code>rails-ports</code> workspace."
        )
    else:
        workspace = "Not in the workspace; the source is the standalone repository."

    if "upstream_html" in r and r["upstream_html"]:
        upstream = r["upstream_html"]
    elif r["upstream_md"]:
        upstream = pc.render_inline(r["upstream_md"])
    else:
        upstream = html.escape(r["upstream_plain"])

    parts.append(f'<li><strong>Kind:</strong> {html.escape(_kind_line(r))}.</li>')
    if upstream:
        parts.append(f"<li><strong>Upstream package:</strong> {upstream}</li>")
    parts.append(f'<li><strong>What it does:</strong> {html.escape(r["description"])}</li>')
    parts.append(f"<li><strong>Workspace source:</strong> {workspace}</li>")
    parts.append(f"<li><strong>Standalone repository:</strong> {standalone}</li>")
    parts.append(f"<li><strong>Documentation:</strong> {' · '.join(docs)}</li>")
    for label, value in _facts(r, True):
        parts.append(f"<li><strong>{html.escape(label)}:</strong> {value}</li>")
    parts.append(f'<li><strong>Publication status:</strong> {html.escape(r["publication_note"])}</li>')
    return "".join(parts)


def render_body_html(records: list[dict]) -> str:
    s = summary(records)
    pending = [r for r in records if r["status"] == "pending"]

    def master_table() -> str:
        rows = []
        for r in records:
            links = [_html_link("source", r["repo_url"])]
            if r["docs_url"]:
                links.append(_html_link("guide", r["docs_url"]))
            if r["blog_url"]:
                links.append(_html_link("how and why", r["blog_url"]))
            elif r["overview_url"]:
                links.append(_html_link("overview", r["overview_url"]))
            if r["archive_url"]:
                links.append(_html_link("archive", r["archive_url"]))
            elif r["github_archive_url"]:
                links.append(_html_link("archive", r["github_archive_url"]))
            rows.append(
                "<tr>"
                f'<td><a href="#{html.escape(r["name"])}"><code>{html.escape(r["label"])}</code></a></td>'
                f'<td>{html.escape(r["group"])}</td>'
                f'<td>{html.escape(r["layer"])}</td>'
                f'<td>{r["status_label"]}</td>'
                f'<td>{html.escape(r["description"])}</td>'
                f'<td>{" · ".join(links)}</td>'
                "</tr>"
            )
        return (
            '<div class="table-wrap"><table><thead><tr>'
            "<th>Port</th><th>Group</th><th>Layer</th><th>Standalone</th><th>What it is</th><th>Links</th>"
            "</tr></thead><tbody>" + "".join(rows) + "</tbody></table></div>"
        )

    def pending_table() -> str:
        rows = []
        for r in pending:
            docs = []
            if r["readme_url"]:
                docs.append(_html_link("README", r["readme_url"]))
            if r["docs_url"]:
                docs.append(_html_link("guide", r["docs_url"]))
            if r["blog_url"]:
                docs.append(_html_link("how and why", r["blog_url"]))
            if r["archive_url"]:
                docs.append(_html_link("archive", r["archive_url"]))
            ready = (
                "README, tests, guide, post, source archive, workspace tests, target repository name"
                if r["is_top20"]
                else "README, tests, guide, post, source archive, standalone repository tree, MIT license, CI and sync workflows"
            )
            source_link = _html_link("workspace source", r["workspace_repo_url"]) if r["workspace_repo_url"] else "—"
            rows.append(
                "<tr>"
                f'<td><a href="#{html.escape(r["name"])}"><code>{html.escape(r["label"])}</code></a></td>'
                f'<td>{html.escape(r["group"])}</td>'
                f'<td><code>{html.escape(r["repo"])}</code></td>'
                f"<td>{source_link}</td>"
                f'<td>{" · ".join(docs)}</td>'
                f"<td>{html.escape(ready)}</td>"
                "</tr>"
            )
        return (
            '<div class="table-wrap"><table><thead><tr>'
            "<th>Port</th><th>Group</th><th>Target repository</th><th>Workspace source</th>"
            "<th>Documentation</th><th>Ready pieces</th>"
            "</tr></thead><tbody>" + "".join(rows) + "</tbody></table></div>"
        )

    detail = []
    for r in records:
        label_extra = f" — {html.escape(r['label'])}" if r["label"] != r["name"] else ""
        detail.append(
            f'<h3 id="{html.escape(r["name"])}"><code>{html.escape(r["name"])}</code>{label_extra}</h3>'
            f'<ul class="catalog-facts">{_record_html(r)}</ul>'
        )

    pending_links = ", ".join(
        f'<a href="#{html.escape(r["name"])}"><code>{html.escape(r["name"])}</code></a>'
        for r in pending
    )
    sub_pending = (
        " Pending standalone repositories stay on the same list, with their workspace source, target name and ready documentation."
        if pending
        else ""
    )
    callout_heading = (
        "One list for every port, stragglers included."
        if pending
        else "One list for every port."
    )
    callout_pending = (
        f"the pending table gathers the {s['pending']} standalone repositories still waiting for GitHub's repository limit, and "
        if pending
        else ""
    )
    pending_card = (
        f'<div class="card"><span class="kicker">Pending standalone</span><strong>{s["pending"]} repositories</strong><p>{s["pending_rails"]} Rails and {s["pending_python"]} Python; workspace source and docs are ready.</p></div>'
        if pending
        else f'<div class="card"><span class="kicker">Top-20 Rails</span><strong>{s["top20"]} repositories</strong><p>All {s["top20"]} top-20 Rails crates have live standalone repositories.</p></div>'
    )
    pending_links_line = (
        f'    <p class="sub" style="font-size:.95rem"><strong>Pending standalone repositories ({s["pending"]}):</strong> {pending_links}.</p>\n'
        if pending
        else ""
    )
    standalone_note = (
        "<code>Standalone</code> says whether its own GitHub repository is live or still pending."
        if pending
        else "<code>Standalone</code> shows the live repository status."
    )
    pending_section = (
        f'    <h2 id="pending-standalones">Pending standalone repositories ({s["pending"]})</h2>\n'
        "    <p>These ports are on the same unified list. Their guides, posts, archives and workspace sources are ready; repository creation waits for GitHub's limit of 10 new repositories per UTC hour.</p>\n"
        f"    {pending_table()}\n"
        if pending
        else '    <h2 id="pending-standalones">Pending standalone repositories (0)</h2>\n'
        "    <p>None. Every port has a live standalone GitHub repository.</p>\n"
    )
    meta_pending = f" · {s['pending']} pending standalone" if pending else ""
    return f"""  <article class="post">
    <p class="meta">Unified catalog · {pc.DATE} · {s['total']} entries · {s['live']} live standalone{meta_pending}</p>
    <h1>Every port, one detailed list.</h1>
    <p class="sub">All {s['total']} ports in one place: {s['rails']} Rails gems, {s['python']} Python packages, {s['earlier']} earlier Rust crates and the ironauth Go auth port.{sub_pending}</p>
    <div class="callout">
      <strong>{callout_heading}</strong>
      The master list below has one row per port, {callout_pending}and the detailed records list each port's source, documentation, manifest metadata, tests and README outline. All {s['workspace']} workspace crates document every public item with Rust doc comments, enable <code>#![warn(missing_docs)]</code>, and pass strict rustdoc checks in both workspaces. Also see the concise <a href="/map">port map</a>, the <a href="/docs/">guide index</a>, the <a href="/blog/">blog index</a>, and the repository copy at <a href="{CATALOG_REPO_URL}">docs/PORT_CATALOG.md</a>.
    </div>
    <div class="cards">
      <div class="card"><span class="kicker">Total entries</span><strong>{s['total']} ports</strong><p>{s['rails']} Rails · {s['python']} Python · {s['earlier']} earlier Rust · 1 Go auth.</p></div>
      <div class="card"><span class="kicker">Live standalone</span><strong>{s['live']} repositories</strong><p>{s['live_rails']} Rails, {s['live_python']} Python, {s['earlier']} earlier Rust and ironauth.</p></div>
      {pending_card}
      <div class="card"><span class="kicker">Workspace crates</span><strong>{s['workspace']} crates</strong><p>{s['workspace_rails']} Rails (with the {s['top20']} top-20 ports) and {s['workspace_python']} Python.</p></div>
    </div>
{pending_links_line}    <h2 id="unified-list">Unified list</h2>
    <p>All {s['total']} entries in alphabetical order. <code>Layer</code> says where the port lives; {standalone_note} Each row links to the detailed record below.</p>
    {master_table()}
{pending_section}    <h2 id="detailed-records">Detailed records</h2>
    <p>Every entry in the unified list has a record here with its upstream package, source, status, documentation links, manifest metadata, tests and README outline where available.</p>
    {''.join(detail)}
    <h2 id="supporting-examples">Supporting workspace examples (not ports)</h2>
    <p>These example apps compose workspace ports and are listed here so no related workspace item is left out of the unified documentation. They are not counted in the port totals above.</p>
    <ul class="catalog-facts">{''.join(f'<li><strong><code>{html.escape(ex["name"])}</code></strong> — {_html_link(ex["path"], pc.GITHUB_ORG + "/rails-ports/tree/main/" + ex["path"])}: {html.escape(ex["description"])} Run: <code>{html.escape(ex["command"])}</code>.</li>' for ex in WORKSPACE_EXAMPLES)}</ul>
    <p class="back"><a href="/">Home</a> · <a href="/map">Port map</a> · <a href="/docs/">All guides</a> · <a href="/blog/">All posts</a></p>
  </article>"""
