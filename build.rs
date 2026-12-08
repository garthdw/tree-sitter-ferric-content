//! Compiles the parser `tree-sitter generate` wrote from `grammar.js`.

fn main() {
    let source = std::path::Path::new("src");
    let parser = source.join("parser.c");
    cc::Build::new()
        .std("c11")
        .include(source)
        .file(&parser)
        .compile("tree-sitter-ferric-content");
    println!("cargo:rerun-if-changed={}", parser.display());
}
