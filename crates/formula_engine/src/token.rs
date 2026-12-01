//! Tokenizer.

use crate::error::FormulaError;

/// A single token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// Number literal (kept as text; converted later).
    Number(String),
    /// String literal (without quotes).
    String(String),
    /// Identifier: function name or unquoted reference.
    Ident(String),
    /// `+ - * / = ( ) , :`
    Punct(char),
    /// `A1`-style reference (single cell).
    Ref {
        sheet: Option<String>,
        row: usize,
        col: usize,
    },
    /// `A1:B10` range (unsupported but tokenized for detection).
    Range { sheet: Option<String> },
}

/// Tokenizes `formula` (without leading `=`).
pub fn tokenize(formula: &str) -> Result<Vec<Token>, FormulaError> {
    let chars: Vec<char> = formula.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                i += 1;
            }
            '+' | '-' | '*' | '/' | '=' | '(' | ')' | ',' | ':' => {
                out.push(Token::Punct(c));
                i += 1;
            }
            '"' => {
                i += 1;
                let start = i;
                while i < chars.len() && chars[i] != '"' {
                    i += 1;
                }
                if i >= chars.len() {
                    return Err(FormulaError::Tokenize("unterminated string".into()));
                }
                let s: String = chars[start..i].iter().collect();
                out.push(Token::String(s));
                i += 1;
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                out.push(Token::Number(s));
            }
            'A'..='Z' | 'a'..='z' | '_' => {
                // Could be: identifier / ref / sheet-qualified ref.
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
                {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                // Sheet-qualified reference?
                if i < chars.len() && chars[i] == '!' {
                    i += 1; // skip '!'
                    let rstart = i;
                    while i < chars.len()
                        && (chars[i].is_ascii_alphabetic() || chars[i].is_ascii_digit())
                    {
                        i += 1;
                    }
                    let rcell: String = chars[rstart..i].iter().collect();
                    if let Some((row, col)) = parse_ref(&rcell) {
                        if i < chars.len() && chars[i] == ':' {
                            // Range: record and skip.
                            return Err(FormulaError::Range);
                        }
                        out.push(Token::Ref {
                            sheet: Some(word),
                            row,
                            col,
                        });
                    } else {
                        return Err(FormulaError::Tokenize(format!(
                            "bad reference after '!': {}",
                            rcell
                        )));
                    }
                } else if let Some((row, col)) = parse_ref(&word) {
                    if i < chars.len() && chars[i] == ':' {
                        return Err(FormulaError::Range);
                    }
                    out.push(Token::Ref {
                        sheet: None,
                        row,
                        col,
                    });
                } else {
                    out.push(Token::Ident(word));
                }
            }
            _ => return Err(FormulaError::Tokenize(format!("unexpected char: {}", c))),
        }
    }
    Ok(out)
}

/// Parses `A1` / `AA10` into `(row0, col0)`.
fn parse_ref(s: &str) -> Option<(usize, usize)> {
    let mut letters = String::new();
    let mut digits = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            if !digits.is_empty() {
                return None;
            }
            letters.push(c.to_ascii_uppercase());
        } else if c.is_ascii_digit() {
            digits.push(c);
        } else {
            return None;
        }
    }
    if letters.is_empty() || digits.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for c in letters.chars() {
        col = col * 26 + (c as usize - 'A' as usize + 1);
    }
    let row: usize = digits.parse().ok()?;
    Some((row.checked_sub(1)?, col - 1))
}
