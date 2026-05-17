use serde::Serialize;

/// Represents a precise 1-indexed cursor position inside a source code file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Position {
    /// Absolute byte offset from the start of the file.
    pub offset: usize,
    /// 1-indexed line number.
    pub line: usize,
    /// 1-indexed character column offset on the line.
    pub column: usize,
}

impl Position {
    /// Creates a new Position marker.
    pub fn new(offset: usize, line: usize, column: usize) -> Self {
        Self { offset, line, column }
    }
}

/// Represents a bounded range of text inside a source file, defined by a start and end Position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Span {
    /// Starting character Position (inclusive).
    pub start: Position,
    /// Ending character Position (exclusive).
    pub end: Position,
}

impl Span {
    /// Creates a new Span spanning between two positions.
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }

    /// Creates a single character width Span at a given Position.
    pub fn character(pos: Position) -> Self {
        let mut end = pos;
        end.offset += 1;
        end.column += 1;
        Self { start: pos, end }
    }

    /// Extends this span to cover the range up to the end of another span.
    pub fn union(self, other: Span) -> Self {
        Self {
            start: if self.start.offset < other.start.offset { self.start } else { other.start },
            end: if self.end.offset > other.end.offset { self.end } else { other.end },
        }
    }
}
