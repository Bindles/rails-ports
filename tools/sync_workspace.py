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


def live_python_names(crates: list[dict]) -> str:
    names = {c["name"] for c in crates if c["group"] == "python"}
    return ", ".join(f"`{name}`" for name in pc.LIVE_PYTHON_REPOS if name in names)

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


def update_root_readme(n: dict[str, int]):
    path = ROOT / "README.md"
    text = path.read_text()
    text = text.replace(
        "https://github.com/Bindles/bindles#rust-ports)",
        "https://github.com/Bindles/bindles#rust-ports-rustports)",
    )
    catalog_pending_text = (
        f" The other {n['pending']} standalone repositories are queued behind "
        "GitHub's repository creation limit; their READMEs, source archives, guides "
        "and how-and-why posts are ready."
        if n["pending"]
        else ""
    )
    top20_text = (
        f"{n['top20_live']} of them have live standalone repositories and "
        f"{n['top20_pending']} are pending."
        if n["top20_pending"]
        else "All of them have live standalone repositories."
    )
    catalog_extra = ", pending stragglers included" if n["pending"] else ""
    published = f"""**Published:** {n['workspace_live_rails']} of {n['workspace_rails']} workspace Rails crates and
{n['workspace_live_python']} of {n['workspace_python']} Python crates have live standalone GitHub
repositories.{catalog_pending_text} All {n['workspace']} workspace
crates document every public item with Rust doc comments and enable
`#![warn(missing_docs)]`; strict rustdoc checks pass in both workspaces. The
{len(pc.TOP20_RAILS_CRATES)} top-20 Rails gem crates also live in this workspace
under `crates/<name>` with READMEs, tests, guides, posts and source archives.
{top20_text} See the [unified port catalog](docs/PORT_CATALOG.md) for one detailed
list of every port{catalog_extra} and the [readiness audit](docs/PORT_READINESS.md)
for completeness and gaps, plus the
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
    if not n["pending"]:
        old_pending_install = (
            "crate with a live standalone GitHub repository also installs from git, and\n"
            "pending crates link their workspace source. Each crate README has its own\n"
        )
        new_live_install = (
            "crate with a live standalone GitHub repository also installs from git. Each\n"
            "crate README has its own\n"
        )
        if old_pending_install in text:
            text = text.replace(old_pending_install, new_live_install, 1)
    path.write_text(text)


def update_python_readme(crates: list[dict], n: dict[str, int]):
    path = ROOT / "python-ports" / "README.md"
    text = path.read_text()
    live_names = live_python_names(crates)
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


def update_tasks(crates: list[dict], n: dict[str, int]):
    path = ROOT / "TASKS.md"
    text = path.read_text()
    pending_text = (
        f"{n['pending']} standalone\n  repositories ({n['pending_rails']} Rails, {n['pending_python']} Python) await\n  GitHub's repository creation limit."
        if n["pending"]
        else "no standalone repositories are pending."
    )
    line = (
        f"- **Publication pass** — {n['live']} of {n['total']} catalog records have live\n"
        f"  standalone repositories ({n['live_rails']} Rails, {n['live_python']} Python,\n"
        f"  {n['earlier']} earlier Rust and {n['go_auth']} Go auth); {pending_text} Every crate has a README, MIT license,\n"
        "  CI or workspace tests, source archive, guide and how-and-why post; static site\n"
        f"  updated to {n['pages']} pages with `/map` and `/catalog`; unified\n"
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
    live_names = live_python_names(crates)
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
        f"  {n['pages']} pages including `/catalog`; map README, workspace docs and\n"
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


def publication_doc(
    built_crates: list[dict],
    all_crates: list[dict],
    all_records: list[dict],
    n: dict[str, int],
) -> str:
    rails = [c for c in built_crates if c["group"] == "rails"]
    python = [c for c in built_crates if c["group"] == "python"]
    live_names = live_python_names(all_crates)
    extra_ports = [
        r
        for r in all_records
        if r["is_extra_remote"] or (r["is_top20"] and r["status"] == "pending")
    ]
    pending_records = [r for r in all_records if r["status"] == "pending"]
    pending_catalog = [r for r in pending_records if not r["is_top20"]]
    pending_top20 = [r for r in pending_records if r["is_top20"]]
    extra_standalone = [c for c in extra_ports if c["status"] == "live"]
    extra_workspace = [c for c in extra_ports if c["status"] == "pending"]
    pending_standalone = n["pending"]
    pending_lines = []
    for r in pending_records:
        if r["is_top20"]:
            pending_lines.append(
                f"- `{r['name']}` (rails workspace) — [workspace source]({r['source_url']}) · standalone repository pending"
            )
        else:
            pending_lines.append(
                f"- `{r['name']}` ({r['group']}) — target [{r['repo']}]({r['target_repo_url']}) · "
                f"[workspace source]({r['source_url']})"
            )
    pending_list = "\n".join(pending_lines)
    extra_ports_lines = "\n".join(
        f"- `{c['label']}` — [guide]({pc.docs_url(c['name'])}) · "
        f"[how and why]({pc.blog_url(c['name'])}) · "
        f"[source]({c.get('repo_url') or pc.GITHUB_ORG + '/' + c['repo']})"
        for c in extra_ports
    )
    site_pages = n["pages"]
    live_top20 = n["top20_live"]
    if extra_workspace:
        extra_summary = (
            f"plus {len(extra_ports)} extra Rails ports ({len(extra_standalone)} "
            f"additional standalone Rails ports and {len(extra_workspace)} pending top-20 Rails "
            "workspace crates)."
        )
        extra_live_sentence = (
            f"In addition,\n{len(extra_standalone)} extra standalone Rails repositories are live and\n"
            f"{len(extra_workspace)} top-20 Rails workspace crates live in the `rails-ports`\n"
            "workspace awaiting standalone repositories."
        )
        extra_section_intro = (
            "They are additional\nstandalone repositories or pending top-20 Rails workspace crates; the pending\n"
            "workspace crates are also included in the workspace counts above:"
        )
    else:
        extra_summary = f"plus {len(extra_ports)} extra standalone Rails ports."
        extra_live_sentence = f"In addition,\n{len(extra_standalone)} extra standalone Rails repositories are live."
        extra_section_intro = "Each has its own standalone repository:"
    pending_intro_parts = []
    if pending_catalog:
        pending_intro_parts.append(
            f"The {len(pending_catalog)} pending catalog crates have a standalone repository tree "
            "(README, MIT license, CI/sync workflows), source archive, guide, how-and-why "
            "post and map entry ready."
        )
    if pending_top20:
        pending_intro_parts.append(
            f"The {len(pending_top20)} top-20 Rails workspace crates have a README, tests, "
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
    built_total = len(built_crates)
    built_rails_catalog = sum(1 for c in rails if c["name"] not in pc.TOP20_RAILS_CRATES)
    built_live = sum(1 for c in built_crates if pc.crate_live(c))
    built_live_text = (
        f"all {built_total} have live standalone repositories on GitHub"
        if built_live == built_total
        else f"{built_live} have live standalone repositories on GitHub and {built_total - built_live} are pending"
    )
    unified_total = n["total"]
    workspace_rails_total = n["workspace_rails"]
    if pending_standalone:
        unified_tail = (
            "The pending\nstandalone stragglers share the same list and tables; this document remains the\n"
            "publication and deployment checklist."
        )
        pending_section = (
            f"## Pending standalone repositories ({pending_standalone})\n\n"
            f"{pending_intro}\n\n{pending_list}"
        )
    else:
        unified_tail = (
            "All entries have live standalone repositories; this document remains the\n"
            "publication and deployment checklist. The completeness audit is in\n"
            "[`docs/PORT_READINESS.md`](PORT_READINESS.md)."
        )
        pending_section = (
            "## Pending standalone repositories (0)\n\n"
            "None. Every catalog entry has a live standalone repository."
        )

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

The publication set covers {n['new']} new port records:
{built_total} built crate records across the two workspaces ({built_rails_catalog}
Rails catalog crates, {live_top20} live top-20 Rails crates and {len(python)}
Python crates) {extra_summary} Every new port record has a README, full guide, how-and-why
post and a row in the Bindles map; every built crate record also has a
deterministic source archive, and every live standalone repository carries an MIT
license and CI/sync workflows. As of 16 December 2026, of the {built_total} built
crate records ({built_rails_catalog} Rails catalog crates, {live_top20} top-20
Rails crates and {len(python)} Python crates), {built_live_text}. {extra_live_sentence} The target URLs and workspace sources
are listed below. The Python crates in the first publication batch were selected
for broad utility and strong test coverage; `markupsafe` followed because the
published `markdown` crate installs it from Git.

## Unified catalog

The single, detailed list of every port is [`docs/PORT_CATALOG.md`](PORT_CATALOG.md)
and its site rendering is <{pc.SITE_URL}/catalog>. It covers all {unified_total}
entries on one alphabetical list and has a detailed record for each: the
{workspace_rails_total} Rails workspace crates ({built_rails_catalog} Rails catalog
crates and {n['top20']} top-20 Rails crates, {live_top20} of them
with live standalone repositories), {n['workspace_python']} Python catalog crates, the
{len(extra_standalone)} extra standalone Rails ports, the {n['earlier']} earlier Rust crates
and `ironauth`, with workspace source, standalone status, documentation links,
manifest metadata, dependencies, features, tests and README outline. {unified_tail}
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

Four crate names collided with existing unrelated repositories, so their
standalone repositories use a suffix while the crate and docs pages keep the
original names:

- `interactor` -> `Bindles/interactor-rs`
- `wisper` -> `Bindles/wisper-rs`
- `dotenv` -> `Bindles/dotenv-rs`
- `jbuilder` -> `Bindles/jbuilder-rs` (the existing `Bindles/jbuilder` is a fork of `rails/jbuilder`)

`Bindles/jbuilder`, `Bindles/wisper`, `Bindles/interactor` and `Bindles/dotenv` were not modified.

## Rails ports ({len(rails)})

{table(rails)}

## Python ports ({len(python)})

Live: {live_names}.{python_note}

{table(python)}

{pending_section}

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

The earlier {n['earlier']} Rust ports and the Go auth port remain on the site and map:

- `active-job` — <{pc.SITE_URL}/docs/active-job> — <https://github.com/Bindles/active-job>
- `toggles` — <{pc.SITE_URL}/docs/toggles> — <https://github.com/Bindles/toggles>
- `inbound-email` — <{pc.SITE_URL}/docs/inbound-email> — <https://github.com/Bindles/inbound-email>
- `fictory` — <{pc.SITE_URL}/docs/fictory> — <https://github.com/Bindles/fictory>
- `iron` (Rust framework) — <{pc.SITE_URL}/docs/iron> · <https://iron.freebuff.site> — <https://github.com/Bindles/iron>
- `ironauth` (Go auth port) — <{pc.SITE_URL}/blog/go-auth-port> — <https://github.com/Bindles/ironauth>

## Additional Rails ports on the same site ({len(extra_ports)})

These Rails ports share the same site, map and format. {extra_section_intro}

{extra_ports_lines}

## Local checks

- `python3 tools/build_release.py` clones or refreshes `Bindles/rust-ports` and
  `Bindles/bindles` in `/tmp/ref-rust-ports` and `/tmp/ref-bindles`, then rebuilds
  the {built_total} built crate records and their standalone repository trees, the
  source archives for all {n['workspace']} workspace crates plus the 6 extra
  standalone Rails archives rebuilt from `remote-ports/`, the merged
  {site_pages}-page site repository, map repository and deploy folder in
  `/tmp/railspy-export`.
- `cd /tmp/railspy-export/site-repo && bun test && bun check-links.mjs` checks
  all {site_pages} pages and internal links.
- `cd /tmp/railspy-export/verify && cargo test --workspace --all-features --offline`
  compiles and tests all {built_total} built crate records together (path deps substituted
  for the two git deps).
"""


def main():
    all_crates = pc.load_crates(include_top20=True)
    built_crates = [c for c in all_crates if pc.is_built_crate(c["name"], c["group"])]
    n = pc.publication_counts_for(all_crates)
    for c in built_crates:
        update_crate_readme(c)
    update_root_readme(n)
    update_python_readme(all_crates, n)
    update_tasks(all_crates, n)
    records = uc.collect(pc.DEFAULT_REF_SITE)
    if uc.summary(records) != n:
        raise ValueError("unified catalog counts do not match publication counts")
    path = ROOT / "docs" / "PUBLICATION.md"
    path.write_text(publication_doc(built_crates, all_crates, records, n))
    if len(records) != n["total"]:
        raise ValueError(f"unified catalog has {len(records)} entries, expected {n['total']}")
    markdown = uc.render_markdown(records)
    headings = re.findall(r"^### (\S+)$", markdown, re.M)
    if len(headings) != len(records) or set(headings) != {r["name"] for r in records}:
        raise ValueError("unified catalog detail headings do not match its records")
    (ROOT / "docs" / "PORT_CATALOG.md").write_text(markdown)
    import readiness  # noqa: PLC0415

    (ROOT / "docs" / "PORT_READINESS.md").write_text(readiness.render(records))
    print(
        f"workspace READMEs, docs/PUBLICATION.md, docs/PORT_CATALOG.md and "
        f"docs/PORT_READINESS.md updated ({len(records)} entries)"
    )


if __name__ == "__main__":
    main()
