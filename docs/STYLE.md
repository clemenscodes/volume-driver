# Style

The rules every file of this repository follows. Every rule binds literally and everywhere: every
file, every language, every directory, every name, every crate and every document. Where a rule
seems not to fit, the code is wrong, never the rule.

## Names

- Every identifier says what it is, never how it came to be. It contains a noun, the thing it
  names, and a participle, an adjective or an adverb comes only in front of the noun it qualifies.
- Every identifier is English and states its full meaning: no abbreviation, no single letter and no
  shortened form. A proper name of a tool or of an interface stays as it is, such as `sd_notify`.
- Every identifier is written in snake case, and a program and a library are named by nouns.
- No identifier contains the words `written`, `given`, `at`, `of`, `over`, `wrote`, `number`,
  `found`, `one`, `other` or `later`, and no function is named `get`, `make`, `build`, `run`, `do`,
  `handle`, `process`, `execute`, `apply` or `perform`. The name of a test is a sentence and may
  contain them.
- An error is called an error in every name, never a failure.

## Errors and output

- Every error is information: a value that names its kind and the context of what is broken. Only
  a presentation turns an error into an exit code or a status of UEFI.
- Every line a program prints is a log line that starts with the name of the program, such as
  `end-to-end: lvm2 read the metadata text`, and an error starts with `error:`. The driver prints
  nothing.

## Rust

- The crates of a family live below `crates/<family>`: `core` contains a crate for every concept of
  the domain, `application` is one crate with the use cases and their driven ports, every adapter
  is a crate at `adapter/<port>/<tool>`, and every program or library is a crate below
  `presentation`. An inner layer never depends on an outer one.
- A crate is named for its full path below `crates`, every segment joined by an underscore, and its
  root contains `Cargo.toml`, `README.md` and `src` alone.
- A dependency is a member of `[workspace.dependencies]`, pinned exactly as `=x.y.z`, and no crate
  outside an adapter or a presentation names a technology, such as an operating system.
- No crate admits `unsafe`, except the two crates at the boundary to the firmware, the adapter
  `disk_reading/disk_io` and the presentation `driver`, where every call passes the raw pointers of
  the firmware, and no crate allows a lint: every lint of clippy of `all` and `pedantic` is denied.
- Every crate besides the presentation is `no_std` with `alloc`, so the host tests what the
  firmware runs.
- Every file is `lib.rs`, `main.rs` or `mod.rs`. A concept is a directory with its `mod.rs`, which
  defines exactly one struct, one enum or one trait, with its impls and its tests.
- A value with a meaning in the domain is a named type, and a `bool` that names a state is an enum
  of two variants. There is no tuple, no tuple struct and no newtype wrapper.
- Every constructor is `From`, or `TryFrom` where it can fail, and a constructor that needs several
  values receives one named struct of them, its parts. There is no `new`.
- `derive` names every trait the type supports, in the order `Clone`, `Debug`, `PartialEq`, `Eq`,
  `Hash`, `PartialOrd`, `Ord`, `Copy`, `Default`.
- A function is a verb, a variable a noun. A function that returns a `Result` is named `try_` and
  its verb and noun, and only a getter returns an `Option`, named `maybe_` and its noun.
- `unwrap`, `expect`, `let _ =` and `.ok()` on a `Result` are absent, and so is every conversion of
  an error into a default. An error is a type named `Error` in a module `error`, and it implements
  `Display` and `core::error::Error`.
- `main.rs` only wires.
- Tests come first and live inline in a `#[cfg(test)] mod tests` at the bottom of the file of what
  they prove. Every test is three blocks in this order, the arrangement, the act and the assertion,
  separated by exactly one blank line.

## Nix

- A Nix file is `<name>/default.nix`, and a `README.md` beside it states what it is for. The
  structure of the outputs of the flake is the structure of the directories below `nix/flake`.
- No Nix file contains a comment, `with` is never used, `inherit` is used wherever it applies, and
  every step has a name in a `let ... in`.
- No line of a Nix file is longer than 100 characters, and `nix fmt` formats every Nix file.

## Foreign code and other languages

- A text in the format of another tool, such as a script of the UEFI shell or a metadata text of
  LVM2, lives in a directory `foreign_code` beside the file that uses it, and follows its own
  format.
- A program of C that a check uses follows the style of the kernel and contains no comment.
- No file of Rust, Nix or shell contains a comment.

## Markdown

- A Markdown file is named in upper snake case, such as `README.md`.
- Every text a person reads is natural English, and no text contains an em dash.
