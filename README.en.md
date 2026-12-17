# P_Logic

**English | [简体中文](README.md)**

P_Logic is a propositional logic project written in Rust. It currently provides foundational data types for proposition symbols, logical items, and linear expressions, together with operations for construction, access, mutation, and formatted display.

> This project is at an early stage of development. `Expression` is currently an ordered symbol container and does not check whether its contents form a well-formed formula. String parsing, formula validation, and proof checking are not implemented yet.

## Development Notes

This project is led by the project author and developed with assistance from **Kimi K3.1Pro**. AI handles repetitive code and code whose pattern has already appeared in the project. **All core function workflows are implemented by the project author.**

## Current Features

- Represents `A`–`Z` and `a`–`z` with `Letter`; uppercase and lowercase letters are distinct variants.
- Represents atomic propositions with optional non-negative integer subscripts using `Prop`, such as `A` and `a_1`.
- Represents atomic propositions, negation, implication, and parentheses with `Item`.
- Stores `Item` values in order with `Expression`.
- Supports checked access, indexing, slicing, and replacement of expression contents.
- Formats expressions as strings such as `A→B_1` and `(¬a)`.
- Has no third-party Rust crate dependencies.

## Data Model

Atomic propositions are assembled in the following hierarchy:

```text
Letter → Prop → Item::Atom → Expression
```

Negation, implication, and parentheses are also represented as individual `Item` values. An `Expression` can therefore contain any ordered sequence of `Item` values.

### `Letter`

`Letter` contains 52 variants for English letters. Create one with `Letter::from_char()`:

```rust
let letter = p_Logic::m_Item::Letter::from_char('A')?;
```

Characters other than English letters return `Err`. The return type of this interface is `Result<Letter, String>`.

### `Prop`

A `Prop` consists of:

- `letter`: a `Letter`.
- `subscript`: an `Option<usize>`; `Some(n)` represents a subscript, while `None` represents no subscript.

The fields are private. Use `Prop::set()` for construction and `letter()` and `subscript()` for access. There is currently no interface for mutating an existing `Prop`.

### `Item`

| Variant | Meaning | Display form |
|---|---|---|
| `Atom(Prop)` | Atomic proposition | Letter and optional subscript |
| `Neg` | Negation | `¬` |
| `Arrow` | Implication | `→` |
| `LeftB` | Left parenthesis | `(` |
| `RightB` | Right parenthesis | `)` |

You can construct items directly through enum variants or with constructors such as `Item::new_Atom()` and `Item::new_Neg()`. Methods such as `is_Atom()` and `is_Neg()` check the item type.

### `Expression`

`Expression` wraps a `Vec<Item>` and provides:

- `new()`: creates an empty expression.
- `set(Vec<Item>)`: creates an expression from an existing sequence of items.
- `push(&Item)`: appends one item.
- `len()` and `is_empty()`: query the length and empty state.
- `get()`: accesses an element or slice safely and returns `None` on failure.
- `as_slice()`: accesses the complete slice.
- `display()`: converts the expression to a string of logical symbols.
- `Index` and `IndexMut`: reads or modifies elements and slices with `[]`.

An `Expression` **preserves order but does not validate syntax**. Both `A→B` and `¬→B` can be stored and displayed.

## Requirements

- A Rust toolchain with Rust 2024 edition support (Rust 1.85 or newer).
- Cargo, which is included with the standard Rust toolchain.

## Running the Project

From the project directory, run the demonstration currently contained in `src/main.rs`:

```bash
cargo run
```

Build and run the test targets:

```bash
cargo test --all-targets
```

The test command currently succeeds, but the project does not yet contain automated test cases.

## Usage Example

The following complete example demonstrates basic use of the current public API:

```rust
use p_Logic::m_Expression::Expression;
use p_Logic::m_Item::{Item, Letter, Prop};

fn main() -> Result<(), String> {
    let a = Prop::set(&Letter::from_char('A')?, None);
    let b1 = Prop::set(&Letter::from_char('B')?, Some(1));

    let expression = Expression::set(vec![
        Item::new_Atom(&a),
        Item::new_Arrow(),
        Item::new_Atom(&b1),
    ]);

    println!("{}", expression.display());
    Ok(())
}
```

Output:

```text
A→B_1
```

## Reading and Modifying Expressions

### Checked Access

```rust
let first = expression.get(0);       // Option<&Item>
let slice = expression.get(0..2);    // Option<&[Item]>
let all = expression.as_slice();     // &[Item]
```

Ranges use `start..end` and exclude `end`. `get()` returns `None` when an index or range is invalid.

### Indexing

```rust
let first = &expression[0];
let slice = &expression[0..2];
```

Indexing with `[]` follows standard Rust slice behavior and panics when out of bounds. Prefer `get()` when the position is uncertain.

### Appending and Replacing

```rust
let mut expression = Expression::new();
expression.push(&Item::new_Neg());
expression.push(&Item::new_Atom(&a));
expression[0] = Item::new_LeftB();
```

A range can also be replaced with contents of the same length:

```rust
let mut expression = Expression::set(vec![
    Item::new_Atom(&a),
    Item::Arrow,
    Item::new_Atom(&b1),
]);

expression[0..3].copy_from_slice(&[
    Item::new_Atom(&b1),
    Item::Arrow,
    Item::new_Atom(&a),
]);

assert_eq!(expression.display(), "B_1→A");
```

`copy_from_slice()` requires both slices to have the same length and panics otherwise. It does not insert or remove elements.

## Project Structure

```text
p_Logic/
├── Cargo.toml          # Package metadata and dependencies
├── Cargo.lock          # Cargo lockfile
├── src/
│   ├── lib.rs          # Core data types and interfaces
│   └── main.rs         # Demonstration of the current API
├── README.md           # 中文说明
├── README.en.md        # English documentation
└── P_Logic文档.md      # Early project notes
```

## Roadmap

The source comments outline the following development directions. None of them are available features yet:

- Parsing strings into `Expression` values.
- Checking well-formed formulas with `check_Formula()`.
- Conversion to Polish notation.
- Proof lines, references, and proof checking.

Interface names and behavior may change during early development.
