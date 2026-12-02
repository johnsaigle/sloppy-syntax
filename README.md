# sloppy-syntax

Detect LLM cliches and AI-slop rhetorical patterns in text.

`sloppy-syntax` is a fast, rule-based CLI that scans text for recurring stylistic tics characteristic of LLM-generated prose and outputs structured JSON with matches, sentence context, and a weighted score.

## Installation

```bash
cargo install --git https://github.com/johnsaigle/sloppy-syntax
```

Or build from source:

```bash
git clone https://github.com/johnsaigle/sloppy-syntax
cd sloppy-syntax
cargo build --release
```

## Usage

```bash
# Analyze text from stdin
echo "it's not bad — it's good. and that's the whole point." | sloppy-syntax

# Analyze a file
sloppy-syntax --file essay.txt

# Analyze inline text
sloppy-syntax "The math is simple: no work, no progress."

# Pretty-print the JSON
sloppy-syntax --pretty --file essay.txt

# Disable specific patterns
sloppy-syntax --file essay.txt --disable no-chain,sit-with

# List all available patterns
sloppy-syntax --list-patterns
```

Inline, file, and stdin inputs are limited to 16 MiB. File inputs must be regular files rather than symbolic links.

## Output

The tool outputs JSON with this structure:

| Field | Description |
|---|---|
| `score` | 1–5 severity rating of cliche density |
| `matches` | Array of detected pattern hits with byte offsets, matched text, sentence context, and optional count badges |
| `stats` | Per-pattern counts and aggregate totals |
| `text_length` | Character count of the input text |
| `patterns_enabled` | Pattern IDs that were active |

## Score interpretation

The score is a density metric: weighted pattern hits per 100 words.

| Score | Density range | Meaning |
|---|---|---|
| 1 | 0 hits | Clean |
| 2 | 1–4 | Light |
| 3 | 5–9 | Moderate |
| 4 | 10–19 | Heavy |
| 5 | 20+ | Saturated |

## Detected patterns

| ID | Pattern | Weight |
|---|---|---|
| `no-chain` | "No X, no Y" chains | 3 |
| `no-sentence-chain` | "No X. No Y." sentence chains | 3 |
| `did-not-chain` | "Did not X, did not Y" chains | 3 |
| `dont-verb-it` | "Don't VERB it — VERB it" | 3 |
| `contrastive-negation` | "It's not X — it's Y" | 3 |
| `nothing-specific` | "Nothing here is specific to …" | 3 |
| `whole` | "That's the whole …" | 2 |
| `sit-with` | "Sit with that" | 2 |
| `already-know` | "You already know" | 2 |
| `is-the-entire` | "Is the entire …" | 2 |
| `the-entire-is` | "The entire … is" | 2 |
| `is-real` | "Is real … and / not" | 2 |
| `punchline` | "The punchline is" | 2 |
| `worth-naming` | "Worth naming" | 2 |
| `not-nothing` | "That's not nothing" | 2 |
| `meta-commentary` | "Here's the twist" | 2 |
| `math-is-simple` | "The math is simple" | 2 |
| `maintenance-love` | "Maintenance love" | 2 |
| `invisible-infrastructure` | "Invisible infrastructure" | 2 |
| `bottom-line-heading` | "The Bottom Line" heading | 2 |
| `em-dash-asides` | Repeated em-dash asides | 1 |
| `unicode-typography` | Polished Unicode punctuation and logical symbols | 1 |
| `alliteration` | Chain of three or more tightly grouped words with the same initial | 1 |
| `multiple-alliteration` | Two or more alliterative chains in one sentence | 4 |
| `sentence-final-obviously` | Sentence-final "obviously" | 1 |
| `real-burden` | "Real operational burden" | 1 |
| `narrower-claim` | "Narrower than that" | 2 |
| `worth-unpacking` | "Worth unpacking" | 2 |
| `byte-identical` | "Byte-identical" / "bit-exact" | 2 |
| `bold-emphasis` | Markdown bold emphasis | 1 |
| `stock-ai-role` | "AI assistant" / "pair programmer" | 1 |
| `ai-vocab` | AI vocabulary words | 1 |
| `not-just` | "Not just X, but Y" | 2 |
| `note-that` | "It's important to note" | 2 |
| `testament` | "Stands as a testament" | 2 |
| `crucial-role` | "Plays a crucial role" | 2 |
| `landscape` | "Ever-evolving landscape" | 2 |
| `vague-experts` | "Experts argue" | 2 |
| `despite-challenges` | "Despite these challenges" | 2 |
| `participle-tail` | Participle sentence tails | 2 |
| `promo` | Promotional boilerplate | 1 |
| `ai-leftovers` | Chatbot leftovers | 3 |
| `semicolon-in-sentence` | Semicolon in a sentence | 2 |
| `semicolon-and-emdash` | Semicolon + em-dash in sentence | 3 |
| `overloaded-asides` | Too many asides in one sentence | 8 |
| `is-the-whole` | "Is the whole …" | 2 |
| `performative-honesty` | Performative honesty ("I won't pretend", "Let's be honest") | 2 |
| `thats-the-part` | "That's the part …" | 2 |
| `the-only-i-trust` | "The only X I trust" | 2 |
| `take-my-word` | "Don't take my word for it" | 2 |
| `turns-out` | "Turns out …" | 2 |
| `fits-in-your-head` | "Fits in your head" / "it just works" / "zero config" | 2 |
| `colon-triple` | Colon into a triple | 2 |
| `x-is-dead` | "X is dead" / "long live X" | 2 |
| `thats-why-mattered` | "That's why X mattered" | 2 |
| `stranded-auxiliary` | Stranded auxiliary contrast ("The tool died; the data didn't.") | 2 |
| `not-but` | "Not X, but Y" | 2 |
| `stacked-questions` | Stacked rhetorical questions | 2 |
| `sentence-anaphora` | Repeated sentence openers | 3 |
| `echo-triad` | Echoing sentence runs | 3 |
| `machine-speed` | "Machine speed" | 2 |

## Library usage

```rust
use sloppy_syntax::{analyze, build_patterns};

let patterns = build_patterns();
let output = analyze("some text to check", &patterns, &[]);
println!("{}", output.score);
```

## Acknowledgments

This project was inspired by [Simon Willison's LLM cliche highlighter](https://tools.simonwillison.net/llm-cliche-highlighter) and [Sloppy Syntax](https://johnsaigle.com/posts/sloppy-syntax).
