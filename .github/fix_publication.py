import re
from pathlib import Path

p = Path("docs/PUBLICATION.md")
s = p.read_text(encoding="utf-8")

s, n = re.subn(
    r"## Top 20 Rails ports \(in this workspace\)\n.*?(?=## Python ports \(35\))",
    "",
    s,
    count=1,
    flags=re.S,
)
print("removed duplicate section:", n)

note = (
    "The 20 new top-20 Rails gem crates (`omniauth`, `doorkeeper`, `jbuilder`, "
    "`httparty`, `carrierwave`, `public-activity`, `enumerize`, `view-component`, "
    "`rack-cors`, `impressionist`, `useragent`, `noticed`, `lograge`, `meta-tags`, "
    "`strong-migrations`, `counter-cache`, `dry-types`, `mobility`, `dry-monads`, "
    "`vcr`) live in the `Bindles/rails-ports` workspace under `crates/<name>`. "
    "They have READMEs, tests, guides, how-and-why posts, source archives and rows "
    "in the Bindles map. No standalone GitHub repository was created for them yet "
    "because of GitHub's repository creation limit.\n"
)
if "No standalone GitHub repository was created for them yet" not in s:
    marker = "- Live site:"
    if marker not in s:
        raise SystemExit("PATTERN MISSING: live site marker")
    s = s.replace(marker, note + "\n" + marker, 1)
    print("added workspace note")
else:
    print("workspace note already present")

p.write_text(s, encoding="utf-8")
