//! The people a service is for (`person`), in its texts: `{deceased}` for a
//! name, `{deceased N.N.}` for a full name, `{deceased: him|her}` for the
//! forms the text takes from them; and `{choice: a|b}`, a form for each of a
//! choice's options (docs/services.md).

/// The forms a person's text can take (`person … forms="…"`), each with its
/// label in the window.
pub(super) const FORMS: [(&str, &str); 3] = [
    ("man", "A man"),
    ("woman", "A woman"),
    ("several", "More than one"),
];

/// The option of a person's forms that prints the book's, first and so the
/// default.
pub(super) const PRINTED: (&str, &str) = ("printed", "As the book prints it");

/// A piece of a text: as written, or a person's.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Piece<'a> {
    Text(&'a str),
    /// `{who}`, or `{who N.N.}` for the full name, or `{who NN.}` for
    /// several names: the mark is what the book prints, if no name is given.
    Name {
        who: &'a str,
        mark: &'a str,
    },
    /// `{who: a|b}`: a form for each of the person's, in order, and what
    /// the book prints, if it's none of them (`{who: a|b = c}`).
    Forms {
        who: &'a str,
        forms: Vec<&'a str>,
        printed: Option<&'a str>,
    },
}

/// A text's pieces.
pub(super) fn pieces(text: &str) -> Result<Vec<Piece<'_>>, String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(['{', '}']) {
        if rest[open..].starts_with('}') {
            return Err("a `}` with no `{` before it".into());
        }
        out.push(Piece::Text(&rest[..open]));
        let after = &rest[open + 1..];
        let close = after
            .find(['{', '}'])
            .filter(|&c| after[c..].starts_with('}'))
            .ok_or("a `{` with no `}` after it")?;
        out.push(piece(&after[..close])?);
        rest = &after[close + 1..];
    }
    out.push(Piece::Text(rest));
    Ok(out)
}

fn piece(inner: &str) -> Result<Piece<'_>, String> {
    if let Some((who, forms)) = inner.split_once(':') {
        let (forms, printed) = match forms.split_once('=') {
            Some((f, p)) => (f, Some(p.trim())),
            None => (forms, None),
        };
        return Ok(Piece::Forms {
            who: who.trim(),
            forms: forms.split('|').map(str::trim).collect(),
            printed,
        });
    }
    let inner = inner.trim();
    let (who, mark) = ["N.N.", "NN."]
        .iter()
        .find_map(|m| inner.strip_suffix(m).map(|who| (who.trim(), *m)))
        .unwrap_or((inner, "N."));
    if who.is_empty() || who.contains(char::is_whitespace) {
        return Err(format!(
            "`{{{inner}}}` names no one: `{{name}}`, `{{name N.N.}}` or `{{name: one|other}}`"
        ));
    }
    Ok(Piece::Name { who, mark })
}

/// What fills a text's people: a name, as the user gave it (blank for none),
/// and the form chosen for them, by its place among theirs (none for the
/// book's).
pub(super) trait People {
    fn name(&self, who: &str, full: bool) -> String;
    fn form(&self, who: &str) -> Option<usize>;
}

/// The text as the book prints it: *N.* for a name, the book's forms.
pub(super) struct AsPrinted;

impl People for AsPrinted {
    fn name(&self, _: &str, _: bool) -> String {
        String::new()
    }
    fn form(&self, _: &str) -> Option<usize> {
        None
    }
}

/// A text with its people filled in: a name as given, else as the book
/// prints it (*N.*, *N.N.*); the form chosen, else the book's. The text
/// was checked when parsed.
pub(super) fn fill(text: &str, people: &dyn People) -> String {
    if !text.contains('{') {
        return text.to_owned();
    }
    let pieces = pieces(text).expect("checked when parsed");
    let mut out = String::new();
    // A sentence that ends with *N.* ends with its stop: "your servant N.
    // Acknowledge", written `{deceased}. Acknowledge`.
    let mut stopped = false;
    for p in pieces {
        match p {
            Piece::Text(t) => {
                out.push_str(if stopped {
                    t.strip_prefix('.').unwrap_or(t)
                } else {
                    t
                });
                stopped = false;
            }
            Piece::Name { who, mark } => {
                let given = people.name(who, mark == "N.N.");
                let given = given.trim();
                out.push_str(if given.is_empty() { mark } else { given });
                stopped = given.is_empty();
            }
            Piece::Forms {
                who,
                forms,
                printed,
            } => {
                let form = match people.form(who) {
                    Some(i) => forms[i],
                    None => printed.unwrap_or(forms[0]),
                };
                out.push_str(form);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Given;

    impl People for Given {
        fn name(&self, who: &str, full: bool) -> String {
            match (who, full) {
                ("a", false) => "Mary".into(),
                ("a", true) => "Mary Smith".into(),
                _ => " ".into(),
            }
        }
        fn form(&self, who: &str) -> Option<usize> {
            (who == "a").then_some(1)
        }
    }

    #[test]
    fn a_text_takes_its_peoples_names_and_forms() {
        let text = "{a}, {a N.N.}, {b NN.}: receive {a: him|her}, our {a: brother|sister = brother (sister)}; {b}, {b N.N.}, {b: him|her}, our {b: brother|sister = brother (sister)}.";
        assert_eq!(
            fill(text, &AsPrinted),
            "N., N.N., NN.: receive him, our brother (sister); N., N.N., him, our brother (sister)."
        );
        assert_eq!(
            fill(text, &Given),
            "Mary, Mary Smith, NN.: receive her, our sister; N., N.N., him, our brother (sister)."
        );
        assert_eq!(fill("No one.", &Given), "No one.");
        // A name ends a sentence with the stop *N.* has.
        assert_eq!(fill("For {b}. Amen.", &Given), "For N. Amen.");
        assert_eq!(fill("For {a}. Amen.", &Given), "For Mary. Amen.");
    }

    #[test]
    fn a_placeholder_is_closed_and_names_someone() {
        for (text, wrong) in [
            ("a { b", "no `}` after it"),
            ("a } b", "no `{` before it"),
            ("{a {b}}", "no `}` after it"),
            ("{}", "names no one"),
            ("{two words}", "names no one"),
        ] {
            let e = pieces(text).unwrap_err();
            assert!(e.contains(wrong), "{text}: {e}");
        }
        assert_eq!(
            pieces("{a: him | her }").unwrap()[1],
            Piece::Forms {
                who: "a",
                forms: vec!["him", "her"],
                printed: None
            }
        );
    }
}
