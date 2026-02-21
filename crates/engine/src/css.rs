use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    Tag(String),
    Class(String),
    Id(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub selector: Selector,
    pub declarations: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}

pub fn parse_stylesheet(input: &str) -> Stylesheet {
    let mut rules = vec![];

    for chunk in input.split('}') {
        let trimmed = chunk.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((sel_raw, decl_raw)) = trimmed.split_once('{') {
            let selector = parse_selector(sel_raw.trim());
            let mut declarations = HashMap::new();
            for decl in decl_raw.split(';') {
                if let Some((k, v)) = decl.split_once(':') {
                    declarations.insert(k.trim().to_lowercase(), v.trim().to_string());
                }
            }
            if let Some(selector) = selector {
                rules.push(Rule {
                    selector,
                    declarations,
                });
            }
        }
    }

    Stylesheet { rules }
}

pub fn parse_stylesheet_from_html(html: &str) -> Stylesheet {
    let mut css = String::new();
    let mut rest = html;
    loop {
        let Some(start) = rest.find("<style>") else {
            break;
        };
        let after_start = &rest[start + "<style>".len()..];
        let Some(end) = after_start.find("</style>") else {
            break;
        };
        css.push_str(&after_start[..end]);
        css.push('\n');
        rest = &after_start[end + "</style>".len()..];
    }
    parse_stylesheet(&css)
}

fn parse_selector(s: &str) -> Option<Selector> {
    if let Some(c) = s.strip_prefix('.') {
        Some(Selector::Class(c.to_string()))
    } else if let Some(id) = s.strip_prefix('#') {
        Some(Selector::Id(id.to_string()))
    } else if !s.is_empty() {
        Some(Selector::Tag(s.to_lowercase()))
    } else {
        None
    }
}

pub fn specificity(selector: &Selector) -> u8 {
    match selector {
        Selector::Tag(_) => 1,
        Selector::Class(_) => 10,
        Selector::Id(_) => 100,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_css() {
        let sheet = parse_stylesheet("div { width: 100px; background-color: #ff0000; }");
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].declarations.get("width").unwrap(), "100px");
    }

    #[test]
    fn parses_style_blocks_from_html() {
        let html = "<style>div { height: 20px; }</style>";
        let sheet = parse_stylesheet_from_html(html);
        assert_eq!(sheet.rules.len(), 1);
    }
}
