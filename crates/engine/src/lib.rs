pub mod color;
pub mod css;
pub mod dom;
pub mod html;
pub mod layout;
pub mod paint;
pub mod raster;
pub mod style;

use std::fs;
use std::path::Path;

use css::Stylesheet;
use dom::Node;
use layout::LayoutBox;

pub struct RenderResult {
    pub dom: Node,
    pub stylesheet: Stylesheet,
    pub layout_root: LayoutBox,
    pub pixels: Vec<u8>,
}

pub fn render_document(input: &str, width: u32, height: u32) -> RenderResult {
    let dom = html::parse_document(input);
    let stylesheet = css::parse_stylesheet_from_html(input);
    let styled = style::resolve_styles(&dom, &stylesheet);
    let layout_root = layout::layout_tree(&styled, width as i32, height as i32);
    let commands = paint::build_display_list(&layout_root);
    let pixels = raster::rasterize(width, height, &commands);

    RenderResult {
        dom,
        stylesheet,
        layout_root,
        pixels,
    }
}

pub fn render_file_to_png(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
    width: u32,
    height: u32,
) -> Result<(), String> {
    let html = fs::read_to_string(&input_path).map_err(|e| e.to_string())?;
    let rendered = render_document(&html, width, height);
    raster::write_png(output_path.as_ref(), width, height, &rendered.pixels)
}
