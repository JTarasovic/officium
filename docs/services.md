# Writing a service

A service in officium is a text file in [KDL](https://kdl.dev) (version 2). It holds the service's own text, with its rubrics. It also says where the day's propers go (the psalms, the lessons, the collect) and which parts are chosen per service. officium fills them for a date and typesets the result. Morning Prayer is [`crates/officium-core/services/morning-prayer-2.kdl`](../crates/officium-core/services/morning-prayer-2.kdl), in Rite One [`morning-prayer-1.kdl`](../crates/officium-core/services/morning-prayer-1.kdl), Evening Prayer [`evening-prayer-2.kdl`](../crates/officium-core/services/evening-prayer-2.kdl), in Rite One [`evening-prayer-1.kdl`](../crates/officium-core/services/evening-prayer-1.kdl), Noonday [`noonday.kdl`](../crates/officium-core/services/noonday.kdl), Compline [`compline.kdl`](../crates/officium-core/services/compline.kdl) and the Holy Eucharist, Rite Two, [`eucharist-2.kdl`](../crates/officium-core/services/eucharist-2.kdl), in Rite One [`eucharist-1.kdl`](../crates/officium-core/services/eucharist-1.kdl), Holy Baptism [`baptism.kdl`](../crates/officium-core/services/baptism.kdl), and the Burial of the Dead, Rite Two, [`burial-2.kdl`](../crates/officium-core/services/burial-2.kdl), in Rite One [`burial-1.kdl`](../crates/officium-core/services/burial-1.kdl), the Celebration and Blessing of a Marriage, [`marriage.kdl`](../crates/officium-core/services/marriage.kdl), and the Blessing of a Civil Marriage, [`civil-marriage.kdl`](../crates/officium-core/services/civil-marriage.kdl), beside it.

A parish can write its own service the same way, from text it has the rights to, and build it in the app: [Your own services](#your-own-services), below.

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

A file starts with `title`; the parts follow in order. Two more may follow the title: `office evening`, for a service whose psalms and lessons are the evening's (Evening Prayer's; otherwise they're the morning's), and `source "…"`, what the service's own texts are owed ([below](#your-own-services)). Text is quoted: `"…"` on one line, or `"""` for several lines, where the closing `"""` sets the indent that is taken off every line:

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
| `canticle 16` | One of the Prayer Book's canticles, 1 to 21, as checked against the book (`crates/officium-core/data/bcp`) |
| `psalm 95` | A psalm of the Prayer Book's Psalter, whole |
| `psalm "119:105–112"` | Some of its verses, with the parts' headings they fall under |

A line of `text` or `people` is a line as printed. A long line wraps with a hanging indent, and a text of one line is a paragraph. An officiant's text that ends in "Amen." gets the people's Amen, in bold.

In `versicles`, `who` is `officiant`, `people`, `reader`, `priest`, `deacon`, `celebrant`, `v` (printed "V.") or `r` ("R."); or Holy Baptism's `sponsor`, `candidate`, `question`, `answer` and `leader`. The people's lines, `people` and `r`, are in bold.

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

The title is optional. `people=#true` sets the whole canticle in bold (the Gloria Patri after the psalms). Any text set in verses and indented lines, as the Creed and the Lord's Prayer are, is written the same way.

## The day's propers and the user's parts

| Slot | What fills it |
|---|---|
| `psalms morning` / `psalms evening` | The psalms appointed for the office |
| `lesson first` / `lesson second` / `lesson third` | The lessons read at the office, in order (below) |
| `collect` / `collect traditional` | The collect of the day, contemporary (BCP pp. 211–246) or traditional (pp. 159–210) |
| `collect at-baptism` | A collect for Various Occasions, by its name: At Baptism (p. 254) |
| `hymn <name> label="…"` | A hymn, if one is chosen at this point: number and title |
| `sermon` | The sermon, if there is one |
| `reading first` / `reading psalm` / `reading second` / `reading gospel` | A reading of the Eucharist's, as the user cited it (below) |

A slot with nothing to fill it is left out. What's written inside a slot follows it only when it's filled: the people's response after a lesson, and the canticle after it.

```kdl
lesson first {
    versicles {
        reader "The Word of the Lord."
        people "Thanks be to God."
    }
    canticle 9
}
```

**The Eucharist's readings** are typed in by the user, a citation each, as a parish has them from its lectionary: the book by its name or abbreviation ("Isaiah 40:1-11", "1 Cor. 13:1–13"), the psalm from the Prayer Book's Psalter ("Psalm 23", "119:1–8", "42; 43"). A reading is read from the user's translations, like the office's lessons. The Gospel is announced as the rite has it, "The Holy Gospel of our Lord Jesus Christ according to John.", and `response` is what the people say then. A citation officium can't read is printed as typed, without its text.

```kdl
reading gospel response="Glory to you, Lord Christ." {
    versicles {
        deacon "The Gospel of the Lord."
        people "Praise to you, Lord Christ."
    }
}
```

**A reading the book lists**, as the Burial's are, is read as `cite` has it, unless the user types another. `cite` may be a choice's, a citation for each of its options in order, as forms are (below), and an empty one for none:

```kdl
choose gospel label="The Gospel" {
    option john-5 label="John 5:24–27: He who believes has everlasting life"
    option john-11 label="John 11:21–27: I am the resurrection and the life"
    option none label="None"
}
reading gospel response="Glory to you, Lord Christ." cite="{gospel: John 5:24-27|John 11:21-27|}"
```

## The people

A service for someone, as Baptism, Marriage and Burial are, names them with `person`, before any text that speaks of them:

```kdl
person deceased label="The one who died" forms="man woman"
```

The window gives each person a row: their name, as it's said ("Mary"), and the forms the text takes for them, if any. In a text, `{deceased}` prints the name. Left blank, it prints *N.*, as the book does, for a parish that writes the name in by hand. `{deceased N.N.}` is the full name ("Mary Smith"), which the window asks for only if a text prints it. Left blank, it prints the name, or *N.N.* `{mourners NN.}`, for several names, prints *NN.* if left blank. A sentence that ends with the name keeps one stop, as the book's *N.* does: `your servant {deceased}. Acknowledge`.

```kdl
text "Into your hands, O merciful Savior, we commend your servant {deceased}. … Receive {deceased: him|her} into the arms of your mercy, … Amen."
```

**The forms**, where the text depends on who it is, are written one for each of the person's `forms`, in order, as `{deceased: him|her}`. The forms are `man`, `woman` and `several` (more than one: "these persons", "them"). Name first the form the book prints. Where the book prints something none of the forms is, write that after `=`: `our {deceased: brother|sister = brother (sister)}`.

The forms are a choice of the person's name, its first option "As the book prints it", the default. Then the text is the book's, and it's what's checked against the book: *N.*, *N.N.*, and the forms the book prints. As a choice, the forms are tags too, for what differs by more than a word: `when="deceased=woman"`.

**A choice's forms** are written the same way, one for each of its options, in order: `commit {deceased: his|her} body to {resting-place: the ground|the deep|the elements|its resting place}`. The first option's is what's checked against the book.

A text can't have a `{` or `}` of its own.

## Choices

`choose` gives several forms, one of which is used. The user can change it per service.

```kdl
choose invitatory label="Invitatory Psalm" {
    option pascha-nostrum label="Christ our Passover" when=easter-week { … }
    option venite label="Venite" { … }
    option jubilate label="Jubilate" { … }
}
```

- **The default** is the first option with a `when` that holds for the day (and no `unless` that does), so the options can be written in the book's order. Failing that, it's the first option with no `when` (and no `unless` that holds), and failing that, the first option.
- **An option may be empty**, to leave the part out (`option none label="None"`).
- **An option may answer to several names**: `option deacon lay { … }`.
- **A choice used twice** is written once with its options, then again as `choose <name>` with no options. Both places use the same option: the antiphon before and after the Invitatory Psalm.
- **Choices nest**: a choice inside an option is only met when that option is used.

**The lessons** read are those the lectionary appoints for the office: Morning Prayer's in Morning Prayer, Evening Prayer's in Evening Prayer. On a day with three lessons for the day, rather than for each office, the choice named `lessons` divides them (BCP p. 934): `once`, all three, for an office read once in the day; `twice`, two in the morning and one in the evening, the Gospel in the evening in Year One and in the morning in Year Two; `two-each`, as `twice` but with the other year's Old Testament reading first in the evening. With no such choice, all three are read. `lesson first` is the first read, whichever it is, so the canticle after it follows it.

**The officiant** is the choice named `officiant`: `priest`, `deacon` or `lay`. It is set for every service, so any part can depend on it. A `choose officiant` with options of its own may come again, inside a part, for what differs there, as the absolution inside the Eucharist's Confession of Sin does:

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

## Shared parts

What several services print alike, or what the book prints apart from a service, is written once, in [`crates/officium-core/services/parts/`](../crates/officium-core/services/parts/), and included where it goes: `include "<name>"`. A part of options is read into the `choose` it's included in, after any options of the service's own:

```kdl
choose prayers label="The Prayers of the People" {
    include "prayers-of-the-people"
}
```

Anywhere else, `include` may take `when` and `unless`, as any part can (below):

```kdl
choose beginning label="The service begins with" {
    option word label="The Word of God"
    option penitential label="A Penitential Order" when=lent
}
include "penitential-order-2" when="beginning=penitential"
```

| Part | What it holds |
|---|---|
| `after-communion-2` | After Communion in the Holy Eucharist: Rite Two (BCP pp. 365–366): the postcommunion prayer, the blessing and the dismissal: in the Eucharist, and after a pastoral office |
| `burial-prayers-1` | The Additional Prayers of the Burial of the Dead: Rite One (BCP pp. 487–489), naming `deceased` as the service declares it: options, at the Prayers without a Communion and at the Committal |
| `burial-prayers-2` | The Additional Prayers of the Burial of the Dead: Rite Two (BCP pp. 503–505): options, at the Prayers and the Committal |
| `decalogue-1` | The Decalogue: Traditional (BCP pp. 317–318), in Rite One's Eucharist and its Penitential Order |
| `holy-communion-1` | The Holy Communion: Rite One (BCP pp. 333–338), from the Offertory to the ministration of Communion, with Eucharistic Prayer II, the Offertory Sentences and the Proper Prefaces (pp. 340–349): in the Eucharist, and after a pastoral office |
| `holy-communion-2` | The Holy Communion: Rite Two (BCP pp. 361–365), from the Offertory to the ministration of Communion, with Eucharistic Prayers B, C and D, the Offertory Sentences and the Proper Prefaces (pp. 367–382): in the Eucharist, and after a pastoral office |
| `marriage-collect` | The Collect of the Celebration and Blessing of a Marriage (BCP p. 425), with its salutation: in Marriage and the Blessing of a Civil Marriage |
| `marriage-lessons` | The Lessons of the Celebration and Blessing of a Marriage before the Gospel, and the Psalms between them (BCP pp. 426–427): in Marriage and the Blessing of a Civil Marriage, each of which has its own Gospel |
| `marriage-prayers` | The Celebration and Blessing of a Marriage from the Prayers to its end (BCP pp. 428–432): the Prayers, the Blessing of the Marriage, the Peace and the Eucharist, naming `man` and `woman` as the service declares them: in Marriage and the Blessing of a Civil Marriage |
| `penitential-order-1` | A Penitential Order: Rite One (BCP pp. 319–321), after its opening acclamation: the Decalogue or not, a sentence of Scripture, either Confession and the absolution |
| `penitential-order-2` | A Penitential Order: Rite Two (BCP pp. 351–353), after its opening acclamation: the Decalogue (p. 350) or not, a sentence of Scripture, the Confession and the absolution |
| `prayers-of-the-people` | The Prayers of the People, Forms I–VI (BCP pp. 383–393), each with its concluding collect, chosen from the Collect at the Prayers (pp. 394–395): options |
| `song-of-praise-2` | The Song of Praise of the Holy Eucharist: Rite Two (BCP p. 356): the Gloria in excelsis, the Kyrie, the Trisagion or another: in the Eucharist and the Blessing of a Civil Marriage |

**A part's choices** have the defaults written in it, unless the `include` names others, a choice's name and an option's, as an office after which the Eucharist follows has its own proper preface:

```kdl
include "holy-communion-2" preface=baptism
```

The user can still choose another. Where the default depends on the day, the part is included twice, `when` and `unless` keeping one: Holy Baptism has the preface of Baptism, but on a Principal Feast the day's.

A part may include another, as the Penitential Order does the Decalogue. A part's texts are checked against the book on their own, its rubrics with them, but for those of a part it includes, checked on theirs. A part the book prints within a service, as the Holy Communion is in the Eucharist, is checked with that service instead. Only the app's parts can be included.

## When a part applies

Any part (text, slot or `choose`) and any option can take `when` and `unless`. Each names tags of the day, separated by spaces. The part applies when **any** of `when`'s tags holds and **none** of `unless`'s does. `+` joins tags that must all hold: `when="advent lent+friday"` is any day in Advent, or a Friday in Lent.

```kdl
people "Glory to the Father, … Amen." when=lent
people "Glory to the Father, … Amen. Alleluia." unless=lent
```

A tag officiant doesn't know is a mistake, reported with its line.

**A choice made before** is a tag too: `name=option` holds when that option is used. The choice must come earlier in the service, but for `officiant`, which holds throughout. A choice's default can then follow another's, as the Confession of Sin is left out if the Penitential Order said it:

```kdl
choose confession label="Confession of Sin" {
    option said label="Said" unless="beginning=penitential prayers=form-6" { … }
    option omitted label="Omitted"
}
```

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
| `principal-feast` | A Principal Feast (BCP p. 15): Easter Day, Ascension Day, the Day of Pentecost, Trinity Sunday, All Saints' Day, Christmas Day, the Epiphany |
| `major-feast` | A Principal Feast or a Holy Day: the "Feasts of our Lord and other Major Feasts" of the table of canticles (BCP p. 144) |
| `holy-name`, `confession-of-st-peter`, `conversion-of-st-paul`, `presentation`, `st-matthias`, `st-joseph`, `annunciation`, `st-mark`, `st-philip-and-st-james`, `visitation`, `st-barnabas`, `nativity-of-st-john-the-baptist`, `st-peter-and-st-paul`, `independence-day`, `st-mary-magdalene`, `st-james`, `transfiguration`, `st-mary-the-virgin`, `st-bartholomew`, `holy-cross`, `st-matthew`, `st-michael`, `st-luke`, `st-james-of-jerusalem`, `st-simon-and-st-jude`, `all-saints`, `thanksgiving`, `st-andrew`, `st-thomas`, `st-stephen`, `st-john`, `holy-innocents` | Each Holy Day, where it is kept that year |

## Your own services

A service a parish writes is used like one of officium's: built for a day, with its choices, hymns, sermon and readings, and exported as PDF or Word. Its text is the parish's, under its own rights; officium doesn't ship it.

**The services folder** holds them, a `.kdl` file each, beside officium's settings:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\officium\services` |
| macOS | `~/Library/Application Support/officium/services` |
| Linux | `~/.config/officium/services` (or under `$XDG_CONFIG_HOME`) |

Under the list of services, **New…** writes a template to start from into the folder (below) and chooses it, **Add…** copies one of yours there and chooses it, **Open folder** opens the folder to edit or remove one, and **Reload** reads them all again after an edit. **Guide** opens this guide, as it was for the version you have, and so does the About box. The window lists each by its `title`, after officium's own. A template is read afresh each time it's chosen.

**With an AI.** **Copy instructions for an AI**, in the **New…** menu (and in the About box), puts instructions on the clipboard for an AI, a chat assistant or a coding agent, to write a service with you, with this whole guide after them: paste them into a chat, then describe your service or paste its order of service. The instructions are [`docs/agent-instructions.md`](agent-instructions.md); what the AI should do about texts under copyright is in them.

**officium-check**, beside officium in each download (on macOS, inside `officium.app/Contents/MacOS`), checks templates from a terminal as officium reads them: `officium-check carols.kdl`, or a folder of them, and `--date 2027-02-10` to build them for that day rather than today. It prints each mistake as the window reports it, or what the service holds (its choices, people, hymns, readings and sermon, and what it's owed), and ends with status 1 if there's a mistake.

**A mistake** in a template is reported with the file, line and column, as ``carols.kdl, line 12, column 1: no such tag `lenten` (docs/services.md)``. The window lists that template as needing fixing and stays on the service before; fix it and choose Reload.

**What's owed.** A service officium ships ends with the Prayer Book's acknowledgment, and those of the translations its lessons are read from. A parish's ends with its own `source`, if it gives one, then the Prayer Book's if it uses any of the book's texts (a canticle or psalm by number, the collect of the day, the appointed psalms, a psalm typed in, or a shared part), then the translations':

```kdl
title "A Service of Lessons and Carols"
office evening
source "The bidding prayer is the parish's own, used by permission."
```

**A template to start from.** Where the book gives the order of a service but not its words, **New…** has it as a template:

- An Order for Burial (pp. 506–507), its directions printed as rubrics, with places for the readings, the hymns and the homily, the Creed and the Lord's Prayer, and the Holy Communion before the commendation if there is one
- An Order for Marriage (pp. 435–436), its directions printed as rubrics, with places for the readings and the hymns, the vows in either of the book's forms, and the Peace and the Holy Communion if there is one

Write the parish's words after each direction, and take out the directions you'd rather not print. The templates are in [`crates/officium-core/services/starting/`](../crates/officium-core/services/starting/).

Another good start is one of officium's own services, from [`crates/officium-core/services/`](../crates/officium-core/services/), saved under a new name and changed. Only officium's shared parts can be included, not a file of the parish's.
