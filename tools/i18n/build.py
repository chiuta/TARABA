#!/usr/bin/env python3
"""Generates README.md, README.<code>.md and docs/index.html from strings_*.py"""
import sys, html, pathlib
here = pathlib.Path(__file__).resolve().parent
root = here.parent.parent
sys.path.insert(0, str(here))
import strings_a, strings_b, strings_c
S = {**strings_a.S, **strings_b.S, **strings_c.S}
ORDER = "en ro fr it es pt de hu uk rmy tr crh ru sr sk bg hr el yi cs pl hy rue sq mk eo la".split()
NAMES = dict(en="English", ro="Română", fr="Français", it="Italiano", es="Español", pt="Português", de="Deutsch",
 hu="Magyar", uk="Українська", rmy="Romani čhib", tr="Türkçe", crh="Qırımtatarca", ru="Русский", sr="Српски",
 sk="Slovenčina", bg="Български", hr="Hrvatski", el="Ελληνικά", yi="ייִדיש", cs="Čeština", pl="Polski",
 hy="Հայերեն", rue="Русинськый", sq="Shqip", mk="Македонски", eo="Esperanto", la="Latina")
assert sorted(ORDER) == sorted(S) == sorted(NAMES) and len(ORDER) == 27
REPO = "https://github.com/chiuta/taraba"
QS = """```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```"""
def fn(c): return "README.md" if c == "en" else f"README.{c}.md"
def bar(cur):
    return " · ".join(f"**{NAMES[c]}**" if c == cur else f"[{NAMES[c]}]({fn(c)})" for c in ORDER)
for c in ORDER:
    s = S[c]
    rtl = c == "yi"
    L = ["# TARABA", "", f"{bar(c)}", "", f"**{s[0]}**", "", s[1], ""]
    if s[15]: L += [f"> {s[15]}", ""]
    L += [f"## {s[2]}", ""] + [f"- {x}" for x in s[3:10]] + ["", f"## {s[10]}", "", QS, "", f"## {s[11]}", "", s[12], "", s[13], "",
          f"## {s[14]}", "", "Apache-2.0 — [LICENSE](LICENSE)", "", f"## {s[17]} / {s[18]}", "",
          f"- {s[17]}: {REPO}", f"- {s[18]}: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)", ""]
    (root / fn(c)).write_text("\n".join(L), encoding="utf-8")
# presentation page
e = html.escape
data = {c: S[c] for c in ORDER}
import json
page = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>TARABA — self-hosted app platform for YunoHost or your own server</title>
<meta name="description" content="TARABA is a self-hosted app platform: install open-source apps in a few clicks, on YunoHost or on your own server. Apache-2.0.">
<link rel="canonical" href="https://taraba.chiuta.ro/">
<meta name="referrer" content="strict-origin-when-cross-origin">
<meta property="og:type" content="website"><meta property="og:site_name" content="TARABA"><meta property="og:title" content="TARABA — self-hosted app platform for YunoHost or your own server">
<meta property="og:description" content="TARABA is a self-hosted app platform: install open-source apps in a few clicks, on YunoHost or on your own server. Apache-2.0."><meta property="og:url" content="https://taraba.chiuta.ro/"><meta property="og:locale" content="en_US">
<meta name="twitter:card" content="summary">
<script type="application/ld+json">{{"@context": "https://schema.org", "@type": "SoftwareApplication", "name": "TARABA", "description": "TARABA is a self-hosted app platform: install open-source apps in a few clicks, on YunoHost or on your own server. Apache-2.0.", "url": "https://taraba.chiuta.ro/", "applicationCategory": "UtilitiesApplication", "operatingSystem": "Linux", "inLanguage": "en", "isAccessibleForFree": true, "offers": {{"@type": "Offer", "price": "0", "priceCurrency": "EUR"}}, "license": "https://github.com/chiuta/TARABA/blob/main/LICENSE", "author": {{"@type": "Person", "name": "Alexandru-Ionuț Chiuță", "alternateName": "Alexio", "url": "https://chiuta.ro/"}}}}</script>
<style>
:root{{--bg:#0f1720;--fg:#e8eef5;--mut:#9fb0c3;--ac:#4fd1a5;--card:#18232f}}
*{{box-sizing:border-box}}body{{margin:0;font:17px/1.55 system-ui,sans-serif;background:var(--bg);color:var(--fg)}}
header{{padding:3rem 1.2rem 1.5rem;max-width:56rem;margin:auto}}h1{{font-size:3rem;margin:0;letter-spacing:.15em;color:var(--ac)}}
main{{max-width:56rem;margin:auto;padding:0 1.2rem 3rem}}pre{{overflow:auto;max-width:100%}}.card{{background:var(--card);border-radius:12px;padding:1rem 1.3rem;margin:1rem 0}}
nav{{display:flex;flex-wrap:wrap;gap:.4rem;margin-top:1rem}}nav button{{background:var(--card);color:var(--fg);border:1px solid #2c3d4f;border-radius:999px;padding:.3rem .8rem;cursor:pointer;font:inherit;font-size:.85rem}}
nav button[aria-pressed=true]{{background:var(--ac);color:#04231a;border-color:var(--ac)}}
a{{color:var(--ac)}}li{{margin:.3rem 0}}.note{{color:var(--mut);font-size:.9rem}}h2{{margin:.2rem 0 .5rem;color:var(--ac)}}
</style></head><body>
<header><h1>TARABA</h1><p id="tag" style="font-size:1.25rem"></p><nav id="nav" aria-label="languages"></nav></header>
<main id="m"></main>
<script>
const D={json.dumps(data,ensure_ascii=False)};
const N={json.dumps(NAMES,ensure_ascii=False)};
const REPO={json.dumps(REPO)};
const nav=document.getElementById('nav'),m=document.getElementById('m');
function esc(t){{const d=document.createElement('div');d.textContent=t;return d.innerHTML}}
function show(c){{const s=D[c];document.documentElement.lang=c;document.body.dir=c==='yi'?'rtl':'ltr';
document.getElementById('tag').textContent=s[0];
m.innerHTML='<div class=card>'+esc(s[1])+'</div>'+(s[15]?'<p class=note>'+esc(s[15])+'</p>':'')+
'<div class=card><h2>'+esc(s[2])+'</h2><ul>'+s.slice(3,10).map(x=>'<li>'+esc(x)+'</li>').join('')+'</ul></div>'+
'<div class=card><h2>'+esc(s[10])+'</h2><pre dir=ltr>cargo build --release\\n./target/release/taraba-server\\n./target/release/taraba login\\n./target/release/taraba catalog</pre></div>'+
'<div class=card><h2>'+esc(s[11])+'</h2><p>'+esc(s[12])+'</p><p class=note>'+esc(s[13])+'</p></div>'+
'<div class=card><h2>'+esc(s[14])+'</h2><p>Apache-2.0</p><p><a href="'+REPO+'">'+esc(s[17])+'</a> · <a href="'+REPO+'/blob/main/docs/FEATURES.md">'+esc(s[18])+'</a></p></div>';
[...nav.children].forEach(b=>b.setAttribute('aria-pressed',b.dataset.c===c));
try{{location.hash=c}}catch(e){{}}}}
Object.keys(D).forEach(c=>{{const b=document.createElement('button');b.textContent=N[c];b.dataset.c=c;b.onclick=()=>show(c);nav.appendChild(b)}});
const h=location.hash.slice(1);const nl=(navigator.language||'en').slice(0,2);
show(D[h]?h:(D[nl]?nl:'en'));
</script></body></html>"""
(root / "docs").mkdir(exist_ok=True)
(root / "docs" / "index.html").write_text(page, encoding="utf-8")
(root / "docs" / ".nojekyll").write_text("")
print("ok", len(ORDER))
