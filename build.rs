// build.rs

fn main() {
    slint_build::compile("ui/ui.slint").unwrap();
}