fn main() {
    // NDK r26 defaults to 4 KiB. Support devices with 16 KiB pages too.
    println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
}
