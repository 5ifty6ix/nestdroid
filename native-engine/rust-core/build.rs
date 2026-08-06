fn main() {
    cc::Build::new()
        .file("../cpp-glue/seccomp_filter.c")
        .include("../cpp-glue")
        .compile("seccomp_glue");

    println!("cargo:rustc-link-lib=log");
}
