# OriginPM — EBNF & Lexical Grammar Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

This document establishes the formal **EBNF (Extended Backus-Naur Form)** syntax rules and lexical token guidelines for the OriginPM compiler frontend, supporting deterministic, zero-ambiguity parsing.

---

## 1. Lexical Token Definitions

Lexical analysis scans `.opm` UTF-8 source files into standard token streams. The following EBNF rules govern lexical tokens:

```ebnf
(* Whitespace & Comments *)
Whitespace      = " " | "\t" ;
LineComment     = "#" , { Character } , "\n" ;

(* Identifiers *)
PascalCase      = UpperCaseChar , { AlphaNumeric } ;
camelCase       = LowerCaseChar , { AlphaNumeric } ;
UpperSnakeCase  = UpperCaseChar , { UpperCaseChar | "_" | Digit } ;

Identifier      = PascalCase | camelCase | UpperSnakeCase ;

(* Numerics *)
Digit           = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
IntegerLiteral  = [ "-" ] , Digit , { Digit } ;
FloatLiteral    = [ "-" ] , Digit , { Digit } , "." , Digit , { Digit } ;

(* Strings and Characters *)
Character       = ? Any Unicode Scalar Character ? ;
StringLiteral   = '"' , { Character - '"' } , '"' ;
CharLiteral     = "'" , Character , "'" ;

(* Keywords *)
Keyword         = "let" | "mut" | "pub" | "function" | "type" | "module" 
                | "import" | "if" | "else" | "while" | "break" | "continue" 
                | "return" | "match" | "spawn" | "async" | "await" 
                | "and" | "or" | "not" ;
```

---

## 2. Syntactic Grammar Rules (EBNF)

Visual blocks in OriginPM are defined by a trailing colon (`:`) followed by an indentation boundary (strictly enforced at 4 spaces).

```ebnf
(* Root AST Structure *)
SourceFile         = ModuleDeclaration , { ImportDeclaration } , { TopLevelDecl } ;

ModuleDeclaration  = "module" , ModulePath , NewLine ;
ModulePath         = PascalCase , { "." , PascalCase } ;

ImportDeclaration  = "import" , ModulePath , [ ":" , NewLine , IndentBlock ] , NewLine ;
IndentBlock        = Indent , CapabilityBlock , Outdent ;
CapabilityBlock    = "version" , ":" , StringLiteral , NewLine ,
                     "capabilities" , ":" , "[" , [ Identifier , { "," , Identifier } ] , "]" ;

(* Top Level Declarations *)
TopLevelDecl       = FunctionDecl | TypeDecl ;

(* Nominal Type Declarations *)
TypeDecl           = [ "pub" ] , "type" , PascalCase , [ GenericParams ] , ":" , NewLine , 
                     Indent , { TypeField | TaggedUnionField } , Outdent ;
TypeField          = camelCase , ":" , TypeSignature , NewLine ;
TaggedUnionField   = PascalCase , [ "(" , [ ParameterList ] , ")" ] , NewLine ;

(* Function Declarations *)
FunctionDecl       = [ "pub" ] , [ "async" ] , "function" , FunctionName , [ GenericParams ] , 
                     "(" , [ ParameterList ] , ")" , [ "->" , TypeSignature ] , ":" , NewLine ,
                     Indent , StatementBlock , Outdent ;
FunctionName       = camelCase | ( PascalCase , "." , camelCase ) ;
ParameterList      = Parameter , { "," , Parameter } ;
Parameter          = camelCase , ":" , [ "ref" ] , [ "mut" ] , TypeSignature ;

(* Type Signatures *)
TypeSignature      = Identifier | GenericType | ReferenceType ;
GenericType        = Identifier , "[" , TypeSignature , { "," , TypeSignature } , "]" ;
ReferenceType      = "ref" , [ "mut" ] , TypeSignature ;

(* Statements *)
StatementBlock     = { Statement } ;
Statement          = SimpleStatement , NewLine 
                   | IfStatement 
                   | WhileStatement 
                   | MatchStatement ;

SimpleStatement    = LetBinding | Assignment | ReturnStatement | Expression ;

LetBinding         = "let" , [ "mut" ] , camelCase , [ ":" , TypeSignature ] , "=" , Expression ;
Assignment         = Expression , "=" , Expression ;
ReturnStatement    = "return" , [ Expression ] ;

(* Control Flow *)
IfStatement        = "if" , Expression , ":" , NewLine ,
                     Indent , StatementBlock , Outdent ,
                     { "else if" , Expression , ":" , NewLine , Indent , StatementBlock , Outdent } ,
                     [ "else" , ":" , NewLine , Indent , StatementBlock , Outdent ] ;

WhileStatement     = "while" , Expression , ":" , NewLine ,
                     Indent , StatementBlock , Outdent ;

MatchStatement     = "match" , Expression , ":" , NewLine ,
                     Indent , { MatchCase } , Outdent ;
MatchCase          = MatchPattern , ":" , NewLine ,
                     Indent , StatementBlock , Outdent ;
MatchPattern       = Identifier | TaggedPattern ;
TaggedPattern      = PascalCase , [ "(" , [ Identifier , { "," , Identifier } ] , ")" ] ;

(* Expressions *)
Expression         = LogicalExpr ;
LogicalExpr        = ComparisonExpr , { ( "and" | "or" ) , ComparisonExpr } ;
ComparisonExpr     = AdditiveExpr , [ ( "==" | "!=" | "<" | ">" | "<=" | ">=" ) , AdditiveExpr ] ;
AdditiveExpr       = MultiplicativeExpr , { ( "+" | "-" ) , MultiplicativeExpr } ;
MultiplicativeExpr = UnaryExpr , { ( "*" | "/" | "%" ) , UnaryExpr } ;
UnaryExpr          = [ "not" | "-" ] , PrimaryExpr ;
PrimaryExpr        = Literal | Identifier | CallExpr | IndexExpr | "(" , Expression , ")" ;

CallExpr           = PrimaryExpr , "(" , [ ArgumentList ] , ")" ;
ArgumentList       = Argument , { "," , Argument } ;
Argument           = [ camelCase , ":" ] , Expression ; (* Named parameters *)

IndexExpr          = PrimaryExpr , "[" , Expression , "]" ;

Literal            = IntegerLiteral | FloatLiteral | StringLiteral | CharLiteral | "True" | "False" ;
```

---

## 3. Visual Indentation Block Enforcements

Because indentation is semantically bound, the lexical analyzer yields virtual tokens to mark block state transitions:

* **`INDENT`:** Yielded when the active line's leading space count exceeds the active scope stack depth by exactly **4 spaces**.
* **`OUTDENT`:** Yielded when the active line's leading space count drops back to match a previous scope stack marker.
* **Mixed Spacing Rejection:** The compiler flags tab characters (`\t`) with error `OPM1003` inside visual spacing boundaries, guaranteeing layout consistency.
