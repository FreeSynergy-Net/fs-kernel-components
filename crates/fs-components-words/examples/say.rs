//! Example: one call, English and Polish.
//!
//! Pattern: none — an example that uses `Words`, `Catalog` and `English`.

use fs_components_words::{Args, Catalog, English, PolishPlural, TextId, Words};

const EN: &[(&str, &str)] = &[
    (
        "files.deleted",
        "{who} deleted {count, plural, one {# file} other {# files}}",
    ),
    ("hello", "Hello"),
];

fn main() {
    let polish = Catalog::from_text(
        PolishPlural,
        "files.deleted = {who} usunął {count, plural, one {# plik} few {# pliki} many {# plików}}",
    )
    .expect("valid table");
    let english = English::new(EN);

    for n in [1, 3, 5] {
        let args = Args::new().text("who", "Ada").count("count", n);
        println!("{}", polish.say(&TextId::new("files.deleted"), &args));
        println!("{}", english.say(&TextId::new("files.deleted"), &args));
    }
    // Not anywhere: shows the identifier.
    println!("{}", english.say(&TextId::new("hello"), &Args::new()));
    println!("{}", english.say(&TextId::new("nope"), &Args::new()));
}
