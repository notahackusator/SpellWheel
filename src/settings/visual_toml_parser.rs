use std::ops::Range;
use crate::settings::SettingsParse;

#[derive(Clone, Copy, PartialEq)]
pub enum Tok {
    Comment,
    Table,
    Key,
    Str,
    Num,
    Bool,
    Punct,
    Plain,
}

impl Tok {
    pub const fn color(&self) -> [f32; 4] {
        match self {
            Tok::Comment => [0.474510, 0.490196, 0.486275, 1.0],
            Tok::Key => [0.752941, 0.384314, 0.207843, 1.0],
            Tok::Str => [0.411765, 0.666667, 0.435294, 1.0],
            Tok::Num => [0.152941, 0.584314, 0.717647, 1.0],
            Tok::Bool | Tok::Punct | Tok::Plain | Tok::Table => [0.737255, 0.745098, 0.768627, 1.0],
        }
    }
}

pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: Tok,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum St {
    #[default] Normal,
    MlBasic,
    MlLit,
}

pub fn find_close(s: &str, from: usize, delim: &str, escapes: bool) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = from;
    while i < b.len() {
        if escapes && b[i] == b'\\' { i += 2; continue; }
        if s[i..].starts_with(delim) { return Some(i + delim.len()); }
        i += 1;
    }
    None
}

pub fn lex_line(line: &str, st: &mut St, out: &mut Vec<Span>) {
    let b = line.as_bytes();
    let mut i = 0;

    if *st != St::Normal {
        let (d, esc) = if *st == St::MlBasic { ("\"\"\"", true) } else { ("'''", false) };
        match find_close(line, 0, d, esc) {
            Some(e) => { out.push(Span { start: 0, end: e, kind: Tok::Str }); i = e; *st = St::Normal; }
            None => { out.push(Span { start: 0, end: line.len(), kind: Tok::Str }); return; }
        }
    }

    let mut expect_key = true;
    let mut braces: Vec<u8> = vec![]; // track inline tables
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' => { i += 1; }
            b'#' => { out.push(Span { start: i, end: b.len(), kind: Tok::Comment }); break; }
            b'[' if expect_key && line[..i].trim().is_empty() => {
                let end = line[i..].find(']').map(|p| i + p + 1).unwrap_or(b.len());
                let end = if line[end..].starts_with(']') { end + 1 } else { end }; // [[array.tables]]
                out.push(Span { start: i, end, kind: Tok::Table });
                i = end;
            }
            b'"' | b'\'' => {
                let q = c as char;
                let triple = line[i..].starts_with(&q.to_string().repeat(3));
                let kind = if expect_key { Tok::Key } else { Tok::Str };
                if triple {
                    let d = q.to_string().repeat(3);
                    match find_close(line, i + 3, &d, q == '"') {
                        Some(e) => { out.push(Span { start: i, end: e, kind }); i = e; }
                        None => {
                            out.push(Span { start: i, end: b.len(), kind });
                            *st = if q == '"' { St::MlBasic } else { St::MlLit };
                            break;
                        }
                    }
                } else {
                    let e = find_close(line, i + 1, &q.to_string(), q == '"').unwrap_or(b.len());
                    out.push(Span { start: i, end: e, kind });
                    i = e;
                }
            }
            b'=' => { out.push(Span { start: i, end: i + 1, kind: Tok::Punct }); expect_key = false; i += 1; }
            b'{' => { braces.push(b'{'); expect_key = true; out.push(Span { start: i, end: i + 1, kind: Tok::Punct }); i += 1; }
            b'}' => { braces.pop(); out.push(Span { start: i, end: i + 1, kind: Tok::Punct }); i += 1; }
            b'[' | b']' | b',' => {
                if c == b',' && !braces.is_empty() { expect_key = true; }
                out.push(Span { start: i, end: i + 1, kind: Tok::Punct });
                i += 1;
            }
            _ => {
                let s = i;
                while i < b.len() && !matches!(b[i], b' ' | b'\t' | b',' | b']' | b'}' | b'#' | b'=') { i += 1; }
                let w = &line[s..i];
                let kind = if expect_key { Tok::Key }
                else if w == "true" || w == "false" { Tok::Bool }
                else if w.starts_with(|ch: char| ch.is_ascii_digit() || "+-".contains(ch)) || w == "inf" || w == "nan" { Tok::Num }
                else { Tok::Plain };
                out.push(Span { start: s, end: i, kind });
            }
        }
    }
}

// consider checking if the previous src was identical to this one for performance.
pub fn parse_toml(src: &str) -> Vec<Vec<Span>> {
    let mut st = St::Normal;
    src.split('\n')
        .map(|line| {
            let mut spans = Vec::new();
            lex_line(line, &mut st, &mut spans);
            spans
        })
        .collect()
}

pub fn check_errors(src: &str) -> Vec<SettingsError> {
    // 1. Syntax errors
    if let Err(err) = src.parse::<toml::Table>() {
        return vec![SettingsError::from(&err, None, ErrorType::Error)];
    }
    // 2. Schema errors
    match toml::from_str::<SettingsParse>(src) {
        Ok(mut parse) => {
            parse.errors.extend(parse.warnings.into_iter());
            parse.errors
        }
        Err(err) => vec![SettingsError::from(&err, None, ErrorType::Warn)],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorType {
    Warn,
    Error,
}

#[derive(Clone)]
pub struct SettingsError {
    pub ty: ErrorType,
    pub span: Range<usize>,
    pub msg: String,
    pub line: usize,
}

impl SettingsError {
    pub fn from(err: &toml::de::Error, span: Option<Range<usize>>, ty: ErrorType) -> Self {
        let span = span.or(err.span()).unwrap_or(0..0);
        SettingsError {
            ty,
            span,
            msg: err.message().to_string(),
            line: 0,
        }
    }
}