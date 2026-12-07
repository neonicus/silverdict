//! End-to-end StarDict loading test with a synthetic fixture dictionary.

use silverdict_core::stardict::StardictDictionary;
use silverdict_core::Dictionary;
use std::fs;
use std::path::{Path, PathBuf};

fn unique_temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "silverdict-test-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_fixture(dir: &Path) -> PathBuf {
    // .dict payloads (sametypesequence='m' => zero-terminated text)
    let articles: [&[u8]; 2] = [
        b"The definition of hello.\0",
        b"The definition of world.\0",
    ];

    let mut dict_data = Vec::new();
    let mut offsets = Vec::new();
    for article in articles {
        offsets.push(dict_data.len() as u32);
        dict_data.extend_from_slice(article);
    }

    // .idx: word\0 + BE offset + BE size
    let mut idx_data = Vec::new();
    for (i, word) in ["hello", "world"].iter().enumerate() {
        idx_data.extend_from_slice(word.as_bytes());
        idx_data.push(0);
        idx_data.extend_from_slice(&offsets[i].to_be_bytes());
        idx_data.extend_from_slice(&(articles[i].len() as u32).to_be_bytes());
    }

    // .syn: "hi" is a synonym of the first article (index 0)
    let mut syn_data = Vec::new();
    syn_data.extend_from_slice(b"hi\0");
    syn_data.extend_from_slice(&0u32.to_be_bytes());

    let ifo = format!(
        "StarDict's dict ifo file\nversion=2.4.2\nwordcount=2\nsynwordcount=1\nidxfilesize={}\nsametypesequence=m\nbookname=TestDict\n",
        idx_data.len()
    );

    let ifo_path = dir.join("test.ifo");
    fs::write(&ifo_path, ifo).unwrap();
    fs::write(dir.join("test.idx"), &idx_data).unwrap();
    fs::write(dir.join("test.dict"), &dict_data).unwrap();
    fs::write(dir.join("test.syn"), &syn_data).unwrap();
    ifo_path
}

#[test]
fn load_and_lookup() {
    let dir = unique_temp_dir("load");
    let ifo_path = write_fixture(&dir);

    let dict = StardictDictionary::load(&ifo_path).unwrap();
    assert_eq!(dict.name(), "TestDict");
    assert_eq!(dict.word_count(), 2);

    // Exact lookup, case- and diacritic-insensitive via folding
    let hits = dict.lookup_exact("HELLO");
    assert_eq!(hits.len(), 1);
    let article = dict.article(hits[0]);
    assert!(article.contains("definition of hello"), "article was: {article}");

    // Synonym resolution
    let syn_hits = dict.lookup_exact("hi");
    assert_eq!(syn_hits.len(), 1);
    assert!(dict.article(syn_hits[0]).contains("definition of hello"));

    // Prefix search
    let prefix = dict.search_prefix(&silverdict_core::folding::apply("wo", false), 10);
    assert_eq!(prefix, vec!["world".to_string()]);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn sample_dictionary_loads() {
    // The demo StarDict in examples/mindict (skipped if not checked out)
    let ifo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/mindict/mindict.ifo");
    if !ifo.is_file() {
        eprintln!("examples/mindict not present, skipping");
        return;
    }
    let dict = StardictDictionary::load(&ifo).unwrap();
    assert_eq!(dict.name(), "Mindict (SilverDict sample)");
    assert!(dict.word_count() >= 10);
    let hits = dict.lookup_exact("hello");
    assert_eq!(hits.len(), 1);
    let article = dict.article(hits[0]);
    assert!(article.contains("interjection"), "article was: {article}");
    assert!(dict.resource("star.png").unwrap().is_some());
}

#[test]
fn embedded_picture_becomes_data_uri() {
    let dir = unique_temp_dir("pictype");
    // sametypesequence="P": single uppercase (binary) entry; whole article = image bytes
    let png: &[u8] = b"\x89PNG\r\n\x1a\nfake-png-bytes-for-test";
    let mut idx_data = Vec::new();
    idx_data.extend_from_slice(b"picword\x00");
    idx_data.extend_from_slice(&0u32.to_be_bytes());
    idx_data.extend_from_slice(&(png.len() as u32).to_be_bytes());

    let ifo = format!(
        "StarDict's dict ifo file\nversion=2.4.2\nwordcount=1\nsynwordcount=0\nidxfilesize={}\nsametypesequence=P\nbookname=PicDict\n",
        idx_data.len()
    );
    fs::write(dir.join("pic.ifo"), ifo).unwrap();
    fs::write(dir.join("pic.idx"), &idx_data).unwrap();
    fs::write(dir.join("pic.dict"), png).unwrap();

    let dict = StardictDictionary::load(&dir.join("pic.ifo")).unwrap();
    let hits = dict.lookup_exact("picword");
    assert_eq!(hits.len(), 1);
    let article = dict.article(hits[0]);
    use base64::Engine;
    let expected = base64::engine::general_purpose::STANDARD.encode(png);
    assert!(
        article.contains(&format!("data:image/png;base64,{expected}")),
        "article was: {article}"
    );

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn resource_zip_lookup() {
    use std::io::Write;
    let dir = unique_temp_dir("resource");
    let ifo_path = write_fixture(&dir);

    // Build a res.zip with one image entry
    let pic_bytes: &[u8] = b"\x89PNG\r\n\x1a\nfakeimage";
    let zip_file = fs::File::create(dir.join("res.zip")).unwrap();
    let mut zip_writer = zip::ZipWriter::new(zip_file);
    let options: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default();
    zip_writer.start_file("pic.png", options).unwrap();
    zip_writer.write_all(pic_bytes).unwrap();
    zip_writer.finish().unwrap();

    let dict = StardictDictionary::load(&ifo_path).unwrap();
    assert_eq!(dict.resource("pic.png").unwrap().as_deref(), Some(&pic_bytes[..]));
    // Case-insensitive + basename fallback
    assert_eq!(dict.resource("PIC.PNG").unwrap().as_deref(), Some(&pic_bytes[..]));
    assert!(dict.resource("missing.png").unwrap().is_none());

    drop(dict);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_companion_files() {
    let dir = unique_temp_dir("missing");
    let ifo_path = dir.join("broken.ifo");
    fs::write(&ifo_path, "StarDict's dict ifo file\nversion=2.4.2\nwordcount=0\n").unwrap();
    let err = StardictDictionary::load(&ifo_path).unwrap_err();
    assert!(err.to_string().contains(".idx"), "unexpected error: {err}");
    fs::remove_dir_all(&dir).ok();
}
