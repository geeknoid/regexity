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

pub struct CompileError;

impl CompileError {
    pub fn kind(&self) -> CompileErrorKind {
        CompileErrorKind::Unsupported
    }
    pub fn message(&self) -> &str {
        "test boundary"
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

pub struct RegexBuilder;

impl RegexBuilder {
    pub fn new(_: &str, _: &str) -> Self {
        Self
    }
    pub fn dialect(self, _: dialect::Dialect) -> Self {
        self
    }
    pub fn build_reporting(&self) -> Result<(String, Facts), CompileError> {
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
