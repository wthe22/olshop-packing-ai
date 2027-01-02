//! The filter parser: the recursive descent that turns tokens into a flattened condition.

use jiff::civil::Date;

use super::condition::{Condition, Field, FieldKind, NumberOp, Quantifier, Scope, TextOp};
use super::error::FilterError;
use super::tokenizer::{Token, TokenKind, tokenize};

const AFTER_ITEMS: &str = "After items, type .all( … ) or .any( … ).";

/// A day of the calendar, written `YYYY-MM-DD` and no other way.
pub(super) fn date_of(text: &str) -> Option<Date> {
    (text.parse::<Date>().ok()).filter(|date| date.to_string() == text)
}

/// How one syntax reads a comparison, from its first token on.
type Comparison = fn(&mut Parser) -> Result<Condition, FilterError>;

pub(super) struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    comparison: Comparison,
    /// Item inside the brackets of `items.all( )` and `items.any( )`.
    scope: Scope,
}

impl Parser {
    /// Read `text` whole, its comparisons by `comparison`.
    pub(super) fn read(text: &str, comparison: Comparison) -> Result<Condition, FilterError> {
        let tokens = tokenize(text)?;
        if tokens.first().map(|t| t.kind) == Some(TokenKind::Eof) {
            return Err(FilterError::at(1, 1, "Type a condition."));
        }
        let mut parser = Parser {
            tokens,
            pos: 0,
            comparison,
            scope: Scope::Order,
        };
        let condition = parser.parse_or()?;
        if parser.peek().kind != TokenKind::Eof {
            return Err(parser.mistake(
                "There is extra text after a condition. To add another condition, type \"and\" or \
                 \"or\" first.",
            ));
        }
        Ok(condition)
    }

    pub(super) fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    pub(super) fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        self.pos += 1;
        token
    }

    /// A mistake at the token that is next.
    pub(super) fn mistake(&self, message: impl Into<String>) -> FilterError {
        let token = self.peek();
        FilterError::at(token.line, token.col, message)
    }

    fn at_word(&self, word: &str) -> bool {
        let token = self.peek();
        token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case(word)
    }

    /// The next token, when it is of `kind`.
    pub(super) fn take(&mut self, kind: TokenKind) -> Option<Token> {
        (self.peek().kind == kind).then(|| self.advance())
    }

    fn parse_or(&mut self) -> Result<Condition, FilterError> {
        let mut operands = vec![self.parse_and()?];
        while self.at_word("or") {
            self.advance();
            operands.push(self.parse_and()?);
        }
        Ok(Condition::any_of(operands))
    }

    fn parse_and(&mut self) -> Result<Condition, FilterError> {
        let mut operands = vec![self.parse_not()?];
        while self.at_word("and") {
            self.advance();
            operands.push(self.parse_not()?);
        }
        Ok(Condition::all_of(operands))
    }

    fn parse_not(&mut self) -> Result<Condition, FilterError> {
        if self.at_word("not") {
            self.advance();
            return Ok(Condition::Not(Box::new(self.parse_not()?)));
        }
        if self.take(TokenKind::LParen).is_some() {
            return self.parse_to_closing();
        }
        (self.comparison)(self)
    }

    /// A condition and the `)` after it.
    fn parse_to_closing(&mut self) -> Result<Condition, FilterError> {
        let condition = self.parse_or()?;
        self.closing()?;
        Ok(condition)
    }

    fn closing(&mut self) -> Result<(), FilterError> {
        match self.take(TokenKind::RParen) {
            Some(_) => Ok(()),
            None => Err(self.mistake("A ) is missing.")),
        }
    }

    /// Why the next token starts no condition, `name` being the field it does not name.
    pub(super) fn no_field(&self) -> FilterError {
        let token = self.peek();
        let number = token.text.bytes().all(|b| b.is_ascii_digit());
        match token.kind {
            TokenKind::Eof | TokenKind::RParen if self.pos > 0 => self.mistake(format!(
                "Type a condition after \"{}\".",
                self.tokens[self.pos - 1].text
            )),
            TokenKind::Word if !number => {
                self.mistake(format!("There is no field \"{}\".", token.text))
            }
            _ => self.mistake(format!(
                "A condition starts with a field, for example {}.",
                match self.scope {
                    Scope::Order => Field::Courier,
                    Scope::Item => Field::Name,
                }
                .as_str()
            )),
        }
    }

    /// A text in quotes; `mistake` says what to type when it is none.
    pub(super) fn quoted(&mut self, mistake: &str) -> Result<String, FilterError> {
        match self.take(TokenKind::Str) {
            Some(token) => Ok(token.text),
            None => Err(self.mistake(mistake)),
        }
    }

    /// A whole number, as `quoted`.
    pub(super) fn whole_number(&mut self, mistake: &str) -> Result<i64, FilterError> {
        let token = self.peek();
        let digits = token.kind == TokenKind::Word
            && token.text.bytes().all(|b| b.is_ascii_digit())
            && self.tokens[self.pos + 1].kind != TokenKind::Dot;
        match token.text.parse() {
            Ok(number) if digits => {
                self.advance();
                Ok(number)
            }
            _ => Err(self.mistake(mistake)),
        }
    }

    /// A date in quotes, as `quoted`.
    pub(super) fn date(&mut self, mistake: &str) -> Result<Date, FilterError> {
        let token = self.peek();
        match date_of(&token.text) {
            Some(date) if token.kind == TokenKind::Str => {
                self.advance();
                Ok(date)
            }
            _ => Err(self.mistake(mistake)),
        }
    }
}

/// A comparison of a field, or `items.all( … )` / `items.any( … )`.
fn comparison(parser: &mut Parser) -> Result<Condition, FilterError> {
    let token = parser.peek();
    let word = (token.kind == TokenKind::Word).then(|| token.text.to_lowercase());
    if word.as_deref() == Some("items") {
        return items(parser);
    }
    let Some(field) = word.as_deref().and_then(Field::named) else {
        return Err(parser.no_field());
    };
    let name = field.as_str();
    match (parser.scope, field.scope()) {
        (Scope::Order, Scope::Item) => {
            return Err(parser.mistake(format!(
                "\"{name}\" is a field of an item. Type it inside items.all( … ) or items.any( … )."
            )));
        }
        (Scope::Item, Scope::Order) => {
            return Err(parser.mistake(format!(
                "\"{name}\" is a field of the order. Type it outside items.all( … ) and \
                 items.any( … )."
            )));
        }
        _ => {}
    }
    parser.advance();
    match field.kind() {
        FieldKind::Text => text_comparison(parser, field),
        FieldKind::Number => {
            let op = number_op(parser, field)?;
            let value = parser.whole_number(&format!(
                "Type a whole number without quotes, like {name} {} 1",
                op.as_str()
            ))?;
            Ok(Condition::Number { field, op, value })
        }
        FieldKind::Date => {
            let op = number_op(parser, field)?;
            let value = parser.date(&format!(
                "Type a date in quotes, like {name} {} \"2026-12-31\"",
                op.as_str()
            ))?;
            Ok(Condition::Date { field, op, value })
        }
    }
}

fn items(parser: &mut Parser) -> Result<Condition, FilterError> {
    if parser.scope == Scope::Item {
        return Err(
            parser.mistake("items.all( … ) and items.any( … ) cannot be inside each other.")
        );
    }
    parser.advance();
    if parser.take(TokenKind::Dot).is_none() {
        return Err(parser.mistake(AFTER_ITEMS));
    }
    let Some(quantifier) = Quantifier::parse(&parser.peek().text.to_lowercase()) else {
        return Err(parser.mistake(AFTER_ITEMS));
    };
    parser.advance();
    if parser.take(TokenKind::LParen).is_none() {
        return Err(parser.mistake(AFTER_ITEMS));
    }
    parser.scope = Scope::Item;
    let inner = Box::new(parser.parse_to_closing()?);
    parser.scope = Scope::Order;
    Ok(Condition::Items { quantifier, inner })
}

/// What follows a text field: `== "…"`, `!= "…"`, `.contains("…")` or `.starts_with("…")`.
fn text_comparison(parser: &mut Parser, field: Field) -> Result<Condition, FilterError> {
    let name = field.as_str();
    let dot = parser.take(TokenKind::Dot).is_some();
    let token = parser.peek();
    let op = TextOp::parse(&token.text.to_lowercase())
        .filter(|op| op.is_method() == dot && token.kind != TokenKind::Str);
    let Some(op) = op else {
        return Err(parser.mistake(format!(
            "After {name}, type one of these: ==, !=, .contains(\"…\"), .starts_with(\"…\")."
        )));
    };
    parser.advance();
    if !dot {
        let value = parser.quoted(&format!(
            "Type the text in quotes, like {name} {} \"…\"",
            op.as_str()
        ))?;
        return Ok(Condition::Text { field, op, value });
    }
    let method = format!("{name}.{}(\"…\")", op.as_str());
    if parser.take(TokenKind::LParen).is_none() {
        return Err(parser.mistake(format!("Put the text in brackets, like {method}")));
    }
    let value = parser.quoted(&format!("Type the text in quotes, like {method}"))?;
    parser.closing()?;
    Ok(Condition::Text { field, op, value })
}

/// The operator after a number or date field.
fn number_op(parser: &mut Parser, field: Field) -> Result<NumberOp, FilterError> {
    let token = parser.peek();
    let op = NumberOp::parse(&token.text).filter(|_| token.kind == TokenKind::Op);
    let Some(op) = op else {
        return Err(parser.mistake(format!(
            "After {}, type one of these: ==, !=, <, <=, >, >=.",
            field.as_str()
        )));
    };
    parser.advance();
    Ok(op)
}

/// Parse a filter of a sort rule or of a search (conditions.md); on a bad text the error
/// says what to type, and where.
pub fn parse_filter(text: &str) -> Result<Condition, FilterError> {
    Parser::read(text, comparison)
}
