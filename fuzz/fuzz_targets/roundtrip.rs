#![no_main]
//! Round-trip invariant: any value the parser accepts must serialize, and that
//! serialized form must parse back to an equal value. This catches serializer
//! bugs and parser/serializer disagreements (e.g. a value that prints in a way
//! it can't read back, or that mutates across a round-trip).
//!
//! This is sound for floats because `Value` derives `PartialEq` and the number
//! formatter is shortest *round-trippable* (see `src/number.rs`); the parser
//! only ever produces finite floats, so no NaN/Inf equality traps apply.
use libfuzzer_sys::fuzz_target;
use jsonx::Value;

fuzz_target!(|data: &[u8]| {
    let Ok(value) = jsonx::from_slice::<Value>(data) else {
        return;
    };

    // Serializing a value we just parsed must always succeed.
    let text = jsonx::to_string(&value).expect("serializing a parsed Value must not fail");

    // ...and parsing it back must yield the identical value.
    let reparsed: Value =
        jsonx::from_str(&text).expect("re-parsing our own serializer output must succeed");
    assert_eq!(value, reparsed, "round-trip changed the value: {text}");

    // The pretty/indented form must round-trip to the same value as well.
    let pretty = jsonx::to_string_pretty(&value).expect("pretty-serializing must not fail");
    let reparsed_pretty: Value =
        jsonx::from_str(&pretty).expect("re-parsing pretty output must succeed");
    assert_eq!(value, reparsed_pretty, "pretty round-trip changed the value");
});
