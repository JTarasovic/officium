// The daily office, typeset from /service.json. Every text comes in as a
// string, never parsed as markup, so the BCP's text prints exactly.

#let data = json("/service.json")
#let booklet = data.at("paper", default: "letter") == "half-letter"
#let size = if booklet { 10.5pt } else { 12pt }
// Rubrics in red, as the word says (Latin ruber).
#let rubric-fill = rgb("#9b1c1c")

#set document(title: data.title)
#set page(
  width: if booklet { 5.5in } else { 8.5in },
  height: if booklet { 8.5in } else { 11in },
  margin: if booklet { (x: 0.55in, y: 0.6in) } else { 1in },
  footer: context align(center, text(0.85em, counter(page).display())),
)
#set text(font: "Libertinus Serif", size: size, lang: "en", region: "us", hyphenate: false)
#set par(leading: 0.5em, spacing: 0.85em)
#set block(spacing: 0.85em)

// The BCP prints the divine name in small capitals.
#show regex("LORD(['’]S)?"): it => smallcaps(lower(it.text).replace("l", "L"))

#let title(t) = align(center, block(below: 1.2em, text(1.6em, t)))
#let heading(t) = block(width: 100%, above: 1.6em, below: 0.7em, sticky: true, align(center, text(1.15em, smallcaps(t))))
#let rubric(t) = block(sticky: true, text(style: "italic", fill: rubric-fill, t))

#let subheading(t) = block(above: 1.4em, below: 0.7em, sticky: true, text(weight: "bold", t))

// Lines kept as the BCP sets them, each wrapping with a hanging indent; a
// single line is a paragraph. `amen`: the people's Amen follows, in bold.
#let lines(b) = block(breakable: true, {
  set text(weight: if b.people { "bold" } else { "regular" })
  let amen = if b.at("amen", default: false) { [ #strong[Amen.]] } else { [] }
  let last = b.lines.len() - 1
  if last == 0 {
    par[#b.lines.at(0)#amen]
  } else {
    set par(hanging-indent: 1.5em, spacing: 0.5em)
    for (i, l) in b.lines.enumerate() {
      if i == last { par[#l#amen] } else { par(l) }
    }
  }
})

// The speaker's column: wide enough for "Officiant", or narrow for V. and R.
#let speaker-col = if booklet { 4.2em } else { 5.2em }
#let versicles(vs) = block(breakable: false, grid(
  columns: (if vs.all(v => v.who.len() <= 2) { 1.6em } else { speaker-col }, 1fr),
  row-gutter: 0.55em,
  ..vs.map(v => (
    text(style: "italic", v.who),
    if v.at("people", default: false) { strong(v.text) } else { v.text },
  )).flatten()
))

#let sentence(s) = block(sticky: false, {
  s.text
  if s.at("amen", default: false) { [ #strong[Amen.]] }
  linebreak()
  h(1fr)
  text(style: "italic", s.cite)
})

// A psalm or canticle: each verse's lines to the asterisk, then its second
// half indented beneath; verse numbers when the psalm has them.
#let psalm(p) = {
  if p.title != none {
    block(sticky: true, above: 1.4em, {
      text(weight: "bold", p.title)
      if p.latin != none { h(1em); text(style: "italic", p.latin) }
      if p.cite != none { h(1em); text(style: "italic", p.cite) }
    })
  }
  let numbered = p.verses.any(v => v.n != none)
  set text(weight: if p.people { "bold" } else { "regular" })
  for v in p.verses {
    let body = {
      set par(hanging-indent: 2em, spacing: 0.5em)
      let last = v.first.len() - 1
      for (i, l) in v.first.enumerate() {
        if i == last and v.asterisk { par[#l #h(0.25em)\*] } else { par(l) }
      }
      for l in v.second { par(first-line-indent: (amount: 2em, all: true), l) }
    }
    // A verse keeps together; a long group of lines (the Te Deum's, the
    // Creed's) may break.
    let length = v.first.len() + v.second.len()
    block(breakable: length > 4, above: if v.stanza { 0.9em } else { 0.45em }, below: 0.45em,
      if numbered {
        grid(
          columns: (1.6em, 1fr),
          column-gutter: 0.2em,
          align(right, text(0.8em, baseline: -0.1em, if v.n != none { str(v.n) } else { [] })),
          body,
        )
      } else { body })
  }
}

// A lesson's line, in runs: its words; the Divine Name in small capitals;
// a verse number as a small superscript, set against its verse.
#let runs(line) = line.map(r => {
  if "verse" in r { super(r.verse) }
  else if "name" in r { smallcaps(r.name) }
  else { r.text }
}).join()

#let lesson(l) = {
  block(sticky: true, above: 1.4em, {
    text(weight: "bold", l.title)
    if l.cite != "" { h(1em); text(style: "italic", l.cite) }
  })
  let response = l.at("response", default: none)
  if l.announce != "" { block(sticky: l.text.len() > 0 or response != none, l.announce) }
  if response != none { block(sticky: l.text.len() > 0, text(weight: "bold", response)) }
  for p in l.text {
    if p.form == "heading" {
      block(sticky: true, above: 0.9em, below: 0.5em, text(0.9em, style: "italic", runs(p.lines.at(0))))
    } else if p.form == "poetry" {
      block(above: 0.6em, below: 0.6em, {
        set par(hanging-indent: 2em, spacing: 0.3em)
        for line in p.lines { par(runs(line)) }
      })
    } else { par(justify: true, first-line-indent: 1.2em, p.lines.map(runs).join([ ])) }
  }
}

#let hymn(x) = block(above: 1.2em, {
  text(style: "italic", fill: rubric-fill, x.label)
  h(1em)
  text(weight: "bold", "Hymn " + x.number)
  h(0.6em)
  x.title
})

#let sermon(t) = block(above: 1.4em, {
  set par(justify: true, first-line-indent: 1.2em)
  for p in t.split("\n\n") { par(p) }
})

#title(data.title)
#align(center, text(style: "italic", data.day))
#v(0.6em)

#let block-of(b) = {
  if b.kind == "heading" { heading(b.text) }
  else if b.kind == "subheading" { subheading(b.text) }
  else if b.kind == "rubric" { rubric(b.text) }
  else if b.kind == "sentence" { sentence(b) }
  else if b.kind == "text" { lines(b) }
  else if b.kind == "versicles" { versicles(b.lines) }
  else if b.kind == "psalm" { psalm(b) }
  else if b.kind == "lesson" { lesson(b) }
  else if b.kind == "hymn" { hymn(b) }
  else if b.kind == "sermon" { sermon(b.text) }
  else { panic("unknown block: " + b.kind) }
}

// The last block keeps with the acknowledgments, so they never stand alone
// on a page.
#let kept = data.acknowledgments.len() > 0
#for (i, b) in data.blocks.enumerate() {
  if kept and i == data.blocks.len() - 1 { block(sticky: true, block-of(b)) } else { block-of(b) }
}

// An acknowledgment, its web addresses links.
#let linked(a) = {
  let at = 0
  for m in a.matches(regex("https?://\\S*[^\\s.,;:)]")) {
    a.slice(at, m.start)
    underline(link(m.text))
    at = m.end
  }
  a.slice(at)
}

#if kept {
  block(above: 1.4em, breakable: false, {
    set text(0.8em, style: "italic")
    for a in data.acknowledgments { par(linked(a)) }
  })
}
