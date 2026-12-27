#[derive(Debug, Clone, PartialEq)]
pub enum Value { Atom(String), Block(Vec<Entry>) }
#[derive(Debug, Clone, PartialEq)]
pub struct Entry { pub key: Option<String>, pub value: Value }
#[derive(Debug, PartialEq)]
pub struct Error { pub offset: usize, pub message: &'static str }
#[derive(Debug, PartialEq)]
enum Token { Atom(String), Open, Close, Eq }
fn lex(s: &str) -> Result<Vec<(usize, Token)>, Error> {
    let mut it = s.char_indices().peekable();
    let mut out = Vec::new();
    while let Some((i,c)) = it.next() {
        let t = match c {
            c if c.is_whitespace() || c == '\u{feff}' => continue,
            '#' => { while let Some((_,c)) = it.next() { if c == '\n' { break; } } continue; },
            '{' => Token::Open, '}' => Token::Close, '=' => Token::Eq,
            '"' => {
                let mut a = String::new(); let mut closed = false;
                while let Some((_,c)) = it.next() {
                    if c == '"' { closed = true; break; }
                    if c == '\\' {
                        match it.next() { Some((_,n)) => { if n != '"' && n != '\\' { a.push('\\'); } a.push(n); }, None => break }
                    } else { a.push(c); }
                }
                if !closed { return Err(Error { offset:i, message:"unterminated string" }); }
                Token::Atom(a)
            },
            _ => {
                let mut a = String::from(c);
                while let Some(&(_,n)) = it.peek() {
                    if n.is_whitespace() || "{}=#\"".contains(n) { break; }
                    a.push(n); it.next();
                }
                Token::Atom(a)
            }
        };
        out.push((i,t));
    }
    Ok(out)
}
pub fn parse(s: &str) -> Result<Vec<Entry>, Error> {
    let t = lex(s)?;
    fn block(t: &[(usize,Token)], p: &mut usize, depth: usize, end: usize) -> Result<Vec<Entry>,Error> {
        let err = |p:usize,message| Error { offset:t.get(p).map_or(end,|x|x.0), message };
        if depth > 128 { return Err(err(*p,"nesting limit")); }
        let mut out = Vec::new();
        while let Some((_,tok)) = t.get(*p) {
            if *tok == Token::Close {
                if depth == 0 { return Err(err(*p,"unexpected closing brace")); }
                *p += 1; return Ok(out);
            }
            let key = if let (Token::Atom(a),Some((_,Token::Eq))) = (tok,t.get(*p+1)) {
                *p += 2; Some(a.clone())
            } else { None };
            let value = match t.get(*p).map(|x| &x.1) {
                Some(Token::Atom(a)) if key.is_some() && matches!(a.as_str(),"rgb"|"hsv"|"hsv360") && matches!(t.get(*p+1),Some((_,Token::Open))) => {
                    *p += 2;
                    let mut entries=block(t,p,depth+1,end)?;
                    entries.insert(0,Entry{key:Some("__color_space".into()),value:Value::Atom(a.clone())});
                    Value::Block(entries)
                },
                Some(Token::Atom(a)) => { *p += 1; Value::Atom(a.clone()) },
                Some(Token::Open) => { *p += 1; Value::Block(block(t,p,depth+1,end)?) },
                _ => return Err(err(*p,"expected value"))
            };
            out.push(Entry { key,value });
        }
        if depth != 0 { return Err(err(*p,"missing closing brace")); }
        Ok(out)
    }
    block(&t,&mut 0,0,s.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nested() { let v=parse("state={ id=1 provinces={ 2 3 } name=\"hello world\" } # comment").unwrap(); assert_eq!(v.len(),1); assert!(matches!(&v[0].value,Value::Block(b) if b.len()==3)); }
    #[test] fn duplicate() { assert_eq!(parse("a=1 a=2").unwrap().len(),2); }
    #[test] fn malformed() { for s in ["a={","a=","}","a=\"bad"] { assert!(parse(s).is_err()); } }
}

/// Parse a Clausewitz text document with Jomini's token tape parser.
/// The custom AST parser remains available for OpenCW-specific diagnostics.
pub fn jomini_token_count(data: &[u8]) -> Result<usize, String> {
    jomini::TextTape::from_slice(data)
        .map(|tape| tape.tokens().len())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[test]
fn tagged_color_block(){let v=parse("color = rgb { 10 20 30 }").unwrap();assert!(matches!(&v[0].value,Value::Block(b) if b.len()==4));}
