//! Every text that people see, from the files in texts/. In them, `{name}` and `{time}` are replaced
//! by the values given to [`t_with`].

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Globalization::GetUserDefaultLocaleName;

/// To add a language, write its file and its line here.
const FILES: [(&str, &str); 8] = [
    ("en", include_str!("../texts/en.txt")),
    ("de", include_str!("../texts/de.txt")),
    ("es", include_str!("../texts/es.txt")),
    ("fr", include_str!("../texts/fr.txt")),
    ("pt-BR", include_str!("../texts/pt-BR.txt")),
    ("zh-CN", include_str!("../texts/zh-CN.txt")),
    ("ja", include_str!("../texts/ja.txt")),
    ("ko", include_str!("../texts/ko.txt")),
];

type Texts = HashMap<&'static str, &'static str>;

static LANGUAGES: LazyLock<Vec<Texts>> = LazyLock::new(|| {
    FILES
        .iter()
        .map(|(_, file)| file.lines().filter_map(|l| l.split_once(" = ")).collect())
        .collect()
});
static CHOSEN: AtomicUsize = AtomicUsize::new(0);

/// Chooses the language by its code, or the one of Windows if there is no such code.
pub fn choose(code: &str) {
    let mut buffer = [0; 85];
    let size = unsafe { GetUserDefaultLocaleName(&mut buffer) } as usize;
    let system = String::from_utf16_lossy(&buffer[..size]);
    let find = |wanted: &str| {
        FILES.iter().position(|(code, _)| wanted.len() >= 2 && code[..2] == wanted[..2])
    };
    choose_index(find(code).or_else(|| find(&system)).unwrap_or(0));
}

pub fn choose_index(index: usize) {
    CHOSEN.store(index, Ordering::Relaxed);
}

pub fn chosen_index() -> usize {
    CHOSEN.load(Ordering::Relaxed)
}

pub fn chosen_code() -> &'static str {
    FILES[chosen_index()].0
}

pub fn language_names() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|texts| texts["language_name"])
}

/// The server may send an error of the system, which has no translation: it is shown as it came.
pub fn t(key: &str) -> &str {
    LANGUAGES[chosen_index()].get(key).copied().unwrap_or(key)
}

pub fn t_with(key: &str, values: &[(&str, &str)]) -> String {
    let mut text = t(key).to_string();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}
