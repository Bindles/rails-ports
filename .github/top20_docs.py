import re
from pathlib import Path

SITE = "https://bindles-rust-ports-7k5h3q.freebuff.site"
SOURCE = "https://github.com/Bindles/rails-ports/tree/main/crates"
SLUGS = [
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
]

p = Path("TASKS.md")
s = p.read_text(encoding="utf-8")
if "Top 20 wave (2026-12-16)" not in s:
    log_entry = (
        "- **Top 20 wave (2026-12-16)** — 20 more Rails gems ported in this workspace: "
        "`omniauth`, `doorkeeper`, `jbuilder`, `httparty`, `carrierwave`, "
        "`public-activity`, `enumerize`, `view-component`, `rack-cors`, "
        "`impressionist`, `useragent`, `noticed`, `lograge`, `meta-tags`, "
        "`strong-migrations`, `counter-cache`, `dry-types`, `mobility`, "
        "`dry-monads`, `vcr`. Each has `Cargo.toml`, `src/lib.rs` with a runnable "
        "doctest, `tests/basic.rs` and `README.md`. Workspace CI runs "
        "`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets "
        "--all-features --locked -- -D warnings` and `cargo test --workspace "
        "--all-features --locked`. Guides, how-and-why posts, source archives, the "
        "site map, `Bindles/rust-ports/TOP20.md` and the `Bindles/bindles` map "
        "README are updated. Not published to crates.io yet."
    )
    s = s.replace("## Delivery log\n", "## Delivery log\n\n" + log_entry + "\n", 1)
    rows = "\n".join(
        f"| Top 20 | {slug} | {slug} | `{slug}` | — | DONE |" for slug in SLUGS
    )
    board = (
        "### Top 20 wave (2026-12-16)\n\n"
        "| Wave | Card | Ports (gem) | Crate(s) | Est. | Status |\n"
        "|---|---|---|---|---|---|\n"
        + rows
        + "\n\n"
    )
    if "\n## Cards\n" not in s:
        raise SystemExit("TASKS.md: ## Cards heading not found")
    s = s.replace("\n## Cards\n", "\n" + board + "## Cards\n", 1)
    p.write_text(s, encoding="utf-8")
    print("TASKS updated")
else:
    print("TASKS already updated")

p = Path("docs/PUBLICATION.md")
s = p.read_text(encoding="utf-8")
if "Top 20 Rails ports (in this workspace)" not in s:
    s = re.sub(
        r"All 65 crates in this workspace are uploaded as standalone MIT GitHub\s+repositories, with README, CI workflow, source archive, full guide,\s+how-and-why post and a row in the Bindles map\.",
        "This workspace has 50 Rails gem port crates. The 30 earlier crates are uploaded\n"
        "as standalone MIT GitHub repositories, each with a README, CI workflow, source\n"
        "archive, full guide, how-and-why post and a row in the Bindles map. The 20 new\n"
        "top-20 crates live in this workspace under `crates/<name>`; each has a README,\n"
        "tests, source archive, full guide, how-and-why post and a row in the site map\n"
        "and the Bindles map. Standalone repositories for the 20 new crates were not\n"
        "created yet (GitHub repository creation was rate-limited).",
        s,
        count=1,
    )
    s = s.replace("## Rails ports (30)", "## Rails ports — earlier standalone crates (30)", 1)
    rows = "\n".join(
        f"| `{slug}` | [crates/{slug}]({SOURCE}/{slug}) | [docs]({SITE}/docs/{slug}) | [how and why]({SITE}/blog/{slug}-how-and-why) |"
        for slug in SLUGS
    )
    section = (
        "## Top 20 Rails ports (in this workspace)\n\n"
        "| Crate | Source | Guide | How and why |\n"
        "|---|---|---|---|\n"
        + rows
        + "\n\n"
    )
    if "## Python ports (35)" not in s:
        raise SystemExit("PUBLICATION.md: Python ports heading not found")
    s = s.replace("## Python ports (35)", section + "## Python ports (35)", 1)
    s = s.replace("148-page", "214-page").replace("all 148 pages", "all 214 pages")
    s = s.replace("rebuilds the 65 standalone repositories", "rebuilds the 65 earlier standalone repositories", 1)
    s = s.replace("compiles and tests all 65 standalone crates together", "compiles and tests the 65 earlier standalone crates together", 1)
    needle = (
        "- Every crate repository contains `.github/workflows/ci.yml` (fmt, clippy,\n"
        "  test, docs) and `.github/workflows/sync.yml` (the bootstrap sync workflow,\n"
        "  guarded by commit message)."
    )
    if needle in s:
        s = s.replace(
            needle,
            needle
            + "\n- The 20 new crates live in `Bindles/rails-ports` and run under the single\n"
            "  workspace CI workflow (`.github/workflows/ci.yml`: fmt, clippy and tests with\n"
            "  `--locked`); they do not have standalone repositories or sync workflows yet.",
            1,
        )
    else:
        print("WARN: standalone workflow bullet pattern not found")
    p.write_text(s, encoding="utf-8")
    print("PUBLICATION updated")
else:
    print("PUBLICATION already updated")
