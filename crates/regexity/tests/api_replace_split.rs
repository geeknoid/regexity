//! Api replace split contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "api_replace_split/date_templates.rs"]
mod date_templates;

#[path = "api_replace_split/empty_fields.rs"]
mod empty_fields;

#[path = "api_replace_split/replacement_forms.rs"]
mod replacement_forms;

#[path = "api_replace_split/replacement_limits.rs"]
mod replacement_limits;

#[path = "api_replace_split/replacement_templates.rs"]
mod replacement_templates;

#[path = "api_replace_split/replacer_trait_forms.rs"]
mod replacer_trait_forms;

#[path = "api_replace_split/separator_limits.rs"]
mod separator_limits;

#[path = "api_replace_split/split_mutation_guards.rs"]
mod split_mutation_guards;

#[path = "api_replace_split/string_replacers.rs"]
mod string_replacers;

#[path = "api_replace_split/template_references.rs"]
mod template_references;

#[path = "api_replace_split/unmatched_inputs.rs"]
mod unmatched_inputs;
