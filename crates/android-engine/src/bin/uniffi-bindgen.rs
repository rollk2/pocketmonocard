//! UniFFI's bindings generator, built from this crate's own UniFFI so
//! the Kotlin it writes matches the library (scripts/android.sh).

fn main() {
    uniffi::uniffi_bindgen_main()
}
