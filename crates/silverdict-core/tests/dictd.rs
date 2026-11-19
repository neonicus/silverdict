//! End-to-end Dictd loading test with a synthetic fixture dictionary.

use silverdict_core::dictd::DictdDictionary;
use std::fs;
use std::path::{Path, PathBuf};

fn unique_temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "silverdict-dictd-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn b64(mut n: u64) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    if n == 0 {
        return "A".to_string();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(DIGITS[(n % 64) as usize]);
        n /= 64;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

fn write_fixture(dir: &Path) -> PathBuf {
    // Articles (raw bytes). First is the 00databaseshort pseudo-entry used
    // to determine the dictionary name.
    let articles: [&[u8]; 3] = [
        b"00databaseshort\nFixtureDict Name\n",
        b"Hello \\phonetics are great\\ and {see also:world} links\n",
        b"World article body\n",
    ];

    let mut dict_data = Vec::new();
    let mut offsets = Vec::new();
    for article in articles {
        offsets.push(dict_data.len() as u64);
        dict_data.extend_from_slice(article);
    }
    let sizes: Vec<u64> = articles.iter().map(|a| a.len() as u64).collect();
    let entry = |word: &str, off: u64, size: u64, orig: Option<&str>| {
        let mut line = format!("{word}\t{}\t{}", b64(off), b64(size));
        if let Some(orig) = orig {
            line.push('\t');
            line.push_str(orig);
        }
        line.push('\n');
        line
    };

    let mut index = String::new();
    index.push_str(&entry("00databaseshort", offsets[0], sizes[0], None));
    index.push_str(&entry("hello", offsets[1], sizes[1], Some("Hello There")));
    index.push_str(&entry("world", offsets[2], sizes[2], None));

    let index_path = dir.join("fixture.index");
    fs::write(&index_path, index).unwrap();
    fs::write(dir.join("fixture.dict"), &dict_data).unwrap();
    index_path
}

#[test]
fn load_and_lookup() {
    let dir = unique_temp_dir("load");
    let index_path = write_fixture(&dir);

    let dict = DictdDictionary::load(&index_path).unwrap();
    assert_eq!(dict.name(), "FixtureDict Name");
    assert_eq!(dict.word_count(), 4); // hello, Hello There, world + 00databaseshort

    let hits = dict.lookup_exact("HELLO");
    assert_eq!(hits.len(), 1);
    let article = dict.article(hits[0]);
    assert!(article.contains("class=\"dictd_phonetic\""), "article was: {article}");
    assert!(article.contains("gdlookup://localhost/see also:world"), "article was: {article}");

    // 4th-column original form resolves to the same article
    let alt = dict.lookup_exact("Hello There");
    assert_eq!(alt.len(), 1);
    assert!(dict.article(alt[0]).contains("phonetics"));

    // Prefix search
    let prefix = dict.search_prefix(&silverdict_core::folding::apply("wo", false), 10);
    assert_eq!(prefix, vec!["world".to_string()]);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_companion_files() {
    let dir = unique_temp_dir("missing");
    let index_path = dir.join("broken.index");
    fs::write(&index_path, "hello\tQQ\tQQ\n").unwrap();
    let err = DictdDictionary::load(&index_path).unwrap_err();
    assert!(err.to_string().contains(".dict"), "unexpected error: {err}");
    fs::remove_dir_all(&dir).ok();
}
