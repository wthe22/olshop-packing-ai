//! The filter parser: the recursive descent that turns tokens into a flattened condition.

use jiff::civil::Date;

use super::condition::{Condition, FieldType, IS_EMPTY, NumberOp, TextOp, field_type};
use super::error::FilterError;
use super::tokenizer::{Token, TokenKind, tokenize};

/// Whether `text` is a day of the calendar, written `YYYY-MM-DD` and no other way.
pub(super) fn is_date(text: &str) -> bool {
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

    fn parse_or(&mut self) -> Result<Condition, FilterError> {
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

    fn parse_and(&mut self) -> Result<Condition, FilterError> {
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

    fn parse_not(&mut self) -> Result<Condition, FilterError> {
        if self.at_word("not") {
            self.advance();
            return Ok(Condition::Not(Box::new(self.parse_not()?)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Condition, FilterError> {
        if self.peek().kind == TokenKind::LParen {
            self.advance();
            let expr = self.parse_or()?;
            let closing = self.peek();
            if closing.kind != TokenKind::RParen {
                return Err(FilterError::at(
                    closing.line,
                    closing.col,
                    "A ) is missing.",
                ));
            }
            self.advance();
            return Ok(expr);
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Condition, FilterError> {
        let token = self.peek().clone();
        let field = token.text.to_lowercase();
        let Some(kind) = field_type(&field) else {
            let message = match token.kind {
                // A text that holds nothing stops before this, so a word or a `(` stands before the end.
                TokenKind::Eof => {
                    format!(
                        "Type a condition after \"{}\".",
                        self.tokens[self.pos - 1].text
                    )
                }
                _ => format!("There is no field \"{}\".", token.text),
            };
            return Err(FilterError::at(token.line, token.col, message));
        };
        self.advance();

        match kind {
            FieldType::Text => self.parse_text_comparison(&field),
            FieldType::Date => self.parse_date_comparison(&field),
            FieldType::Number => self.parse_number_comparison(&field),
        }
    }

    fn parse_text_comparison(&mut self, field: &str) -> Result<Condition, FilterError> {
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
            return Err(FilterError::at(
                op_token.line,
                op_token.col,
                format!(
                    "After {field}, type one of these: contains, equals, starts_with, is_empty."
                ),
            ));
        };
        self.advance();
        let value_token = self.peek().clone();
        if value_token.kind != TokenKind::Str {
            return Err(FilterError::at(
                value_token.line,
                value_token.col,
                format!("Type the text in quotes after {field} {}.", op.as_str()),
            ));
        }
        self.advance();
        Ok(Condition::Text {
            field: field.to_string(),
            op,
            value: value_token.text,
        })
    }

    fn parse_date_comparison(&mut self, field: &str) -> Result<Condition, FilterError> {
        let op_token = self.peek().clone();
        let op = (op_token.kind == TokenKind::Op)
            .then(|| NumberOp::parse(&op_token.text))
            .flatten();
        let Some(op) = op else {
            return Err(FilterError::at(
                op_token.line,
                op_token.col,
                format!("After {field}, type one of these: =, !=, <, <=, >, >=."),
            ));
        };
        self.advance();
        let value_token = self.peek().clone();
        if value_token.kind != TokenKind::Str || !is_date(&value_token.text) {
            return Err(FilterError::at(
                value_token.line,
                value_token.col,
                format!(
                    "Type a date in quotes after {field} {}, for example \"2026-12-31\".",
                    op.as_str()
                ),
            ));
        }
        self.advance();
        Ok(Condition::Time {
            field: field.to_string(),
            op,
            value: value_token.text,
        })
    }

    fn parse_number_comparison(&mut self, field: &str) -> Result<Condition, FilterError> {
        let op_token = self.peek().clone();
        let op = (op_token.kind == TokenKind::Op)
            .then(|| NumberOp::parse(&op_token.text))
            .flatten();
        let Some(op) = op else {
            return Err(FilterError::at(
                op_token.line,
                op_token.col,
                format!("After {field}, type one of these: =, !=, <, <=, >, >=."),
            ));
        };
        self.advance();
        let value_token = self.peek().clone();
        let is_integer = value_token.kind == TokenKind::Word
            && !value_token.text.is_empty()
            && value_token.text.chars().all(|c| c.is_ascii_digit());
        if !is_integer {
            return Err(FilterError::at(
                value_token.line,
                value_token.col,
                format!("Type a whole number after {field} {}.", op.as_str()),
            ));
        }
        let parsed = value_token.text.parse::<i64>().map_err(|_| {
            FilterError::at(
                value_token.line,
                value_token.col,
                format!("Type a whole number after {field} {}.", op.as_str()),
            )
        })?;
        self.advance();
        Ok(Condition::Number {
            field: field.to_string(),
            op,
            value: parsed,
        })
    }
}

/// Parse a filter of a sort rule or of a search (conditions.md); on a bad text the error
/// says what to type, and where.
pub fn parse_filter(text: &str) -> Result<Condition, FilterError> {
    let tokens = tokenize(text)?;
    if tokens.first().map(|t| t.kind) == Some(TokenKind::Eof) {
        return Err(FilterError::at(1, 1, "Type a condition."));
    }
    let mut parser = Parser { tokens, pos: 0 };
    let node = parser.parse_or()?;
    let trailing = parser.peek();
    if trailing.kind != TokenKind::Eof {
        return Err(FilterError::at(
            trailing.line,
            trailing.col,
            "There is extra text after a condition. To add another condition, type \"and\" or \"or\" \
             first.",
        ));
    }
    Ok(node)
}
