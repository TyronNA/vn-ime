//! The Windows English dictionary, asked from its own thread: the keyboard hook must return fast
//! and cannot make COM calls. Each doubtful word is asked while it is still being typed, so the
//! answer is normally waiting when the word ends.
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::Duration;
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::core::{HSTRING, w};

type Pair = (String, String);
type Answers = Arc<(Mutex<HashMap<Pair, bool>>, Condvar)>;

pub struct Speller {
    ask: mpsc::Sender<Pair>,
    answers: Answers,
}

impl Speller {
    pub fn start() -> Self {
        let (ask, asked) = mpsc::channel::<Pair>();
        let answers = Answers::default();
        let out = answers.clone();
        std::thread::spawn(move || {
            let checker = english();
            for pair in asked {
                let keep = checker.as_ref().is_some_and(|c| spelled(c, &pair.0) && !spelled(c, &pair.1));
                let mut a = out.0.lock().unwrap();
                if a.len() > 500 { a.clear(); }
                a.insert(pair, keep);
                out.1.notify_all();
            }
        });
        Self { ask, answers }
    }

    pub fn prepare(&self, pair: Pair) {
        if !self.answers.0.lock().unwrap().contains_key(&pair) {
            let _ = self.ask.send(pair);
        }
    }

    /// True when only the raw keys spell an English word. No answer in time counts as no.
    pub fn keep_raw(&self, raw: &str, word: &str) -> bool {
        let pair = (raw.to_string(), word.to_string());
        self.prepare(pair.clone());
        let (map, ready) = &*self.answers;
        let (a, _) = ready.wait_timeout_while(map.lock().unwrap(), Duration::from_millis(30), |a| !a.contains_key(&pair)).unwrap();
        a.get(&pair).copied().unwrap_or(false)
    }
}

/// None on a Windows without the English dictionary: undo keys are then always dropped.
fn english() -> Option<ISpellChecker> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
        let f: ISpellCheckerFactory = CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        f.IsSupported(w!("en-US")).ok()?.as_bool().then(|| f.CreateSpellChecker(w!("en-US")).ok())?
    }
}

fn spelled(c: &ISpellChecker, word: &str) -> bool {
    unsafe {
        let Ok(errors) = c.Check(&HSTRING::from(word)) else { return false };
        let mut e = None;
        errors.Next(&mut e).is_ok() && e.is_none()
    }
}
