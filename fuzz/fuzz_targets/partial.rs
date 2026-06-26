#![no_main]
//! Non-greedy decoding invariant for [`jsonx::from_str_partial`]: the returned
//! offset must be a valid char boundary within the input, and the prefix it
//! reports as consumed must itself parse as a single complete value equal to the
//! one returned.
use libfuzzer_sys::fuzz_target;
use jsonx::Value;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok((value, offset)) = jsonx::from_str_partial::<Value>(text) else {
        return;
    };

    // The reported offset must be a usable index into the input.
    assert!(offset <= text.len(), "offset {offset} past end {}", text.len());
    assert!(
        text.is_char_boundary(offset),
        "offset {offset} is not on a char boundary"
    );

    // `text[..offset]` is exactly one value plus trailing whitespace, so a full
    // (whole-input) parse of that prefix must succeed and produce the same value.
    let prefix = &text[..offset];
    let full: Value = jsonx::from_str(prefix)
        .expect("prefix consumed by from_str_partial must parse as a complete value");
    assert_eq!(value, full, "partial and full parse of the same prefix disagree");
});
