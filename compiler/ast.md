# OriginPM — Abstract Syntax Tree (AST) Schema Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

This document establishes the programmatic structural layout of Abstract Syntax Tree (AST) nodes emitted by the OriginPM parser. All AST representations use a structured JSON format to assist IDE highlighters, compiler backends, and AI refactoring agents.

---

## 1. Unified Node Base Contract

Every node in the AST complies with the standard Base Contract, ensuring absolute traceability back to original `.opm` source files:

```json
{
  "type": "string",
  "location": {
    "file": "string",
    "line": "integer",
    "column": "integer",
    "span_length": "integer"
  }
}
```

---

## 2. AST Node Schemas

### A. Source File Node (`SourceFileNode`)
Represents the root parsing entry point of a single `.opm` file:

```json
{
  "type": "SourceFile",
  "module": {
    "type": "ModuleDeclaration",
    "path": ["Examples", "Fibonacci"]
  },
  "imports": [
    {
      "type": "ImportDeclaration",
      "path": ["Std", "Io"],
      "version": "1.0.0",
      "capabilities": ["disk_read"]
    }
  ],
  "declarations": []
}
```

### B. Type Declaration Node (`TypeDeclarationNode`)
Represents nominal structures and tagged unions:

```json
{
  "type": "TypeDeclaration",
  "name": "DatabaseConfig",
  "is_public": true,
  "generic_params": [],
  "fields": [
    {
      "type": "StructField",
      "name": "port",
      "signature": { "type": "NamedType", "name": "Int" }
    }
  ],
  "union_variants": []
}
```

### C. Function Declaration Node (`FunctionDeclarationNode`)
Represents functional execution blocks:

```json
{
  "type": "FunctionDeclaration",
  "name": "generateFibonacci",
  "is_public": true,
  "is_async": false,
  "generic_params": [],
  "parameters": [
    {
      "name": "maxValue",
      "is_reference": false,
      "is_mutable": false,
      "signature": { "type": "NamedType", "name": "Int" }
    }
  ],
  "return_type": { "type": "GenericType", "name": "List", "args": [{ "type": "NamedType", "name": "Int" }] },
  "body": []
}
```

### D. Let Binding Statement Node (`LetBindingNode`)
Represents local immutable or mutable variables:

```json
{
  "type": "LetBinding",
  "name": "sequence",
  "is_mutable": false,
  "type_annotation": null,
  "initializer": {
    "type": "ArrayLiteral",
    "elements": [
      { "type": "Literal", "value_type": "Int", "value": "0" },
      { "type": "Literal", "value_type": "Int", "value": "1" }
    ]
  }
}
```

### E. Match Statement Node (`MatchStatementNode`)
Represents control flow pattern matching:

```json
{
  "type": "MatchStatement",
  "discriminant": {
    "type": "Identifier",
    "name": "status"
  },
  "cases": [
    {
      "type": "MatchCase",
      "pattern": {
        "type": "TaggedPattern",
        "variant_name": "Active",
        "bindings": ["id"]
      },
      "body": []
    }
  ]
}
```

### F. Binary Expression Node (`BinaryExpressionNode`)
Represents binary operators (arithmetic, comparison, logical):

```json
{
  "type": "BinaryExpression",
  "operator": "and",
  "left": {
    "type": "BinaryExpression",
    "operator": ">",
    "left": { "type": "Identifier", "name": "count" },
    "right": { "type": "Literal", "value_type": "Int", "value": "0" }
  },
  "right": {
    "type": "BinaryExpression",
    "operator": "==",
    "left": { "type": "Identifier", "name": "isReady" },
    "right": { "type": "Literal", "value_type": "Bool", "value": "True" }
  }
}
```
