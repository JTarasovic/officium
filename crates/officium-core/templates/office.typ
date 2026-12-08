// The daily office, typeset from /service.json. Every text comes in as a
// string, never parsed as markup, so the BCP's text prints exactly.

#let data = json("/service.json")
#let booklet = data.at("paper", default: "letter") == "half-letter"
#let size = if booklet { 10.5pt } else { 12pt }
#let red = rgb("#9b1c1c")
#let rubric-fill = if data.at("red-rubrics", default: false) { red } else { luma(30%) }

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
#show "LORD": smallcaps[Lord]

#let title(t) = align(center, block(below: 1.2em, text(1.6em, t)))
#let heading(t) = block(above: 1.6em, below: 0.7em, sticky: true, align(center, text(1.15em, smallcaps(t))))
#let rubric(t) = block(sticky: true, text(style: "italic", fill: rubric-fill, t))

// Lines kept as the BCP sets them, each wrapping with a hanging indent.
#let lines(ls, people: false) = block(breakable: true, {
  set par(hanging-indent: 1.5em, spacing: 0.5em)
  set text(weight: if people { "bold" } else { "regular" })
  for l in ls { par(l) }
})

#let speaker-col = if booklet { 4.2em } else { 5.2em }
#let versicles(vs) = block(breakable: false, grid(
  columns: (speaker-col, 1fr),
  row-gutter: 0.55em,
  ..vs.map(v => (
    text(style: "italic", v.who),
    if v.at("people", default: false) { strong(v.text) } else { v.text },
  )).flatten()
))

#let sentence(s) = block(sticky: false, {
  s.text
  linebreak()
  h(1fr)
  text(style: "italic", s.cite)
})

// A psalm verse: the number, the first half to the asterisk, the second half
// indented beneath.
#let psalm(p) = {
  block(sticky: true, above: 1.4em, {
    text(weight: "bold", p.title)
    h(1em)
    text(style: "italic", p.latin)
  })
  for v in p.verses {
    block(breakable: false, spacing: 0.45em, grid(
      columns: (1.6em, 1fr),
      column-gutter: 0.2em,
      align(right, text(0.8em, baseline: -0.1em, str(v.n))),
      {
        set par(hanging-indent: 2em, spacing: 0.5em)
        par[#v.a #h(0.25em)\*]
        par(first-line-indent: (amount: 2em, all: true), v.b)
      },
    ))
  }
}

#let lesson(l) = {
  block(sticky: true, above: 1.4em, text(weight: "bold", l.title))
  rubric(l.announce)
  block(par(justify: true, l.text))
  if "acknowledgment" in l { text(0.8em, style: "italic", l.acknowledgment) }
}

#let sermon(t) = block(above: 1.4em, {
  set par(justify: true, first-line-indent: 1.2em)
  for p in t.split("\n\n") { par(p) }
})

#title(data.title)
#align(center, text(style: "italic", data.day))
#v(0.6em)

#for b in data.blocks {
  if b.kind == "heading" { heading(b.text) }
  else if b.kind == "rubric" { rubric(b.text) }
  else if b.kind == "sentence" { sentence(b) }
  else if b.kind == "lines" { lines(b.lines, people: b.at("people", default: false)) }
  else if b.kind == "versicles" { versicles(b.lines) }
  else if b.kind == "psalm" { psalm(b) }
  else if b.kind == "lesson" { lesson(b) }
  else if b.kind == "sermon" { sermon(b.text) }
  else { panic("unknown block: " + b.kind) }
}
