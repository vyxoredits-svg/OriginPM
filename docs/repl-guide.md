# OriginPM REPL Guide

OriginPM features an interactive Multiline REPL (Read-Eval-Print Loop) for testing code on-the-fly.

---

## 1. Starting the REPL

Launch the REPL by running the compiler binary without arguments:

```bash
cargo run --bin originpm-compiler
```

Output:
```text
==================================================
       OriginPM Interactive REPL (±) v0.1.0       
==================================================
Type :help for commands, empty line to evaluate.

opm> 
```

---

## 2. REPL Commands

You can control the REPL environment using special commands:

* **`:help`**: Displays available commands.
* **`:exit`**: Exits the REPL session.
* **`:env`**: Lists all active variable bindings and types in the current scope.
* **`:reset`**: Clears the active environment scope.
* **`:ast`**: Toggles showing the AST representation of evaluated expressions.
* **`:tokens`**: Toggles showing the token stream.
* **`:load <file>`**: Loads and executes an external `.opm` file in the current session.
