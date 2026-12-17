from pathlib import Path
import re, concurrent.futures, urllib.request, os

ROOT = Path.cwd()
SITE = ROOT.parent / 'rust-ports'
BIND = ROOT.parent / 'bindles'
PART = os.environ.get('PART', 'all')
TOP = ['omniauth','doorkeeper','jbuilder','httparty','carrierwave','public-activity','enumerize','view-component','rack-cors','impressionist','useragent','noticed','lograge','meta-tags','strong-migrations','counter-cache','dry-types','mobility','dry-monads','vcr']
UP = {
'omniauth':'https://github.com/omniauth/omniauth',
'doorkeeper':'https://github.com/doorkeeper-gem/doorkeeper',
'jbuilder':'https://github.com/rails/jbuilder',
'httparty':'https://github.com/jnunemaker/httparty',
'carrierwave':'https://github.com/carrierwaveuploader/carrierwave',
'public-activity':'https://github.com/public-activity/public_activity',
'enumerize':'https://github.com/brainspec/enumerize',
'view-component':'https://github.com/ViewComponent/view_component',
'rack-cors':'https://github.com/cyu/rack-cors',
'impressionist':'https://github.com/charlotte-ruby/impressionist',
'useragent':'https://github.com/gshutler/useragent',
'noticed':'https://github.com/excid3/noticed',
'lograge':'https://github.com/roidrage/lograge',
'meta-tags':'https://github.com/kpumuk/meta-tags',
'strong-migrations':'https://github.com/ankane/strong_migrations',
'counter-cache':'https://github.com/magnusvk/counter_culture',
'dry-types':'https://github.com/dry-rb/dry-types',
'mobility':'https://github.com/shioyama/mobility',
'dry-monads':'https://github.com/dry-rb/dry-monads',
'vcr':'https://github.com/vcr/vcr',
}
REPO = {s: ('jbuilder-rs' if s == 'jbuilder' else s) for s in TOP}
BASE = 'https://bindles-rust-ports-7k5h3q.freebuff.site'

def show(rel, pats, ctx=4):
    lines = (ROOT / rel).read_text().splitlines()
    print('=== SNIPPETS', rel, '===')
    seen = set()
    for i,l in enumerate(lines):
        if any(re.search(p,l) for p in pats):
            lo=max(0,i-ctx); hi=min(len(lines),i+ctx+1)
            if (lo,hi) in seen: continue
            seen.add((lo,hi))
            print(f'--- {rel}:{i+1} ---')
            for j in range(lo,hi):
                print(f'{j+1}: {lines[j][:260]}')

if PART in ('all','code'):
    print('=== FUNCTION INDEX ===')
    for rel in ['tools/build_release.py','tools/port_catalog.py']:
        lines = (ROOT / rel).read_text().splitlines()
        print('--', rel, len(lines), 'lines')
        for i,l in enumerate(lines,1):
            if l.startswith('def ') or l.startswith('class ') or l.startswith('EXTRA_REMOTE_CRATES') or ('REMOTE' in l and '=' in l):
                print(f'{i}: {l[:150]}')
    show('tools/build_release.py', [r'def docs_index_page', r'Rails gems', r'Why it exists', r'def doc_page', r'def _render_ports_line', r'def blog_page', r'def map_page', r'def catalog_page', r'def extra_blog_page', r'def build_site', r'def ensure_refs', r'Ports:', r'Original package', r'ports_html', r'original'], ctx=10)
    show('tools/port_catalog.py', [r'ports_by_slug', r'EXTRA_REMOTE_CRATES', r'def _load_remote_extra_crates_cached', r'Original package', r'ports_html', r'original', r'def load_remote'], ctx=12)

if PART in ('all','content'):
    print('=== README TESTS AUDIT ===')
    for s in TOP:
        p = ROOT / 'crates' / s / 'README.md'
        if not p.exists():
            print(s, 'MISSING README'); continue
        text = p.read_text()
        m = re.search(r'^## Tests\s*$(.*?)(?=^## |\Z)', text, re.M|re.S)
        if not m:
            print(s, 'NO TESTS SECTION'); continue
        body = m.group(1)
        prose = []
        in_code = False
        for line in body.splitlines():
            if line.strip().startswith('```'):
                in_code = not in_code; continue
            if in_code: continue
            t = line.strip()
            if t and not t.startswith('cargo '): prose.append(t)
        ports = [l.strip()[:90] for l in text.splitlines() if l.strip().startswith('**Ports:**')]
        print(f'{s}: test_prose_lines={len(prose)} ports={ports[:1]}')
        if not prose:
            print('  TESTS_RAW:', repr(body.strip()[:200]))

    print('=== MAP / DOCS INDEX AUDIT ===')
    map_html = (SITE/'public/map.html').read_text()
    rows = re.findall(r'<tr>.*?</tr>', map_html, re.S)
    bad = []
    for row in rows:
        if '<td>Live</td><td>Live</td>' in row:
            m = re.search(r'href="/docs/([^"]+)"', row)
            bad.append(m.group(1) if m else '?')
    print('live_live_rows:', bad)
    for s in TOP:
        m = re.search(r'<tr><td><a href="/docs/' + re.escape(s) + r'">.*?</tr>', map_html, re.S)
        print('MAP', s, '->', (m.group(0) if m else 'MISSING').replace('\n',' ')[:330])
    docs_idx = (SITE/'public/docs/index.html').read_text()
    print('docs_index_rails_id_count:', docs_idx.count('id="rails-gems"'))
    print('map_absolute_blog_links:', len(re.findall(r'href="https://bindles-rust-ports-7k5h3q\.freebuff\.site/blog/', map_html)))

    print('=== TOP20 / PROJECT_MAP AUDIT ===')
    top_md = (SITE/'TOP20.md').read_text()
    print('TOP20 lines:', len(top_md.splitlines()), 'rails-ports-tree links:', top_md.count('/tree/main/crates/'))
    for l in top_md.splitlines():
        if l.startswith('done') and not l.startswith('|'):
            print('BROKEN_TABLE_ROW_SUFFIX:', l[:120])
    pm = (BIND/'PROJECT_MAP.md').read_text()
    missing=[]
    for s in TOP:
        u = f'https://github.com/Bindles/{REPO[s]}'
        if u not in pm: missing.append(u)
    print('PROJECT_MAP top20 missing:', missing)

if PART in ('all','links'):
    print('=== EXTERNAL LINK CHECK ===')
    urls = set()
    for s in TOP:
        repo = REPO[s]
        urls.update([f'https://github.com/Bindles/{repo}', f'https://github.com/Bindles/{repo}/archive/refs/heads/main.tar.gz', UP[s], f'{BASE}/docs/{s}', f'{BASE}/blog/{s}-how-and-why'])
    def check(u):
        try:
            req = urllib.request.Request(u, method='GET', headers={'User-Agent':'Mozilla/5.0'})
            with urllib.request.urlopen(req, timeout=25) as r:
                return u, r.getcode()
        except Exception as e:
            return u, f'ERR {e}'
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
        results = list(ex.map(check, sorted(urls)))
    badlinks = [(u,c) for u,c in results if c != 200]
    print('checked', len(results), 'urls; failures:', len(badlinks))
    for u,c in badlinks: print('FAIL', c, u)
