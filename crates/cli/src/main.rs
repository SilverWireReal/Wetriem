use std::env;

fn usage() {
    eprintln!("Usage: cargo run -- render <input.html> <out.png> --width <w> --height <h>");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 7 || args[1] != "render" {
        usage();
        std::process::exit(1);
    }

    let input = &args[2];
    let output = &args[3];
    let mut width = 800;
    let mut height = 600;

    let mut i = 4;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--width" => width = args[i + 1].parse().unwrap_or(800),
            "--height" => height = args[i + 1].parse().unwrap_or(600),
            _ => {}
        }
        i += 2;
    }

    if let Err(err) = engine::render_file_to_png(input, output, width, height) {
        eprintln!("render failed: {err}");
        std::process::exit(1);
    }
}
