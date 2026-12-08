# Writing a service

A service in officium is a text file in [KDL](https://kdl.dev) (version 2). It holds the service's own text, with its rubrics. It also says where the day's propers go (the psalms, the lessons, the collect) and which parts are chosen per service. officium fills them for a date and typesets the result. Morning Prayer is [`crates/officium-core/services/morning-prayer-2.kdl`](../crates/officium-core/services/morning-prayer-2.kdl).

A parish can write its own service the same way, from text it has the rights to.

```kdl
title "Daily Morning Prayer: Rite Two"

heading "The Invitatory and Psalter"
rubric "All stand"
versicles {
    officiant "Lord, open our lips."
    people "And our mouth shall proclaim your praise."
}
people "Glory to the Father, … for ever. Amen. Alleluia." unless=lent
```

A file starts with `title`; the parts follow in order. Text is quoted: `"…"` on one line, or `"""` for several lines, where the closing `"""` sets the indent that is taken off every line:

```kdl
people """
    Most merciful God,
    we confess that we have sinned against you
    """
```

`//` starts a comment.

## Text

| Part | What it prints |
|---|---|
| `heading "…"` | A section's heading ("The Lessons") |
| `subheading "…"` | A smaller heading ("The Psalm or Psalms Appointed") |
| `rubric "…"` | A direction, in italics |
| `text "…"` | What the officiant or a reader says |
| `people "…"` | What the people say, or all together: in bold |
| `sentence "…" cite="…"` | A sentence of Scripture with its citation |
| `versicles { … }` | Versicles and responses, each line `who "…"` |
| `canticle "Title" latin="…" cite="…" """…"""` | A canticle (below) |

A line of `text` or `people` is a line as printed. A long line wraps with a hanging indent, and a text of one line is a paragraph. An officiant's text that ends in "Amen." gets the people's Amen, in bold.

In `versicles`, `who` is `officiant`, `people`, `reader`, `priest`, `deacon`, `celebrant`, `v` (printed "V.") or `r` ("R."). The people's lines, `people` and `r`, are in bold.

### Canticles

A canticle is written as the Prayer Book prints it. A line ending in `*` ends the first half of a verse, and the indented lines after it are the second half. A first half may run over several lines, and a blank line starts a new group of verses. Indented lines without an asterisk before them, as in the Te Deum, are printed indented, with no asterisk.

```kdl
canticle "Venite" cite="Psalm 95:1–7" """
    Come, let us sing to the Lord; *
        let us shout for joy to the Rock of our salvation.

    For he is our God,
    and we are the people of his pasture and the sheep of his hand. *
        Oh, that today you would hearken to his voice!
    """
```

The title is optional. `people=#true` sets the whole canticle in bold (the Gloria Patri after the psalms).

## The day's propers and the user's parts

| Slot | What fills it |
|---|---|
| `psalms morning` / `psalms evening` | The psalms appointed for the office |
| `lesson first` / `lesson second` / `lesson gospel` | A lesson appointed for the day |
| `collect` | The collect of the day |
| `hymn <name> label="…"` | A hymn, if one is chosen at this point: number and title |
| `sermon` | The sermon, if there is one |

A slot with nothing to fill it is left out.

## Choices

`choose` gives several forms, one of which is used. The user can change it per service.

```kdl
choose invitatory label="Invitatory Psalm" {
    option pascha-nostrum label="Christ our Passover" when=easter-week { … }
    option venite label="Venite" { … }
    option jubilate label="Jubilate" { … }
}
```

- **The default** is the first option whose `when` and `unless` hold for the day. An option with neither always holds, and if none holds, the first option is the default.
- **An option may be empty**, to leave the part out (`option none label="None"`).
- **An option may answer to several names**: `option deacon lay { … }`.
- **A choice used twice** is written once with its options, then again as `choose <name>` with no options. Both places use the same option: the antiphon before and after the Invitatory Psalm.
- **Choices nest**: a choice inside an option is only met when that option is used.

**The officiant** is the choice named `officiant`: `priest`, `deacon` or `lay`. It is set for every service, so any part can depend on it:

```kdl
choose officiant {
    option priest {
        rubric "The Priest alone stands and says"
        text "Almighty God have mercy on you, … Amen."
    }
    option deacon lay {
        text "Almighty God have mercy on us, … Amen."
    }
}
```

## When a part applies

Any part (text, slot or `choose`) and any option can take `when` and `unless`. Each names tags of the day, separated by spaces. The part applies when **any** of `when`'s tags holds and **none** of `unless`'s does. `+` joins tags that must all hold: `when="advent lent+friday"` is any day in Advent, or a Friday in Lent.

```kdl
people "Glory to the Father, … Amen." when=lent
people "Glory to the Father, … Amen. Alleluia." unless=lent
```

A tag officiant doesn't know is a mistake, reported with its line.

### Tags

| Tags | When they hold |
|---|---|
| `advent`, `christmas`, `epiphany`, `lent`, `easter`, `after-pentecost` | The seasons. `christmas` is the Twelve Days, `epiphany` runs from the Epiphany to the day before Ash Wednesday, `lent` includes Holy Week, and `easter` runs from Easter Day to the Day of Pentecost |
| `holy-week`, `easter-week` | Palm Sunday to Holy Saturday; Easter Day to the Saturday after |
| `epiphany-week` | The Epiphany and the days after it, to the Saturday before the First Sunday after the Epiphany |
| `baptism-of-christ` | The First Sunday after the Epiphany |
| `ascensiontide` | Ascension Day to the eve of Pentecost |
| `sunday`, `monday`, `tuesday`, `wednesday`, `thursday`, `friday`, `saturday` | The day of the week |
| `christmas-day`, `the-epiphany`, `ash-wednesday`, `palm-sunday`, `maundy-thursday`, `good-friday`, `holy-saturday`, `easter-day`, `ascension-day`, `pentecost`, `trinity-sunday` | The days of the temporal cycle |
| `holy-day` | A Holy Day (BCP pp. 16–17) kept that day, on its own date or transferred |
| `feast-of-our-lord` | The Holy Name, the Presentation, the Annunciation, the Visitation, the Nativity of St. John the Baptist, the Transfiguration, Holy Cross Day |
| `saints-day` | Any other Holy Day, except Independence Day and Thanksgiving Day |
| `holy-name`, `confession-of-st-peter`, `conversion-of-st-paul`, `presentation`, `st-matthias`, `st-joseph`, `annunciation`, `st-mark`, `st-philip-and-st-james`, `visitation`, `st-barnabas`, `nativity-of-st-john-the-baptist`, `st-peter-and-st-paul`, `independence-day`, `st-mary-magdalene`, `st-james`, `transfiguration`, `st-mary-the-virgin`, `st-bartholomew`, `holy-cross`, `st-matthew`, `st-michael`, `st-luke`, `st-james-of-jerusalem`, `st-simon-and-st-jude`, `all-saints`, `thanksgiving`, `st-andrew`, `st-thomas`, `st-stephen`, `st-john`, `holy-innocents` | Each Holy Day, where it is kept that year |
