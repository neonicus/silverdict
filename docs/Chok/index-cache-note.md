# Index Cache / Startup Note (tasks 5-7, partial)

- Date: 2026-11-29
- Status: partial [verified: code+tests+real-corpus smoke]

## Done
- `crates/silverdict-core/src/index_cache.rs`: versioned lookup cache (`SDICTIDX` v1) for sorted `Vec<(folded_key, entry_index)>`, keyed by source metadata (len+mtime; composite key for stardict idx+syn). 256MB cap, evict to 200MB by mtime.
- Decompressed blob cache (`SDICTBLB` v1) for `.gz/.dz` and BGL payloads via `read_maybe_compressed_cached` / `load_blob`/`save_blob`.
- Wired: lookup cache in `stardict,dictd,aard,bgl`; blob cache in stardict/dictd compressed reads and BGL decompressed stream.
- `cargo test --workspace`: 31/31 pass.

## Real-corpus smoke [verified, debug build]
Corpus: `D:\PortableApps\GoldenDictPortable\App\DefaultData\content\dictdata` (BGL + StarDict .dz). First vs second load (cache warm):

| Dict | Words | 1st | 2nd |
| --- | ---: | ---: | ---: |
| OED (BGL) | 247818 | 13943ms | 5774ms |
| Cambridge Idiom (BGL) | 18674 | 991ms | 313ms |
| Collins (BGL) | 102385 | 4282ms | 2004ms |
| Picture Dict (BGL) | 3831 | 3635ms | 2789ms |
| COBUILD5 (BGL) | 40378 | 4832ms | 2587ms |
| Collins5 (StarDict .dz) | 34159 | 747ms | 550ms |
| Concise OED (BGL) | 74145 | 5972ms | 2980ms |
| WordNet (StarDict) | 145625 | 3930ms | 2820ms |

Observation: warm loads improve, but BGLs still pay block parse/entry build; dictz .dz avoids re-decompress on warm load. True random-access dictzip chunks + LRU and BGL parsed-entry cache/mmap not implemented.

## Remaining (5-7)
- `fst::Map` vs arena+binary-search: **not measured** (needs release+criterion).
- True dictzip random-access (RA chunks) + LRU block cache (task 6 full).
- BGL parsed-entry/index persistent cache or mmap (task 7 full).
- Cache eviction silent, no UI.