#[path = "../src/error.rs"]
mod error;
#[path = "../src/wrap.rs"]
mod wrap;

use wrap::wrap_text;

#[test]
fn long_word_is_not_split() {
    let wrapped = wrap_text("supercalifragilistic tail", 8).unwrap();
    assert_eq!(wrapped, "supercalifragilistic\ntail");
}

#[test]
fn indentation_counts_toward_width() {
    let wrapped = wrap_text("    alpha beta gamma", 14).unwrap();
    assert_eq!(wrapped, "    alpha beta\n    gamma");
}
