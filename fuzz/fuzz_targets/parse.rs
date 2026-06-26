#![no_main]
//! Feed arbitrary bytes to the JSONX parser: it must always return `Ok`/`Err`
//! and never panic, overflow the stack, or loop forever on adversarial input.
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The byte-slice entry point accepts anything.
    let _ = jsonx::from_slice::<jsonx::Value>(data);

    // `from_str` requires valid UTF-8; exercise it on the inputs that qualify
    // so the string-specific paths get coverage too.
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = jsonx::from_str::<jsonx::Value>(text);
    }
});
