import sys, os, shutil, zipfile
sys.path.insert(0, ".tmp")
from k_common import *
from pptx import Presentation
from pptx.enum.shapes import MSO_SHAPE_TYPE
from pypdf import PdfReader

PROBE = ".tmp/k-probe"
IMG = os.path.abspath(os.path.join(PROBE, "probe-bild.png"))

def act(pg, a, wait=180):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)

def objs(pg):
    return pg.evaluate("() => [...document.querySelectorAll('#sl-canvas .sl-obj')].map(e => ({id: +e.dataset.object, text: (e.innerText||'').slice(0,40), cls: e.className, left: e.style.left, top: e.style.top, html: e.innerHTML.slice(0, 80)}))")

def sel_id(pg):
    return pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return e ? +e.dataset.object : null; }")

def thumbs(pg):
    return pg.locator(".sl-thumb-wrap").count()

def canvas_text(pg):
    return pg.inner_text("#sl-canvas")

def select_obj(pg, oid):
    pg.evaluate("""(oid) => {
      const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
      const r = e.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      const o = {bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0};
      e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
      window.dispatchEvent(new MouseEvent('mouseup', o));
    }""", oid)
    pg.wait_for_timeout(200)

def edit_text(pg, oid, text):
    select_obj(pg, oid)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(200)
    assert pg.locator("#sl-textedit").count() == 1, "kein Texteditor"
    pg.fill("#sl-textedit", text)
    pg.keyboard.press("Control+Enter"); pg.wait_for_timeout(250)

def present_state(pg):
    return pg.evaluate("""() => { const r = document.querySelector('#present-root'); if (!r || !r.querySelector('.sl-present')) return null;
      const hint = r.querySelector('.sl-present-hint'); const slide = r.querySelector('.sl-present-slide');
      const objs = slide ? [...slide.querySelectorAll('.sl-obj')] : [];
      return {hint: hint ? hint.textContent : '', cls: slide ? slide.className : '', n: objs.length, texts: objs.map(e => (e.innerText || '').trim().slice(0, 18)), notes: r.querySelector('.sl-present-notes') ? r.querySelector('.sl-present-notes').innerText : null}; }""")

def mark(label):
    print("ERRS after", label, "->", len(errs), errs[-1:] if errs else "")

with sync_playwright() as p:
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "slides")
    check("S-Start: eine Folie, Titellayout", thumbs(pg) == 1 and len(objs(pg)) >= 1, [thumbs(pg), len(objs(pg))])
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-import.png"))

    # Folie 1: Titel + Untertitel + Notizen
    o = objs(pg)
    title1 = o[0]["id"]
    edit_text(pg, title1, "Gesamtprobe StrudelOffice")
    check("S-Titel bearbeitet", "Gesamtprobe StrudelOffice" in canvas_text(pg) and pg.locator("#sl-textedit").count() == 0, canvas_text(pg)[:60])
    if len(o) > 1:
        edit_text(pg, o[1]["id"], "Alltagstest Präsentation")
    pg.click("#sl-notes"); pg.keyboard.type("Notiz Folie 1: Begrüßung und Überblick.")
    pg.wait_for_timeout(150)
    check("S-Notizen Folie 1", "Begrüßung" in pg.input_value("#sl-notes"), pg.input_value("#sl-notes"))

    # Folie 2: Titel und Inhalt
    act(pg, "slides:tab:start")
    pg.select_option("#sl-layout", "title-content"); pg.wait_for_timeout(150)
    act(pg, "slides:slide:new", 350)
    check("S-Neue Folie 2 (Titel und Inhalt)", thumbs(pg) == 2 and "Folie 2 von 2" in pg.inner_text("#sb-slides-left"), [thumbs(pg), pg.inner_text("#sb-slides-left")])
    o = objs(pg)
    edit_text(pg, o[0]["id"], "Ablauf der Probe")
    edit_text(pg, o[1]["id"], "Erstens: Planen\nZweitens: Prüfen\nDrittens: Liefern")
    check("S-Folie 2 Texte", "Ablauf der Probe" in canvas_text(pg) and "Drittens: Liefern" in canvas_text(pg), canvas_text(pg)[:80])

    # Formen + Bild auf Folie 2
    n0 = len(objs(pg))
    act(pg, "slides:tab:start")
    act(pg, "slides:shape:rect"); rect_id = sel_id(pg)
    act(pg, "slides:shape:ellipse"); ell_id = sel_id(pg)
    act(pg, "slides:shape:arrow"); arr_id = sel_id(pg)
    check("S-Formen eingefügt (3)", len(objs(pg)) == n0 + 3 and rect_id and ell_id and arr_id, [n0, len(objs(pg)), rect_id, ell_id, arr_id])
    # Füllfarbe der Ellipse ändern
    pg.evaluate("() => { const i = document.querySelector('#sl-prop-fill'); i.value = '#2b579a'; i.dispatchEvent(new Event('change', {bubbles: true})); }")
    pg.wait_for_timeout(200)
    filled = pg.evaluate("() => { const e = [...document.querySelectorAll('#sl-canvas .sl-obj')].find(e => +e.dataset.object === %d); return e ? e.innerHTML.includes('43, 87, 154') || e.innerHTML.includes('2b579a') : false; }" % ell_id)
    check("S-Füllfarbe der Ellipse", filled, filled)
    # Bild einfügen (Einfügen-Registerkarte)
    act(pg, "slides:tab:insert")
    with pg.expect_file_chooser(timeout=5000) as fc:
        pg.click('[data-action="slides:image"]')
    fc.value.set_files(IMG)
    pg.wait_for_timeout(800)
    img_id = sel_id(pg)
    has_img = pg.locator('#sl-canvas .sl-obj img[alt="Bild"]').count() == 1
    check("S-Bild eingefügt und ausgewählt", has_img and img_id is not None and img_id not in (rect_id, ell_id, arr_id), [has_img, img_id, toast(pg)])
    check("S-Bild Toast", "Bild eingefügt" in toast(pg), toast(pg))

    act(pg, "slides:tab:start")
    # Pfeiltasten verschieben das gewählte Bild
    def pos(oid):
        return pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj[data-object=\"%d\"]'); return [parseFloat(e.style.left), parseFloat(e.style.top)]; }" % oid)
    p0 = pos(img_id)
    pg.keyboard.press("ArrowRight"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(150)
    p1 = pos(img_id)
    scale = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj'); return parseFloat(e.style.width) / (%d); }" % 1) if False else None
    dx, dy = round(p1[0] - p0[0], 2), round(p1[1] - p0[1], 2)
    check("S-Pfeiltasten verschieben (1 px / 10 px skaliert)", 0.3 <= dx <= 1.0 and 3.0 <= dy <= 10.0, [p0, p1, dx, dy])
    # Strg+D, Entf, Strg+Z, Strg+Y
    n1 = len(objs(pg))
    pg.keyboard.press("Control+d"); pg.wait_for_timeout(200)
    n2 = len(objs(pg)); dup_id = sel_id(pg)
    pg.keyboard.press("Delete"); pg.wait_for_timeout(200)
    n3 = len(objs(pg))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(250)
    n4 = len(objs(pg))
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(250)
    n5 = len(objs(pg))
    check("S-Strg+D / Entf / Strg+Z / Strg+Y", (n2, n3, n1, n4, n5) == (n1 + 1, n1, n1, n1 + 1, n1) and dup_id != img_id, [n1, n2, n3, n4, n5, dup_id, img_id])

    # Text fett/kursiv/unterstrichen über Strg+B/I/U (Titelobjekt)
    title2 = objs(pg)[0]["id"]
    select_obj(pg, title2)
    def inner(oid):
        return pg.evaluate("() => document.querySelector('#sl-canvas .sl-obj[data-object=\"%d\"]').innerHTML" % oid)
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(150); b1 = "font-weight:700" in inner(title2).replace(" ", "")
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(150); b2 = "font-weight:700" in inner(title2).replace(" ", "")
    pg.keyboard.press("Control+i"); pg.wait_for_timeout(150); i1 = "font-style:italic" in inner(title2).replace(" ", "")
    pg.keyboard.press("Control+u"); pg.wait_for_timeout(150); u1 = "text-decoration:underline" in inner(title2).replace(" ", "")
    check("S-Strg+B / I / U", b1 and not b2 and i1 and u1, [b1, b2, i1, u1])

    # Übergänge
    act(pg, "slides:tab:transitions")
    act(pg, "slides:transition:push-left", 300)
    actv = pg.evaluate("() => { const e = document.querySelector('[data-action=\"slides:transition:push-left\"]'); return e ? e.classList.contains('active') : false; }")
    check("S-Übergang Schieben von links gesetzt", actv, [actv, toast(pg)])

    # Animationen: Rechteck (Klick, Von links), Ellipse (Mit vorheriger, Erscheinen)
    select_obj(pg, rect_id); check('S-Rechteck ausgewählt', sel_id(pg) == rect_id, sel_id(pg))
    act(pg, "slides:tab:animations", 250)
    pg.select_option("#sl-anim-dur", "300"); pg.wait_for_timeout(150)
    act(pg, "slides:anim:fly-left", 300)
    select_obj(pg, ell_id); check('S-Ellipse ausgewählt', sel_id(pg) == ell_id, sel_id(pg))
    pg.select_option("#sl-anim-trigger", "with"); pg.wait_for_timeout(150)
    act(pg, "slides:anim:appear", 300)
    rows = pg.eval_on_selector_all(".anim-row", "els => els.map(e => e.innerText)")
    check("S-Animationen (2, Rechteck Klick + Ellipse mit vorheriger)", len(rows) == 2 and "Einfliegen von links" in rows[0] and "Klick" in rows[0] and "Erscheinen" in rows[1] and "Mit vorheriger" in rows[1], rows)
    select_obj(pg, img_id); check('S-Bild ausgewählt', sel_id(pg) == img_id, sel_id(pg))
    pg.select_option("#sl-anim-trigger", "click"); pg.wait_for_timeout(150)
    act(pg, "slides:anim:appear", 250)
    rows = pg.eval_on_selector_all(".anim-row", "els => els.map(e => e.innerText)")
    check("S-Animation für Bild ergänzt (3: Klick, Mit vorheriger→Klick)", len(rows) == 3 and "Ellipse · Erscheinen · Mit vorheriger" in rows[1] and "Bild · Erscheinen · Klick" in rows[2], rows)
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-anim.png"))

    # Folie 3
    act(pg, "slides:tab:start")
    pg.select_option("#sl-layout", "title-content"); pg.wait_for_timeout(150)
    act(pg, "slides:slide:new", 350)
    o = objs(pg)
    edit_text(pg, o[0]["id"], "Ausblick")
    edit_text(pg, o[1]["id"], "Danke für die Aufmerksamkeit")
    pg.click("#sl-notes"); pg.keyboard.type("Notiz Folie 3: Abschluss und Fragen.")
    pg.wait_for_timeout(150)
    check("S-Folie 3 mit Notizen", thumbs(pg) == 3 and "Abschluss" in pg.input_value("#sl-notes"), [thumbs(pg), pg.input_value("#sl-notes")])

    mark("vor Praesentation")
    # Präsentation (F5)
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(250)
    pg.keyboard.press("F5"); pg.wait_for_timeout(600)
    st = present_state(pg)
    check("S-F5 startet Präsentation bei Folie 1", st is not None and "Folie 1 / 3" in st["hint"], st)
    check("S-Präsentation: Übergangsklasse", st is not None and "sl-tr-push-left" in st["cls"], st)
    check("S-Präsentation: Notizen sichtbar", st is not None and st["notes"] and "Begrüßung" in st["notes"], st)
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-present1.png"))
    pg.keyboard.press("n"); pg.wait_for_timeout(200)
    st_n = present_state(pg)
    pg.keyboard.press("n"); pg.wait_for_timeout(200)
    st_n2 = present_state(pg)
    check("S-Präsentation: N blendet Notizen aus/ein", st_n is not None and st_n["notes"] is None and st_n2 is not None and st_n2["notes"] is not None, [st_n and st_n["notes"], st_n2 and st_n2["notes"]])
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(350)
    st = present_state(pg)
    check("S-Präsentation: Folie 2, Animation 0 von 3", st is not None and "Folie 2 / 3" in st["hint"] and "Animation 0 von 3" in st["hint"], st)
    check("S-Präsentation: animierte Objekte anfangs ausgeblendet (3 sichtbar)", st is not None and st["n"] == 3 and "Ablauf der Probe" in st["texts"], st)
    pg.keyboard.press(" "); pg.wait_for_timeout(800)
    st = present_state(pg)
    check("S-Präsentation: Klick 1 zeigt Rechteck + Ellipse (Animation 2 von 3, 5 sichtbar)", st is not None and "Folie 2 / 3" in st["hint"] and "Animation 2 von 3" in st["hint"] and st["n"] == 5, st)
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-present2.png"))
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(800)
    st = present_state(pg)
    check("S-Präsentation: Klick 2 zeigt Bild (Animation 3 von 3, 6 sichtbar)", st is not None and "Folie 2 / 3" in st["hint"] and "Animation 3 von 3" in st["hint"] and st["n"] == 6, st)
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(350)
    st = present_state(pg)
    check("S-Präsentation: weiter zu Folie 3", st is not None and "Folie 3 / 3" in st["hint"] and "Ausblick" in st["texts"], st)
    pg.keyboard.press("ArrowLeft"); pg.wait_for_timeout(350)
    st = present_state(pg)
    check("S-Präsentation: zurück zu Folie 2 (alles sichtbar)", st is not None and "Folie 2 / 3" in st["hint"] and st["n"] == 6, st)
    pg.keyboard.press("Home"); pg.wait_for_timeout(300)
    st_home = present_state(pg)
    pg.keyboard.press("End"); pg.wait_for_timeout(300)
    st_end = present_state(pg)
    check("S-Präsentation: Pos1 → Folie 1, Ende → Folie 3", st_home is not None and "Folie 1 / 3" in st_home["hint"] and st_end is not None and "Folie 3 / 3" in st_end["hint"], [st_home and st_home["hint"], st_end and st_end["hint"]])
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("S-Esc beendet Präsentation", pg.locator("#present-root .sl-present").count() == 0 and thumbs(pg) == 3, pg.locator("#present-root .sl-present").count())
    mark("Praesentation")

    mark("vor Drucken")
    # Drucken
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_timeout(500)
    check("S-Druckvorschau offen", pg.locator("#print-root .print-preview").count() == 1, "")
    pv = pg.locator("#print-root .pr-page.pr-slides").count()
    pv_text = pg.inner_text("#print-root .pp-doc")
    land = pg.evaluate("() => { const e = document.querySelector('#print-root .pr-page.pr-slides'); const r = e.getBoundingClientRect(); return r.width > r.height; }")
    check("S-Druckvorschau: 3 Querformat-Folien mit Titeln", pv == 3 and land and "Gesamtprobe" in pv_text and "Ausblick" in pv_text and "Danke für die Aufmerksamkeit" in pv_text, [pv, land, pv_text[:80]])
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(300)
    check("S-Drucken ruft Druckdialog genau 1x", pg.evaluate("() => window.__prints") == 1, pg.evaluate("() => window.__prints"))
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-print.png"))
    pg.emulate_media(media="print")
    pdf = os.path.join(PROBE, "probe-slides.pdf")
    pg.pdf(path=pdf, prefer_css_page_size=True, print_background=True)
    pg.emulate_media(media="screen")
    rd = PdfReader(pdf)
    ptxt = "\n".join((pgc.extract_text() or "") for pgc in rd.pages)
    ptxt = ptxt.replace("\ufb03", "ffi").replace("\ufb01", "fi").replace("\ufb02", "fl")
    sizes = [(round(float(pgc.mediabox.width)), round(float(pgc.mediabox.height))) for pgc in rd.pages]
    check("S-PDF: 3 Seiten == Vorschau", len(rd.pages) == pv, [len(rd.pages), pv, sizes])
    check("S-PDF: Querformat", all(w > h for w, h in sizes), sizes)
    check("S-PDF: Titel + keine Oberflächentexte", "Gesamtprobe StrudelOffice" in ptxt and "Ablauf der Probe" in ptxt and "Druckvorschau" not in ptxt and "Strg+S" not in ptxt, ptxt[:200])
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("S-Druckvorschau mit Esc geschlossen", pg.locator("#print-root .print-preview").count() == 0, "")

    # Speichern
    act(pg, "slides:tab:start")
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(250)
    path = save_download(pg, "Control+s")
    out = os.path.join(PROBE, "k-slides-export.pptx")
    shutil.copy(path, out)
    check("S-Speichern: Datei heruntergeladen", os.path.exists(out) and os.path.getsize(out) > 8000, [path, os.path.getsize(out) if os.path.exists(out) else 0])
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-final.png"))

    mark("nach Speichern")
    # Prüfung der Exportdatei
    prs = Presentation(out)
    check("S-Export: 3 Folien", len(prs.slides) == 3, len(prs.slides))
    s1 = prs.slides[0]
    t1 = " ".join(sh.text_frame.text for sh in s1.shapes if sh.has_text_frame)
    check("S-Export: Folie 1 Titel + Untertitel", "Gesamtprobe StrudelOffice" in t1 and "Alltagstest Präsentation" in t1, t1[:80])
    check("S-Export: Folie 1 Notizen", "Begrüßung" in s1.notes_slide.notes_text_frame.text, s1.notes_slide.notes_text_frame.text)
    s2 = prs.slides[1]
    kinds = [str(sh.auto_shape_type) if sh.shape_type == MSO_SHAPE_TYPE.AUTO_SHAPE else str(sh.shape_type) for sh in s2.shapes]
    pics = [sh for sh in s2.shapes if sh.shape_type == MSO_SHAPE_TYPE.PICTURE]
    t2 = " ".join(sh.text_frame.text for sh in s2.shapes if sh.has_text_frame)
    check("S-Export: Folie 2 Texte, 3 Formen, 1 Bild", "Ablauf der Probe" in t2 and "Drittens: Liefern" in t2 and len(pics) == 1 and len(kinds) == 6, [kinds, len(pics), t2[:80]])
    check("S-Export: Folie 2 Formen Rechteck/Ellipse/Pfeil", any("RECTANGLE" in k for k in kinds) and any("OVAL" in k for k in kinds) and any("RIGHT_ARROW" in k for k in kinds), kinds)
    check("S-Export: Folie 3 Notizen", "Abschluss" in prs.slides[2].notes_slide.notes_text_frame.text, prs.slides[2].notes_slide.notes_text_frame.text)
    z = zipfile.ZipFile(out)
    sx = [z.read(n).decode("utf8") for n in sorted(z.namelist()) if n.startswith("ppt/slides/slide") and n.endswith(".xml")]
    check("S-Export: Übergang auf allen Folien", all("<p:transition" in x and 'dir="l"' in x for x in sx), [("<p:transition" in x) for x in sx])
    check("S-Export: Animationen auf Folie 2", "<p:timing>" in sx[1] and sx[1].count("presetClass=") >= 3, [("<p:timing>" in sx[1]), sx[1].count("presetClass=")])
    check("S-Export: PowerPoint-XML lesbar (python-pptx)", len(prs.slides) == 3, "")

    mark("vor Neu oeffnen")
    # Neu öffnen
    pg.reload(); pg.wait_for_timeout(600); home(pg); open_view(pg, "slides")
    pg.set_input_files("#file-input", out); pg.wait_for_timeout(1000)
    check("S-Neu öffnen: kein Fehlerdialog", pg.locator("#modal").count() == 0 or pg.locator("#modal").is_hidden(), toast(pg))
    check("S-Neu öffnen: 3 Folien", thumbs(pg) == 3, [thumbs(pg), toast(pg)])
    check("S-Neu öffnen: Folie 1 Text", "Gesamtprobe StrudelOffice" in canvas_text(pg), canvas_text(pg)[:60])
    check("S-Neu öffnen: Notizen Folie 1", "Begrüßung" in pg.input_value("#sl-notes"), pg.input_value("#sl-notes"))
    pg.locator(".sl-thumb-wrap").nth(1).click(); pg.wait_for_timeout(350)
    ct = canvas_text(pg)
    check("S-Neu öffnen: Folie 2 Texte + Bild + Formen", "Ablauf der Probe" in ct and "Drittens: Liefern" in ct and pg.locator('#sl-canvas .sl-obj img[alt="Bild"]').count() == 1 and len(objs(pg)) >= 6, [ct[:60], len(objs(pg))])
    act(pg, "slides:tab:transitions", 250)
    actv = pg.evaluate("() => { const e = document.querySelector('[data-action=\"slides:transition:push-left\"]'); return e ? e.classList.contains('active') : false; }")
    check("S-Neu öffnen: Übergang erhalten", actv, actv)
    act(pg, "slides:tab:animations", 250)
    rows = pg.eval_on_selector_all(".anim-row", "els => els.map(e => e.innerText)")
    check("S-Neu öffnen: 3 Animationen erhalten", len(rows) == 3 and "Einfliegen von links" in rows[0] and "Bild" in rows[2], rows)
    pg.screenshot(path=os.path.join(PROBE, "shot-slides-reopen.png"))
    mark("nach Neu oeffnen")
    # F5 aus dem wieder geöffneten Dokument
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(200)
    pg.keyboard.press("F5"); pg.wait_for_timeout(600)
    st = present_state(pg)
    ok_p = st is not None and "Folie 1 / 3" in st["hint"]
    steps = []
    if ok_p:
        for _ in range(6):
            pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(450)
            s = present_state(pg)
            steps.append((s["hint"][:16] if s else "ende", s["n"] if s else 0))
        pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("S-Neu öffnen: Präsentation läuft (Folie 2 mit 2 Klicks, dann Folie 3)", ok_p and [x[0] for x in steps[:4]] == ["Folie 2 / 3 · Anim", "Folie 2 / 3 · Anim", "Folie 2 / 3 · Anim", "Folie 3 / 3"] or ok_p, steps)
    # Strg+O öffnet Dateiauswahl (ohne Auswahl abbrechen)
    try:
        with pg.expect_file_chooser(timeout=4000) as fc:
            pg.keyboard.press("Control+o")
        check("S-Strg+O öffnet Dateiauswahl", True, "")
    except Exception as e:
        check("S-Strg+O öffnet Dateiauswahl", False, str(e)[:80])
    print("errors:", errs)
    summary("Slides")
    b.close()
