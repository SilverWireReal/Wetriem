use crate::{color::parse_color, layout::LayoutBox};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub color: [u8; 4],
}

pub fn build_display_list(root: &LayoutBox) -> Vec<DrawRect> {
    let mut list = vec![];
    walk(root, &mut list);
    list
}

fn walk(node: &LayoutBox, out: &mut Vec<DrawRect>) {
    if let Some(bg) = &node.background {
        if let Some(c) = parse_color(bg) {
            out.push(DrawRect {
                x: node.rect.x,
                y: node.rect.y,
                width: node.rect.width,
                height: node.rect.height,
                color: [c.r, c.g, c.b, c.a],
            });
        }
    }

    for child in &node.children {
        walk(child, out);
    }
}
