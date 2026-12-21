**[Open the P_Logic practice app](https://zzzagreus.github.io/p_Logic/)**

<video src="docs/assets/P_Logic-intro.mp4" controls width="800" preload="metadata"></video>

# P_Logic

**English | [简体中文](README.md)**

P_Logic is a propositional logic kernel written in Rust. It covers the foundational pipeline from linear symbols and well-formed formulas to proof checking, using the generic recursive `Parts` structure for formula trees, rules, and proofs.

> The project is still at an early stage. Proof checking supports axioms, formula-premise rules such as MP, and recursive subproof discharge. Complex backtracking for multiple hypothesis candidates is still under development.
>
> Current version: **1.0.0**. Next update direction: **visual design**.

## Development Notes

This project is led by the project author and developed with assistance from **Kimi K3.1Pro**. AI handles repetitive code and code whose pattern has already appeared in the project. **All core function workflows are implemented by the project author.** Functions or independent blocks written entirely by AI are marked `Written by K3.1Pro`.

## Current Features

- Represent proposition letters, optional subscripts, negation, implication, and parentheses.
- Construct, randomly generate, read, modify, and display ordered `Expression` values.
- Parse expression text with `from_String()`.
- Validate well-formed formulas with `check_Formula()`, producing linear and tree representations together.
- Read, zip, expand, measure, and match generic recursive `Parts` structures.
- Parse TXT rule libraries containing axioms, formula premises, and recursive subrules.
- Resolve previous-line and rule-ID references in Proof / Line text.
- Match premises with a shared binding table, substitute patterns, and verify conclusions.
- Check proofs using axioms and rules with formula premises.

## Module Structure

```text
m_Item      —— Letter / Prop / Item
m_Parts     —— Part / Parts; generic recursion without grammar knowledge
m_Formula   —— Expression / Formula / check_Layer / check_Formula
m_Proof     —— Rule libraries, Proof / Line, binding, substitution, and checking
```

Dependencies remain one-directional:

```text
m_Item ← m_Parts ← m_Formula ← m_Proof
```

Common imports:

```rust
use p_Logic::m_Formula::Expression;
use p_Logic::m_Parts::{Part, Parts};
use p_Logic::m_Proof::{check_Proof, parse_Rule_Library, Proof};
```

## Requirements

- Rust 1.85 or newer with Rust 2024 edition support.
- Cargo.
- Current third-party dependency: `rand = "0.9"` for random expression generation.

## Build and Run

```bash
cargo run
cargo test --all-targets
```

Behavioral verification currently lives primarily in examples and assertions in `src/main.rs`. `cargo test` builds and runs the test targets; standalone Rust unit tests are still to be added.

## Frontend

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd frontend
npm ci
npm run wasm
npm run dev
```

Open `http://127.0.0.1:8000/`. React frontend assets in `frontend/public/assets` include the supplied textbook, 23 exercises, and 24 rules. Drafts use sessionStorage; completed proofs and completion marks use localStorage.

## Expressions and Formulas

`Expression` wraps an ordered `Vec<Item>` and does not guarantee validity by itself. Use `check_Formula()` to validate a formula.

```rust
use p_Logic::m_Formula::Expression;

fn main() -> Result<(), String> {
    let expression = Expression::from_String(&"¬(p→q)".to_string())?;
    let formula = expression.check_Formula()?;

    assert_eq!(formula.display(), "¬(p→q)");
    let tree = formula.to_Parts();
    assert!(tree.len() > 0);
    Ok(())
}
```

A `Formula` privately stores:

```text
expr: Expression  —— surface linear form
tree: Parts       —— validated tree structure
```

Read-only `Deref` exposes operations such as `len/get/as_slice/display/Index`. `DerefMut` is not implemented. `to_Parts()` returns an independent clone of the stored tree.

Valid examples:

```text
p
¬p
p→q
((p→q)→r)
¬(p→q)
```

Invalid examples:

```text
an empty string
(¬p
¬p)
C(¬p)
(p)
()
AB
```

## Core Design: One Parts Structure for WFFs, Rules, and Proofs

`Parts` is the project's shared **ordered recursive container**. It describes only leaves and nested groups, without knowing formula grammar:

```text
Part_as_Item(Item)   —— a leaf: Atom, ¬, →, and other symbols
Part_as_Parts(Parts) —— a node containing another Parts sequence
```

This lets formula trees, rule patterns, and proof lines share one tree representation instead of inventing separate tree types. Detailed operations can be covered later; this section focuses only on shape.

### A WFF is a Parts tree

```text
Formula: A→(B→A)

Parts
├── Part_as_Item(Atom(A))
├── Part_as_Item(Arrow)
└── Part_as_Parts(Parts)
    ├── Part_as_Item(Atom(B))
    ├── Part_as_Item(Arrow)
    └── Part_as_Item(Atom(A))
```

`Expression` stores the linear surface form. After `check_Formula`, `Formula` stores both the linear form and this tree.

### A Rule is still Parts

Consider MP:

```text
A→B, A ⊢ B
```

It is arranged as a premise box plus a conclusion:

```text
Parts
├── Part_as_Parts(premise-box Parts)
│   ├── Part_as_Parts(Parts for A→B)
│   └── Part_as_Parts(Parts for A)
└── Part_as_Parts(Parts for B)
```

A subrule simply replaces a premise with another nested premise-box/conclusion pair, so the same representation recurses naturally. Only discharged hypotheses appear in the pattern; Γ needs no separate structure.

### A Proof is Parts too

A proof is an ordered sequence of lines, each containing a body and a citation:

```text
p→q
p
q | 1,2,MP
```

Structurally:

```text
Proof Parts
├── Part_as_Parts(Line 1: body p→q + empty citation)
├── Part_as_Parts(Line 2: body p + empty citation)
└── Part_as_Parts(Line 3: body q + citation Parts[premise sequence, MP rule])
```

Bodies are Parts of validated formulas, the premise sequence contains formula trees, and the terminal rule is also Parts.

**The representation is unified; grammar boundaries remain.** `check_Formula`, `check_Rule`, and `check_Proof` still validate formulas, rules, and derivations separately. `Parts` itself knows none of their grammars.

## Rule Library

A single TXT document is the source of truth. Entries start with `[ID]` and are separated by blank lines:

```text
[MP]
A, A→B ⊢ B

[Ax1]
⊢ A→(B→A)

[→I]
(A ⊢ B) ⊢ A→B
```

Rule syntax:

```text
rule     = premise1, premise2, ... ⊢ conclusion
premise  = formula | (subrule)
axiom    = ⊢ formula
```

Parse a library with:

```rust
let library = parse_Rule_Library(rule_text)?;
```

Every formula passes through `from_String + check_Formula`, and every rule is checked by `check_Rule`. Arbitrarily nested subrules can be stored in the library.

## Proof Text and Checking

Text conventions:

- Newlines separate proof lines.
- `|` separates a body from its citation.
- English commas separate citation entries.
- Line numbers start at `1` and must refer to earlier lines.
- A line without a citation is treated as a premise.

An MP proof:

```text
p
p→q
q | 1,2,MP
```

Complete checking example:

```rust
use p_Logic::m_Proof::{check_Proof, parse_Rule_Library, Proof};

fn main() -> Result<(), String> {
    let library = parse_Rule_Library("[MP]\nA, A→B ⊢ B")?;
    let proof = Proof::from_String("p\np→q\nq | 1,2,MP", &library)?;
    check_Proof(&proof)?;
    Ok(())
}
```

Checking performs the following steps:

1. Resolve previous-line and rule-ID references.
2. Validate bodies, cited premises, and rule formulas.
3. Create a fresh binding table for each line and check premises in order.
4. Require repeated occurrences of a variable to have consistent bindings.
5. Apply `substitute` to the conclusion pattern and compare it with the body using `==`.
6. For an empty-premise axiom, establish bindings from the conclusion pattern and body before substitution.

Failures are returned through `Result`; proof parsing and checking errors include line numbers.

## Current Limits and Future Work

- Subproofs support recursive reference expansion, segment rechecking, and Γ removal; complex backtracking across multiple hypotheses and candidates remains under development.
- Derivation-segment citations and Γ contexts are not implemented.
- Cross-chapter reference visibility is not defined.
- Controlled theorem-library management and automatic insertion after proof validation are not implemented.
- Conversion to Polish notation is not implemented.
- A detailed `first_mismatch` diagnostic interface is not implemented.

Names and behavior may still change during early development.

## Project Structure

```text
p_Logic/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs          # Modules and core implementation
│   └── main.rs         # Examples and behavioral assertions
├── frontend/
│   ├── public/assets/  # Textbook, exercises, and rule library
│   ├── public/pkg/     # Automatically synchronized WASM files
│   └── src/            # React frontend source
├── README.md           # 中文说明
├── README.en.md        # English documentation
└── P_Logic文档.md      # Synchronized with the Chinese README
```
