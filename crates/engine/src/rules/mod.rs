//! The filter language: tokenizer, parser, evaluator, printer, the boxes the window shows, and the
//! rewriting of a filter of the syntax before.

mod condition;
mod error;
mod evaluate;
mod older;
mod parser;
mod printer;
mod tokenizer;
mod tree;

pub use condition::{Condition, Field, NumberOp, Quantifier, TextOp};
pub use error::FilterError;
pub use evaluate::{FilterFields, FilterLine, evaluate_filter};
pub use older::{convert_filter, convert_sort_key};
pub use parser::parse_filter;
pub use printer::format_condition;
pub use tree::{Group, GroupKind, Node, Row, RowValue, Tree, filter_to_tree, tree_to_filter};

/// How the filters and the label orders of a file are written, its `sort_rule_syntax`. 1 is the
/// syntax of a file without the line.
pub const SORT_RULE_SYNTAX: i64 = 2;
