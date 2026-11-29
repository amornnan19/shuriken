#!/usr/bin/env python3
"""Build docs/features/index.html from docs/features/*.md.

Standard library only. Supports the Markdown subset used in those pages:
headings, tables, fenced code, bullet and numbered lists, paragraphs,
inline code, bold, italics and links. Links to sibling pages become in-page
anchors, so the result is one self-contained file with a table of contents.

Usage: python3 scripts/build_feature_docs_html.py [--check]
--check exits non-zero when index.html is out of date or a link is broken.
"""
import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "docs" / "features"
OUT = SRC / "index.html"


def slug(text):
    s = re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
    return s or "section"


def page_id(path):
    return "p-" + re.sub(r"^\d+-", "", path.stem)


def inline(text, pages, problems, where, pid=""):
    parts = re.split(r"(`[^`]+`)", text)
    out = []
    for part in parts:
        if part.startswith("`") and part.endswith("`") and len(part) > 1:
            out.append("<code>" + html.escape(part[1:-1]) + "</code>")
            continue
        t = html.escape(part, quote=False)

        def link(m):
            label, href = m.group(1), html.unescape(m.group(2))
            m2 = re.match(r"^([\w.\-]+\.md)(#[\w\-]+)?$", href)
            if m2:
                target = SRC / m2.group(1)
                if target.name in pages:
                    anchor = m2.group(2)[1:] if m2.group(2) else page_id(target)
                    return f'<a href="#{anchor}">{label}</a>'
                problems.append(f"{where}: broken page link {href}")
                return label
            if href.startswith("#"):
                return f'<a href="#{pid}--{href[1:]}">{label}</a>'
            if href.startswith("../"):
                return f'<a href="../{html.escape(href[3:])}">{label}</a>'
            return f'<a href="{html.escape(href)}">{label}</a>'

        t = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, t)
        t = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", t)
        t = re.sub(r"(?<![\w*])\*([^*\s][^*]*)\*(?![\w*])", r"<em>\1</em>", t)
        out.append(t)
    return "".join(out)


def split_row(line):
    line = line.strip()
    if line.startswith("|"):
        line = line[1:]
    if line.endswith("|"):
        line = line[:-1]
    cells, cur, in_code, i = [], "", False, 0
    while i < len(line):
        c = line[i]
        if c == "`":
            in_code = not in_code
        if c == "\\" and i + 1 < len(line) and line[i + 1] == "|":
            cur += "|"
            i += 2
            continue
        if c == "|" and not in_code:
            cells.append(cur.strip())
            cur = ""
        else:
            cur += c
        i += 1
    cells.append(cur.strip())
    return cells


def convert(md, pages, problems, where, pid, toc):
    lines = md.splitlines()
    out, i, used = [], 0, set()
    while i < len(lines):
        line = lines[i]
        if line.startswith("```"):
            lang = line[3:].strip()
            i += 1
            buf = []
            while i < len(lines) and not lines[i].startswith("```"):
                buf.append(lines[i])
                i += 1
            i += 1
            out.append(f'<pre><code class="lang-{html.escape(lang)}">' + html.escape("\n".join(buf)) + "</code></pre>")
            continue
        m = re.match(r"^(#{1,4})\s+(.*)$", line)
        if m:
            level = len(m.group(1))
            text = m.group(2)
            if level == 1:
                hid = pid
            else:
                base = f"{pid}--{slug(text)}"
                hid, n = base, 2
                while hid in used:
                    hid = f"{base}-{n}"
                    n += 1
                used.add(hid)
                if level == 2:
                    toc.append((hid, text))
            out.append(f'<h{level} id="{hid}">{inline(text, pages, problems, where, pid)}</h{level}>')
            i += 1
            continue
        if line.startswith("|") and i + 1 < len(lines) and re.match(r"^\|[\s:\-|]+\|?$", lines[i + 1]):
            head = split_row(line)
            i += 2
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(split_row(lines[i]))
                i += 1
            t = ["<table><thead><tr>" + "".join(f"<th>{inline(c, pages, problems, where, pid)}</th>" for c in head) + "</tr></thead><tbody>"]
            for r in rows:
                t.append("<tr>" + "".join(f"<td>{inline(c, pages, problems, where, pid)}</td>" for c in r) + "</tr>")
            t.append("</tbody></table>")
            out.append("".join(t))
            continue
        if re.match(r"^\s*([-*]|\d+\.)\s+", line):
            ordered = bool(re.match(r"^\s*\d+\.\s+", line))
            items = []
            while i < len(lines) and re.match(r"^\s*([-*]|\d+\.)\s+", lines[i]):
                items.append(re.sub(r"^\s*([-*]|\d+\.)\s+", "", lines[i]))
                i += 1
            tag = "ol" if ordered else "ul"
            out.append(f"<{tag}>" + "".join(f"<li>{inline(x, pages, problems, where, pid)}</li>" for x in items) + f"</{tag}>")
            continue
        if not line.strip():
            i += 1
            continue
        buf = [line]
        i += 1
        while i < len(lines) and lines[i].strip() and not re.match(r"^(#{1,4}\s|```|\||\s*([-*]|\d+\.)\s+)", lines[i]):
            buf.append(lines[i])
            i += 1
        out.append("<p>" + inline(" ".join(buf), pages, problems, where, pid) + "</p>")
    return "\n".join(out)


CSS = """
:root{color-scheme:light dark;--bg:#fff;--fg:#1f2328;--mut:#59636e;--line:#d1d9e0;--code:#f6f8fa;--acc:#0969da}
@media (prefers-color-scheme:dark){:root{--bg:#1e1e2e;--fg:#cdd6f4;--mut:#a6adc8;--line:#45475a;--code:#313244;--acc:#89b4fa}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.6 system-ui,-apple-system,"Segoe UI",sans-serif}
.layout{display:flex;min-height:100vh}
nav{position:sticky;top:0;align-self:flex-start;height:100vh;overflow:auto;width:300px;flex:none;padding:20px;border-right:1px solid var(--line);font-size:14px}
nav h2{font-size:13px;text-transform:uppercase;letter-spacing:.06em;color:var(--mut);margin:0 0 10px}
nav ol{list-style:none;margin:0;padding:0}
nav li{margin:2px 0}
nav a{color:var(--fg);text-decoration:none}
nav a:hover{color:var(--acc)}
nav ul{list-style:none;margin:2px 0 8px 12px;padding:0;color:var(--mut);font-size:13px}
main{flex:1;min-width:0;max-width:960px;padding:24px 40px 80px}
section.page{padding-top:12px;border-top:1px solid var(--line);margin-top:36px}
section.page:first-of-type{border-top:0;margin-top:0}
h1{font-size:30px;margin:.4em 0 .5em}h2{font-size:22px;margin:1.6em 0 .5em}h3{font-size:18px}
a{color:var(--acc)}
code{background:var(--code);padding:.12em .35em;border-radius:4px;font:13.5px ui-monospace,SFMono-Regular,Menlo,monospace}
pre{background:var(--code);padding:14px 16px;border-radius:6px;overflow:auto}
pre code{background:none;padding:0}
table{border-collapse:collapse;display:block;overflow:auto;margin:1em 0}
th,td{border:1px solid var(--line);padding:6px 12px;text-align:left;vertical-align:top}
th{background:var(--code)}
@media (max-width:800px){.layout{display:block}nav{position:static;width:auto;height:auto;border:0;border-bottom:1px solid var(--line)}main{padding:16px}}
"""


def build():
    files = sorted(SRC.glob("[0-9][0-9]-*.md"))
    pages = {f.name for f in files}
    problems, sections, nav = [], [], []
    for f in files:
        md = f.read_text(encoding="utf-8")
        title = next((l[2:].strip() for l in md.splitlines() if l.startswith("# ")), f.stem)
        pid = page_id(f)
        toc = []
        body = convert(md, pages, problems, f.name, pid, toc)
        sections.append(f'<section class="page" id="sec-{pid}">\n{body}\n</section>')
        subs = "".join(f'<li><a href="#{h}">{html.escape(t)}</a></li>' for h, t in toc)
        nav.append(f'<li><a href="#{pid}">{html.escape(title)}</a>' + (f"<ul>{subs}</ul>" if subs else "") + "</li>")
    doc = (
        '<!doctype html>\n<html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        "<title>Shuriken features</title><style>" + CSS + "</style></head><body>"
        '<div class="layout"><nav><h2>Shuriken features</h2><ol>' + "".join(nav) + "</ol></nav>"
        "<main>\n" + "\n".join(sections) + "\n</main></div></body></html>\n"
    )
    ids = set(re.findall(r'id="([^"]+)"', doc))
    for a in re.findall(r'href="#([^"]+)"', doc):
        if a not in ids:
            problems.append(f"index.html: dangling anchor #{a}")
    return doc, problems, len(files)


def main():
    doc, problems, n = build()
    for p in problems:
        print("PROBLEM:", p, file=sys.stderr)
    if "--check" in sys.argv:
        current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if current != doc:
            print("docs/features/index.html is out of date; run this script", file=sys.stderr)
            return 1
        return 1 if problems else 0
    OUT.write_text(doc, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)}: {n} pages, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
