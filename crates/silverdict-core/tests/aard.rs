//! End-to-end Aard2 loading test with a synthetic fixture dictionary.
//!
//! Fixture layout (32-bit index, plain JSON metadata/article):
//!   header ("aard" signature, format markers) → metadata JSON →
//!   word index → words → articles

use silverdict_core::aard::AardDictionary;
use std::fs;
use std::path::{Path, PathBuf};

fn unique_temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "silverdict-aard-{tag}-{}-{}",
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
    let words = ["hello"];
    let articles: [&str; 1] = [r#"["<k>hello</k><b>bold answer</b>"]"#];

    let metadata = br#"{"title":"TestAard","index_language":"eng","article_language":"eng","description":"fixture"}"#;

    // Layout math
    let header_size = 86usize;
    let meta_len = metadata.len() as u32;
    let index_end = header_size + meta_len as usize + words.len() * 8;

    // word offsets (relative to words_base = index_end)
    let mut word_region = Vec::new();
    let mut word_offsets = Vec::new();
    for word in words {
        word_offsets.push(word_region.len() as u32);
        word_region.extend_from_slice(&(word.len() as u16).to_be_bytes());
        word_region.extend_from_slice(word.as_bytes());
    }

    let articles_base = (index_end + word_region.len()) as u32;

    // article bytes
    let mut article_region = Vec::new();
    let mut article_offsets = Vec::new();
    for article in articles {
        article_offsets.push(article_region.len() as u32);
        let bytes = article.as_bytes();
        article_region.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        article_region.extend_from_slice(bytes);
    }

    // header
    let mut header = Vec::with_capacity(header_size);
    header.extend_from_slice(b"aard"); // signature
    header.extend_from_slice(&[0u8; 40]); // checksum
    header.extend_from_slice(&9u16.to_be_bytes()); // version
    header.extend_from_slice(&[0u8; 16]); // uuid
    header.extend_from_slice(&1u16.to_be_bytes()); // volume
    header.extend_from_slice(&1u16.to_be_bytes()); // totalVolumes
    header.extend_from_slice(&meta_len.to_be_bytes());
    header.extend_from_slice(&(words.len() as u32).to_be_bytes());
    header.extend_from_slice(&articles_base.to_be_bytes());
    header.extend_from_slice(b">LL\0"); // indexItemFormat
    header.extend_from_slice(b">H"); // keyLengthFormat
    header.extend_from_slice(b">L"); // articleLengthFormat
    assert_eq!(header.len(), header_size);

    let aar = dir.join("test.aar");
    let mut bytes = header;
    bytes.extend_from_slice(metadata);
    // index: wordOffset, articleOffset (both u32 BE, relative)
    for i in 0..words.len() {
        bytes.extend_from_slice(&word_offsets[i].to_be_bytes());
        bytes.extend_from_slice(&article_offsets[i].to_be_bytes());
    }
    bytes.extend_from_slice(&word_region);
    bytes.extend_from_slice(&article_region);
    fs::write(&aar, bytes).unwrap();
    aar
}

#[test]
fn load_and_lookup() {
    let dir = unique_temp_dir("load");
    let aar = write_fixture(&dir);

    let dict = AardDictionary::load(&aar).unwrap();
    assert_eq!(dict.name(), "TestAard");
    assert_eq!(dict.word_count(), 1);

    let hits = dict.lookup_exact("HELLO");
    assert_eq!(hits.len(), 1);
    let article = dict.article(hits[0]);
    assert!(article.contains("bold answer"), "article was: {article}");
    assert!(article.contains("class=\"aard\""), "article was: {article}");

    let prefix = dict.search_prefix(&silverdict_core::folding::apply("he", false), 10);
    assert_eq!(prefix, vec!["hello".to_string()]);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn not_an_aar_file() {
    let dir = unique_temp_dir("not");
    let aar = dir.join("fake.aar");
    fs::write(&aar, b"not an aard file at all").unwrap();
    let err = AardDictionary::load(&aar).unwrap_err();
    assert!(err.to_string().contains("not a supported"), "unexpected error: {err}");
    fs::remove_dir_all(&dir).ok();
}
