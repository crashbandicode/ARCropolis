// Marks this crate as the host harness: the main crate compiles its Switch-only helpers here too.
fn main() {
    println!("cargo:rustc-cfg=arcrop_host_harness");
}
