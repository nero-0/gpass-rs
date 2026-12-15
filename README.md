# passgen

Small dark-themed password generator built with gpui and the zxcvbn crate.

Build: `cargo run --release` (needs the latest stable Rust).
On GitHub: push the repository and download the binaries from the run in the Actions tab.

"Entropy" is length × log2(character pool). The "zxcvbn crate estimate" line is the
crate's guess from the text alone and does not match KeePassXC (zxcvbn-c).
