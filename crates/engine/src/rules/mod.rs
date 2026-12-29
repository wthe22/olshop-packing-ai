//! The filter language: tokenizer, parser, evaluator, printer, and the boxes the window shows.

mod condition;
mod error;
mod evaluate;
mod parser;
mod printer;
mod tokenizer;
mod tree;

pub use condition::{Condition, IS_EMPTY, NumberOp, TextOp};
pub use error::FilterError;
pub use evaluate::{FilterFields, FilterLine, evaluate_filter};
pub use parser::parse_filter;
pub use printer::format_condition;
pub use tree::{Group, GroupKind, Node, Row, RowValue, Tree, filter_to_tree, tree_to_filter};
