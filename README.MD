# MiniCmd — Shell Syntax, Grammar & AST Specification

## 1. Architecture Overview

MiniCmd processes user input in two sequential stages before execution:

```text
Raw Input (&str)
   │
   ▼  tokenize()
Token Stream (Vec<Token>)
   │
   ▼  Parser::parse_command_list()
Abstract Syntax Tree (CommandList)
```

* **Lexer (`tokenize`):** Resolves quoting and escaping rules, strips unquoted whitespace, and emits a flat `Vec<Token>`.
* **Parser (`Parser`):** Consumes `Vec<Token>` via recursive descent and constructs a `CommandList` AST encoding operator precedence and execution order.

---

## 2. Formal Grammar (EBNF)

```ebnf
command_list   ::= ( and_or ( ";" | "&" ) )* [ and_or ]
and_or         ::= pipeline ( ( "&&" | "||" ) pipeline )*
pipeline       ::= simple_command ( "|" simple_command )*
simple_command ::= ( assignment | redirection | word )+
assignment     ::= IDENTIFIER "=" VALUE
redirection    ::= ( "<" | ">" | ">>" ) WORD
```

### Grammar Rules
* Empty or whitespace-only input is valid and produces `CommandList { items: [] }`.
* Inside `simple_command`, `assignment` tokens are recognized **only before** the first `program` word appears.
* A trailing `;` or `&` at the end of `command_list` is valid (e.g., `ls ;` or `sleep 5 &`).

---

## 3. Operator Precedence & Associativity

Listed from **highest** binding priority (grouped first) to **lowest**:

| Priority | Construct | Operators |
| :--- | :--- | :--- |
| **1 (Highest)** | Quoting & Escaping | `'...'`, `"..."`, `\` |
| **2** | Simple Command Elements | `NAME=VAL`, `<`, `>`, `>>` |
| **3** | Pipeline | `\|` |
| **4** | Logical Chain | `&&`, `\|\|` (equal precedence, left-to-right) |
| **5 (Lowest)** | List Separator | `;`, `&` (left-to-right) |

Because `|` binds tighter than `&&` and `||`, an expression like `cat a.txt | grep hi && wc -l` groups as `(cat a.txt | grep hi) && (wc -l)`.

---

## 4. Lexical Rules (`tokenize`)

### Whitespace & Word Boundaries
* Unquoted whitespace (`' '`, `'\t'`, `'\n'`) terminates the current word and is discarded.
* Structural operators (`|`, `||`, `&`, `&&`, `;`, `<`, `>`, `>>`) act as automatic token boundaries even without surrounding spaces (e.g., `ls|wc>out` emits 5 tokens).
* Adjacent quoted and unquoted segments merge into a single `Token::Word` (e.g., `FOO="hello world"` becomes `Token::Word("FOO=hello world")`, and `foo'bar'` becomes `Token::Word("foobar")`).

### Quoting & Escaping Modes

| Mode | Behavior |
| :--- | :--- |
| **Normal** | `\` escapes the next character literally (`\ `, `\|`, `\"`, `\\`, `\;`). A trailing `\` at the end of input raises a lexer error. |
| **Single Quotes (`'...'`)** | Every character inside—including `\`, `$`, `"`, spaces, and operators—is treated literally until the closing `'`. |
| **Double Quotes (`"..."`)** | Preserves spaces and operators literally. Backslash escapes `\"`, `\\`, and `\$`; any other `\x` preserves its backslash literally. |
| **Empty Quotes (`""` or `''`)** | Emits an explicit empty word `Token::Word("")` rather than being ignored. |

### Token Variants (`Token`)

| Lexeme | Variant | Role |
| :--- | :--- | :--- |
| Word text | `Token::Word(String)` | Assignments, program names, args, redirection targets |
| `\|` | `Token::Pipe` | Connects stdout of left command to stdin of right |
| `&&` | `Token::And` | Executes right pipeline if left exits with status `0` |
| `\|\|` | `Token::Or` | Executes right pipeline if left exits with non-zero status |
| `;` | `Token::Semicolon` | Separates sequential commands |
| `&` | `Token::Background` | Marks preceding `AndOr` command for background execution |
| `<` | `Token::InputRedirect` | Redirects stdin from a file |
| `>` | `Token::OutputRedirect` | Redirects stdout to a file (truncate/create) |
| `>>` | `Token::AppendRedirect` | Redirects stdout to a file (append/create) |

---

## 5. AST Definitions & Parsing Semantics

```rust
struct SimpleCommand {
    assignment: Vec<Assignment>,
    program: Option<String>,
    args: Vec<String>,
    redirections: Vec<Redirection>,
}

enum Redirection {
    Input { fd: Option<u32>, target: String },
    Output { fd: Option<u32>, target: String },
    Append { fd: Option<u32>, target: String },
    Duplicate { fd: Option<u32>, target: String },
}

struct Assignment {
    name: String,
    value: String,
}

struct Pipeline {
    commands: Vec<SimpleCommand>,
}

enum LogicalOperator {
    And,
    Or,
}

struct AndOr {
    first: Pipeline,
    rest: Vec<(LogicalOperator, Pipeline)>,
}

enum ListSeparator {
    Semicolon,
    Background,
}

struct ListItem {
    command: AndOr,
    separator: Option<ListSeparator>,
}

struct CommandList {
    items: Vec<ListItem>,
}
```

### Node Semantics
* **`SimpleCommand`:**
  * **Assignments:** Matched only while `program` is `None` and the word contains `=`. `name` must be non-empty, must not start with an ASCII digit (`0-9`), and may contain only ASCII alphanumeric characters or `_`. Splits on the **first** `=` only (`URL=https://a.com?x=1` yields `name = "URL"`, `value = "https://a.com?x=1"`). Words with `=` appearing *after* `program` (e.g., `echo FOO=bar`) are stored in `args`.
  * **Program & Args:** The first `Word` that is neither a leading assignment nor a redirection target sets `program = Some(word)`. Subsequent `Word` tokens are pushed into `args`.
  * **Redirections:** Consumes `<`, `>`, or `>>` along with the immediately following `Word` (`target`). Can appear anywhere inside the simple command (`> out.txt echo hi`) and is stored in left-to-right appearance order so later redirections on the same stream override earlier ones during execution.
  * **Program-less Commands:** Standalone assignments (`FOO=1 BAR=2`) and standalone redirections (`> out.txt`) are valid with `program: None`.
* **`Pipeline`:** Groups one or more `SimpleCommand` nodes separated by `|`. Commands without pipes are wrapped as single-element pipelines.
* **`AndOr`:** Stores the initial `Pipeline` in `first` and each `(LogicalOperator, Pipeline)` pair in `rest` for left-to-right short-circuit evaluation.
* **`CommandList` & `ListItem`:** Top-level AST root pairing each `AndOr` command with its optional trailing separator (`Some(Semicolon)`, `Some(Background)`, or `None`).

---

## 6. Examples: Supported vs. Rejected Inputs

### Valid Inputs
```bash
ls -la
FOO=bar BAZ="hello world" ./app --flag=1 arg2
< input.txt grep "pattern" >> output.txt
cat file.txt | grep "error" | wc -l
mkdir build && cd build || echo "failed"
sleep 10 & ls ; pwd;
```

### Rejected Inputs & Error Conditions

| Input Example | Error Stage | Reason |
| :--- | :--- | :--- |
| `echo "hello` | Lexer | Unclosed double or single quote |
| `echo hello\` | Lexer | Trailing backslash at end of input |
| `\| ls`, `ls \|`, `ls \| \| wc` | Parser | Missing command before, after, or between `\|` |
| `&& pwd`, `ls &&`, `ls && \|\| pwd` | Parser | Missing pipeline before, after, or between `&&` / `\|\|` |
| `; ls`, `& ls`, `ls ;; pwd`, `ls & ;` | Parser | Leading or consecutive list separators |
| `cat <`, `echo hi > \| wc`, `ls > ;` | Parser | Missing filename (`Token::Word`) after redirection operator |

---

## 7. Reserved AST Fields & Future Extensions

* **File Descriptor Redirections (`2>`, `2>>`, `2>&1`):** `Redirection` already includes `fd: Option<u32>` (currently populated as `None`) and `Redirection::Duplicate` for future lexer/parser support.
* **Shell Expansions:** Environment variable expansion (`$VAR`, `${VAR}`), command substitution (`$(...)`), tilde expansion (`~`), and globbing (`*`, `?`).
* **Compound Commands & Comments:** Subshells `(...)`, brace groups `{ ...; }`, heredocs (`<<`), control structures (`if`, `while`, `for`), and `#` comments.