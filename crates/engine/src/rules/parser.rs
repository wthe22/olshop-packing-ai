//! The filter parser: the recursive descent that turns tokens into a flattened condition.

use jiff::civil::Date;

use super::condition::{Condition, FieldType, IS_EMPTY, NumberOp, TextOp, field_type};
use super::error::RulesError;
use super::tokenizer::{Token, TokenKind, tokenize};

const DATE_ERROR: &str = "expected a date \"YYYY-MM-DD\"";

/// Whether `text` is a day of the calendar, written `YYYY-MM-DD` and no other way.
fn is_date(text: &str) -> bool {
    text.parse::<Date>()
        .is_ok_and(|date| date.to_string() == text)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        self.pos += 1;
        token
    }

    fn at_word(&self, word: &str) -> bool {
        let token = self.peek();
        token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case(word)
    }

    fn parse_or(&mut self) -> Result<Condition, RulesError> {
        let mut operands = vec![self.parse_and()?];
        while self.at_word("or") {
            self.advance();
            operands.push(self.parse_and()?);
        }
        if operands.len() == 1 {
            return Ok(operands.pop().expect("one operand"));
        }
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Condition::Or(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        Ok(Condition::Or(flat))
    }

    fn parse_and(&mut self) -> Result<Condition, RulesError> {
        let mut operands = vec![self.parse_not()?];
        while self.at_word("and") {
            self.advance();
            operands.push(self.parse_not()?);
        }
        if operands.len() == 1 {
            return Ok(operands.pop().expect("one operand"));
        }
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Condition::And(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        Ok(Condition::And(flat))
    }

    fn parse_not(&mut self) -> Result<Condition, RulesError> {
        if self.at_word("not") {
            self.advance();
            return Ok(Condition::Not(Box::new(self.parse_not()?)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Condition, RulesError> {
        if self.peek().kind == TokenKind::LParen {
            self.advance();
            let expr = self.parse_or()?;
            let closing = self.peek();
            if closing.kind != TokenKind::RParen {
                return Err(RulesError::new(format!(
                    "line {}, col {}: expected ')'",
                    closing.line, closing.col
                )));
            }
            self.advance();
            return Ok(expr);
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Condition, RulesError> {
        let token = self.peek().clone();
        let field = token.text.to_lowercase();
        let Some(kind) = field_type(&field) else {
            return Err(RulesError::new(format!(
                "line {}, col {}: unknown field \"{}\"",
                token.line, token.col, token.text
            )));
        };
        self.advance();

        match kind {
            FieldType::Text => self.parse_text_comparison(&field),
            FieldType::Date => self.parse_date_comparison(&field),
            FieldType::Number => self.parse_number_comparison(&field),
        }
    }

    fn parse_text_comparison(&mut self, field: &str) -> Result<Condition, RulesError> {
        let op_token = self.peek().clone();
        if op_token.kind == TokenKind::Word && op_token.text.eq_ignore_ascii_case(IS_EMPTY) {
            self.advance();
            return Ok(Condition::Empty {
                field: field.to_string(),
            });
        }
        let op = (op_token.kind == TokenKind::Word)
            .then(|| TextOp::parse(&op_token.text.to_lowercase()))
            .flatten();
        let Some(op) = op else {
            return Err(RulesError::new(format!(
                "line {}, col {}: expected a text operator (contains, equals, starts_with, is_empty) after \"{field}\"",
                op_token.line, op_token.col
            )));
        };
        self.advance();
        let value_token = self.peek().clone();
        if value_token.kind != TokenKind::Str {
            return Err(RulesError::new(format!(
                "line {}, col {}: expected a string after \"{field} {}\"",
                value_token.line,
                value_token.col,
                op.as_str()
            )));
        }
        self.advance();
        Ok(Condition::Text {
            field: field.to_string(),
            op,
            value: value_token.text,
        })
    }

    fn parse_date_comparison(&mut self, field: &str) -> Result<Condition, RulesError> {
        let op_token = self.peek().clone();
        let op = (op_token.kind == TokenKind::Op)
            .then(|| NumberOp::parse(&op_token.text))
            .flatten();
        let Some(op) = op else {
            return Err(RulesError::new(format!(
                "line {}, col {}: expected a number operator (=, !=, <, <=, >, >=) after \"{field}\"",
                op_token.line, op_token.col
            )));
        };
        self.advance();
        let value_token = self.peek().clone();
        if value_token.kind != TokenKind::Str || !is_date(&value_token.text) {
            return Err(RulesError::new(format!(
                "line {}, col {}: {DATE_ERROR}",
                value_token.line, value_token.col
            )));
        }
        self.advance();
        Ok(Condition::Time {
            field: field.to_string(),
            op,
            value: value_token.text,
        })
    }

    fn parse_number_comparison(&mut self, field: &str) -> Result<Condition, RulesError> {
        let op_token = self.peek().clone();
        let op = (op_token.kind == TokenKind::Op)
            .then(|| NumberOp::parse(&op_token.text))
            .flatten();
        let Some(op) = op else {
            return Err(RulesError::new(format!(
                "line {}, col {}: expected a number operator (=, !=, <, <=, >, >=) after \"{field}\"",
                op_token.line, op_token.col
            )));
        };
        self.advance();
        let value_token = self.peek().clone();
        let is_integer = value_token.kind == TokenKind::Word
            && !value_token.text.is_empty()
            && value_token.text.chars().all(|c| c.is_ascii_digit());
        if !is_integer {
            return Err(RulesError::new(format!(
                "line {}, col {}: expected an integer after \"{field} {}\"",
                value_token.line,
                value_token.col,
                op.as_str()
            )));
        }
        let parsed = value_token.text.parse::<i64>().map_err(|_| {
            RulesError::new(format!(
                "line {}, col {}: expected an integer after \"{field} {}\"",
                value_token.line,
                value_token.col,
                op.as_str()
            ))
        })?;
        self.advance();
        Ok(Condition::Number {
            field: field.to_string(),
            op,
            value: parsed,
        })
    }
}

/// Parse a filter of a sort rule or of a search (conditions.md); on a bad text the error is
/// `line L, col C: expected …`.
pub fn parse_filter(text: &str) -> Result<Condition, RulesError> {
    let tokens = tokenize(text)?;
    if tokens.first().map(|t| t.kind) == Some(TokenKind::Eof) {
        return Err(RulesError::new("line 1, col 1: expected a condition"));
    }
    let mut parser = Parser { tokens, pos: 0 };
    let node = parser.parse_or()?;
    let trailing = parser.peek();
    if trailing.kind != TokenKind::Eof {
        return Err(RulesError::new(format!(
            "line {}, col {}: unexpected text after the condition",
            trailing.line, trailing.col
        )));
    }
    Ok(node)
}
