"""Construit les rapports PDF depuis principal.html et curl.html (même dossier).

    python build.py            # les deux rapports → ../rapport-*.pdf
    python build.py curl       # un seul

Besoins : Google Chrome (impression PDF) et PyMuPDF (`pip install pymupdf`).
Deux passes Chrome : la première place les pages, la seconde écrit les numéros de page dans la table des matières.
Les entrées de la table des matières sont de vrais liens internes : Chrome écrit dans le PDF la page de chaque cible,
ce qui donne les numéros. Ensuite PyMuPDF pose les en-têtes « Chapitre N. Titre » et les pieds de page.
"""
import html
import os
import re
import subprocess
import sys
import tempfile

import pymupdf

ICI = os.path.dirname(os.path.abspath(__file__))
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
RAPPORTS = {"principal": "rapport-sujet-national.pdf", "curl": "rapport-defi-curl-moi-ca.pdf"}
W, H = 595.28, 841.89
MARGE_G, MARGE_D = 71, 71


# ---------- captures de terminal : émulation minimale (SGR 256 couleurs, \r, curseur vers le haut) ----------

def xterm(n):
    base = ["000000", "cd0000", "00cd00", "cdcd00", "0000ee", "cd00cd", "00cdcd", "e5e5e5",
            "7f7f7f", "ff0000", "00ff00", "ffff00", "5c5cff", "ff00ff", "00ffff", "ffffff"]
    if n < 16:
        return "#" + base[n]
    if n < 232:
        n -= 16
        lv = [0, 95, 135, 175, 215, 255]
        return "#%02x%02x%02x" % (lv[n // 36], lv[n // 6 % 6], lv[n % 6])
    g = 8 + 10 * (n - 232)
    return "#%02x%02x%02x" % (g, g, g)


def terminal(texte):
    """Rejoue le flux comme un terminal et renvoie l'écran final en lignes de (caractère, style)."""
    lignes, r, c = [[]], 0, 0
    fg, gras = None, False
    i = 0
    while i < len(texte):
        ch = texte[i]
        if ch == "\x1b":
            m = re.match(r"\x1b\[([0-9;?]*)([A-Za-z])", texte[i:])
            if m:
                args, cmd = m.group(1), m.group(2)
                if cmd == "m":
                    ps = [int(x) for x in args.split(";") if x] or [0]
                    j = 0
                    while j < len(ps):
                        if ps[j] == 0:
                            fg, gras = None, False
                        elif ps[j] == 1:
                            gras = True
                        elif ps[j] == 38 and j + 2 < len(ps) and ps[j + 1] == 5:
                            fg = xterm(ps[j + 2]); j += 2
                        elif 30 <= ps[j] <= 37:
                            fg = xterm(ps[j] - 30)
                        elif 90 <= ps[j] <= 97:
                            fg = xterm(ps[j] - 82)
                        j += 1
                elif cmd == "A":
                    r = max(0, r - int(args or 1))
                elif cmd == "K":
                    del lignes[r][c:]
                i += m.end()
                continue
        if ch == "\r":
            c = 0
        elif ch == "\n":
            r, c = r + 1, 0
        else:
            while len(lignes) <= r:
                lignes.append([])
            ligne = lignes[r]
            while len(ligne) < c:
                ligne.append((" ", (None, False)))
            cell = (ch, (fg, gras))
            if c < len(ligne):
                ligne[c] = cell
            else:
                ligne.append(cell)
            c += 1
        while len(lignes) <= r:
            lignes.append([])
        i += 1
    return lignes


def ligne_html(cells):
    out, cur, buf = [], None, ""
    def flush():
        if not buf:
            return
        fg, gras = cur
        style = (f"color:{fg};" if fg else "") + ("font-weight:bold;" if gras else "")
        out.append(f'<span style="{style}">{html.escape(buf)}</span>' if style else html.escape(buf))
    for ch, st in cells:
        if st != cur:
            flush(); cur, buf = st, ""
        buf += ch
    flush()
    return "".join(out).rstrip()


def bloc_terminal(m):
    attrs = {k: a or b for k, a, b in re.findall(r"""data-(\w+)=(?:"([^"]*)"|'([^']*)')""", m.group(1))}
    with open(os.path.join(ICI, "term", attrs["src"]), encoding="utf-8", newline="") as f:  # garde les \r
        lignes = terminal(f.read())
    while lignes and not lignes[-1]:
        lignes.pop()
    if "lines" in attrs:
        a, b = (int(x) for x in attrs["lines"].split("-"))
        coupe = b < len(lignes)
        lignes = lignes[a - 1:b]
    else:
        coupe = False
    corps = [f'<span style="color:#8ae234">$</span> <span style="color:#fff">{html.escape(attrs["cmd"])}</span>']
    corps += [ligne_html(l) for l in lignes]
    if coupe:
        corps.append('<span class="more">  … (suite de l\'écran)</span>')
    return '<div class="term"><pre>' + "\n".join(corps) + "</pre></div>"


# ---------- numérotation, repères, tables ----------

def preparer(source):
    """Numérote chapitres, sections, figures ; donne à chaque entrée l'ancre e<k>. Renvoie (html, entrées)."""
    entrees = []  # (genre, numéro, titre, niveau)  genre : front | chap | sec | fig

    chap = sec = sous = fig = 0
    out = []
    pos = 0
    motif = re.compile(r'<h1 class="(front|chap)"( data-notoc)?>(.*?)</h1>|<h([23])>(.*?)</h\4>|<figcaption>(.*?)</figcaption>', re.S)
    for m in motif.finditer(source):
        out.append(source[pos:m.start()])
        pos = m.end()
        k = len(entrees)
        if m.group(1) == "front":
            titre = m.group(3)
            entrees.append(("front", "", titre, 0 if m.group(2) else 1))
            out.append(f'<h1 class="front-title" id="e{k}">{titre}</h1>')
        elif m.group(1) == "chap":
            chap += 1; sec = sous = fig = 0
            titre = m.group(3)
            entrees.append(("chap", str(chap), titre, 1))
            out.append(f'<div class="chapter" id="e{k}"><div class="num">{chap}</div><h1>{titre}</h1></div>')
        elif m.group(4):
            niv, titre = int(m.group(4)), m.group(5)
            if niv == 2:
                sec += 1; sous = 0; num = f"{chap}.{sec}"
            else:
                sous += 1; num = f"{chap}.{sec}.{sous}"
            entrees.append(("sec", num, titre, niv))
            out.append(f'<h{niv} id="e{k}"><span class="n">{num}</span> {titre}</h{niv}>')
        else:
            fig += 1
            num = f"{chap}.{fig}"
            entrees.append(("fig", num, m.group(6), 2))
            out.append(f'<figcaption id="e{k}">Figure {num} : {m.group(6)}</figcaption>')
    out.append(source[pos:])
    return "".join(out), entrees


def sans_balises(s):
    return re.sub(r"<[^>]+>", "", s)


def ordre_liens(entrees):
    """Indices des entrées dans l'ordre des liens : table des matières puis table des figures."""
    toc = [k for k, e in enumerate(entrees) if e[0] in ("chap", "sec") or (e[0] == "front" and e[3])]
    return toc + [k for k, e in enumerate(entrees) if e[0] == "fig"]


def tables(entrees, pages):
    def p(k):
        return str(pages.get(k, "00"))
    toc, lof = [], []
    for k, (genre, num, titre, niv) in enumerate(entrees):
        t = sans_balises(titre)
        if genre == "front" and niv:
            toc.append(f'<li class="c1"><a class="t" href="#e{k}">{t}</a><span class="dots"></span><span class="p">{p(k)}</span></li>')
        elif genre == "chap":
            toc.append(f'<li class="c1"><a class="t" href="#e{k}"><span class="num">{num}</span> {t}</a><span class="dots"></span><span class="p">{p(k)}</span></li>')
        elif genre == "sec":
            toc.append(f'<li class="c{niv}"><a class="t" href="#e{k}"><span class="num">{num}</span> {t}</a><span class="dots"></span><span class="p">{p(k)}</span></li>')
        elif genre == "fig":
            gap = " gap" if lof and num.endswith(".1") else ""
            lof.append(f'<li class="c2{gap}"><a class="t" href="#e{k}"><span class="num">{num}</span> {t}</a><span class="dots"></span><span class="p">{p(k)}</span></li>')
    return '<ul class="toc">' + "".join(toc) + "</ul>", '<ul class="toc lof">' + "".join(lof) + "</ul>"


def imprimer(doc_html, pdf):
    tmp_html = os.path.join(ICI, "_rendu.html")
    with open(tmp_html, "w", encoding="utf-8") as f:
        f.write(doc_html)
    with tempfile.TemporaryDirectory() as profil:
        subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--no-pdf-header-footer",
                        "--run-all-compositor-stages-before-draw", "--virtual-time-budget=10000",
                        f"--user-data-dir={profil}", f"--print-to-pdf={pdf}",
                        "file:///" + tmp_html.replace("\\", "/")], check=True, capture_output=True)
    os.remove(tmp_html)


def pages_des_entrees(pdf, ordre):
    """{indice d'entrée: page} d'après les liens internes des tables, lus dans l'ordre (page, hauteur)."""
    liens = []
    with pymupdf.open(pdf) as d:
        for i, page in enumerate(d):
            liens += [(i, l["from"].y0, l["page"]) for l in page.get_links() if l["kind"] in (pymupdf.LINK_GOTO, pymupdf.LINK_NAMED) and l.get("page", -1) >= 0]
    liens.sort()
    assert len(liens) == len(ordre), f"{len(liens)} liens pour {len(ordre)} entrées"
    return {k: cible for k, (_, _, cible) in zip(ordre, liens)}


def finir(pdf_brut, sortie, entrees, pages):
    d = pymupdf.open(pdf_brut)
    # page → chapitre en cours ; pages d'ouverture sans en-tête
    debut = {}
    for k, (genre, num, titre, _) in enumerate(entrees):
        if genre in ("front", "chap") and k in pages:
            debut[pages[k]] = (genre, num, sans_balises(titre))
    police = os.path.join(ICI, "fonts", "cmunrm.ttf")
    courant = None
    for i, page in enumerate(d):
        if i == 0:
            continue
        ouverture = i in debut
        if ouverture:
            courant = debut[i]
        if courant and courant[0] == "chap" and not ouverture:
            page.insert_text((MARGE_G, 64), f"Chapitre {courant[1]}. {courant[2]}", fontsize=10.95,
                             fontname="cmr", fontfile=police)
            page.draw_line((MARGE_G, 70), (W - MARGE_D, 70), width=0.4)
        page.draw_line((MARGE_G, H - 56), (W - MARGE_D, H - 56), width=0.4)
        n = str(i)
        largeur = pymupdf.Font(fontfile=police).text_length(n, fontsize=10.95)
        page.insert_text((W - MARGE_D - largeur, H - 41), n, fontsize=10.95, fontname="cmr", fontfile=police)
    d.set_metadata({"title": sans_balises(entrees[0][2]) if entrees else "", "creator": "build.py"})
    d.save(sortie, garbage=3, deflate=True)
    d.close()


def construire(nom):
    with open(os.path.join(ICI, nom + ".html"), encoding="utf-8") as f:
        source = f.read()
    source = re.sub(r'<div class="term"([^>]*)></div>', bloc_terminal, source)
    corps, entrees = preparer(source)
    sortie = os.path.join(os.path.dirname(ICI), RAPPORTS[nom])
    with tempfile.TemporaryDirectory() as tmp:
        brut = os.path.join(tmp, "brut.pdf")
        pages, ordre = {}, ordre_liens(entrees)
        for passe in range(3):
            toc, lof = tables(entrees, pages)
            imprimer(corps.replace("<!--TOC-->", toc).replace("<!--LOF-->", lof), brut)
            nouvelles = pages_des_entrees(brut, ordre)
            if nouvelles == pages:
                break
            pages = nouvelles
        finir(brut, sortie, entrees, pages)
    with pymupdf.open(sortie) as d:
        print(f"{RAPPORTS[nom]} : {d.page_count} pages, {len(entrees)} entrées")


if __name__ == "__main__":
    for nom in sys.argv[1:] or list(RAPPORTS):
        construire(nom)
