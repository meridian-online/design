"""The component pages: one for each `meridian-egui` component, showing its design,
Brightfield's drawing of it and the website's, side by side.

`build-pages.py` calls `build()`. Nothing on a page is a second copy of a fact:

- the **design** is lifted from `components/sheet.html`, the specimens marked
  `data-page`, with the sheet's own styles and drawing script;
- **Brightfield's** is the gallery's drawing of the real component, run in the
  page by `gallery-web`;
- the **website's** is a picture of meridian.online taken by
  `scripts/capture-website.mjs`;
- the **properties** are read from the crate's source and its doc comments, and
  the **code** from the gallery's.

What is written by hand is `components/pages.toml`: when to use a component, when
not to, and what the keyboard and a screen reader get.
"""

from __future__ import annotations

import datetime
import html
import json
import re
import shutil
import sys
import tomllib
from dataclasses import dataclass, field
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "components/pages.toml"
SHEET = ROOT / "components/sheet.html"
INVENTORY = ROOT / "meridian-egui/INVENTORY.md"
GALLERY = ROOT / "meridian-egui/examples/gallery/body.rs"
CRATE = ROOT / "meridian-egui/src"
SOURCE_URL = "https://github.com/meridian-online/design/blob/main"
SITE = "https://meridian.online"

# The sheet's script draws the icons, the state marks and the step rows, and then
# runs its own playground. The pages take the first half.
PLAYGROUND = "// Live reference controller"

VOID = {"img", "br", "hr", "input", "meta", "link", "source", "path", "circle", "rect", "line"}


def fail(message: str) -> None:
    sys.exit(f"component-pages: {message}")


# --- the manifest, and what it has to agree with ---------------------------


def inventory() -> dict[str, list[str]]:
    """Each component and composition row: its first name, and every name in it."""
    rows = {}
    for line in INVENTORY.read_text().splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| ") and len(cells) > 1 and cells[1] in ("component", "composition"):
            names = [n.strip() for n in cells[0].split(",")]
            rows[names[0]] = names
    return rows


def parts() -> dict[str, list[str]]:
    """Each part of the gallery, and the functions that draw it."""
    body = GALLERY.read_text()
    start = body.index("pub fn show_part(")
    arms = re.split(r'\n\s*"([\w-]+)" => ', body[start : body.index("_ => return false", start)])
    return {
        arm: [f for f in re.findall(r"(\w+)\(ui", code) if f != "subheading"]
        for arm, code in zip(arms[1::2], arms[2::2])
    }


def manifest() -> dict:
    data = tomllib.loads(MANIFEST.read_text())
    pages = {p["slug"]: p for p in data["page"]}
    grouped = [s for g in data["group"] for s in g["slugs"]]
    if len(pages) != len(data["page"]):
        fail("two pages in pages.toml have one slug")
    if sorted(grouped) != sorted(pages):
        fail(f"grouped and described slugs differ: {sorted(set(grouped) ^ set(pages))}")

    rows = inventory()
    covered = [i for p in pages.values() for i in p["items"]]
    if missing := sorted(set(rows) - set(covered)):
        fail(f"in INVENTORY.md with no page in pages.toml: {', '.join(missing)}")
    if unknown := sorted(set(covered) - set(rows)):
        fail(f"in pages.toml and not a component of INVENTORY.md: {', '.join(unknown)}")

    drawn = parts()
    if set(drawn) != set(pages):
        fail(f"the gallery's parts and the pages differ: {sorted(set(drawn) ^ set(pages))}")
    listed = re.search(r"pub const PARTS: [^=]*= \[(.*?)\];", GALLERY.read_text(), re.S)
    if not listed or set(re.findall(r'"([\w-]+)"', listed.group(1))) != set(drawn):
        fail("the gallery draws parts that PARTS does not list, or lists parts it does not draw")
    for page in pages.values():
        if unknown := sorted(set(page["related"]) - set(pages)):
            fail(f"{page['slug']} names pages that are not there: {', '.join(unknown)}")
    return {"groups": data["group"], "pages": pages, "rows": rows, "parts": drawn}


# --- the sheet -------------------------------------------------------------


@dataclass
class Specimen:
    """One block of the sheet that holds settled drawings of one component."""

    title: str
    pieces: list[str] = field(default_factory=list)


class SheetReader(HTMLParser):
    """Cuts the marked drawings out of the sheet, as they are written there."""

    def __init__(self, source: str) -> None:
        super().__init__(convert_charrefs=True)
        self.source = source
        self.lines = [0]
        for line in source.splitlines(keepends=True):
            self.lines.append(self.lines[-1] + len(line))
        self.stack: list[dict] = []
        self.cap: list[str] | None = None
        self.pages: dict[str, list[Specimen]] = {}
        self.feed(source)
        if self.stack:
            fail(f"sheet.html leaves <{self.stack[-1]['tag']}> open")

    def where(self) -> int:
        line, column = self.getpos()
        return self.lines[line - 1] + column

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag in VOID:
            return
        given = dict(attrs)
        classes = (given.get("class") or "").split()
        entry = {
            "tag": tag,
            "start": self.where(),
            "page": given.get("data-page"),
            "spec": "spec" in classes,
            "cap": "cap" in classes,
            "title": "",
            "body": None,
            "found": {},
        }
        if entry["page"] and any(e["page"] for e in self.stack):
            fail(f"sheet.html:{self.getpos()[0]}: a marked drawing inside a marked drawing")
        if entry["cap"]:
            self.cap = []
        elif self.cap is not None and tag == "span":
            self.cap.append("\0")
        self.stack.append(entry)

    def handle_data(self, data: str) -> None:
        if self.cap is not None:
            self.cap.append(data)

    def handle_endtag(self, tag: str) -> None:
        if tag in VOID:
            return
        while self.stack and self.stack[-1]["tag"] != tag and self.stack[-1]["tag"] in ("p", "li"):
            self.stack.pop()
        if not self.stack or self.stack[-1]["tag"] != tag:
            fail(f"sheet.html:{self.getpos()[0]}: </{tag}> closes nothing")
        entry = self.stack.pop()
        end = self.source.index(">", self.where()) + 1
        spec = next((e for e in reversed(self.stack) if e["spec"]), None)
        if entry["cap"] and spec is not None:
            spec["title"], spec["body"] = caption("".join(self.cap or [])), end
            self.cap = None
        if not entry["page"]:
            return
        if entry["spec"]:
            inside = entry["body"] or self.source.index(">", entry["start"]) + 1
            title, piece = entry["title"], self.source[inside : self.where()]
            self.pages.setdefault(entry["page"], []).append(Specimen(title, [piece]))
        else:
            if spec is None:
                fail(f"sheet.html:{self.getpos()[0]}: a marked drawing outside a specimen")
            found = spec["found"].get(entry["page"])
            if found is None:
                found = spec["found"][entry["page"]] = Specimen(spec["title"])
                self.pages.setdefault(entry["page"], []).append(found)
            found.pieces.append(self.source[entry["start"] : end])


def caption(text: str) -> str:
    """A specimen's caption as its page says it: without the letter a candidate had."""
    title, _, note = (t.strip() for t in text.partition("\0"))
    if title.startswith("Settled look"):
        return ""
    if re.fullmatch(r"[A-F]", title):
        title = note[:1].upper() + note[1:]
    return title.removesuffix(", settled")


def drawing(specimens: list[Specimen], page: str = "", up: str = "../") -> str:
    """The specimens as one component's page shows them; `page` is its title, which
    a specimen of the same name does not repeat."""
    blocks = []
    for spec in specimens:
        pieces = "\n".join(spec.pieces)
        if pieces.lstrip().startswith("<figure"):
            pieces = f'<div class="row" style="align-items: flex-start">\n{pieces}\n</div>'
        pieces = re.sub(r"<figcaption>[A-F] · ", "<figcaption>", pieces)
        pieces = re.sub(r' data-page="[^"]*"', "", pieces).replace('="../', f'="{up}')
        title = f"<h4>{html.escape(spec.title)}</h4>\n" if spec.title not in ("", page) else ""
        blocks.append(f'<div class="specimen">{title}{pieces}</div>')
    return "\n".join(blocks)


def sheet_assets(source: str) -> tuple[str, str]:
    """The sheet's styles, and the half of its script that draws."""
    style = re.search(r"<style>\n(.*?)</style>", source, re.S)
    script = source[source.rindex("<script>") + len("<script>") : source.rindex("</script>")]
    if not style or PLAYGROUND not in script:
        fail("sheet.html has lost its styles, or the comment its playground begins with")
    draw = script[: script.index(PLAYGROUND)]
    return style.group(1), draw[: draw.rindex("// ===")]


# --- the crate -------------------------------------------------------------


@dataclass
class Member:
    name: str
    takes: str
    doc: str


@dataclass
class Item:
    kind: str
    name: str
    signature: str
    doc: str
    file: str
    line: int
    members: list[Member] = field(default_factory=list)


def doc_lines(lines: list[str], at: int) -> str:
    """The doc comment above line `at`, past any attributes."""
    found = []
    i = at - 1
    while i >= 0 and (s := lines[i].strip()) and (s.startswith("///") or s.startswith("#[") or s == ")]"):
        if s.startswith("///"):
            found.append(s[3:].removeprefix(" "))
        i -= 1
    return "\n".join(reversed(found))


def tidy(rust: str) -> str:
    rust = re.sub(r"\s+", " ", rust).strip().rstrip(",").strip()
    rust = re.sub(r"&'\w+ ", "&", rust)
    rust = re.sub(r"<'\w+>", "", rust)
    return re.sub(r"<'\w+, ", "<", rust)


def signature(lines: list[str], at: int) -> str:
    taken = ""
    for line in lines[at:]:
        taken += " " + line.strip()
        if line.rstrip().endswith(("{", ";")):
            break
    return tidy(taken.rstrip("{; ").split(" where ")[0]).replace("( ", "(").replace(", )", ")")


def params(sig: str) -> str:
    """What is between a signature's own brackets, closures and all, but for `self`."""
    start = sig.index("(")
    depth = 0
    for end in range(start, len(sig)):
        depth += {"(": 1, ")": -1}.get(sig[end], 0)
        if depth == 0:
            break
    else:
        fail(f"a signature never closes its brackets: {sig}")
    inside = tidy(sig[start + 1 : end])
    return re.sub(r"^(?:mut self|&mut self|&self|self)(?:, )?", "", inside)


def crate() -> dict[str, Item]:
    """Every public item of the crate, with what its source says about it."""
    items: dict[str, Item] = {}
    methods: list[tuple[str, Member]] = []
    for path in sorted(CRATE.glob("*.rs")):
        source = path.read_text().split("\n#[cfg(test)]")[0]
        lines = source.splitlines()
        for i, line in enumerate(lines):
            if m := re.match(r"pub (?:const )?(fn|struct|enum|trait) (\w+)", line):
                kind, name = m.groups()
                item = Item(kind, name, signature(lines, i), doc_lines(lines, i), path.name, i + 1)
                items.setdefault(name, item)
                if kind in ("struct", "enum") and line.rstrip().endswith("{"):
                    end = lines.index("}", i)
                    for j in range(i + 1, end):
                        shape = r"    pub (\w+): (.+)" if kind == "struct" else r"    ([A-Z]\w*)(.*)"
                        if f := re.match(shape, lines[j]):
                            takes = tidy(f.group(2)) if kind == "struct" else ""
                            item.members.append(Member(f.group(1), takes, doc_lines(lines, j)))
                elif kind == "trait" and line.rstrip().endswith("{"):
                    for j in range(i + 1, lines.index("}", i)):
                        if f := re.match(r"    fn (\w+)", lines[j]):
                            takes = params(signature(lines, j))
                            item.members.append(Member(f.group(1), takes, doc_lines(lines, j)))
            elif m := re.match(r"impl(?:<[^{]*?>)? (\w+)(?:<.*>)? \{", line):
                owner, end = m.group(1), lines.index("}", i)
                for j in range(i + 1, end):
                    if f := re.match(r"    pub (?:const )?fn (\w+)", lines[j]):
                        sig = signature(lines, j)
                        methods.append((owner, Member(f.group(1), params(sig), doc_lines(lines, j))))
    for owner, member in methods:
        if owner in items:
            items[owner].members.append(member)
    return items


def prose(doc: str) -> str:
    """A doc comment's Markdown, as far as the crate's comments use it."""
    blocks = []
    for block in re.split(r"\n\s*\n", doc.strip()):
        if block.startswith("#"):
            continue
        block = re.sub(r"\[(`[^`]+`)\](?:\([^)]*\))?", r"\1", block)
        block = re.sub(r"\[([^\]`]+)\]\((?!https?:)[^)]*\)", r"\1", block)
        out = ""
        for i, text in enumerate(re.split(r"`([^`]*)`", " ".join(block.split("\n")))):
            if i % 2:
                text = text.replace("crate::", "").removesuffix("()")
                out += f"<code>{html.escape(text)}</code>"
            else:
                text = html.escape(text, quote=False)
                text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
                text = re.sub(r"\*(\w[^*]*)\*", r"<em>\1</em>", text)
                out += text
        blocks.append(f"<p>{out}</p>")
    return "".join(blocks)


def members_table(item: Item, heads: tuple[str, str, str]) -> str:
    rows = "\n".join(
        f"<tr><th scope=\"row\"><code>{m.name}</code></th>"
        f"<td>{f'<code>{html.escape(m.takes)}</code>' if m.takes else ''}</td>"
        f"<td>{prose(m.doc)}</td></tr>"
        for m in item.members
    )
    head = "".join(f'<th scope="col">{h}</th>' for h in heads)
    return f'<div class="scroll"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>'


def reference(page: dict, rows: dict[str, list[str]], items: dict[str, Item]) -> str:
    names = [n for i in page["items"] for n in rows[i]]
    if unknown := [n for n in names if n not in items]:
        fail(f"{page['slug']}: no public item of meridian-egui is called {', '.join(unknown)}")
    found = [items[n] for n in names]
    blocks = []
    for item in found:
        link = f"{SOURCE_URL}/meridian-egui/src/{item.file}#L{item.line}"
        head = f'<h3><a href="{link}"><code>{item.name}</code></a></h3>'
        if item.kind == "fn":
            blocks.append(f"{head}<pre><code>{html.escape(item.signature)}</code></pre>{prose(item.doc)}")
        elif item.members:
            heads = ("Name", "Takes", "What it does")
            if item.kind == "enum":
                heads = ("Value", "", "What it means")
            elif re.search(r"(Response|Click|State)$", item.name):
                heads = ("Name", "Type", "What it says")
            blocks.append(f"{head}{prose(item.doc)}{members_table(item, heads)}")
        else:
            blocks.append(f"{head}{prose(item.doc)}")
    return "\n".join(f'<div class="item">{b}</div>' for b in blocks)


def example(functions: list[str]) -> str:
    body = GALLERY.read_text()
    starts = [body.index(f"\nfn {f}(") + 1 for f in functions]
    return "\n\n".join(body[s : body.index("\n}\n", s) + 2] for s in starts)


# --- the website -----------------------------------------------------------


def website_list() -> list[dict]:
    """What `capture-website.mjs` has to picture, one entry for each picture."""
    return [
        {"name": f"{slug}-{i}", "url": SITE + shot["url"]}
        | {k: shot[k] for k in ("selector", "width", "height", "waitFor", "before") if k in shot}
        for slug, page in manifest()["pages"].items()
        for i, shot in enumerate(page.get("website", []), 1)
    ]


def pictures(slug: str, nth: int, captures: dict) -> dict[str, dict]:
    """A page's nth website picture in both themes, or nothing if either is missing."""
    taken = captures["pictures"].get(f"{slug}-{nth}", {})
    return taken if set(taken) == {"light", "dark"} else {}


def website_panel(page: dict, captures: dict) -> str:
    shots = page.get("website", [])
    if not shots:
        return '<p class="absent">The website has no version of this.</p>'
    figures = []
    for i, shot in enumerate(shots, 1):
        where = f'<a href="{SITE}{shot["url"]}">{html.escape(shot["caption"])}</a>'
        taken = pictures(page["slug"], i, captures)
        images = "".join(
            f'<img class="in-{theme}" src="../website/{pic["file"]}" width="{pic["width"]}" '
            f'height="{pic["height"]}" alt="{html.escape(page["title"])} on the website, {theme}">'
            for theme, pic in sorted(taken.items(), reverse=True)
        )
        if not taken:
            images = '<span class="absent">No picture was taken this time. The link opens the page itself.</span>'
        figures.append(f"<figure>{images}<figcaption>{where}</figcaption></figure>")
    return "\n".join(figures)


# --- the pages -------------------------------------------------------------

HEAD = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="icon" href="{up}meridian-design/brand/meridian_whiteob.svg">
<script>
{boot}</script>
<link rel="stylesheet" href="{up}meridian-design/tests/snapshots/tokens.css">
<link rel="stylesheet" href="{up}components/sheet.css">
<link rel="stylesheet" href="{up}components/page.css">
</head>
<body>
<header class="top">
  <a class="brand" href="{up}index.html"><img class="in-light" src="{up}meridian-design/brand/meridian_black.svg" alt=""><img class="in-dark" src="{up}meridian-design/brand/meridian_white.svg" alt=""><span>Meridian components</span></a>
  <nav aria-label="Site"><a href="{up}evidence.html">Evidence</a><a href="https://github.com/meridian-online/design/tree/main/guidelines">Guidelines</a><a href="https://github.com/meridian-online/design/blob/main/reference/tokens.md">Tokens</a></nav>
  <div class="switches">
    <div role="group" aria-label="Theme"><button type="button" data-set-theme="light">Light</button><button type="button" data-set-theme="dark">Dark</button></div>
    <div role="group" aria-label="Motion"><button type="button" data-set-motion="on">Motion on</button><button type="button" data-set-motion="off">Less motion</button></div>
  </div>
</header>
"""

FOOT = """
<script src="{up}components/sheet-draw.js"></script>
<script src="{up}components/page.js"></script>
</body>
</html>
"""


def nav(groups: list[dict], pages: dict, here: str) -> str:
    lists = "".join(
        f"<h2>{html.escape(g['title'])}</h2><ul>"
        + "".join(
            f'<li><a href="{s}.html"{" aria-current=\"page\"" if s == here else ""}>'
            f"{html.escape(pages[s]['title'])}</a></li>"
            for s in g["slugs"]
        )
        + "</ul>"
        for g in groups
    )
    return f'<nav class="side" aria-label="Components">{lists}</nav>'


def bullets(title: str, points: list[str]) -> str:
    return f"<section><h2>{title}</h2><ul>" + "".join(f"<li>{html.escape(p)}</li>" for p in points) + "</ul></section>"


def component_page(page: dict, data: dict, sheet: dict, items: dict, captures: dict, live: bool, boot: str) -> str:
    slug, title = page["slug"], html.escape(page["title"])
    design = drawing(sheet.get(slug, []), page["title"]) or '<p class="absent">Not drawn on the component sheet yet.</p>'
    if live:
        canvas = (
            f'<div class="live" data-part="{slug}" data-module="../live/gallery_web.js">'
            f'<canvas aria-label="{title}, as Brightfield draws it"></canvas>'
            f'<p class="absent" role="status">Starting the live drawing…</p></div>'
        )
    else:
        canvas = '<p class="absent">This copy of the site was built without the live drawing.</p>'
    related = "".join(f'<a href="{s}.html">{html.escape(data["pages"][s]["title"])}</a>' for s in page["related"])
    pictured = any(pictures(slug, i, captures) for i, _ in enumerate(page.get("website", []), 1))
    when = f", pictured {captures['taken']}" if pictured else ""
    code = html.escape(example(data["parts"][slug]))
    return (
        HEAD.format(title=f"{title} · Meridian components", description=html.escape(page["summary"]), up="../", boot=boot)
        + '<div class="shell">\n'
        + nav(data["groups"], data["pages"], slug)
        + f"""
<main>
  <h1>{title}</h1>
  <p class="lede">{html.escape(page["summary"])}</p>
  <div class="compare" data-layout="{page.get("layout", "three")}">
    <section class="panel"><header><h2>Design</h2><p>The look everything else is held to</p></header>
      <div class="pane">{design}</div></section>
    <section class="panel"><header><h2>Brightfield</h2><p>The real component: point, press and type</p></header>
      <div class="pane flush">{canvas}</div></section>
    <section class="panel"><header><h2>Website</h2><p>meridian.online{when}</p></header>
      <div class="pane shots">{website_panel(page, captures)}</div></section>
  </div>
  <div class="guide">
    {bullets("When to use it", page["use"])}
    {bullets("When not to", page["avoid"])}
    {bullets("Keyboard and screen reader", page["access"])}
  </div>
  <section class="reference"><h2>Properties</h2>
    {reference(page, data["rows"], items)}
    <details><summary>The code behind Brightfield's drawing above</summary><pre><code>{code}</code></pre></details>
  </section>
  <p class="related"><span>Related</span>{related}</p>
</main>
</div>"""
        + FOOT.format(up="../")
    )


def index_page(data: dict, sheet: dict, boot: str) -> str:
    groups = []
    for group in data["groups"]:
        cards = []
        for slug in group["slugs"]:
            page = data["pages"][slug]
            if slug in sheet:
                shown = sheet[slug][page.get("preview", 0)]
                preview = drawing([Specimen("", shown.pieces)], up="")
            else:
                preview = '<p class="absent">Not drawn on the sheet yet</p>'
            has = [("Design", slug in sheet), ("Brightfield", True), ("Website", bool(page.get("website")))]
            marks = "".join(f'<li class="{"yes" if y else "no"}">{n}{"" if y else ": none"}</li>' for n, y in has)
            cards.append(
                f'<li class="card"><div class="pane" inert>{preview}</div>'
                f'<h3><a href="components/{slug}.html">{html.escape(page["title"])}</a></h3>'
                f'<p>{html.escape(page["summary"])}</p><ul class="has">{marks}</ul></li>'
            )
        groups.append(f'<section><h2>{html.escape(group["title"])}</h2><ul class="cards">{"".join(cards)}</ul></section>')
    description = "Meridian's components: the design, Brightfield's drawing of it and the website's, side by side."
    return (
        HEAD.format(title="Meridian components", description=description, up="", boot=boot)
        + f"""<main class="index">
  <h1>Components</h1>
  <p class="lede">The components Meridian's apps are built from. Each page sets the design beside the
  one Brightfield draws and the one on the website, so a difference between them can be seen.</p>
  {"".join(groups)}
  <footer>
    <p>The pages are built from <a href="https://github.com/meridian-online/design">the design
    repository</a>: the drawings from its component sheet, the properties from the crate's own
    documentation, and Brightfield's version by running the crate in your browser.</p>
    <p>The Meridian mark and its motion are trademarks, reserved, and not covered by the repository's MIT grant.</p>
  </footer>
</main>"""
        + FOOT.format(up="")
    )


def refs(text: str) -> set[str]:
    """The files beside the pages that a page or a stylesheet asks for."""
    return {r for pair in re.findall(r"""(?:src|href)="(\.\./[^"#?]+)|url\(['"]?(\.\./[^'")]+)""", text) for r in pair if r}


def build(out: Path, built: Path) -> list[str]:
    """Write the pages into `out` from the repository, and from `built`: the live
    drawing in `built/live` and the website's pictures in `built/website`, either
    of which may be missing. Returns every page written."""
    data = manifest()
    source = SHEET.read_text()
    sheet = SheetReader(source).pages
    if unknown := sorted(set(sheet) - set(data["pages"])):
        fail(f"sheet.html marks drawings for pages that are not there: {', '.join(unknown)}")

    live = (built / "live/gallery_web.js").is_file()
    captures = {"taken": "", "pictures": {}}
    if (built / "website/captures.json").is_file():
        captures = json.loads((built / "website/captures.json").read_text())
        taken = datetime.date.fromisoformat(captures["taken"])
        captures["taken"] = f"{taken.day} {taken:%B %Y}"
    for part in ("live", "website"):
        if (built / part).is_dir():
            shutil.copytree(built / part, out / part, dirs_exist_ok=True)

    home = out / "components"
    home.mkdir(parents=True, exist_ok=True)
    style, draw = sheet_assets(source)
    (home / "sheet.css").write_text(style)
    (home / "sheet-draw.js").write_text(draw)
    for name in ("page.css", "page.js"):
        shutil.copy2(ROOT / "components" / name, home / name)

    boot = (ROOT / "components/boot.js").read_text()
    items = crate()
    written = ["index.html", "components/sheet.css", "components/page.css"]
    (out / "index.html").write_text(index_page(data, sheet, boot))
    for slug, page in data["pages"].items():
        written.append(f"components/{slug}.html")
        (home / f"{slug}.html").write_text(component_page(page, data, sheet, items, captures, live, boot))

    # What the sheet's styles and drawings reach for, and nothing more.
    wanted = set().union(*(refs((out / name).read_text()) for name in written[1:]))
    for ref in wanted:
        path = (ROOT / "components" / ref).resolve().relative_to(ROOT)
        if (ROOT / path).is_file() and not (out / path).exists():
            (out / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / path, out / path)

    undrawn = [s for s in data["pages"] if s not in sheet]
    print(
        f"component-pages: {len(data['pages'])} components; live drawing {'in' if live else 'MISSING'}; "
        f"{len(captures['pictures'])} website pictures; not on the sheet yet: {', '.join(undrawn) or 'none'}"
    )
    return written


if __name__ == "__main__":
    # `capture-website.mjs` reads this.
    json.dump(website_list(), sys.stdout, indent=1, ensure_ascii=False)
