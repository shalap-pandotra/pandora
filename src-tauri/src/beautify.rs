//! Tidies a book's text files for the editor: pages, stylesheets and XML.
//!
//! Pages are tidied the way calibre's editor does it, so they look the same afterwards. Block
//! elements (paragraphs, divs, headings, lists, tables) each start on their own line, indented by
//! nesting. Text and inline tags inside them are never touched, because in HTML a line break
//! between two inline tags counts as a space and moving one would change the page. Whitespace is
//! only changed at the edges of blocks, where a browser drops it anyway. The insides of `pre`,
//! `script`, `style` and `textarea` are left exactly as they are.
//!
//! A file whose tags do not match up, or that cannot be read safely, is left alone: tidying gives
//! back nothing for it rather than guessing.

/// Tidies one file, picked by its name. Nothing comes back for a file that is already tidy, or
/// that is not a kind this can tidy, or that could not be read safely.
pub fn beautify(name: &str, text: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n");
    let lower = name.to_ascii_lowercase();
    let out = match lower.rsplit('.').next().unwrap_or("") {
        "xhtml" | "html" | "htm" => page(&text, lower.ends_with(".xhtml") || text.trim_start().starts_with("<?xml"))?,
        "css" => stylesheet(&text)?,
        "opf" | "ncx" | "xml" | "svg" => xml(&text)?,
        _ => return None,
    };
    (out != text).then_some(out)
}

// ---- Reading tags

#[derive(Debug, Clone, Copy)]
enum Tok<'a> {
    Text(&'a str),
    /// The untouched insides of a pre, script, style or textarea.
    Raw(&'a str),
    Start { name: &'a str, raw: &'a str, closed: bool },
    End { name: &'a str, raw: &'a str },
    /// A comment, CDATA, a declaration or a processing instruction.
    Other(&'a str),
}

const RAW: [&str; 4] = ["pre", "script", "style", "textarea"];

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C')
}

/// The end of a tag that starts at `from`, past its `>`, stepping over quoted attribute values.
fn tag_end(s: &str, from: usize) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (i, &b) in s.as_bytes().iter().enumerate().skip(from) {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i + 1),
            None => {}
        }
    }
    None
}

fn tag_name(inner: &str) -> &str {
    let end = inner.find(|c: char| is_space(c) || c == '/' || c == '>').unwrap_or(inner.len());
    &inner[..end]
}

fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase()
}

/// Splits markup into tags and text. With `raw`, the insides of pre, script, style and textarea
/// come back whole. Nothing comes back for markup with a tag or comment that never ends.
fn tokens(s: &str, raw: bool) -> Option<Vec<Tok<'_>>> {
    let mut out = Vec::new();
    let mut text_from = 0;
    let mut i = 0;
    while let Some(p) = s[i..].find('<') {
        let at = i + p;
        let rest = &s[at..];
        let (tok, end) = if rest.starts_with("<!--") {
            let end = at + 4 + rest[4..].find("-->")? + 3;
            (Tok::Other(&s[at..end]), end)
        } else if rest.starts_with("<![CDATA[") {
            let end = at + rest.find("]]>")? + 3;
            (Tok::Other(&s[at..end]), end)
        } else if rest.starts_with("<?") {
            let end = at + rest.find("?>")? + 2;
            (Tok::Other(&s[at..end]), end)
        } else if rest.starts_with("<!") {
            let close = rest.find('>')?;
            let end = if rest[..close].contains('[') { at + rest.find("]>")? + 2 } else { at + close + 1 };
            (Tok::Other(&s[at..end]), end)
        } else if rest.starts_with("</") {
            let end = tag_end(s, at)?;
            (Tok::End { name: tag_name(&s[at + 2..end]), raw: &s[at..end] }, end)
        } else if rest[1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            let end = tag_end(s, at)?;
            let tag = &s[at..end];
            (Tok::Start { name: tag_name(&tag[1..]), raw: tag, closed: tag.ends_with("/>") }, end)
        } else {
            // A lone < in text, which only loose HTML has.
            i = at + 1;
            continue;
        };
        if text_from < at {
            out.push(Tok::Text(&s[text_from..at]));
        }
        out.push(tok);
        i = end;
        text_from = end;
        if let Tok::Start { name, closed: false, .. } = tok {
            let lname = local(name);
            if raw && RAW.contains(&lname.as_str()) {
                let lower = s[i..].to_ascii_lowercase();
                let close = i + lower.find(&format!("</{}", name.to_ascii_lowercase()))?;
                if i < close {
                    out.push(Tok::Raw(&s[i..close]));
                }
                i = close;
                text_from = close;
            }
        }
    }
    if text_from < s.len() {
        out.push(Tok::Text(&s[text_from..]));
    }
    Some(out)
}

// ---- Pages

const BLOCK: [&str; 56] = [
    "html", "head", "body", "title", "meta", "link", "base", "style", "script", "noscript", "div", "p", "h1", "h2",
    "h3", "h4", "h5", "h6", "ul", "ol", "li", "dl", "dt", "dd", "table", "thead", "tbody", "tfoot", "tr", "td", "th",
    "caption", "colgroup", "col", "blockquote", "section", "article", "aside", "header", "footer", "nav", "figure",
    "figcaption", "hr", "address", "main", "center", "form", "fieldset", "legend", "details", "summary", "pre",
    "hgroup", "menu", "textarea",
];

/// Elements that never have an end tag in plain HTML.
const VOID: [&str; 14] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];

struct Frame {
    name: String,
    block: bool,
    had_block: bool,
}

/// Starts a new line at `depth`, first dropping any whitespace the line before ended with. That
/// whitespace sits at the edge of a block, where a browser ignores it.
fn new_line(out: &mut String, depth: usize) {
    let kept = out.trim_end_matches(is_space).len();
    out.truncate(kept);
    if !out.is_empty() {
        out.push('\n');
    }
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn page(s: &str, is_xml: bool) -> Option<String> {
    let mut out = String::with_capacity(s.len() + s.len() / 8);
    let mut stack: Vec<Frame> = Vec::new();
    // Whether the last thing written was a block's edge, so whitespace here means nothing.
    let mut at_edge = true;
    for tok in tokens(s, true)? {
        match tok {
            Tok::Text(t) => {
                if at_edge {
                    let t = t.trim_start_matches(is_space);
                    if t.is_empty() {
                        continue;
                    }
                    out.push_str(t);
                    at_edge = false;
                } else {
                    out.push_str(t);
                }
            }
            Tok::Raw(t) => {
                out.push_str(t);
                at_edge = false;
            }
            Tok::Other(t) => {
                if at_edge {
                    new_line(&mut out, stack.len());
                }
                out.push_str(t);
            }
            Tok::Start { name, raw, closed } => {
                let lname = local(name);
                let void = closed || (!is_xml && VOID.contains(&lname.as_str()));
                if BLOCK.contains(&lname.as_str()) {
                    if let Some(parent) = stack.last_mut() {
                        parent.had_block = true;
                    }
                    new_line(&mut out, stack.len());
                    out.push_str(raw);
                    if !void {
                        stack.push(Frame { name: lname, block: true, had_block: false });
                    }
                    at_edge = true;
                } else {
                    out.push_str(raw);
                    if !void {
                        stack.push(Frame { name: lname, block: false, had_block: false });
                    }
                    at_edge = false;
                }
            }
            Tok::End { name, raw } => {
                let frame = stack.pop()?;
                if frame.name != local(name) {
                    return None;
                }
                if frame.block {
                    if frame.had_block {
                        new_line(&mut out, stack.len());
                    } else if !RAW.contains(&frame.name.as_str()) {
                        let kept = out.trim_end_matches(is_space).len();
                        out.truncate(kept);
                    }
                    out.push_str(raw);
                    at_edge = true;
                } else {
                    out.push_str(raw);
                }
            }
        }
    }
    if !stack.is_empty() {
        return None;
    }
    let kept = out.trim_end_matches(is_space).len();
    out.truncate(kept);
    out.push('\n');
    Some(out)
}

// ---- XML

enum Node<'a> {
    Element { start: &'a str, end: Option<&'a str>, children: Vec<Node<'a>> },
    Text(&'a str),
    Other(&'a str),
}

impl Node<'_> {
    fn has_text(&self) -> bool {
        matches!(self, Node::Text(t) if !t.trim_matches(is_space).is_empty())
    }

    /// The node exactly as it was written.
    fn write_as_is(&self, out: &mut String) {
        match self {
            Node::Text(t) | Node::Other(t) => out.push_str(t),
            Node::Element { start, end, children } => {
                out.push_str(start);
                for child in children {
                    child.write_as_is(out);
                }
                if let Some(end) = end {
                    out.push_str(end);
                }
            }
        }
    }

    fn write(&self, out: &mut String, depth: usize) {
        match self {
            Node::Text(_) => {}
            Node::Other(t) => {
                new_line(out, depth);
                out.push_str(t);
            }
            Node::Element { start, end, children } => {
                new_line(out, depth);
                // An element that mixes text with tags is written as it was: its spacing can matter.
                if children.iter().any(Node::has_text) {
                    self.write_as_is(out);
                    return;
                }
                out.push_str(start);
                let inner: Vec<&Node> = children.iter().filter(|c| !matches!(c, Node::Text(_))).collect();
                for child in &inner {
                    child.write(out, depth + 1);
                }
                if let Some(end) = end {
                    if !inner.is_empty() {
                        new_line(out, depth);
                    }
                    out.push_str(end);
                }
            }
        }
    }
}

fn xml(s: &str) -> Option<String> {
    // Each open element's start tag, name and children so far.
    let mut stack: Vec<(&str, String, Vec<Node>)> = vec![("", String::new(), Vec::new())];
    for tok in tokens(s, false)? {
        match tok {
            Tok::Text(t) | Tok::Raw(t) => stack.last_mut()?.2.push(Node::Text(t)),
            Tok::Other(t) => stack.last_mut()?.2.push(Node::Other(t)),
            Tok::Start { raw, closed: true, .. } => {
                stack.last_mut()?.2.push(Node::Element { start: raw, end: None, children: Vec::new() })
            }
            Tok::Start { name, raw, closed: false } => stack.push((raw, name.to_string(), Vec::new())),
            Tok::End { name, raw } => {
                if stack.len() < 2 {
                    return None;
                }
                let (start, open, children) = stack.pop()?;
                if open != name {
                    return None;
                }
                stack.last_mut()?.2.push(Node::Element { start, end: Some(raw), children });
            }
        }
    }
    if stack.len() != 1 {
        return None;
    }
    let (_, _, top) = stack.pop()?;
    // Text outside the root element is not allowed, so anything but whitespace there is a mistake.
    if top.iter().any(Node::has_text) {
        return None;
    }
    let mut out = String::with_capacity(s.len() + s.len() / 8);
    for node in &top {
        node.write(&mut out, 0);
    }
    out.push('\n');
    Some(out)
}

// ---- Stylesheets

enum Rule {
    Comment(String),
    /// An at-rule without a block, like @import or @charset.
    Statement(String),
    Block { prelude: String, body: Body },
}

enum Body {
    Declarations(Vec<Declaration>),
    Rules(Vec<Rule>),
}

enum Declaration {
    Comment(String),
    Property(String),
}

struct Css<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Css<'a> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(|b| is_space(b as char)) {
            self.i += 1;
        }
    }

    fn comment(&mut self) -> Option<String> {
        let end = self.i + 2 + self.s[self.i + 2..].find("*/")? + 2;
        let text = self.s[self.i..end].to_string();
        self.i = end;
        Some(text)
    }

    /// Reads up to (not past) the first of `stops` outside strings, comments and brackets.
    fn read_until(&mut self, stops: &[u8]) -> Option<&'a str> {
        let from = self.i;
        let mut depth = 0i32;
        let bytes = self.s.as_bytes();
        while self.i < bytes.len() {
            let b = bytes[self.i];
            match b {
                b'"' | b'\'' => {
                    self.i += 1;
                    while self.i < bytes.len() && bytes[self.i] != b {
                        if bytes[self.i] == b'\\' {
                            self.i += 1;
                        }
                        self.i += 1;
                    }
                    if self.i >= bytes.len() {
                        return None;
                    }
                }
                b'/' if bytes.get(self.i + 1) == Some(&b'*') => {
                    self.i += 2 + self.s[self.i + 2..].find("*/")? + 1;
                }
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                _ if depth == 0 && stops.contains(&b) => return Some(&self.s[from..self.i]),
                _ => {}
            }
            self.i += 1;
        }
        Some(&self.s[from..self.i])
    }

    fn rules(&mut self, nested: bool) -> Option<Vec<Rule>> {
        let mut out = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None => return if nested { None } else { Some(out) },
                Some(b'}') => {
                    if !nested {
                        return None;
                    }
                    self.i += 1;
                    return Some(out);
                }
                Some(b'/') if self.s[self.i..].starts_with("/*") => out.push(Rule::Comment(self.comment()?)),
                Some(_) => {
                    let prelude = tidy(self.read_until(b"{;}")?);
                    match self.peek() {
                        Some(b';') => {
                            self.i += 1;
                            out.push(Rule::Statement(prelude));
                        }
                        Some(b'{') => {
                            self.i += 1;
                            let body = if self.holds_rules()? {
                                Body::Rules(self.rules(true)?)
                            } else {
                                Body::Declarations(self.declarations()?)
                            };
                            out.push(Rule::Block { prelude, body });
                        }
                        // A stray } or the end of the file in the middle of a rule.
                        _ => return None,
                    }
                }
            }
        }
    }

    /// Whether the block that has just opened holds rules (as @media does) rather than properties.
    fn holds_rules(&mut self) -> Option<bool> {
        let start = self.i;
        let found = self.read_until(b"{}");
        let rules = found.is_some() && self.peek() == Some(b'{');
        self.i = start;
        found.map(|_| rules)
    }

    fn declarations(&mut self) -> Option<Vec<Declaration>> {
        let mut out = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None => return None,
                Some(b'}') => {
                    self.i += 1;
                    return Some(out);
                }
                Some(b';') => self.i += 1,
                Some(b'/') if self.s[self.i..].starts_with("/*") => out.push(Declaration::Comment(self.comment()?)),
                Some(_) => {
                    let text = self.read_until(b";}")?;
                    let text = tidy(text);
                    if text.is_empty() {
                        continue;
                    }
                    out.push(Declaration::Property(match text.split_once(':') {
                        Some((name, value)) => format!("{}: {}", name.trim(), value.trim()),
                        None => text,
                    }));
                }
            }
        }
    }
}

/// Runs of whitespace outside strings become one space.
fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut quote: Option<char> = None;
    let mut space = false;
    let mut escaped = false;
    for c in text.trim_matches(is_space).chars() {
        if let Some(q) = quote {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        if is_space(c) {
            space = true;
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        if c == '"' || c == '\'' {
            quote = Some(c);
        }
        out.push(c);
    }
    out
}

fn write_rules(out: &mut String, rules: &[Rule], depth: usize) {
    let indent = "  ".repeat(depth);
    for (n, rule) in rules.iter().enumerate() {
        if n > 0 {
            out.push('\n');
        }
        match rule {
            Rule::Comment(c) => {
                out.push_str(&indent);
                out.push_str(c);
                out.push('\n');
            }
            Rule::Statement(s) => {
                out.push_str(&indent);
                out.push_str(s);
                out.push_str(";\n");
            }
            Rule::Block { prelude, body } => {
                out.push_str(&indent);
                out.push_str(prelude);
                match body {
                    Body::Declarations(list) if list.is_empty() => out.push_str(" {}\n"),
                    Body::Declarations(list) => {
                        out.push_str(" {\n");
                        for d in list {
                            out.push_str(&indent);
                            out.push_str("  ");
                            match d {
                                Declaration::Comment(c) => out.push_str(c),
                                Declaration::Property(p) => {
                                    out.push_str(p);
                                    out.push(';');
                                }
                            }
                            out.push('\n');
                        }
                        out.push_str(&indent);
                        out.push_str("}\n");
                    }
                    Body::Rules(inner) => {
                        out.push_str(" {\n");
                        write_rules(out, inner, depth + 1);
                        out.push_str(&indent);
                        out.push_str("}\n");
                    }
                }
            }
        }
    }
}

fn stylesheet(s: &str) -> Option<String> {
    let rules = Css { s, i: 0 }.rules(false)?;
    let mut out = String::with_capacity(s.len() + s.len() / 4);
    write_rules(&mut out, &rules, 0);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_break_at_blocks_and_keep_inline_text_exactly() {
        let src = "<?xml version=\"1.0\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head><body><div class=\"a\"><p>He said <i>hi</i>, then <a id=\"x\"/>left.</p><p>  Two  <b>b</b><span>c</span>  </p></div></body></html>";
        let out = beautify("a.xhtml", src).unwrap();
        assert_eq!(
            out,
            "<?xml version=\"1.0\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\n  <head>\n    <title>T</title>\n  </head>\n  <body>\n    <div class=\"a\">\n      <p>He said <i>hi</i>, then <a id=\"x\"/>left.</p>\n      <p>Two  <b>b</b><span>c</span></p>\n    </div>\n  </body>\n</html>\n"
        );
        // Tidying a tidy page changes nothing.
        assert_eq!(beautify("a.xhtml", &out), None);
    }

    #[test]
    fn pre_and_style_are_left_alone() {
        let src = "<html><head><style>p{a:b}\n  q{}</style></head><body><pre>  a\n    b  </pre></body></html>";
        let out = beautify("a.html", src).unwrap();
        assert!(out.contains("<style>p{a:b}\n  q{}</style>"));
        assert!(out.contains("<pre>  a\n    b  </pre>"));
    }

    #[test]
    fn pages_with_tags_that_do_not_match_are_left_alone() {
        assert_eq!(beautify("a.xhtml", "<html><body><p>one<p>two</body></html>"), None);
        assert_eq!(beautify("a.xhtml", "<html><body><p>open"), None);
    }

    #[test]
    fn plain_html_void_elements_need_no_end_tag() {
        let out = beautify("a.html", "<html><body><p>a<br>b</p><hr><img src=x></body></html>").unwrap();
        assert!(out.contains("<p>a<br>b</p>\n    <hr>"));
    }

    #[test]
    fn xml_is_indented_but_text_elements_stay_on_one_line() {
        let src = "<?xml version=\"1.0\"?><ncx><navMap><navPoint id=\"a\"><navLabel><text>Chapter <b>1</b></text></navLabel><content src=\"a.xhtml\"/></navPoint></navMap></ncx>";
        let out = beautify("toc.ncx", src).unwrap();
        assert_eq!(
            out,
            "<?xml version=\"1.0\"?>\n<ncx>\n  <navMap>\n    <navPoint id=\"a\">\n      <navLabel>\n        <text>Chapter <b>1</b></text>\n      </navLabel>\n      <content src=\"a.xhtml\"/>\n    </navPoint>\n  </navMap>\n</ncx>\n"
        );
        assert_eq!(beautify("toc.ncx", &out), None);
    }

    #[test]
    fn stylesheets_get_one_property_per_line() {
        let src = "@charset \"utf-8\";/* c */p,div{margin:0;  font-family:\"A  B\";background:url(data:image/png;base64,AAA)}@media screen{h1{color:red}}";
        let out = beautify("a.css", src).unwrap();
        assert_eq!(
            out,
            "@charset \"utf-8\";\n\n/* c */\n\np,div {\n  margin: 0;\n  font-family: \"A  B\";\n  background: url(data:image/png;base64,AAA);\n}\n\n@media screen {\n  h1 {\n    color: red;\n  }\n}\n"
        );
        assert_eq!(beautify("a.css", &out), None);
    }

    #[test]
    fn broken_stylesheets_are_left_alone() {
        assert_eq!(beautify("a.css", "p { color: red;"), None);
        assert_eq!(beautify("a.css", "p { color: red; }}"), None);
    }
}
