use crate::external::Engine;
use std::fmt;
/// Identifies the engine that checks a dialect, or explains why none does.
///
/// Failure reports distinguish `fancy-regex`, a stand-in for PCRE, from the
/// modelled engine itself. The right-to-left pool has no external oracle.
/// `tests/oracle_provenance.rs` checks [`oracle_for`] against every dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oracle {
    /// The modelled engine itself, driven as a subprocess. The strongest
    /// evidence available: the thing the dialect claims to model is the thing
    /// answering.
    Subprocess(Engine),
    /// A Rust crate linked into the test binary which *is* the modelled engine
    /// -- `regex` for `Dialect::Rust` and
    /// `Dialect::Go`, both of which are RE2 semantics.
    InProcess(&'static str),
    /// A Rust crate standing in for an engine that is not linked, with a note on
    /// what the substitution costs.
    StandIn {
        /// The crate actually answering.
        crate_name: &'static str,
        /// What it is standing in for, and where the two may part company.
        why: &'static str,
    },
    /// Nothing external, with a note on why not.
    Unoracled {
        /// Why no oracle exists, and what is checked in its place.
        why: &'static str,
    },
}

impl fmt::Display for Oracle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subprocess(engine) => {
                write!(f, "oracle={} (the engine itself)", engine.program())
            }
            Self::InProcess(krate) => write!(f, "oracle={krate} crate"),
            Self::StandIn { crate_name, why } => {
                write!(f, "oracle={crate_name}, a stand-in: {why}")
            }
            Self::Unoracled { why } => write!(f, "no external oracle: {why}"),
        }
    }
}

/// The provenance of a dialect's differential oracle, or `None` for a dialect
/// name that has none declared.
///
/// Keyed on the `Debug` name rather than on `Dialect` itself, because
/// [`Case::dialect`](crate::Case::dialect) is a `&'static str` -- the library
/// deliberately keeps its dependency on the compiler crate out of the non-test
/// build. `tests/oracle_provenance.rs` closes that gap with an exhaustive match
/// over the real enum.
#[must_use]
pub fn oracle_for(dialect: &str) -> Option<Oracle> {
    Some(match dialect {
        // RE2 semantics, and `regex` is RE2. Go is spelled separately in the
        // dialect table for intent, but compiles to the same profile.
        "Rust" | "Go" => Oracle::InProcess("regex"),
        // The one stand-in. `pcre2-sys` needs a C toolchain in every CI image
        // and on every contributor's machine, which is a heavier dependency than
        // this pool is worth; `fancy-regex` parses and backtracks over the same
        // constructs. Where they can differ is exactly where PCRE is peculiar:
        // possessive quantifiers, conditionals, and the empty-loop and
        // backtracking-limit conventions. A disagreement here is therefore a
        // question, not a verdict -- read it as "regexity and `fancy-regex`
        // differ", never as "PCRE says otherwise".
        "Pcre" => Oracle::StandIn {
            crate_name: "fancy-regex",
            why: "a Rust backtracker, not PCRE; possessive quantifiers, conditionals and \
                  empty-loop conventions are where the two may legitimately part company",
        },
        "JavaScript" => Oracle::Subprocess(Engine::Node),
        "Python" => Oracle::Subprocess(Engine::Python),
        "DotNet" => Oracle::Subprocess(Engine::DotNet),
        "Java" => Oracle::Subprocess(Engine::Java),
        _ => return None,
    })
}

/// The right-to-left pool's provenance, which no dialect name can express.
///
/// The pool is compiled in `Dialect::DotNet`, whose forward
/// cases *are* oracled by .NET, but the .NET driver is forward-only.
pub const RTL_ORACLE: Oracle = Oracle::Unoracled {
    why: "neither `regex` nor `fancy-regex` has a right-to-left mode and the .NET driver is \
          forward-only, so reduce parity is the whole check",
};

/// The byte pool's provenance: `regex::bytes::Regex`, the same engine the
/// `Rust` dialect is compared against, over `&[u8]` instead of `&str`.
pub const BYTE_ORACLE: Oracle = Oracle::InProcess("regex::bytes");
