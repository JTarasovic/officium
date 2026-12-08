//! A sample of Morning Prayer, Rite Two (BCP 1979, public domain), as the
//! office template's data, until the services are built from KDL. No Bible
//! translation's text: the lesson is a placeholder.

use serde_json::{Value, json};

/// The opening of Morning Prayer through Psalm 146 and the first lesson.
/// `paper` is `"letter"` or `"half-letter"`.
pub fn service(paper: &str) -> Value {
    json!({
        "paper": paper,
        "red-rubrics": false,
        "title": "Daily Morning Prayer: Rite Two",
        "day": "Monday, December 28, 2026: Saint John, Apostle and Evangelist",
        "blocks": [
            { "kind": "rubric", "text": "The Officiant begins the service with one or more of these sentences of Scripture, or with the versicle \u{201c}Lord, open our lips\u{201d} on page 80." },
            { "kind": "sentence", "text": "Behold, the dwelling of God is with mankind. He will dwell with them, and they shall be his people, and God himself will be with them, and be their God.", "cite": "Revelation 21:3" },
            { "kind": "heading", "text": "Confession of Sin" },
            { "kind": "rubric", "text": "The Officiant says to the people" },
            { "kind": "lines", "lines": ["Let us confess our sins against God and our neighbor."] },
            { "kind": "rubric", "text": "Silence may be kept." },
            { "kind": "rubric", "text": "Officiant and People together, all kneeling" },
            { "kind": "lines", "people": true, "lines": [
                "Most merciful God,",
                "we confess that we have sinned against you",
                "in thought, word, and deed,",
                "by what we have done,",
                "and by what we have left undone.",
                "We have not loved you with our whole heart;",
                "we have not loved our neighbors as ourselves.",
                "We are truly sorry and we humbly repent.",
                "For the sake of your Son Jesus Christ,",
                "have mercy on us and forgive us;",
                "that we may delight in your will,",
                "and walk in your ways,",
                "to the glory of your Name. Amen."
            ]},
            { "kind": "rubric", "text": "A deacon or lay person using the preceding form remains kneeling, and substitutes \u{201c}us\u{201d} for \u{201c}you\u{201d} and \u{201c}our\u{201d} for \u{201c}your.\u{201d}" },
            { "kind": "lines", "lines": [
                "Almighty God have mercy on us, forgive us all our sins through our Lord Jesus Christ, strengthen us in all goodness, and by the power of the Holy Spirit keep us in eternal life. Amen."
            ]},
            { "kind": "heading", "text": "The Invitatory and Psalter" },
            { "kind": "rubric", "text": "All stand" },
            { "kind": "versicles", "lines": [
                { "who": "Officiant", "text": "Lord, open our lips." },
                { "who": "People", "text": "And our mouth shall proclaim your praise.", "people": true }
            ]},
            { "kind": "rubric", "text": "Officiant and People" },
            { "kind": "lines", "people": true, "lines": [
                "Glory to the Father, and to the Son, and to the Holy Spirit:",
                "as it was in the beginning, is now, and will be for ever. Amen. Alleluia."
            ]},
            { "kind": "psalm", "title": "Psalm 146", "latin": "Lauda, anima mea", "verses": [
                { "n": 1, "a": "Hallelujah! Praise the LORD, O my soul!", "b": "I will praise the LORD as long as I live; I will sing praises to my God while I have my being." },
                { "n": 2, "a": "Put not your trust in rulers, nor in any child of earth,", "b": "for there is no help in them." },
                { "n": 3, "a": "When they breathe their last, they return to earth,", "b": "and in that day their thoughts perish." },
                { "n": 4, "a": "Happy are they who have the God of Jacob for their help!", "b": "whose hope is in the LORD their God;" }
            ]},
            { "kind": "rubric", "text": "At the end of the Psalms is sung or said" },
            { "kind": "lines", "people": true, "lines": [
                "Glory to the Father, and to the Son, and to the Holy Spirit:",
                "as it was in the beginning, is now, and will be for ever. Amen."
            ]},
            { "kind": "heading", "text": "The Lessons" },
            { "kind": "lesson", "title": "The First Lesson", "announce": "A Reading from the First Letter of John.",
              "text": "[The lesson, 1 John 1:1\u{2013}9, is printed here: from the translation chosen in the settings, or its citation alone.]" },
            { "kind": "versicles", "lines": [
                { "who": "Reader", "text": "The Word of the Lord." },
                { "who": "People", "text": "Thanks be to God.", "people": true }
            ]}
        ]
    })
}
