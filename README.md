# lwrap

A fixed-width text wrapper for notes and configuration fragments. It preserves paragraph breaks and leading indentation, and it never splits a word: a word wider than the target column is emitted intact on its own line.

The default width is 72 columns. Width must be between 1 and 4096.

    cargo run -- notes.txt --width 72

Input can come from a file or from standard input with `-`.

Run the unit tests with `cargo test`.
