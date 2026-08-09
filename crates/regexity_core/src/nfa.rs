//! Compiler instruction identifiers. Generated matchers do not decode them.

/// Byte-range instruction in the compiler representation.
pub const PIKE_BYTE: u8 = 0;
/// Ordered branch instruction.
pub const PIKE_SPLIT: u8 = 1;
/// Positional assertion instruction.
pub const PIKE_LOOK: u8 = 2;
/// Accepting instruction.
pub const PIKE_MATCH: u8 = 3;
/// Capture-slot instruction.
pub const PIKE_SAVE: u8 = 4;
/// Start of input.
pub const LOOK_START: u8 = 0;
/// End of input.
pub const LOOK_END: u8 = 1;
/// Start of a line.
pub const LOOK_START_LINE: u8 = 2;
/// End of a line.
pub const LOOK_END_LINE: u8 = 3;
/// ASCII word boundary.
pub const LOOK_WORD_BOUNDARY: u8 = 4;
/// ASCII nonboundary.
pub const LOOK_NOT_WORD_BOUNDARY: u8 = 5;
/// Start of an ASCII word.
pub const LOOK_WORD_START: u8 = 6;
/// End of an ASCII word.
pub const LOOK_WORD_END: u8 = 7;
/// Start of a CRLF-delimited line.
pub const LOOK_START_LINE_CRLF: u8 = 8;
/// End of a CRLF-delimited line.
pub const LOOK_END_LINE_CRLF: u8 = 9;
/// Start of a line with a dialect-specific terminator set.
pub const LOOK_START_LINE_ANY: u8 = 10;
/// End of a line with a dialect-specific terminator set.
pub const LOOK_END_LINE_ANY: u8 = 11;
/// End of input or its final configured terminator.
pub const LOOK_END_Z: u8 = 12;
/// End of input or its final dialect-specific terminator.
pub const LOOK_END_Z_ANY: u8 = 13;
/// Rust Unicode word boundary.
pub const LOOK_UNICODE_WORD_BOUNDARY: u8 = 14;
/// Rust Unicode nonboundary.
pub const LOOK_NOT_UNICODE_WORD_BOUNDARY: u8 = 15;
/// Python word boundary.
pub const LOOK_WORD_BOUNDARY_PYTHON: u8 = 16;
/// Python nonboundary.
pub const LOOK_NOT_PYTHON_WORD_BOUNDARY: u8 = 17;
/// .NET word boundary.
pub const LOOK_WORD_BOUNDARY_DOTNET: u8 = 18;
/// .NET nonboundary.
pub const LOOK_NOT_DOTNET_WORD_BOUNDARY: u8 = 19;
/// Java word boundary.
pub const LOOK_WORD_BOUNDARY_JAVA: u8 = 20;
/// Java nonboundary.
pub const LOOK_NOT_JAVA_WORD_BOUNDARY: u8 = 21;
/// Start of a Rust Unicode word.
pub const LOOK_UNICODE_WORD_START: u8 = 22;
/// End of a Rust Unicode word.
pub const LOOK_UNICODE_WORD_END: u8 = 23;
/// Python ASCII nonboundary, excluding empty input.
pub const LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY: u8 = 24;
