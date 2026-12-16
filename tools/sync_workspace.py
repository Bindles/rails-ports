#!/usr/bin/env python3
"""Sync publication links into workspace READMEs and generate docs/PUBLICATION.md."""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import port_catalog as pc  # noqa: E402

ROOT = pc.ROOT
SITE_ID = "d7a8e6a1-4b5c-4d2e-9f10-2a3b4c5d6e7f"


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
    if text != original:
        path.write_text(text)
    if "[port-repo]:" in text:
        return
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
        f"\n[port-repo]: {pc.repo_url(crate['name'])}\n"
        f"[port-docs]: {pc.docs_url(crate['name'])}\n"
        f"[port-blog]: {pc.blog_url(crate['name'])}\n"
        f"[port-map]: {pc.MAP_URL}\n"
    )
    text = header + marker + rest.rstrip() + "\n" + definitions
    path.write_text(text)


def update_root_readme():
    path = ROOT / "README.md"
    text = path.read_text()
    text = text.replace(
        "https://github.com/Bindles/bindles#rust-ports)",
        "https://github.com/Bindles/bindles#rust-ports-rustports)",
    )
    if "**Published:**" not in text:
        marker = "## Install\n"
        published = f"""**Published:** all 30 crates are uploaded as standalone GitHub
repositories with READMEs, MIT licenses, CI workflows, source archives,
guides and how-and-why posts. See the [port map]({pc.SITE_URL}/map),
[docs]({pc.SITE_URL}/docs/), [blog]({pc.SITE_URL}/blog/) and
[`docs/PUBLICATION.md`](docs/PUBLICATION.md) for every repository and link.

"""
        if marker not in text:
            raise ValueError("root README: Install heading missing")
        text = text.replace(marker, published + marker, 1)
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


def update_python_readme():
    path = ROOT / "python-ports" / "README.md"
    text = path.read_text()
    if "**Published:**" not in text:
        marker = "## Crates\n"
        published = f"""**Published:** all 35 crates are uploaded as standalone GitHub
repositories with READMEs, MIT licenses, CI workflows, source archives,
guides and how-and-why posts. See the [port map]({pc.SITE_URL}/map),
[docs]({pc.SITE_URL}/docs/), [blog]({pc.SITE_URL}/blog/) and
[`docs/PUBLICATION.md`](../docs/PUBLICATION.md) for every repository and link.

"""
        if marker not in text:
            raise ValueError("python README: Crates heading missing")
        text = text.replace(marker, published + marker, 1)
    old = "The crates live in this workspace and are not published to crates.io. Use a\npath dependency:"
    new = (
        "The crates are not published to crates.io yet. Inside this workspace use a\n"
        "path dependency; each standalone GitHub repository also installs from git\n"
        "(see the Online links in each crate README):"
    )
    if old in text:
        text = text.replace(old, new, 1)
    path.write_text(text)


def update_tasks():
    path = ROOT / "TASKS.md"
    text = path.read_text()
    line = (
        "- **Publication pass** — all 30 crates uploaded as standalone GitHub\n"
        "  repositories with READMEs, CI, source archives, guides and how-and-why\n"
        "  posts; static site updated to 148 pages with `/map`; map README, release\n"
        "  checklist and scorecard synced. See `docs/PUBLICATION.md`.\n"
    )
    if "**Publication pass**" not in text:
        marker = "\n\nThe API contract for every crate on the board is in"
        if marker not in text:
            raise ValueError("TASKS: marker missing")
        text = text.replace(marker, "\n" + line.rstrip("\n") + marker, 1)
        path.write_text(text)
    path = ROOT / "python-ports" / "TASKS.md"
    text = path.read_text()
    if "**Publication pass**" not in text:
        text = text.rstrip() + (
            "\n\n- **Publication pass** — all 35 crates uploaded as standalone\n"
            "  GitHub repositories with READMEs, CI, source archives, guides and\n"
            "  how-and-why posts; site, map README and workspace docs synced. See\n"
            "  `../docs/PUBLICATION.md`.\n"
        )
        path.write_text(text)


def publication_doc(crates: list[dict]) -> str:
    rails = [c for c in crates if c["group"] == "rails"]
    python = [c for c in crates if c["group"] == "python"]

    def table(items):
        rows = ["| Crate | Repository | Guide | How and why |", "|---|---|---|---|"]
        for c in items:
            n = c["name"]
            rows.append(
                f"| `{n}` | [{c['repo']}]({pc.repo_url(n)}) | "
                f"[docs]({pc.docs_url(n)}) | [how and why]({pc.blog_url(n)}) |"
            )
        return "\n".join(rows)

    return f"""# Publication map

All 65 crates in this workspace are uploaded as standalone MIT GitHub
repositories, with README, CI workflow, source archive, full guide,
how-and-why post and a row in the Bindles map.

- Live site: <{pc.SITE_URL}>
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

## Rails ports (30)

{table(rails)}

## Python ports (35)

{table(python)}

## Site and map sync

- `Bindles/rust-ports` is synced from <{pc.SITE_URL}/packages/site-repo.tar.gz.base64.txt>.
  It holds the 148-page static site, tests, link checker, deploy manifest and
  the base64 source archives under `public/packages/`.
- `Bindles/bindles` is synced from <{pc.SITE_URL}/packages/bindles-repo.tar.gz.base64.txt>.
  It holds the updated README map, `RELEASE.md` and `QUALITY.md`.
- Each crate repository syncs from
  `{pc.SITE_URL}/packages/<repo>.tar.gz.base64.txt` on its Bootstrap commit.
  The archive is a deterministic tar of the standalone repository tree, base64
  encoded because the Sites asset host accepts text files only.
- Every crate repository contains `.github/workflows/ci.yml` (fmt, clippy,
  test, docs) and `.github/workflows/sync.yml` (the bootstrap sync workflow,
  guarded by commit message).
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

## Local checks

- `python3 tools/build_release.py` rebuilds the 65 standalone repositories,
  archives, updated site repository, map repository and deploy folder in
  `/tmp/railspy-export`.
- `cd /tmp/railspy-export/site-repo && bun test && bun check-links.mjs` checks
  all 148 pages and internal links.
- `cd /tmp/railspy-export/verify && cargo test --workspace --all-features --offline`
  compiles and tests all 65 standalone crates together (path deps substituted
  for the two git deps).
"""


def main():
    crates = pc.load_crates()
    for c in crates:
        update_crate_readme(c)
    update_root_readme()
    update_python_readme()
    update_tasks()
    path = ROOT / "docs" / "PUBLICATION.md"
    path.write_text(publication_doc(crates))
    print("workspace READMEs and docs/PUBLICATION.md updated")


if __name__ == "__main__":
    main()
