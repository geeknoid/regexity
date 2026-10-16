//! Inspect the module bound to the public matcher, not an unused helper.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder};

fn compact(value: &impl ToTokens) -> String {
    value
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

fn public_module(tokens: TokenStream) -> (String, TokenStream) {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let bindings = tokens
        .windows(3)
        .filter_map(|window| {
            let [
                TokenTree::Ident(name),
                TokenTree::Punct(bang),
                TokenTree::Group(args),
            ] = window
            else {
                return None;
            };
            (name == "impl_regex" && bang.as_char() == '!').then(|| args.stream())
        })
        .collect::<Vec<_>>();
    assert_eq!(bindings.len(), 1, "one public matcher binding");
    let args = bindings[0].clone().into_iter().collect::<Vec<_>>();
    assert!(
        matches!(args.as_slice(), [
            TokenTree::Punct(at), TokenTree::Ident(_), TokenTree::Ident(_),
            TokenTree::Punct(comma), TokenTree::Ident(_), ..
        ] if at.as_char() == '@' && comma.as_char() == ','),
        "public binding must name matcher and module: {args:?}"
    );
    let kind = args[1].to_string();
    let module = args[4].to_string();
    let body = tokens
        .windows(3)
        .find_map(|window| {
            let [
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
                TokenTree::Group(body),
            ] = window
            else {
                return None;
            };
            (keyword == "mod" && name == module.as_str() && body.delimiter() == Delimiter::Brace)
                .then(|| body.stream())
        })
        .expect("module named by public matcher");
    (kind, body)
}

fn function(items: &TokenStream, name: &str) -> String {
    let tokens = items.clone().into_iter().collect::<Vec<_>>();
    let index = tokens
        .windows(2)
        .position(|window| {
            matches!(window, [TokenTree::Ident(keyword), TokenTree::Ident(found)]
            if keyword == "fn" && found == name)
        })
        .expect("selected module entry point");
    let body = tokens[index + 2..]
        .iter()
        .find_map(|token| match token {
            TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => Some(body),
            _ => None,
        })
        .expect("entry point body");
    compact(body)
}

const COMMANDS: &str = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";

#[test]
fn captured_public_count_selects_filtered_set_and_filtered_prefix_guard() {
    for dialect in [Dialect::Rust, Dialect::Go] {
        let (tokens, facts) = RegexBuilder::new("CapturedCommandsAdmission", COMMANDS)
            .dialect(dialect)
            .build_reporting()
            .expect("captured command fixture");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::CapturedLiteralSet)
        );
        let (kind, items) = public_module(tokens);
        assert_eq!(kind, "ltr_memo");
        let count = function(&items, "count");
        assert!(count.contains("LiteralSet::new_filtered("), "{count}");
        assert!(count.contains("prefix_guard.find(bytes,0)"), "{count}");
        assert!(count.contains("set().find_pattern(bytes,from)"), "{count}");
        assert!(function(&items, "set").contains("LiteralSet::new_filtered("));
        let source = compact(&items);
        assert!(source.matches("LiteralSet::new_filtered(").count() >= 2);
    }
}

#[test]
fn captured_byte_fixture_declines_filtered_unicode_boundary_scanner() {
    let (tokens, facts) = RegexBuilder::new("CapturedCommandBytesAdmission", COMMANDS)
        .dialect(Dialect::Rust)
        .bytes(true)
        .build_reporting()
        .expect("byte command fixture");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let (_, items) = public_module(tokens);
    assert!(!compact(&items).contains("LiteralSet::new_filtered("));
}

#[test]
fn literal_public_set_binding_retains_minimum_and_lazy_initializer() {
    let (tokens, _) = RegexBuilder::new("MinimumAdmission", "abcdefgh|ijklmnop|qrstuvwx|yzabcdef")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("literal set fixture");
    let (kind, items) = public_module(tokens);
    assert_eq!(kind, "set");
    let source = compact(&items);
    assert!(source.contains("constMIN_LEN:usize=8usize;"), "{source}");
    assert!(function(&items, "set").contains("SET.get_or_init("));
}

#[test]
fn folded_public_count_does_not_use_literal_byte_minimum_for_unicode_orbits() {
    let (tokens, _) = RegexBuilder::new("UnicodeCiAdmission", "(?i:sk!|sk\\?)")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("Unicode CI fixture");
    let (_, items) = public_module(tokens);
    let source = compact(&items);
    assert!(source.contains("constMIN_LEN:usize=0usize;"), "{source}");
    assert!(source.contains("CiFoldedLiteralSet"), "{source}");
}
