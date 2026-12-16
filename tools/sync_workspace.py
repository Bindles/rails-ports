#!/usr/bin/env python3
"""Sync publication links into workspace READMEs and generate docs/PUBLICATION.md."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import port_catalog as pc  # noqa: E402
import unified_catalog as uc  # noqa: E402

ROOT = pc.ROOT
SITE_ID = "d7a8e6a1-4b5c-4d2e-9f10-2a3b4c5d6e7f"
LIVE_PYTHON_REPOS = pc.LIVE_PYTHON_REPOS


def publication_counts(crates: list[dict]) -> dict[str, int]:
    return pc.publication_counts(crates)


def remote_extra_crates(crates: list[dict]) -> list[dict]:
    return pc.load_remote_extra_crates(Path("/tmp/ref-rust-ports"), {c["name"] for c in crates})


def site_page_count(crates: list[dict]) -> int:
    extras = len(pc.EXTRA_REMOTE_CRATES) + len(pc.PENDING_TOP20_RAILS_CRATES)
    return publication_counts(crates)["pages"] + 2 * extras + 1


def fix_stale_wording(text: str) -> str:
    """Remove workspace-only wording that is wrong for the standalone repos."""
    text = re.sub(
        r"\(0\.1\.0, path dependency only; not on\s+crates\.io yet\)",
        "(0.1.0)",
        text,
    )
    text = re.sub(r"\(0\.1\.0, path dependency only\)", "(0.1.0)", text)
    text = re.sub(
        r"Not published yet; use it as a path\s+dependency\.",
        "Not on crates.io yet. Inside this workspace use a path dependency; "
        "the standalone GitHub repository installs from git.",
        text,
    )
    text = re.sub(
        r"This crate is part of the local `python-ports` workspace and is not published\s+"
        r"on crates\.io\. Use a path dependency:",
        "This crate is part of the local `python-ports` workspace and is not on "
        "crates.io yet. Inside this workspace use a path dependency; the standalone "
        "GitHub repository installs from git:",
        text,
    )
    text = text.replace(
        "Workspace path dependency (zero dependencies):",
        "Inside this workspace, use a path dependency (zero dependencies):",
    )
    return text


def update_crate_readme(crate: dict):
    path = crate["src_dir"] / "README.md"
    original = path.read_text()
    text = fix_stale_wording(original)
    text = re.sub(r"\n\*\*Online:\*\*[^\n]*\n+", "\n", text, count=1)
    text = re.sub(r"\n{3,}Online:", "\n\nOnline:", text)
    if "[port-repo]:" in text:
        replacements = {
            "port-repo": pc.source_url(crate["name"], crate["group"]),
            "port-docs": pc.docs_url(crate["name"]),
            "port-blog": pc.blog_url(crate["name"]),
            "port-map": pc.MAP_URL,
        }
        for label, url in replacements.items():
            text = re.sub(
                rf"^\[{re.escape(label)}\]: .*$",
                lambda _match, u=url: f"[{label}]: {u}",
                text,
                flags=re.M,
            )
        if text != original:
            path.write_text(text)
        return
    if text != original:
        path.write_text(text)
    text = text.replace(
        "https://github.com/Bindles/bindles#rust-ports)",
        "https://github.com/Bindles/bindles#rust-ports-rustports)",
    )
    text = text.replace(
        "https://github.com/Bindles/bindles#rustports)",
        "https://github.com/Bindles/bindles#rust-ports-rustports)",
    )
    marker = "\n## Install\n"
    if marker not in text:
        raise ValueError(f"{path}: Install heading missing")
    header, rest = text.split(marker, 1)
    online = (
        "Online: [GitHub][port-repo] · [Docs][port-docs] ·\n"
        "[How and why][port-blog] · [Map][port-map]."
    )
    header = header.rstrip() + "\n\n" + online + "\n"
    definitions = (
        f"\n[port-repo]: {pc.source_url(crate['name'], crate['group'])}\n"
        f"[port-docs]: {pc.docs_url(crate['name'])}\n"
        f"[port-blog]: {pc.blog_url(crate['name'])}\n"
        f"[port-map]: {pc.MAP_URL}\n"
    )
    text = header + marker + rest.rstrip() + "\n" + definitions
    path.write_text(text)


def update_root_readme(crates: list[dict]):
    path = ROOT / "README.md"
    text = path.read_text()
    text = text.replace(
        "https://github.com/Bindles/bindles#rust-ports)",
        "https://github.com/Bindles/bindles#rust-ports-rustports)",
    )
    n = publication_counts(crates)
    pending_top20 = len(pc.PENDING_TOP20_RAILS_CRATES)
    live_top20 = len(pc.LIVE_TOP20_RAILS_REPOS)
    catalog_pending_text = (
        f" The other {n['pending']} standalone catalog repositories are queued behind "
        "GitHub's repository creation limit; their READMEs, source archives, guides "
        "and how-and-why posts are ready, and each pending catalog crate has a "
        "standalone repository tree with an MIT license and CI workflows waiting for its repository."
        if n["pending"]
        else ""
    )
    top20_text = (
        f"{live_top20} of them have live standalone repositories and {pending_top20} are pending."
        if pending_top20
        else "All of them have live standalone repositories."
    )
    published = f"""**Published:** {n['live_rails']} of {n['rails'] + pending_top20} workspace Rails crates and
{n['live_python']} of {n['python']} Python crates have live standalone GitHub
repositories.{catalog_pending_text} All {len(crates) + pending_top20} workspace
crates document every public item with Rust doc comments and enable
`#![warn(missing_docs)]`; strict rustdoc checks pass in both workspaces. The
{len(pc.TOP20_RAILS_CRATES)} top-20 Rails gem crates also live in this workspace
under `crates/<name>` with READMEs, tests, guides, posts and source archives;
{top20_text} See the [unified port catalog](docs/PORT_CATALOG.md) for one detailed
list of every port, pending stragglers included, plus the
[port map]({pc.SITE_URL}/map), [web catalog]({pc.SITE_URL}/catalog),
[docs]({pc.SITE_URL}/docs/), [blog]({pc.SITE_URL}/blog/),
[`docs/PUBLICATION.md`](docs/PUBLICATION.md) and
[`Bindles/rust-ports/TOP20.md`](https://github.com/Bindles/rust-ports/blob/main/TOP20.md)
for every crate and link."""
    if "**Published:**" in text:
        text = re.sub(
            r"\*\*Published:\*\*.*?(?=\n## Install)",
            lambda _match: published + "\n",
            text,
            count=1,
            flags=re.S,
        )
    else:
        marker = "## Install\n"
        if marker not in text:
            raise ValueError("root README: Install heading missing")
        text = text.replace(marker, published + "\n\n" + marker, 1)
    old = (
        "No crate is on crates.io yet: use workspace path dependencies. Each crate\n"
        "README has its own install line. Example:"
    )
    new = (
        "No crate is on crates.io yet. Inside this workspace use path dependencies;\n"
        "each crate's standalone GitHub repository installs from git. Each crate\n"
        "README has its own install line and Online links. Example:"
    )
    if old in text:
        text = text.replace(old, new, 1)
    path.write_text(text)


def update_python_readme(crates: list[dict]):
    path = ROOT / "python-ports" / "README.md"
    text = path.read_text()
    n = publication_counts(crates)
    live_names = ", ".join(f"`{name}`" for name in LIVE_PYTHON_REPOS if any(c["name"] == name for c in crates))
    pending = n["pending_python"]
    github_text = (
        f"On GitHub, {n['live_python']} standalone Python repositories ({live_names}) "
        f"are live; the other {pending} are pending GitHub's limit of 10 new repositories per UTC hour."
        if pending
        else f"On GitHub, all {n['live_python']} standalone Python repositories "
        f"({live_names}) are live."
    )
    published = f"""**Publication:** site guides, how-and-why posts and source archives exist
for all {n['python']} crates. {github_text} Every Python crate documents every public
item with Rust doc comments and enables `#![warn(missing_docs)]`. Every crate is on the
[unified port catalog](../docs/PORT_CATALOG.md) with its status and details.
See the [port map]({pc.SITE_URL}/map), [web catalog]({pc.SITE_URL}/catalog),
[docs]({pc.SITE_URL}/docs/), [blog]({pc.SITE_URL}/blog/) and
[`docs/PUBLICATION.md`](../docs/PUBLICATION.md)."""
    if re.search(r"\*\*(?:Published|Publication):\*\*", text):
        text = re.sub(
            r"\*\*(?:Published|Publication):\*\*.*?(?=\n## Crates)",
            lambda _match: published + "\n",
            text,
            count=1,
            flags=re.S,
        )
    else:
        marker = "## Crates\n"
        if marker not in text:
            raise ValueError("python README: Crates heading missing")
        text = text.replace(marker, published + "\n\n" + marker, 1)
    old = "The crates live in this workspace and are not published to crates.io. Use a\npath dependency:"
    new = (
        "The crates are not published to crates.io yet. Inside this workspace use a\n"
        "path dependency; each standalone GitHub repository also installs from git\n"
        "(see the Online links in each crate README):"
    )
    if old in text:
        text = text.replace(old, new, 1)
    path.write_text(text)


def update_tasks(crates: list[dict]):
    n = publication_counts(crates)
    path = ROOT / "TASKS.md"
    text = path.read_text()
    pending_top20 = len(pc.PENDING_TOP20_RAILS_CRATES)
    line = (
        f"- **Publication pass** — {n['live']} of {n['new']} built crate records have live\n"
        f"  standalone repositories ({n['live_rails']} Rails, {n['live_python']} Python);\n"
        f"  {n['pending']} built crate records and {pending_top20} top-20 Rails workspace\n"
        "  crates await GitHub's\n"
        "  repository creation limit. Every crate has a README, MIT license, CI or\n"
        "  workspace tests, source archive, guide and how-and-why post; static site\n"
        f"  updated to {site_page_count(crates)} pages with `/map` and `/catalog`; unified\n"
        "  catalog generated at `docs/PORT_CATALOG.md`; every workspace crate documents\n"
        "  every public item with rustdoc and enables `#![warn(missing_docs)]`; strict\n"
        "  rustdoc checks pass in both workspaces; map README, release checklist and\n"
        "  scorecard synced. See `docs/PUBLICATION.md`.\n"
    )
    if "**Publication pass**" in text:
        text = re.sub(
            r"- \*\*Publication pass\*\* — .*?(?=\n\nThe API contract)",
            lambda _match: line.rstrip("\n"),
            text,
            count=1,
            flags=re.S,
        )
    else:
        marker = "\n\nThe API contract for every crate on the board is in"
        if marker not in text:
            raise ValueError("TASKS: marker missing")
        text = text.replace(marker, "\n" + line.rstrip("\n") + marker, 1)
    path.write_text(text)
    path = ROOT / "python-ports" / "TASKS.md"
    text = path.read_text()
    live_names = ", ".join(f"`{name}`" for name in LIVE_PYTHON_REPOS if any(c["name"] == name for c in crates))
    pending = n["pending_python"]
    github_text = (
        f"{n['live_python']} standalone GitHub repositories ({live_names}) are live and "
        f"{pending} are pending GitHub's limit of 10 new repositories per UTC hour."
        if pending
        else f"all {n['live_python']} standalone GitHub repositories ({live_names}) are live."
    )
    line = (
        "- **Publication pass** — site pages, archives, guides and how-and-why posts\n"
        f"  are ready for all {n['python']} crates; {github_text} Every crate documents every public item\n"
        "  with rustdoc and enables `#![warn(missing_docs)]`. Every crate is on the\n"
        "  unified catalog at `../docs/PORT_CATALOG.md`. The shared site now has\n"
        f"  {site_page_count(crates)} pages including `/catalog`; map README, workspace docs and\n"
        "  `docs/PUBLICATION.md` are synced. See `../docs/PUBLICATION.md`.\n"
    )
    if "**Publication pass**" in text:
        text = re.sub(
            r"- \*\*Publication pass\*\* — .*",
            lambda _match: line.rstrip("\n"),
            text,
            count=1,
            flags=re.S,
        ).rstrip() + "\n"
    else:
        text = text.rstrip() + "\n\n" + line.rstrip("\n") + "\n"
    path.write_text(text)


def publication_doc(crates: list[dict]) -> str:
    rails = [c for c in crates if c["group"] == "rails"]
    python = [c for c in crates if c["group"] == "python"]
    n = publication_counts(crates)
    live_names = ", ".join(f"`{name}`" for name in LIVE_PYTHON_REPOS if any(c["name"] == name for c in crates))
    all_records = uc.collect(Path("/tmp/ref-rust-ports"))
    extra_ports = [
        {
            "name": r["name"],
            "label": r["label"],
            "group": r["group"],
            "repo": r["repo"],
            "repo_url": r["repo_url"],
        }
        for r in all_records
        if r["is_extra_remote"] or (r["is_top20"] and r["status"] == "pending")
    ]
    extra_workspace = [c for c in extra_ports if "/rails-ports/tree/" in (c.get("repo_url") or "")]
    extra_standalone = [c for c in extra_ports if c not in extra_workspace]
    catalog_live_rails = len(rails) - n["pending_rails"]
    pending_standalone = n["pending"] + len(extra_workspace)
    pending_catalog_lines = [
        f"- `{c['name']}` ({c['group']}) — target [{c['repo']}]({pc.repo_url(c['name'])}) · "
        f"[workspace source]({pc.source_url(c['name'], c['group'])})"
        for c in [*rails, *python]
        if not c["standalone_live"]
    ]
    pending_extra_lines = [
        f"- `{c['label']}` (rails workspace) — [workspace source]({c.get('repo_url')}) · "
        "standalone repository pending"
        for c in extra_workspace
    ]
    pending_list = "\n".join(pending_catalog_lines + pending_extra_lines)
    extra_ports_lines = "\n".join(
        f"- `{c['label']}` — [guide]({pc.docs_url(c['name'])}) · "
        f"[how and why]({pc.blog_url(c['name'])}) · "
        f"[source]({c.get('repo_url') or pc.GITHUB_ORG + '/' + c['repo']})"
        for c in extra_ports
    )
    site_pages = n["pages"] + 2 * len(extra_ports) + 1
    live_top20 = len(pc.LIVE_TOP20_RAILS_REPOS)
    pending_intro_parts = []
    if n["pending"]:
        pending_intro_parts.append(
            f"The {n['pending']} pending catalog crates have a standalone repository tree "
            "(README, MIT license, CI/sync workflows), source archive, guide, how-and-why "
            "post and map entry ready."
        )
    if extra_workspace:
        pending_intro_parts.append(
            f"The {len(extra_workspace)} top-20 Rails workspace crates have a README, tests, "
            "guide, how-and-why post and source archive in `rails-ports`; their standalone "
            "repositories are queued for a later repository-creation window."
        )
    pending_intro = " ".join(pending_intro_parts) + (
        " GitHub limits new repository creation per hour, so all of these are queued for a later window."
        if pending_standalone
        else ""
    )
    if n["pending_python"]:
        python_note = (
            f" Pending (rate-limited; target URL): the other {n['pending_python']} crates; "
            f"they are listed under [Pending standalone repositories](#pending-standalone-repositories-{pending_standalone})."
        )
    else:
        python_note = f" All {len(python)} Python crates have live standalone repositories."
    built_total = len(crates)
    built_rails_catalog = len(rails) - live_top20
    built_live = n["live_rails"] + n["live_python"]
    built_live_text = (
        f"all {built_total} have live standalone repositories on GitHub"
        if n["pending"] == 0
        else f"{built_live} have live standalone repositories on GitHub and {n['pending']} are pending"
    )
    unified_total = (
        len(rails) + len(extra_workspace) + len(python) + len(extra_standalone)
        + len(uc.EARLIER_PORTS)
    )
    workspace_rails_total = len(rails) + len(extra_workspace)

    def table(items):
        rows = ["| Crate | Repository | Guide | How and why |", "|---|---|---|---|"]
        for c in items:
            crate_name = c["name"]
            if c["standalone_live"]:
                link = f"[{c['repo']}]({pc.repo_url(crate_name)})"
            else:
                link = (
                    f"[{c['repo']}]({pc.repo_url(crate_name)}) (pending; "
                    f"[source]({pc.source_url(crate_name, c['group'])}))"
                )
            rows.append(
                f"| `{crate_name}` | {link} | "
                f"[docs]({pc.docs_url(crate_name)}) | [how and why]({pc.blog_url(crate_name)}) |"
            )
        return "\n".join(rows)

    return f"""# Publication map

The publication set covers {built_total + len(extra_ports)} new port records:
{built_total} built crate records across the two workspaces ({built_rails_catalog}
Rails catalog crates, {live_top20} live top-20 Rails crates and {len(python)}
Python crates) plus {len(extra_ports)} extra Rails ports ({len(extra_standalone)}
additional standalone Rails ports and {len(extra_workspace)} pending top-20 Rails
workspace crates). Every new port record has a README, full guide, how-and-why
post and a row in the Bindles map; every built crate record also has a
deterministic source archive, and every live standalone repository carries an MIT
license and CI/sync workflows. As of 16 December 2026, of the {built_total} built
crate records ({built_rails_catalog} Rails catalog crates, {live_top20} top-20
Rails crates and {len(python)} Python crates), {built_live_text}. In addition,
{len(extra_standalone)} extra standalone Rails repositories are live and
{len(extra_workspace)} top-20 Rails workspace crates live in the `rails-ports`
workspace awaiting standalone repositories. The target URLs and workspace sources
are listed below. The Python crates in the first publication batch were selected
for broad utility and strong test coverage; `markupsafe` followed because the
published `markdown` crate installs it from Git.

## Unified catalog

The single, detailed list of every port is [`docs/PORT_CATALOG.md`](PORT_CATALOG.md)
and its site rendering is <{pc.SITE_URL}/catalog>. It covers all {unified_total}
entries on one alphabetical list and has a detailed record for each: the
{workspace_rails_total} Rails workspace crates ({built_rails_catalog} Rails catalog
crates and {len(pc.TOP20_RAILS_CRATES)} top-20 Rails crates, {live_top20} of them
with live standalone repositories), {len(python)} Python catalog crates, the
{len(extra_standalone)} extra standalone Rails ports, the four earlier Rust crates
and `ironauth`, with workspace source, standalone status, documentation links,
manifest metadata, dependencies, features, tests and README outline. The pending
standalone stragglers share the same list and tables; this document remains the
publication and deployment checklist.
""" + f"""

- Live site: <{pc.SITE_URL}>
- Unified catalog: [`docs/PORT_CATALOG.md`](PORT_CATALOG.md) — <{pc.SITE_URL}/catalog>
- Port map: <{pc.SITE_URL}/map>
- Docs index: <{pc.SITE_URL}/docs/>
- Blog index: <{pc.SITE_URL}/blog/>
- GitHub map: <{pc.MAP_URL}>
- Freebuff Site: `bindles-rust-ports`, site ID `{SITE_ID}`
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

## Rails ports ({len(rails)})

{table(rails)}

## Python ports ({len(python)})

Live: {live_names}.{python_note}

{table(python)}

## Pending standalone repositories ({pending_standalone})

{pending_intro}

{pending_list}

## Site and map sync

- `Bindles/rust-ports` is synced from <{pc.SITE_URL}/packages/site-repo.tar.gz.base64.txt>.
  It holds the {site_pages}-page static site, tests, link checker, deploy manifest and
  the base64 source archives under `public/packages/`.
- `Bindles/bindles` is synced from <{pc.SITE_URL}/packages/bindles-repo.tar.gz.base64.txt>.
  It holds the updated README map, `RELEASE.md` and `QUALITY.md`.
- Each crate repository syncs from
  `{pc.SITE_URL}/packages/<repo>.tar.gz.base64.txt` on push to `main` or a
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

- `active-job` — <{pc.SITE_URL}/docs/active-job> — <https://github.com/Bindles/active-job>
- `toggles` — <{pc.SITE_URL}/docs/toggles> — <https://github.com/Bindles/toggles>
- `inbound-email` — <{pc.SITE_URL}/docs/inbound-email> — <https://github.com/Bindles/inbound-email>
- `fictory` — <{pc.SITE_URL}/docs/fictory> — <https://github.com/Bindles/fictory>
- `ironauth` (Go auth port) — <{pc.SITE_URL}/blog/go-auth-port> — <https://github.com/Bindles/ironauth>

## Additional Rails ports on the same site ({len(extra_ports)})

These Rails ports share the same site, map and format. They are separate
repositories (or workspace crates in `rails-ports`) outside the workspace counts
above:

{extra_ports_lines}

## Local checks

- `python3 tools/build_release.py` clones or refreshes `Bindles/rust-ports` and
  `Bindles/bindles` in `/tmp/ref-rust-ports` and `/tmp/ref-bindles`, then rebuilds
  the {built_total} built crate records, their standalone repository trees and archives,
  the merged {site_pages}-page site repository, map repository and deploy folder
  in `/tmp/railspy-export`.
- `cd /tmp/railspy-export/site-repo && bun test && bun check-links.mjs` checks
  all {site_pages} pages and internal links.
- `cd /tmp/railspy-export/verify && cargo test --workspace --all-features --offline`
  compiles and tests all {built_total} built crate records together (path deps substituted
  for the two git deps).
"""


def main():
    crates = pc.load_crates()
    for c in crates:
        update_crate_readme(c)
    update_root_readme(crates)
    update_python_readme(crates)
    update_tasks(crates)
    path = ROOT / "docs" / "PUBLICATION.md"
    path.write_text(publication_doc(crates))
    records = uc.collect(Path("/tmp/ref-rust-ports"))
    expected = (
        len(crates)
        + len(pc.PENDING_TOP20_RAILS_CRATES)
        + len(pc.EXTRA_REMOTE_CRATES)
        + len(uc.EARLIER_PORTS)
    )
    if len(records) != expected:
        raise ValueError(f"unified catalog has {len(records)} entries, expected {expected}")
    markdown = uc.render_markdown(records)
    headings = re.findall(r"^### (\S+)$", markdown, re.M)
    if len(headings) != len(records) or set(headings) != {r["name"] for r in records}:
        raise ValueError("unified catalog detail headings do not match its records")
    (ROOT / "docs" / "PORT_CATALOG.md").write_text(markdown)
    print(f"workspace READMEs, docs/PUBLICATION.md and docs/PORT_CATALOG.md updated ({len(records)} entries)")


if __name__ == "__main__":
    main()
