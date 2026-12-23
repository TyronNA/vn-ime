//! What to do with each key, free of any Windows call so it is tested on every platform.
//! Same idea as macos/Controller.swift: the word is real text in the document, `shown` is what
//! is there, and only the tail that changed is rewritten.
use vn_ime_engine::{transform, Engine};

/// Delete `back` letters before the caret, then type `text`.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub back: usize,
    pub text: String,
}

#[derive(Default)]
pub struct Typist {
    engine: Engine,
    shown: String,
}

impl Typist {
    /// None = the key's own letter is all that changes, so the app can have the key itself.
    pub fn letter(&mut self, c: char) -> Option<Edit> {
        let new = self.engine.push(c);
        let own = new.strip_prefix(self.shown.as_str()).is_some_and(|t| t.chars().eq([c]));
        let edit = self.show(new);
        if own { None } else { Some(edit) }
    }

    /// Takes back the last key, not the last letter. None = the app's own backspace does it.
    pub fn backspace(&mut self) -> Option<Edit> {
        let new = self.engine.backspace()?;
        let mut less = self.shown.clone();
        less.pop();
        let own = new == less;
        let edit = self.show(new);
        if own { None } else { Some(edit) }
    }

    /// Ends the word. `keep_raw(raw, word)` is asked when undo keys were dropped from an English
    /// word (`session` → `sesion`): true puts the keys back. None = the screen is already right.
    pub fn commit(&mut self, keep_raw: impl FnOnce(&str, &str) -> bool) -> Option<Edit> {
        let doubt = self.doubt();
        let word = self.engine.take();
        let last = match doubt {
            Some((raw, word)) if keep_raw(&raw, &word) => raw,
            _ => word,
        };
        let edit = self.show(last);
        self.shown.clear();
        (edit.back > 0 || !edit.text.is_empty()).then_some(edit)
    }

    /// The pair `commit` would ask about, so a slow dictionary can be asked ahead of time.
    pub fn doubt(&self) -> Option<(String, String)> {
        let raw = self.engine.raw();
        let word = transform(raw);
        (word != raw && word.is_ascii()).then(|| (raw.to_string(), word))
    }

    /// The caret moved away: forget the word, leave the document alone.
    pub fn forget(&mut self) {
        self.engine.take();
        self.shown.clear();
    }

    fn show(&mut self, new: String) -> Edit {
        let same = self.shown.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
        let edit = Edit { back: self.shown.chars().count() - same, text: new.chars().skip(same).collect() };
        self.shown = new;
        edit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A document that obeys edits the way an app does. `<` is backspace; other non-letters end the word.
    fn typed(keys: &str, english: &[&str]) -> String {
        let (mut t, mut doc) = (Typist::default(), String::new());
        let apply = |doc: &mut String, e: Edit| {
            for _ in 0..e.back { doc.pop().expect("deleted past the start"); }
            doc.push_str(&e.text);
        };
        for c in keys.chars() {
            match c {
                '<' => match t.backspace() { Some(e) => apply(&mut doc, e), None => { doc.pop(); } },
                c if c.is_ascii_alphabetic() => match t.letter(c) { Some(e) => apply(&mut doc, e), None => doc.push(c) },
                c => {
                    if let Some(e) = t.commit(|raw, word| english.contains(&raw) && !english.contains(&word)) { apply(&mut doc, e) }
                    doc.push(c);
                }
            }
        }
        doc
    }

    #[test]
    fn sentences() {
        for (keys, want) in [
            ("Tooi ddang gox tieengs Vieetj ", "Tôi đang gõ tiếng Việt "),
            ("#vieetj @nguoiwf ", "#việt @người "),
            ("TIEENGS SDDT ", "TIẾNG SĐT "),
            ("github user class ", "github user class "),
            ("dduwocj, nguwoif. ", "được, người. "),
        ] {
            assert_eq!(typed(keys, &[]), want, "{keys}");
        }
    }

    #[test]
    fn backspace_takes_back_a_key() {
        assert_eq!(typed("tieengs< ", &[]), "tiêng ");
        assert_eq!(typed("tieengs<<<<<<< x", &[]), " x");
        assert_eq!(typed("ab <<<c", &[]), "c"); // past the word the app deletes on its own
    }

    #[test]
    fn dictionary_brings_double_letters_back() {
        assert_eq!(typed("session ", &["session"]), "session ");
        assert_eq!(typed("ressearch ", &["research"]), "research ");
        assert_eq!(typed("off ", &["off", "of"]), "of "); // both are words: the undo stands
    }

    #[test]
    fn plain_letters_stay_with_the_app() {
        let mut t = Typist::default();
        assert_eq!(t.letter('t'), None);
        assert_eq!(t.letter('i'), None);
        assert_eq!(t.letter('e'), None);
        assert_eq!(t.letter('e'), Some(Edit { back: 1, text: "ê".into() }));
        assert_eq!(t.letter('n'), None);
        t.forget();
        assert_eq!(t.backspace(), None);
    }
}
