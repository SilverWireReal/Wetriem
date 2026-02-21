use std::collections::HashMap;

use crate::css::{specificity, Selector, Stylesheet};
use crate::dom::{ElementData, Node, NodeType};

#[derive(Debug, Clone, PartialEq)]
pub struct StyledNode {
    pub node: Node,
    pub specified_values: HashMap<String, String>,
    pub children: Vec<StyledNode>,
}

pub fn resolve_styles(root: &Node, stylesheet: &Stylesheet) -> StyledNode {
    style_node(root, stylesheet)
}

fn style_node(node: &Node, stylesheet: &Stylesheet) -> StyledNode {
    let mut specified_values = HashMap::new();
    if let Some(element) = node.as_element() {
        apply_rules(element, stylesheet, &mut specified_values);
        apply_inline(element, &mut specified_values);
    }

    let children = node
        .children
        .iter()
        .map(|child| style_node(child, stylesheet))
        .collect();

    StyledNode {
        node: node.clone(),
        specified_values,
        children,
    }
}

fn apply_rules(
    element: &ElementData,
    stylesheet: &Stylesheet,
    target: &mut HashMap<String, String>,
) {
    let mut matched = vec![];
    for (idx, rule) in stylesheet.rules.iter().enumerate() {
        if matches_selector(element, &rule.selector) {
            matched.push((specificity(&rule.selector), idx, &rule.declarations));
        }
    }
    matched.sort_by_key(|(spec, idx, _)| (*spec, *idx));
    for (_, _, declarations) in matched {
        for (k, v) in declarations {
            target.insert(k.clone(), v.clone());
        }
    }
}

fn apply_inline(element: &ElementData, target: &mut HashMap<String, String>) {
    if let Some(style) = element.attributes.get("style") {
        for decl in style.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                target.insert(k.trim().to_lowercase(), v.trim().to_string());
            }
        }
    }
}

fn matches_selector(element: &ElementData, selector: &Selector) -> bool {
    match selector {
        Selector::Tag(tag) => &element.tag_name == tag,
        Selector::Class(class) => element
            .attributes
            .get("class")
            .map(|c| c.split_whitespace().any(|name| name == class))
            .unwrap_or(false),
        Selector::Id(id) => element.attributes.get("id") == Some(id),
    }
}

pub fn is_element(styled: &StyledNode) -> bool {
    matches!(styled.node.node_type, NodeType::Element(_))
}

#[cfg(test)]
mod tests {
    use crate::{css::parse_stylesheet, html::parse_document};

    use super::*;

    #[test]
    fn cascade_prefers_higher_specificity_and_inline() {
        let dom = parse_document(
            r#"<html><body><div id="x" class="c" style="width: 50px"></div></body></html>"#,
        );
        let css = parse_stylesheet(
            r#"
            div { width: 10px; }
            .c { width: 20px; }
            #x { width: 30px; }
            "#,
        );
        let styled = resolve_styles(&dom, &css);
        let div = &styled.children[0].children[0];
        assert_eq!(div.specified_values.get("width").unwrap(), "50px");
    }
}
