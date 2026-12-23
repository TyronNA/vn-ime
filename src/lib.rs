//! Telex engine. Output is recomputed from the raw keys on every key, never patched in
//! place, so backspace is just popping a key and the state cannot desync.

use std::ffi::{c_char, CString};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    None,
    Circ,   // â ê ô
    Breve,  // ă
    Horn,   // ơ ư
    Stroke, // đ
}

#[derive(Clone, Copy, Debug)]
struct L {
    base: char, // lowercase ascii
    mark: Mark,
    upper: bool,
    from_w: bool, // a standalone `w` that became ư: undoing it gives back `w`, not `uw`
}

fn lit(c: char) -> L {
    L { base: c.to_ascii_lowercase(), mark: Mark::None, upper: c.is_uppercase(), from_w: false }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Vowel with its mark, lowercase, no tone.
fn marked(l: &L) -> char {
    match (l.base, l.mark) {
        ('a', Mark::Circ) => 'â',
        ('a', Mark::Breve) => 'ă',
        ('e', Mark::Circ) => 'ê',
        ('o', Mark::Circ) => 'ô',
        ('o', Mark::Horn) => 'ơ',
        ('u', Mark::Horn) => 'ư',
        ('d', Mark::Stroke) => 'đ',
        (c, _) => c,
    }
}

// Tone order: none, sắc (s), huyền (f), hỏi (r), ngã (x), nặng (j).
const TONE_TABLE: [&str; 12] = [
    "aáàảãạ", "ăắằẳẵặ", "âấầẩẫậ", "eéèẻẽẹ", "êếềểễệ", "iíìỉĩị",
    "oóòỏõọ", "ôốồổỗộ", "ơớờởỡợ", "uúùủũụ", "ưứừửữự", "yýỳỷỹỵ",
];

fn with_tone(c: char, tone: usize) -> char {
    for row in TONE_TABLE {
        if row.starts_with(c) {
            return row.chars().nth(tone).unwrap();
        }
    }
    c
}

fn tone_of(k: char) -> Option<usize> {
    match k {
        's' => Some(1),
        'f' => Some(2),
        'r' => Some(3),
        'x' => Some(4),
        'j' => Some(5),
        _ => None,
    }
}

/// Splits into (initial, vowel cluster, final) at indices (fv, ev). `qu` and `gi` (before
/// another vowel) belong to the initial: `quá` puts the tone on a, `giếng` on ê.
fn split(w: &[L]) -> Option<(usize, usize)> {
    let mut fv = w.iter().position(|l| is_vowel(l.base))?;
    let mut ev = fv;
    while ev < w.len() && is_vowel(w[ev].base) {
        ev += 1;
    }
    if ev - fv > 1 && fv == 1 {
        let (c0, c1) = (w[0].base, w[1].base);
        if (c0 == 'q' && c1 == 'u') || (c0 == 'g' && c1 == 'i') {
            fv += 1;
        }
    }
    Some((fv, ev))
}

fn tone_pos(w: &[L], fv: usize, ev: usize) -> usize {
    let cl = &w[fv..ev];
    let has_final = ev < w.len();
    if let Some(last) = (0..cl.len()).rev().find(|&i| cl[i].mark != Mark::None) {
        return fv + last; // ươ → ơ, iê/uô/uâ → the marked one, ưa/ưu → ư
    }
    if has_final {
        return ev - 1;
    }
    let s: String = cl.iter().map(|l| l.base).collect();
    fv + match cl.len() {
        1 => 0,
        3 => 1,
        _ if matches!(s.as_str(), "oa" | "oe" | "uy") => 1, // new style: hoà, khoẻ, thuỷ
        _ => 0,
    }
}

fn render(w: &[L], tone: usize) -> String {
    let tp = split(w).map(|(fv, ev)| tone_pos(w, fv, ev));
    w.iter()
        .enumerate()
        .map(|(i, l)| {
            let mut c = marked(l);
            if Some(i) == tp {
                c = with_tone(c, tone);
            }
            if l.upper { c.to_uppercase().next().unwrap() } else { c }
        })
        .collect()
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];
const CLUSTERS: &[&str] = &[
    "a", "ă", "â", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y", "ai", "ao", "au", "âu", "ay",
    "ây", "eo", "êu", "ia", "iê", "iu", "oa", "oă", "oe", "oi", "ôi", "ơi", "oo", "ua", "uâ",
    "uê", "ui", "uô", "uơ", "uy", "ưa", "ưi", "ươ", "ưu", "yê", "iêu", "oai", "oao", "oay",
    "oeo", "uây", "uôi", "uya", "uyê", "uyu", "ươi", "ươu", "yêu",
];
const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// A Vietnamese initial and vowel cluster with nothing but consonants after: `ăs` is one
/// syllable gone wrong only in its tail, `hêadls` (headless) is English.
fn one_syllable(w: &[L]) -> bool {
    let s = |r: &[L]| r.iter().map(marked).collect::<String>();
    split(w).is_some_and(|(fv, ev)| {
        INITIALS.contains(&s(&w[..fv]).as_str())
            && CLUSTERS.contains(&s(&w[fv..ev]).as_str())
            && !w[ev..].iter().any(|l| is_vowel(l.base))
    })
}

/// Which finals a vowel cluster takes (bamboo-core's vcMatrix): `ui`, `ưi`, `ao`… take none,
/// so `uíng` (using) and `ưin` (win) are no syllables. `iê`, `uô`, `ươ`, `uâ`, `oă` need one
/// once the word is finished (`tiên`, never `tiê`); while typing they are on the way to it.
fn fits_final(cluster: &str, fin: &str, strict: bool) -> bool {
    let key: String = cluster.chars().map(unmark).collect();
    let marked = |c: &str| cluster == c;
    let open_only = matches!(key.as_str(),
        "ai" | "ao" | "au" | "ay" | "eo" | "eu" | "ia" | "ieu" | "iu" | "oai" | "oao" | "oay" | "oeo"
        | "oi" | "uay" | "ui" | "uoi" | "uou" | "uu" | "uya" | "uyu" | "yeu")
        || marked("ưa")
        || marked("uơ");
    if fin.is_empty() {
        return !strict || !matches!(cluster, "iê" | "yê" | "uyê" | "uô" | "ươ" | "uâ" | "oă");
    }
    if open_only {
        return false;
    }
    match fin {
        // ch/nh follow only front or a-type vowels: `ếch`, `anh`, `uỳnh`, never `ônh`.
        "ch" | "nh" => matches!(cluster, "a" | "ê" | "i" | "y" | "oa" | "uê" | "uy" | "iê" | "yê" | "uyê"),
        // c/ng never follow ê, i, y, uê, uy: `ing` is English (`using`, `during`).
        "c" | "ng" => !matches!(cluster, "ê" | "i" | "y" | "uê" | "uy" | "ua"),
        _ => !matches!(cluster, "ua"),
    }
}

fn unmark(c: char) -> char {
    match c {
        'ă' | 'â' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        c => c,
    }
}

/// `strict` = the finished word. While typing, a cluster that only lacks its marks (`đie` on
/// the way to `điê`) must pass, or the screen jumps to the raw keys and back.
fn valid(w: &[L], tone: usize, strict: bool) -> bool {
    let s = |r: &[L]| r.iter().map(marked).collect::<String>();
    let Some((fv, ev)) = split(w) else {
        // No vowel: a consonant-only abbreviation (`đc`, `đt`, `ng`) — keep the đ.
        return true;
    };
    let fin = s(&w[ev..]);
    INITIALS.contains(&s(&w[..fv]).as_str())
        && {
            let cl = s(&w[fv..ev]);
            CLUSTERS.contains(&cl.as_str())
                || (!strict
                    && CLUSTERS.iter().any(|c| c.chars().map(unmark).eq(cl.chars().map(unmark))))
        }
        && FINALS.contains(&fin.as_str())
        // `giêng` is gi + iê + ng: the i of the cluster went into the initial.
        && fits_final(&{ let c = s(&w[fv..ev]); if s(&w[..fv]) == "gi" && c.starts_with('ê') { format!("i{c}") } else { c } }, &fin, strict)
        // Stop finals take only sắc or nặng: `học`, never `hòc`. Toneless passes: it is a
        // word whose tone is still to come or was forgotten (`thâp`); the macOS side restores
        // the keys when they spell English (`meet`).
        && (!matches!(fin.as_str(), "c" | "ch" | "p" | "t") || matches!(tone, 0 | 1 | 5))
}

/// The finished word: falls back to the plain keys when the result is not a Vietnamese
/// syllable (`user`, `class`, `ressearch` → `research`).
pub fn transform(raw: &str) -> String {
    transform_with(raw, true)
}

/// The word while it is being typed: also keeps half-typed syllables (`đie`).
pub fn transform_typing(raw: &str) -> String {
    transform_with(raw, false)
}

fn transform_with(raw: &str, strict: bool) -> String {
    // A consonant start Vietnamese never has (`cl`, `str`) means an English word: leave it,
    // even when `ss` would otherwise undo a tone (`class` stays `class`, not `clas`).
    let lower = raw.to_ascii_lowercase();
    let start: String = lower.chars().take_while(|&c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'w')).collect();
    // No vowel at all: an abbreviation (`sddt` → `sđt`, `tscdd` → `tscđ`); only dd changes.
    if start.len() == lower.len() && lower.contains("dd") {
        return abbreviation(raw);
    }
    if !(INITIALS.contains(&start.as_str()) || start == "q" || start.starts_with("dd")) {
        return raw.to_string();
    }

    let mut w: Vec<L> = Vec::new();
    let mut tone = 0usize;
    let mut changed = false;
    let mut undos = 0usize;
    // The keys as plain letters, with each undo pair (`ss`, `ee`, `ww`) collapsed to one
    // letter: what a non-Vietnamese word falls back to (`ressearch` → `research`).
    let mut plain = String::new();
    let mut prev = '\0';

    // An undo that took the tone and nothing marked after it leaves the other marks: `awss` is
    // ăs. Marking again later (`ressearch`) or a tone left over (`release`) means English keys.
    let mut marked_since_undo = false;
    let mut marks = 0usize; // every key that put a mark on
    let mut stray_undo = false; // an undo key not typed right after its key: `server`
    let mut late_d = false; // đ from a `d` typed later: alone it is English (`did`, `dad`)
    for ch in raw.chars() {
        let before = undos;
        let marks_before = marks;
        // Only an undo key typed right after the key it undoes is dropped: `ress` was meant
        // as `res`, but the last r of `server` is a letter, not a fix of the first.
        let repeat = ch.eq_ignore_ascii_case(&prev);
        prev = ch;
        'key: {
        if !ch.is_ascii_alphabetic() {
            w.push(lit(ch));
            break 'key;
        }
        let k = ch.to_ascii_lowercase();
        let has_vowel = w.iter().any(|l| is_vowel(l.base));

        if let Some(t) = tone_of(k) {
            if has_vowel {
                if tone == t {
                    tone = 0; // `ss` → literal s
                    undos += 1;
                    w.push(lit(ch));
                } else {
                    tone = t;
                    changed = true;
                    marks += 1;
                }
                break 'key;
            }
        }
        if k == 'z' && tone != 0 {
            tone = 0;
            changed = true;
                    marks += 1;
            break 'key;
        }
        if matches!(k, 'a' | 'e' | 'o') {
            if let Some(i) = w.iter().rposition(|l| l.base == k) {
                if w[i].mark == Mark::Circ {
                    w[i].mark = Mark::None;
                    w.push(lit(ch));
                    undos += 1;
                } else {
                    w[i].mark = Mark::Circ;
                    changed = true;
                    marks += 1;
                }
                break 'key;
            }
        }
        if k == 'w' {
            if handle_w(&mut w, ch, &mut undos) {
                changed = true;
                    marks += 1;
            }
            break 'key;
        }
        if k == 'd' && w.len() == 1 && w[0].base == 'd' {
            if w[0].mark == Mark::Stroke {
                w[0].mark = Mark::None;
                w.push(lit(ch));
                undos += 1;
            } else {
                w[0].mark = Mark::Stroke;
                changed = true;
                    marks += 1;
            }
            break 'key;
        }
        // `d` gõ muộn (`dodosi` = đối, `dongd` = đong, như gõ tự do của Unikey): âm đầu phải đúng
        // một chữ d, không thì `dd` giữa từ tiếng Anh cũng ăn vào.
        if k == 'd' && w.len() > 1 && w[0].base == 'd' && is_vowel(w[1].base) {
            if w[0].mark == Mark::Stroke {
                w[0].mark = Mark::None;
                w.push(lit(ch));
                undos += 1;
            } else {
                w[0].mark = Mark::Stroke;
                changed = true;
                marks += 1;
                late_d = true;
            }
            break 'key;
        }
        w.push(lit(ch));
        }
        if undos != before {
            marked_since_undo = false;
            stray_undo |= !repeat;
        } else if marks != marks_before {
            marked_since_undo = marked_since_undo || undos > 0;
        }
        if undos == before || !repeat {
            plain.push(ch);
        }
    }

    normalize_uo(&mut w);
    // `d` muộn là dấu duy nhất thì đó là tiếng Anh (`did`, `dad`): trả phím gốc.
    if late_d && w[0].mark == Mark::Stroke && marks == 1 { return plain }
    let out = render(&w, tone);
    if !changed || valid(&w, tone, strict) || (undos > 0 && !stray_undo && !marked_since_undo && tone == 0 && one_syllable(&w)) { out } else { plain }
}

/// `ưo` có gì theo sau là `ươ` (`dduwocj` = được, `nguwoif` = người); `ươ` đứng cuối từ là `uơ`
/// (`thuowr` = thuở, `huow` = huơ) vì `ươ` luôn cần âm cuối.
fn normalize_uo(w: &mut [L]) {
    for i in 0..w.len().saturating_sub(2) {
        if w[i].base == 'u' && w[i].mark == Mark::Horn && w[i + 1].base == 'o' && w[i + 1].mark == Mark::None {
            w[i + 1].mark = Mark::Horn;
        }
    }
    if let Some((fv, ev)) = split(w) {
        if ev == w.len() && ev - fv == 2 && w[fv].base == 'u' && w[fv + 1].base == 'o'
            && w[fv].mark == Mark::Horn && w[fv + 1].mark == Mark::Horn && !w[fv].from_w {
            w[fv].mark = Mark::None;
        }
    }
}

fn abbreviation(raw: &str) -> String {
    let mut out = String::new();
    let mut it = raw.chars().peekable();
    while let Some(c) = it.next() {
        if c.eq_ignore_ascii_case(&'d') && it.peek().is_some_and(|n| n.eq_ignore_ascii_case(&'d')) {
            let d2 = it.next().unwrap();
            if it.peek().is_some_and(|n| n.eq_ignore_ascii_case(&'d')) {
                it.next(); // `ddd` undoes đ
                out.push(c);
                out.push(d2);
            } else {
                out.push(if c == 'D' { 'Đ' } else { 'đ' });
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `w`: uo → ươ, else the last a/o/u gets its breve/horn, else a standalone ư.
/// Returns true when it transformed (false = undo).
fn handle_w(w: &mut Vec<L>, ch: char, undos: &mut usize) -> bool {
    let pair = (0..w.len().saturating_sub(1))
        .rev()
        .find(|&i| w[i].base == 'u' && w[i + 1].base == 'o' && !(i == 1 && w[0].base == 'q'));
    if let Some(i) = pair {
        if w[i].mark == Mark::Horn && w[i + 1].mark == Mark::Horn {
            w[i].mark = Mark::None;
            w[i + 1].mark = Mark::None;
            w.push(lit(ch));
            *undos += 1;
            return false;
        }
        w[i].mark = Mark::Horn;
        w[i + 1].mark = Mark::Horn;
        return true;
    }
    // The last a/o/u takes the mark unless that spells no Vietnamese cluster and an earlier
    // one does: `chuaw` → chưa (not chuă), `uuw` → ưu; `quaw` keeps quă.
    let done_for = |l: &L| if l.base == 'a' { Mark::Breve } else { Mark::Horn };
    let last = w.iter().rposition(|l| matches!(l.base, 'a' | 'o' | 'u'));
    let pick = last.filter(|&i| w[i].mark != done_for(&w[i])).and_then(|last| {
        let fits = |i: usize| {
            let mut t = w.clone();
            t[i].mark = done_for(&t[i]);
            valid(&t, 1, true) // the exact cluster; tone 1 so a stop final cannot veto it
        };
        if fits(last) { return Some(last) }
        (0..last).rev().find(|&i| matches!(w[i].base, 'a' | 'o' | 'u') && w[i].mark == Mark::None && fits(i))
    });
    if let Some(i) = pick.or(last) {
        let done = done_for(&w[i]);
        if w[i].mark == done {
            if w[i].from_w {
                w[i] = lit(ch); // `ww` → w
            } else {
                w[i].mark = Mark::None;
                w.push(lit(ch));
            }
            *undos += 1;
            return false;
        }
        w[i].mark = done;
        return true;
    }
    w.push(L { base: 'u', mark: Mark::Horn, upper: ch.is_uppercase(), from_w: true });
    true
}

/// One word in progress. The macOS side shows the returned text as marked text and
/// commits on a space, punctuation or any non-letter key.
#[derive(Default)]
pub struct Engine {
    raw: String,
}

impl Engine {
    pub fn push(&mut self, c: char) -> String {
        self.raw.push(c);
        transform_typing(&self.raw)
    }
    /// Removes the last key (not the last shown letter). None when nothing is composing.
    pub fn backspace(&mut self) -> Option<String> {
        self.raw.pop()?;
        Some(transform_typing(&self.raw))
    }
    pub fn take(&mut self) -> String {
        let s = transform(&self.raw);
        self.raw.clear();
        s
    }
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
    /// The keys typed for the current word, untransformed.
    pub fn raw(&self) -> &str {
        &self.raw
    }
}

// ---- C ABI for the macOS wrapper. Every returned string is freed with ime_str_free. ----

fn cstr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn ime_new() -> *mut Engine {
    Box::into_raw(Box::default())
}

/// # Safety
/// `e` comes from `ime_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_free(e: *mut Engine) {
    if !e.is_null() {
        drop(unsafe { Box::from_raw(e) });
    }
}

/// # Safety
/// `e` comes from `ime_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_key(e: *mut Engine, c: u32) -> *mut c_char {
    let e = unsafe { &mut *e };
    cstr(char::from_u32(c).map(|c| e.push(c)).unwrap_or_default())
}

/// Null when nothing was composing (the app should handle the backspace itself).
/// # Safety
/// `e` comes from `ime_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_backspace(e: *mut Engine) -> *mut c_char {
    let e = unsafe { &mut *e };
    e.backspace().map(cstr).unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `e` comes from `ime_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_commit(e: *mut Engine) -> *mut c_char {
    let e = unsafe { &mut *e };
    cstr(e.take())
}

/// The keys typed for the current word, untransformed.
/// # Safety
/// `e` comes from `ime_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_raw(e: *mut Engine) -> *mut c_char {
    let e = unsafe { &*e };
    cstr(e.raw.clone())
}

/// # Safety
/// `e` comes from `ime_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_is_empty(e: *mut Engine) -> bool {
    unsafe { &*e }.is_empty()
}

/// # Safety
/// `s` comes from one of the functions above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ime_str_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[cfg(test)]
mod tests {
    use super::transform as t;

    #[test]
    fn words() {
        let cases = [
            ("tieengs", "tiếng"), ("vieetj", "việt"), ("Vieetj", "Việt"), ("TIEENGS", "TIẾNG"),
            ("nguwowif", "người"), ("nguoiwf", "người"), ("dduwowngf", "đường"),
            ("ruouwj", "rượu"), ("hoaf", "hoà"), ("khoer", "khoẻ"), ("thuyr", "thuỷ"),
            ("quas", "quá"), ("quoocs", "quốc"), ("gif", "gì"), ("gieengs", "giếng"),
            ("mwa", "mưa"), ("cuar", "của"), ("tuwj", "tự"), ("ow", "ơ"), ("aw", "ă"),
            ("ddi", "đi"), ("ddaay", "đây"), ("max", "mã"), ("mays", "máy"),
            ("toans", "toán"), ("hocj", "học"), ("thoais", "thoái"), ("nguyeenx", "nguyễn"),
            ("xinh", "xinh"), ("xooong", "xoong"), ("xoong", "xông"), ("asz", "a"), ("raast", "rất"),
("dodosi", "đối"), ("duowngdf", "đường"), ("dongfd", "đòng"), ("doisd", "đói"),
            ("dduwocj", "được"), ("nguwoif", "người"), ("thuowr", "thuở"), ("huow", "huơ"), ("dodois", "đối"), ("daday", "đây"), ("didf", "đì"), ("duwd", "đư"),
            ("ddeemf", "đềm"), ("ddc", "đc"), ("ddt", "đt"), ("dc", "dc"), ("thuongw", "thương"), ("nhuwngx", "những"),
        ];
        for (raw, want) in cases {
            assert_eq!(t(raw), want, "raw={raw}");
        }
    }

    #[test]
    fn undo_and_english() {
        let cases = [
            ("ass", "as"), ("aaa", "aa"), ("ww", "w"), ("ddd", "dd"), ("oww", "ow"),
            ("user", "user"), ("class", "class"), ("hocf", "hocf"), ("hello", "hello"),
            ("github", "github"), ("street", "street"), ("Class", "Class"),
            ("ressearch", "research"), ("research", "research"), ("resseearch", "research"),
            ("release", "release"), ("server", "server"), ("order", "order"),
            ("development", "development"), ("element", "element"),
            ("SDDT", "SĐT"), ("tscdd", "tscđ"), ("KQHDDKD", "KQHĐKD"),
            ("did", "did"), ("dad", "dad"), ("dead", "dead"), ("doodle", "doodle"), ("dodge", "dodge"), ("decide", "decide"),
            ("using", "using"), ("during", "during"), ("win", "win"), ("basic", "basic"), ("lochj", "lochj"),
            ("awss", "ăs"), ("awws", "aws"), ("uxx", "ux"), ("lasst", "last"),
            ("chuaw", "chưa"), ("suawr", "sửa"), ("uuw", "ưu"), ("cuuws", "cứu"), ("quawng", "quăng"), ("thuaw", "thưa"),
        ];
        for (raw, want) in cases {
            assert_eq!(t(raw), want, "raw={raw}");
        }
    }

    // Every prefix of a Vietnamese word shows transformed, never the raw keys.
    #[test]
    fn no_jump_while_typing() {
        for (raw, steps) in [
            ("ddieeuf", vec!["d", "đ", "đi", "đie", "điê", "điêu", "điều"]),
            ("nguoiwf", vec!["n", "ng", "ngu", "nguo", "nguoi", "ngươi", "người"]),
            ("tieengs", vec!["t", "ti", "tie", "tiê", "tiên", "tiêng", "tiếng"]),
        ] {
            let mut e = super::Engine::default();
            let got: Vec<String> = raw.chars().map(|c| e.push(c)).collect();
            assert_eq!(got, steps, "raw={raw}");
        }
        // English still comes back whole once the word is finished.
        let mut e = super::Engine::default();
        "user".chars().for_each(|c| {
            e.push(c);
        });
        assert_eq!(e.take(), "user");
    }

    #[test]
    fn engine_backspace() {
        let mut e = super::Engine::default();
        for c in "tieengs".chars() {
            e.push(c);
        }
        assert_eq!(e.backspace().as_deref(), Some("tiêng"));
        assert_eq!(e.take(), "tiêng");
        assert!(e.backspace().is_none());
    }
}
