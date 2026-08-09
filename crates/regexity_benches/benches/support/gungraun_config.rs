fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
    // Callgrind is deterministic enough that a 1% instruction increase is actionable.
    let mut config = gungraun::LibraryBenchmarkConfig::default();
    config.tool(
        gungraun::Callgrind::default()
            // PCRE2 JIT tail jumps otherwise grow Callgrind's synthetic call stack.
            .args(["--pop-on-jump=0x*"])
            .soft_limits([(gungraun::EventKind::Ir, 1.0)])
            .fail_fast(false),
    );
    config
}
