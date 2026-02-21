use std::{fs, path::PathBuf};

use engine::{layout::snapshot_layout, render_document, render_file_to_png};

#[test]
fn golden_layout_snapshot() {
    let input = r#"
    <html><body style="padding: 10px; margin: 0px;">
      <style>
        div { margin: 5px; padding: 3px; }
        .a { background-color: red; height: 20px; }
        #b { background-color: blue; height: 15px; }
      </style>
      <div class="a"></div>
      <div id="b"></div>
    </body></html>
    "#;

    let result = render_document(input, 200, 120);
    let snapshot = snapshot_layout(&result.layout_root);
    let expected = r#"{tag:Some("html"),x:0,y:0,w:200,h:120,bg:None}
  {tag:Some("body"),x:0,y:0,w:200,h:75,bg:None}
    {tag:Some("style"),x:10,y:10,w:180,h:0,bg:None}
    {tag:Some("div"),x:15,y:15,w:170,h:20,bg:Some("red")}
    {tag:Some("div"),x:15,y:45,w:170,h:15,bg:Some("blue")}
"#;
    assert_eq!(snapshot, expected);
}

#[test]
fn end_to_end_png_pixels() {
    let out = PathBuf::from("../../target/test-output.png");
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    if out.exists() {
        fs::remove_file(&out).unwrap();
    }

    render_file_to_png("../../examples/hello.html", &out, 200, 200).unwrap();
    let bytes = fs::read(&out).unwrap();

    let (width, _height, data) = engine::raster::decode_png_rgba(&bytes).unwrap();

    let pixel = |x: usize, y: usize| -> [u8; 4] {
        let idx = (y * width as usize + x) * 4;
        [data[idx], data[idx + 1], data[idx + 2], data[idx + 3]]
    };

    assert_eq!(pixel(20, 20), [255, 136, 0, 255]);
    assert_eq!(pixel(20, 140), [0, 0, 255, 255]);
}
