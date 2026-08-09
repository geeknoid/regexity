//! Count anchored fields contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_anchored_fields/anchored_field_validator.rs"]
mod anchored_field_validator;

#[path = "count_anchored_fields/anchored_requirement.rs"]
mod anchored_requirement;

#[path = "count_anchored_fields/anchored_segmented_path.rs"]
mod anchored_segmented_path;

#[path = "count_anchored_fields/anchored_validator.rs"]
mod anchored_validator;

#[path = "count_anchored_fields/anchored_whitespace_record.rs"]
mod anchored_whitespace_record;

#[path = "count_anchored_fields/bounded_anchored_class_validator.rs"]
mod bounded_anchored_class_validator;

#[path = "count_anchored_fields/unbounded_anchored_class_validator.rs"]
mod unbounded_anchored_class_validator;
