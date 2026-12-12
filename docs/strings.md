# Strings: formatting and manipulation

A topic note and quick reference, added to as more questions come up. First written in session 7
(2026-12-12), while adding the `SensorId` validation rules. For *why* there are two string types, see
[session 2](session-02-structs-serde-strings.md), sections 6 and 7, and
[ownership-borrowing.md](ownership-borrowing.md).

---

## 1. `&str` vs `String` in one line each

| Type | What it is | TS / C# |
| --- | --- | --- |
| `&str` | A borrowed view of text someone else owns (pointer + length). Literals are `&'static str`. | C# `ReadOnlySpan<char>` |
| `String` | An owned, growable heap buffer. | C# `StringBuilder` + `string` in one |

**Rule of thumb:** take `&str` as a parameter, store and return `String`. A `&String` turns into a
`&str` for free (deref), so a `fn f(s: &str)` accepts both.

### Converting

```rust
let owned: String = "abc".to_string();   // &str → String (allocates)
let owned: String = "abc".into();        // same; the target type comes from context
let owned: String = String::from("abc"); // same
let view: &str = owned.as_str();         // String → &str (free, no copy)
let view: &str = &owned;                 // same, via deref
```

Rust never converts `&str` → `String` silently, because that allocates. That's why
`return Err("id is empty")` doesn't compile when the error type is `String`; write `"id is empty".into()`.

---

## 2. Formatting: `format!` and friends

All of these are **macros** (note the `!`). A macro can take any number of arguments and checks the
format string **at compile time**: a missing argument or a typo in a name is a compile error, not a
runtime surprise.

| Macro | Does |
| --- | --- |
| `format!(...)` | Returns a `String` |
| `println!` / `print!` | Writes to stdout (`print!` doesn't flush, see session 3) |
| `eprintln!` / `eprint!` | Writes to stderr |
| `write!(f, ...)` / `writeln!` | Writes into a formatter or a `String` (section 4) |
| `panic!(...)`, `assert!(cond, ...)` | Same format syntax for the message |

### Placeholders

```rust
let id = "kitchen";
let n = 3;

format!("{} has {} readings", id, n);  // positional: Display
format!("{id} has {n} readings");      // inline names: only plain variables
format!("{0} {0} {1}", id, n);         // indexed: reuse an argument
format!("{name}!", name = id);         // named argument with an expression
format!("{:?}", reading);              // Debug (needs #[derive(Debug)])
format!("{:#?}", reading);             // Debug, pretty-printed over several lines
format!("{{literal braces}}");         // {{ and }} escape braces
```

**Inline names take identifiers only.** `{id}` works; `{id.len()}`, `{reading.value}` and
`{Self::MAX_LEN}` don't. Unlike TS template literals, there are no expressions inside the braces. Pass
expressions as arguments:

```rust
format!("id '{id}' is too long ({} > {})", id.len(), Self::MAX_LEN)
```

Clippy prefers the inline form where it's possible (`uninlined_format_args`).

### Width, precision, alignment, number bases

The spec goes after a `:`. It combines with inline names: `{value:.2}`, `{id:>10}`.

| Spec | Example | Output |
| --- | --- | --- |
| `{:.2}` | `format!("{:.2}", 21.456)` | `21.46` |
| `{:8}` | `format!("[{:8}]", "ab")` | `[ab      ]` (strings left-align by default) |
| `{:>8}` / `{:<8}` / `{:^8}` | `format!("[{:>8}]", "ab")` | `[      ab]` |
| `{:-^8}` | `format!("[{:-^8}]", "ab")` | `[---ab---]` (fill character before the alignment) |
| `{:08.2}` | `format!("{:08.2}", 3.14159)` | `00003.14` (zero-pad numbers) |
| `{:+}` | `format!("{:+}", 5)` | `+5` |
| `{:x}` / `{:X}` / `{:#x}` | `format!("{:#x}", 255)` | `0xff` |
| `{:b}` / `{:o}` / `{:e}` | `format!("{:b}", 5)` | `101` |
| `{:w$}` / `{:.p$}` | `format!("{:>w$}", "ab", w = 6)` | width or precision from a variable |

---

## 3. `Display` and `to_string()`

`{}` uses the `Display` trait; `{:?}` uses `Debug`. `Debug` can be derived, `Display` can't, because
there's no single right way to show a type to a user. Implement it yourself:

```rust
use std::fmt;

impl fmt::Display for SensorId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
```

Implementing `Display` gives you `.to_string()` for free (std has a blanket impl
`impl<T: Display> ToString for T`). → [traits.md](traits.md).

---

## 4. Building strings

```rust
let mut s = String::new();
s.push_str("kitchen");   // append a &str
s.push('-');             // append one char (single quotes = char)
s += "1";                // same as push_str

let a = String::from("a");
let ab = a + "b";        // String + &str → String. `a` is moved (its buffer is reused), so it's gone
let ab = format!("{x}{y}");          // the readable way to join a few values; nothing is moved

let joined = ["a", "b", "c"].join(", ");   // "a, b, c"
let glued  = ["a", "b"].concat();          // "ab"
let line   = "-".repeat(20);
```

**In a loop**, write into one `String` instead of creating many with `format!`:

```rust
use std::fmt::Write;   // needed for write! on a String

let mut out = String::with_capacity(256);   // optional: preallocate
for r in &readings {
    writeln!(out, "{}: {:.1}", r.sensor_id(), r.value()).unwrap(); // writing to a String never fails
}
```

---

## 5. Length, indexing and slicing (the UTF-8 part)

A Rust string is **UTF-8 bytes**. That explains all of these:

```rust
let s = "café";
s.len();             // 5: bytes, not characters ('é' is 2 bytes)
s.chars().count();   // 4: Unicode characters (walks the whole string)
s.is_empty();

// s[0]              // compile error: no integer indexing (a byte isn't a character)
s.chars().next();    // Some('c'): first char
s.chars().nth(3);    // Some('é')
&s[0..3];            // "caf": slicing by BYTE range, no copy
// &s[0..4]          // PANICS at runtime: byte 4 is inside 'é'
s.get(0..4);         // None instead of a panic
```

For ASCII-only text, like `SensorId`, one character is one byte, so `len()` is the character count.

---

## 6. Searching and checking

```rust
let s = "sensor/kitchen-1";

s.contains("kitchen");          // true
s.starts_with("sensor/");       // true
s.ends_with("-1");              // true
s.find('/');                    // Some(6): byte index, or None
s.strip_prefix("sensor/");      // Some("kitchen-1"), or None if the prefix isn't there
s.eq_ignore_ascii_case("SENSOR/KITCHEN-1"); // true, without allocating

// per character, with iterator methods (section 9)
s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
s.chars().any(char::is_whitespace);
```

Useful `char` checks: `is_ascii_alphanumeric`, `is_ascii_digit`, `is_ascii_lowercase`,
`is_whitespace`. The versions without `ascii_` (`is_alphanumeric`, `is_numeric`) also accept Unicode
letters and digits like `æ` or `٣`. Pick the `ascii_` ones for ids and protocols.

---

## 7. Splitting and trimming

These return `&str` slices **into the original**, so no copying:

```rust
"  hi  ".trim();                 // "hi"   (also trim_start / trim_end)
"--hi--".trim_matches('-');      // "hi"

"a,b,c".split(',');                         // iterator of "a", "b", "c"
"a,b,c".split(',').collect::<Vec<&str>>();  // ["a", "b", "c"]
"a b\tc".split_whitespace();                // "a", "b", "c"
"key=value=x".split_once('=');              // Some(("key", "value=x"))
"a/b/c".rsplit_once('/');                   // Some(("a/b", "c"))
"a,b,c".splitn(2, ',');                     // "a", "b,c"
text.lines();                               // handles \n and \r\n
```

`split_once` + `let … else` is the tidy way to parse `key=value`:

```rust
let Some((key, value)) = line.split_once('=') else {
    return Err(format!("expected key=value, got '{line}'"));
};
```

---

## 8. Replacing and changing case

These return a **new `String`** (they allocate):

```rust
"a-b-c".replace('-', "_");        // "a_b_c"
"a-b-c".replacen('-', "_", 1);    // "a_b-c"
"Kitchen".to_lowercase();         // "kitchen" (Unicode-aware)
"Kitchen".to_ascii_lowercase();   // ASCII only, a bit faster
```

To change a `String` in place, without a new allocation:

```rust
let mut s = String::from("Kitchen 1");
s.make_ascii_lowercase();     // "kitchen 1"
s.retain(|c| c != ' ');       // "kitchen1": keep only chars where the closure is true
s.truncate(7);                // "kitchen" (byte index, must be on a char boundary)
s.pop();                      // Some('n')
s.insert(0, '#');             // "#kitche"
s.clear();                    // ""
```

---

## 9. Iterating characters

```rust
for c in s.chars() { }               // char by char
for (i, c) in s.char_indices() { }   // with the byte index of each char
for b in s.bytes() { }               // raw u8 bytes

// filter or map chars, then collect back into a String
let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
let upper: String  = s.chars().map(|c| c.to_ascii_uppercase()).collect();
```

`collect()` can build a `String` from an iterator of `char` or `&str`. → [iterators.md](iterators.md).

---

## 10. Parsing to and from numbers

```rust
let n: u32 = "42".parse().unwrap();      // the target type picks the parser
let n = "42".parse::<u32>();             // Result<u32, ParseIntError>: turbofish form
let x: f64 = " 21.5 ".trim().parse()?;   // parse doesn't trim for you

let s = 42.to_string();                  // any Display type → String
let s = format!("{:.1}", 21.456);        // "21.5": when you need formatting
```

`parse` returns a `Result`, because input can be wrong. Handle it like any other `Result`
(→ [option-result.md](option-result.md)).

---

## 11. Does it allocate? A cheat sheet

| Returns `&str` (a view, free) | Returns `String` (allocates) |
| --- | --- |
| `trim*`, `strip_prefix`/`strip_suffix` | `to_string`, `into`, `String::from`, `to_owned` |
| `split*`, `lines`, `split_once` | `format!`, `replace`, `replacen` |
| `&s[a..b]`, `get(a..b)`, `as_str` | `to_lowercase`, `to_uppercase`, `repeat` |
| | `join`, `concat`, `collect::<String>()` |

If a function only *looks* at text, take and return `&str`. Allocate only when you need to keep or
change the text.
