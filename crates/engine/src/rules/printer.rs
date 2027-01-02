//! The printer: a condition back to its canonical text, one space around the operators and
//! only the parentheses the precedence needs.

use super::condition::Condition;

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn format_node(node: &Condition, min_prec: u8) -> String {
    let joined = |operands: &[Condition], min_prec: u8, word: &str| {
        (operands.iter())
            .map(|one| format_node(one, min_prec))
            .collect::<Vec<_>>()
            .join(word)
    };
    let text = match node {
        Condition::Text { field, op, value } => {
            let (field, op, value) = (field.as_str(), op, quoted(value));
            match op.is_method() {
                true => format!("{field}.{}({value})", op.as_str()),
                false => format!("{field} {} {value}", op.as_str()),
            }
        }
        Condition::Number { field, op, value } => {
            format!("{} {} {value}", field.as_str(), op.as_str())
        }
        Condition::Date { field, op, value } => {
            format!("{} {} \"{value}\"", field.as_str(), op.as_str())
        }
        Condition::Items { quantifier, inner } => {
            format!("items.{}({})", quantifier.as_str(), format_node(inner, 0))
        }
        Condition::Not(operand) => format!("not {}", format_node(operand, 3)),
        Condition::And(operands) => joined(operands, 2, " and "),
        Condition::Or(operands) => joined(operands, 1, " or "),
    };
    if node.precedence() < min_prec {
        format!("({text})")
    } else {
        text
    }
}

/// Canonical text: lowercase keywords, one space around operators, minimal parentheses.
pub fn format_condition(condition: &Condition) -> String {
    format_node(condition, 0)
}
