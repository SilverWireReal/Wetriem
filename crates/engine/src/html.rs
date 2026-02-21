use std::collections::HashMap;

use crate::dom::Node;

#[derive(Debug, Clone, PartialEq)]
pub enum HtmlToken {
    StartTag {
        name: String,
        attrs: HashMap<String, String>,
    },
    EndTag(String),
    Text(String),
}

pub fn tokenize(input: &str) -> Vec<HtmlToken> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let bytes = input.as_bytes();

    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(close) = input[i..].find('>') {
                let raw = input[i + 1..i + close].trim();
                if let Some(stripped) = raw.strip_prefix('/') {
                    tokens.push(HtmlToken::EndTag(stripped.trim().to_lowercase()));
                } else {
                    let (name, attrs) = parse_tag(raw);
                    if !name.is_empty() {
                        tokens.push(HtmlToken::StartTag { name, attrs });
                    }
                }
                i += close + 1;
            } else {
                break;
            }
        } else {
            let next = input[i..].find('<').unwrap_or(input.len() - i);
            let t = input[i..i + next].trim();
            if !t.is_empty() {
                tokens.push(HtmlToken::Text(t.to_string()));
            }
            i += next;
        }
    }

    tokens
}

fn parse_tag(raw: &str) -> (String, HashMap<String, String>) {
    let mut chars = raw.chars().peekable();
    let mut name = String::new();
    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            break;
        }
        name.push(*c);
        chars.next();
    }
    let mut attrs = HashMap::new();

    loop {
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            break;
        }

        let mut key = String::new();
        while let Some(c) = chars.peek() {
            if *c == '=' || c.is_whitespace() {
                break;
            }
            key.push(*c);
            chars.next();
        }

        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }

        let mut value = String::new();
        if matches!(chars.peek(), Some('=')) {
            chars.next();
            while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
                chars.next();
            }
            if matches!(chars.peek(), Some('"')) {
                chars.next();
                while let Some(c) = chars.peek() {
                    if *c == '"' {
                        chars.next();
                        break;
                    }
                    value.push(*c);
                    chars.next();
                }
            } else {
                while let Some(c) = chars.peek() {
                    if c.is_whitespace() {
                        break;
                    }
                    value.push(*c);
                    chars.next();
                }
            }
        }

        if !key.is_empty() {
            attrs.insert(key.to_lowercase(), value);
        }
    }

    (name.to_lowercase(), attrs)
}

pub fn parse_document(input: &str) -> Node {
    let tokens = tokenize(input);
    let mut parser = Parser { tokens, pos: 0 };
    parser
        .parse_nodes("html")
        .unwrap_or_else(|| Node::element("html", HashMap::new(), vec![]))
}

struct Parser {
    tokens: Vec<HtmlToken>,
    pos: usize,
}

impl Parser {
    fn parse_nodes(&mut self, expected_root: &str) -> Option<Node> {
        let mut stack: Vec<Node> = vec![];
        let mut root: Option<Node> = None;

        while self.pos < self.tokens.len() {
            match self.tokens[self.pos].clone() {
                HtmlToken::StartTag { name, attrs } => {
                    stack.push(Node::element(name, attrs, vec![]));
                }
                HtmlToken::EndTag(name) => {
                    if let Some(node) = stack.pop() {
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(node);
                        } else if name == expected_root {
                            root = Some(node);
                        } else {
                            root = Some(node);
                        }
                    }
                }
                HtmlToken::Text(text) => {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(Node::text(text));
                    }
                }
            }
            self.pos += 1;
        }

        while stack.len() > 1 {
            let node = stack.pop().unwrap();
            stack.last_mut().unwrap().children.push(node);
        }

        root.or_else(|| stack.pop())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_basic_html() {
        let t = tokenize(r#"<div id="a" class="x">hello</div>"#);
        assert_eq!(t.len(), 3);
        match &t[0] {
            HtmlToken::StartTag { name, attrs } => {
                assert_eq!(name, "div");
                assert_eq!(attrs.get("id").unwrap(), "a");
            }
            _ => panic!("expected start tag"),
        }
    }

    #[test]
    fn parses_nested_nodes() {
        let doc = parse_document("<html><body><div></div></body></html>");
        let html = doc.as_element().unwrap();
        assert_eq!(html.tag_name, "html");
        assert_eq!(doc.children[0].as_element().unwrap().tag_name, "body");
    }
}
