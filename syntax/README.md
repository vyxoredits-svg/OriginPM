# OriginPM Syntax Domain Specifier

This directory contains the detailed syntactic grammars, tokenizers, and lexical rules of OriginPM, built strictly upon CorePM `SYNTAX.md` guidelines.

## Specifications

* **[Formal Grammar Specification (EBNF)](file:///c:/Users/Yasin/Downloads/Origin±/syntax/grammar.md)** — Detailed EBNF rules, visual indentation block handling, and token definitions.
* **Lexer Specification:** Complete listing of keyword tokens (`let`, `mut`, `function`, `type`, `match`, etc.) and identifier regular expressions.
* **Operator Precedence Matrix:** Mathematical operator bounds, priority hierarchies (multiplications over additions), and logical execution rules.

## Core Rules

1. Visual indentation defines logical boundaries. Tab spacing is explicitly rejected.
2. Trailing colons (`:`) must initiate indentation scopes.
3. Block comments are prohibited; only single-line comments (`#`) are parsed.
