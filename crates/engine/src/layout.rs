use crate::style::{is_element, StyledNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBox {
    pub rect: Rect,
    pub background: Option<String>,
    pub children: Vec<LayoutBox>,
    pub tag: Option<String>,
}

pub fn layout_tree(root: &StyledNode, viewport_width: i32, viewport_height: i32) -> LayoutBox {
    let mut current_y = 0;
    let mut children = vec![];

    for child in &root.children {
        if is_element(child) {
            let b = layout_block(child, 0, &mut current_y, viewport_width);
            children.push(b);
        }
    }

    LayoutBox {
        rect: Rect {
            x: 0,
            y: 0,
            width: viewport_width,
            height: viewport_height,
        },
        background: None,
        children,
        tag: root.node.as_element().map(|e| e.tag_name.clone()),
    }
}

fn px(value: Option<&String>, default: i32) -> i32 {
    value
        .and_then(|v| v.strip_suffix("px"))
        .and_then(|n| n.parse::<i32>().ok())
        .unwrap_or(default)
}

fn layout_block(
    node: &StyledNode,
    parent_x: i32,
    current_y: &mut i32,
    containing_width: i32,
) -> LayoutBox {
    let margin = px(node.specified_values.get("margin"), 0);
    let padding = px(node.specified_values.get("padding"), 0);

    let width = px(
        node.specified_values.get("width"),
        (containing_width - margin * 2).max(0),
    );

    let x = parent_x + margin;
    let y = *current_y + margin;

    let mut child_y = y + padding;
    let mut children = vec![];
    for child in &node.children {
        if is_element(child) {
            let b = layout_block(child, x + padding, &mut child_y, width - padding * 2);
            children.push(b);
        }
    }

    let explicit_height = node.specified_values.get("height").map(|h| px(Some(h), 0));
    let content_height = (child_y - (y + padding)).max(0);
    let height = explicit_height.unwrap_or(content_height + padding * 2);

    *current_y = y + height + margin;

    LayoutBox {
        rect: Rect {
            x,
            y,
            width,
            height,
        },
        background: node.specified_values.get("background-color").cloned(),
        children,
        tag: node.node.as_element().map(|e| e.tag_name.clone()),
    }
}

pub fn snapshot_layout(root: &LayoutBox) -> String {
    fn write(node: &LayoutBox, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth);
        out.push_str(&format!(
            "{}{{tag:{:?},x:{},y:{},w:{},h:{},bg:{:?}}}\n",
            indent,
            node.tag,
            node.rect.x,
            node.rect.y,
            node.rect.width,
            node.rect.height,
            node.background
        ));
        for child in &node.children {
            write(child, depth + 1, out);
        }
    }
    let mut s = String::new();
    write(root, 0, &mut s);
    s
}
