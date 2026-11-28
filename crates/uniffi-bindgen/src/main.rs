//! UniFFI's bindings generator, at the version the dietrx crate uses:
//! `cargo run -p uniffi-bindgen -- generate --library <libdietrx.so>
//! --language kotlin --out-dir <dir>`.

fn main() {
    uniffi::uniffi_bindgen_main()
}
