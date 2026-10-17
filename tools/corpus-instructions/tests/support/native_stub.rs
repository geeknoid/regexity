pub mod dialect {
    pub enum Dialect {
        Rust,
    }
}

#[derive(Clone, Copy, Debug)]
pub enum CompileErrorKind {
    Options,
    Parse,
    Unsupported,
}

pub struct CompileError {
    kind: CompileErrorKind,
}

impl CompileError {
    pub fn kind(&self) -> CompileErrorKind {
        self.kind
    }
    pub fn message(&self) -> &str {
        "native boundary rejection: exact reason"
    }
    pub fn pos(&self) -> Option<usize> {
        None
    }
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

pub enum RegexOperation {
    Count,
    Find,
}

pub struct Backends {
    pub chosen: &'static str,
}

pub struct Plans {
    pub count: &'static str,
}

pub struct Operation {
    pub backends: Backends,
    pub plan: &'static str,
}

pub struct Operations;

impl Operations {
    pub fn get(&self, _: RegexOperation) -> Operation {
        Operation {
            backends: Backends { chosen: "test" },
            plan: "test",
        }
    }
}

pub struct Facts {
    pub plans: Plans,
    pub operations: Operations,
    pub backends: Backends,
}

pub struct RegexBuilder {
    pattern: String,
}

impl RegexBuilder {
    pub fn new(_: &str, pattern: &str) -> Self {
        Self {
            pattern: pattern.into(),
        }
    }
    pub fn dialect(self, _: dialect::Dialect) -> Self {
        self
    }
    pub fn build_reporting(&self) -> Result<(String, Facts), CompileError> {
        for (marker, kind) in [
            ("UNSUPPORTED", CompileErrorKind::Unsupported),
            ("PARSE", CompileErrorKind::Parse),
            ("OPTIONS", CompileErrorKind::Options),
        ] {
            if self.pattern.contains(marker) {
                return Err(CompileError { kind });
            }
        }
        Ok((
            "compile_error!(\"NATIVE_EMISSION_MUST_COMPILE\");".into(),
            Facts {
                plans: Plans { count: "test" },
                operations: Operations,
                backends: Backends { chosen: "test" },
            },
        ))
    }
}
