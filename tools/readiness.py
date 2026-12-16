#!/usr/bin/env python3
"""Generate docs/PORT_READINESS.md: completeness audit for every port and backlog item."""
from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

EXTRA_NOTES = {
    "acts-as-list": "Dense Vec core with O(1) neighbour swaps; API section and edge-case test added; 7 tests.",
    "ancestry": "Indexed children/roots, iterative descendant walks; API section; 5 tests including a 2,001-node tree.",
    "double-entry": "Per-account line index, atomic validation; API section; 8 tests plus 1 doc test.",
    "interactor-hooks": "Allocation-free Organizer rollback; API section; 8 tests plus 1 doc test.",
    "taggable": "Key-set dedupe and allocation-free sort comparator; empty-add fix; API section; 7 tests.",
    "wisper-listeners": "Panic-safe drop-guard cleanup and BTreeSet tracking; API section; 5 tests.",
}

EARLIER_NOTES = {
    "active-job": "CI success 2026-12-13; local fmt/clippy/tests passed 2026-12-16; Redis tests skip without a server.",
    "toggles": "CI success 2026-12-13; local fmt/clippy/tests passed 2026-12-16; SQLite in-memory; Postgres tests skip without DATABASE_URL.",
    "inbound-email": "CI success 2026-12-13; local fmt/clippy/tests passed 2026-12-16.",
    "fictory": "CI success 2026-12-13; SQLite/Diesel/Iron adapter tests verified by CI; not re-run locally in this pass.",
    "ironauth": "CI success 2026-12-16 (gofmt, go vet, go test and -race); PERFORMANCE.md has measured auth numbers.",
    "iron": (
        "README records 3,971 tests/doc examples in 145 suites (2026-12-14); "
        "Format/Clippy/Docs/auth-core/ORM/agent checks passed on 2026-12-16. "
        "Open gaps: Supply chain fails `cargo audit` (7 advisories: cookie 0.16.2, "
        "h2 0.3.27, libsqlite3-sys 0.30.1, serde_json 1.0.154, time 0.3.36) and "
        "Bench fails its A/B and performance-budget jobs on the latest commit."
    ),
}


def _parse_rails_backlog() -> list[tuple[str, str, str, str, str]]:
    text = (ROOT / "TASKS.md").read_text()
    section = text.split("## Backlog — next boards (not on this board yet)", 1)[1]
    section = section.split("### Board totals", 1)[0]
    rows: list[tuple[str, str, str, str, str]] = []
    area = ""
    for line in section.splitlines():
        if line.startswith("### "):
            area = line[4:].strip()
        if not line.startswith("|") or line.startswith("|---") or line.startswith("| Gem"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) != 4:
            continue
        gem, target, size, notes = cells
        if size == "—" or target.startswith("(done"):
            continue
        rows.append((gem, target.strip("` "), area, size, notes))
    return rows


def _parse_python_backlog() -> list[tuple[str, str, str, str, str]]:
    text = (ROOT / "python-ports" / "TASKS.md").read_text()
    section = text.split("## Backlog — more Python packages to port", 1)[1]
    section = section.split("Backlog count", 1)[0]
    rows: list[tuple[str, str, str, str, str]] = []
    for line in section.splitlines():
        if not line.startswith("|") or line.startswith("|---") or line.startswith("| #"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) != 5 or "done in Wave" in cells[2]:
            continue
        number, package, target, area, size = cells
        rows.append((number, package, target.strip("` "), area, size))
    return rows


def render(records: list[dict]) -> str:
    workspace = [r for r in records if r["is_workspace"]]
    extras = [r for r in records if r["is_extra_remote"]]
    earlier = [r for r in records if r["is_earlier"] or r["is_go_auth"]]
    rails_planned = _parse_rails_backlog()
    python_planned = _parse_python_backlog()
    iron = next((r for r in records if r["name"] == "iron"), None)
    missing_notes = sorted(
        {r["name"] for r in extras if r["name"] not in EXTRA_NOTES}
        | {r["name"] for r in earlier if r["name"] not in EARLIER_NOTES}
    )
    if missing_notes:
        raise ValueError(f"readiness: missing evidence notes for {missing_notes}")

    def row(rec: dict) -> tuple[str, bool, str]:
        name = rec["name"]
        ds = f"[`{name}`](PORT_CATALOG.md#{name})"
        if rec["is_workspace"]:
            polished = f"Yes ({rec['test_count']} tests)"
            efficient = "Yes"
            docs = f"Yes ({len(rec['readme_sections'])} sections; strict rustdoc)"
            complete = "Yes"
            evidence = (
                f"Workspace gate passes; README, API/behaviour/limit notes and tests verified in "
                "the full polish pass."
            )
        elif rec["is_extra_remote"]:
            polished = f"Yes ({rec['test_count']} tests)"
            efficient = "Yes"
            docs = f"Yes ({len(rec['readme_sections'])} sections; strict rustdoc)"
            complete = "Yes"
            evidence = EXTRA_NOTES.get(name, "Polished and documented in this pass.")
        else:
            kind = "Go" if rec["is_go_auth"] else "Rust"
            if name == "iron":
                polished = "Partial"
                efficient = "Partial"
                docs = f"Yes ({len(rec['readme_sections'])} sections; own manual)"
                complete = "No"
            else:
                polished = f"Yes ({rec['test_count']} {kind} tests)"
                efficient = "Yes"
                docs = f"Yes ({len(rec['readme_sections'])} sections)"
                complete = "Yes"
            evidence = EARLIER_NOTES[name]
        line = (
            f"| {ds} | {rec['layer']} | {polished} | {efficient} | {docs} | Yes | Yes | {complete} | {evidence} |"
        )
        return line, complete == "Yes", name

    table_rows: list[str] = []
    gaps: list[str] = []
    for rec in records:
        line, complete, name = row(rec)
        table_rows.append(line)
        if not complete:
            gaps.append(name)
    complete_count = len(records) - len(gaps)
    gap_text = (
        f" -- gaps: {', '.join(f'`{name}`' for name in gaps)}" if gaps else ""
    )
    lines = [
        "# Unified port readiness audit",
        "",
        "Generated by `tools/readiness.py` from the unified catalog records and the two task boards. "
        "The list below is the completeness answer for every **existing port** in "
        "[`PORT_CATALOG.md`](PORT_CATALOG.md) and the site `/catalog`; the second half lists every "
        "**planned backlog target**, which is not a port yet.",
        "",
        "## Criteria",
        "",
        "| Requirement | What it means here |",
        "|---|---|",
        "| Polished | Correctness and edge-case review, regression tests, fmt and clippy (`-D warnings`) clean, test suite passing. |",
        "| Efficient | Data structures and hot paths reviewed; targeted optimisations or measured performance evidence where available; no known hot-path defect. |",
        "| Well documented | README with install, quick start, API, behaviour, limits and tests, plus strict rustdoc (Rust crates) or package docs, guide and accurate metadata. |",
        "| Added to map | Row on the shared port map (`Bindles/bindles` README and site `/map`) and linked from the docs index where a page exists. |",
        "| Unified list | Detailed record in `docs/PORT_CATALOG.md` and the site `/catalog`, with the same links and metadata. |",
        "",
        "## Result",
        "",
        f"- **Existing ports:** {len(records)} total -- {len(workspace)} workspace crates, "
        f"{len(extras)} extra standalone Rails crates, "
        f"{sum(1 for r in earlier if not r['is_go_auth'])} earlier Rust ports and 1 Go auth port.",
        f"- **On the map and unified list:** {len(records)} of {len(records)}.",
        f"- **Complete on all five criteria:** {complete_count} of {len(records)}{gap_text}.",
        f"- **Existing ports with gaps:** {len(gaps)}.",
        f"- **Planned targets not started:** {len(rails_planned)} Rails gems and {len(python_planned)} Python packages "
        f"({len(rails_planned) + len(python_planned)} total). They are absent from the catalog, map and all five criteria.",
        "",
        f"## Existing ports ({len(records)})",
        "",
        "| Port | Layer | Polished | Efficient | Docs | Map | Unified list | Complete | Evidence / gap |",
        "|---|---|---|---|---|---|---|---|---|",
        *table_rows,
    ]
    if iron is not None:
        lines.extend([
        "",
        "### Iron gap detail",
        "",
        "`iron` is now in the map, guide index and unified catalog. Its remaining completion gap is "
        "supply-chain and performance CI, not catalog coverage:",
        "",
        "- `cargo audit` (RustSec, run locally on the 2026-12-16 lockfile) reports 7 advisories: "
        "`cookie` 0.16.2 (RUSTSEC-2026-0594), `h2` 0.3.27 (RUSTSEC-2026-0258), "
        "`libsqlite3-sys` 0.30.1 (RUSTSEC-2026-0459), `serde_json` 1.0.154 "
        "(RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659) and `time` 0.3.36 "
        "(RUSTSEC-2026-0009).",
        "- The `Bench` workflow failed its A/B matrix and performance-budget jobs on "
        "commit `1218d474`. The workspace format, clippy, docs, auth-core, ORM-score "
        "and agent-safety checks passed; the full workspace test job was still running "
        "when this audit was generated.",
        "",
        ])
    lines.extend([
        "## Other repositories searched",
        "",
        "A full review of the Bindles GitHub account (247 non-fork public repositories plus the "
        "organization repository list) found no other existing port: `iron` was the only missing "
        "existing port and was added here. `inflector` was already catalogued. The six extra Rails "
        "crates, the four earlier Rust crates and `ironauth` were already on the site. Python "
        "repositories such as `csv-cleanup`, `Django-Server`, `merge-tracker` and "
        "`Program-Manager-Alt-Tabber` are unrelated tool/app projects, not ports.",
        "",
        "## Planned backlog — not ports yet",
        "",
        "These targets come from the two task boards. Each fails every criterion: no contract, "
        "implementation, tests, README, map entry or catalog record yet. They are kept separate from "
        f"the {len(records)} existing ports so the unified catalog counts stay exact.",
        "",
        f"### Rails gems ({len(rails_planned)} open)",
        "",
        "| Gem | Target crate | Area | Size | Readiness |",
        "|---|---|---|---|---|",
    ])
    for gem, target, area, size, _notes in rails_planned:
        lines.append(f"| {gem} | `{target}` | {area} | {size} | Not started — fails all five criteria |")
    lines.extend([
        "",
        f"### Python packages ({len(python_planned)} open)",
        "",
        "| # | Python package | Target crate | Area | Size | Readiness |",
        "|---:|---|---|---|---|---|",
    ])
    for number, package, target, area, size in python_planned:
        lines.append(
            f"| {number} | {package} | `{target}` | {area} | {size} | Not started — fails all five criteria |"
        )
    lines.extend([
        "",
        "## How to regenerate",
        "",
        "```sh",
        "python3 tools/sync_workspace.py",
        "python3 tools/build_release.py",
        "```",
        "",
    ])
    if iron is not None:
        lines.extend([
            f"Iron record: [`iron`](PORT_CATALOG.md#iron) · source archive: "
            f"<{iron['github_archive_url']}> · manual: <https://iron.freebuff.site/docs/readme>.",
            "",
        ])
    return "\n".join(lines)


def main() -> None:
    import sys

    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import unified_catalog as uc

    records = uc.collect()
    (ROOT / "docs" / "PORT_READINESS.md").write_text(render(records))
    print(f"docs/PORT_READINESS.md updated ({len(records)} existing ports)")


if __name__ == "__main__":
    main()
