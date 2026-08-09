// Shared option model for the `regexity_differential_tests` suite. Included verbatim by both
// `build.rs` (to drive `RegexBuilder` / emit `regex!` invocations) and
// `src/lib.rs` (to drive the `regex`-crate oracle and decide which front-ends
// are expressible).

/// The full set of compile-time options a case can request. Mirrors the
/// `RegexBuilder` surface so a single value drives all three front-ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Opts {
    pub unicode: bool,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub ignore_whitespace: bool,
    pub swap_greed: bool,
    pub crlf: bool,
    pub right_to_left: bool,
    pub ecma_script: bool,
    pub octal: bool,
    pub line_terminator: Option<u8>,
    /// Match `&[u8]` haystacks instead of `&str`. Forces Unicode off, and makes
    /// the generated type implement `regexity::bytes::Regex`, so a case with
    /// this set is snapshotted and oracled by a different pair of functions
    /// (`bsnap` / `byte_oracle_snap`) from every other case.
    pub bytes: bool,
    /// The regex dialect name, as accepted by `Dialect::from_name`.
    ///
    /// The corpus predates dialects and deliberately covers every construct
    /// regexity can compile, including backreferences, lookaround, atomic
    /// groups and conditionals, so it defaults to the most permissive dialect
    /// rather than to the library default. Per-dialect behaviour is covered by
    /// dedicated tests instead.
    pub dialect: &'static str,
}

#[allow(
    dead_code,
    clippy::allow_attributes,
    reason = "this file is `include!`d into both the test lib and `build.rs`, and \
              each target uses a different subset of these helpers"
)]
impl Opts {
    /// Default options: Unicode on, everything else off.
    pub const DEFAULT: Opts = Opts {
        unicode: true,
        case_insensitive: false,
        multi_line: false,
        dot_matches_new_line: false,
        ignore_whitespace: false,
        swap_greed: false,
        crlf: false,
        right_to_left: false,
        ecma_script: false,
        octal: false,
        line_terminator: None,
        bytes: false,
        dialect: "DotNet",
    };

    pub const fn dialect(mut self, name: &'static str) -> Self {
        self.dialect = name;
        self
    }

    pub const fn ci(mut self) -> Self {
        self.case_insensitive = true;
        self
    }
    pub const fn ml(mut self) -> Self {
        self.multi_line = true;
        self
    }
    pub const fn dot_nl(mut self) -> Self {
        self.dot_matches_new_line = true;
        self
    }
    pub const fn ignore_ws(mut self) -> Self {
        self.ignore_whitespace = true;
        self
    }
    pub const fn swap_greed(mut self) -> Self {
        self.swap_greed = true;
        self
    }
    pub const fn crlf(mut self) -> Self {
        self.crlf = true;
        self
    }
    pub const fn rtl(mut self) -> Self {
        self.right_to_left = true;
        self
    }
    pub const fn ecma(mut self) -> Self {
        self.ecma_script = true;
        self
    }
    pub const fn octal(mut self) -> Self {
        self.octal = true;
        self
    }
    pub const fn ascii(mut self) -> Self {
        self.unicode = false;
        self
    }
    /// Byte mode. Unicode is forced off, since a byte haystack has no code
    /// points to test.
    pub const fn bytes(mut self) -> Self {
        self.bytes = true;
        self.unicode = false;
        self
    }
    pub const fn line_term(mut self, b: u8) -> Self {
        self.line_terminator = Some(b);
        self
    }

    /// The `regex!` macro cannot express a custom line terminator (there is no
    /// flag for it); every other option has a flag or an inline equivalent.
    pub const fn macro_expressible(&self) -> bool {
        self.line_terminator.is_none()
    }

    /// The `regex` crate cannot express right-to-left or ECMAScript mode, so no
    /// oracle exists for those (regardless of whether the pattern itself builds).
    pub const fn oracle_possible(&self) -> bool {
        !self.right_to_left && !self.ecma_script
    }
}
