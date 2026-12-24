fn main() {
    // Paksa Cargo menjalankan ulang skrip ini bila ada file .slint yang berubah,
    // supaya `include_modules!` tidak memakai hasil kompilasi lama.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ui");
    slint_build::compile("ui/app.slint").expect("gagal mengompilasi file .slint");
}
