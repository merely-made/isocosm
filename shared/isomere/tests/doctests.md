```rust
use isomere::{Seeds, Srgb, sheet};
let seeds = Seeds::anchors(
    Srgb::rgb(0xEE, 0xEA, 0xE1),
    Srgb::rgb(0x27, 0x33, 0x2E),
    Srgb::rgb(0x65, 0x73, 0x6A),
    Srgb::rgb(0x31, 0x5C, 0x3E),
);
let css = sheet(&seeds, ".bench { padding:24px; }");
assert!(css.contains("--isomere-accent: #315C3E;"));
assert!(css.contains(".part.selected"));
```
