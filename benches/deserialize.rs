//! Deserialization benchmarks, with `serde_json` as a baseline.
//!
//! Run with: `cargo bench --bench deserialize`
//!
//! JSONX is a superset of JSON, so for a fair head-to-head both parsers are
//! handed the *same standard-JSON input* and asked for the same target type.
//! Each workload is its own group containing a `jsonx` and a `serde_json`
//! function, so criterion lines them up for comparison:
//!
//! * `value/*` — parsing into the dynamic value type (`jsonx::Value` vs
//!   `serde_json::Value`) across shapes that hit different scanner paths.
//! * `typed/servers` — deserializing into a concrete struct via serde derive.
//!
//! A final `jsonx_only` group exercises JSONX-specific syntax (typed integer
//! constructors and the extended `datetime` / `ip` / `ipport` / `bytes` types)
//! that has no `serde_json` equivalent, so those are measured on their own.
//!
//! Throughput is reported in bytes so results stay comparable across inputs.

use std::hint::black_box;
use std::net::{IpAddr, SocketAddr};

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use jsonx::{Bytes, DateTime, Value};
use serde::Deserialize;

const N: usize = 1_000;

/// Build a JSON/JSONX array literal whose `n` elements are produced by `elem`.
fn array(n: usize, mut elem: impl FnMut(usize) -> String) -> String {
    let mut s = String::with_capacity(n * 16);
    s.push('[');
    for i in 0..n {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&elem(i));
    }
    s.push(']');
    s
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Server {
    name: String,
    port: u16,
    weight: i32,
    tags: Vec<String>,
    nick: Option<String>,
}

/// Register a `jsonx` vs `serde_json` comparison for parsing `input` into each
/// crate's dynamic value type.
fn compare_value(c: &mut Criterion, name: &str, input: &str) {
    let mut group = c.benchmark_group(format!("value/{name}"));
    group.throughput(Throughput::Bytes(input.len() as u64));
    group.bench_function("jsonx", |b| {
        b.iter(|| jsonx::from_str::<Value>(black_box(input)).unwrap());
    });
    group.bench_function("serde_json", |b| {
        b.iter(|| serde_json::from_str::<serde_json::Value>(black_box(input)).unwrap());
    });
    group.finish();
}

fn bench_compare(c: &mut Criterion) {
    // Standard-JSON inputs that BOTH parsers accept.
    let numbers = array(N, |i| format!("{i}.5"));
    let strings_plain = array(N, |i| format!("\"item-{i}\""));
    let strings_escaped = array(N, |i| format!(r#""tab\tnl\n\"{i}\"""#));
    let objects = array(N, |i| {
        format!(r#"{{"name":"db-{i}","port":5432,"weight":-1,"tags":["a","b"],"nick":null}}"#)
    });

    // Dynamic value parsing, head to head.
    compare_value(c, "numbers", &numbers);
    compare_value(c, "strings_plain", &strings_plain);
    compare_value(c, "strings_escaped", &strings_escaped);
    compare_value(c, "objects", &objects);

    // Typed struct deserialization on the same `objects` input, head to head.
    let mut group = c.benchmark_group("typed/servers");
    group.throughput(Throughput::Bytes(objects.len() as u64));
    group.bench_function("jsonx", |b| {
        b.iter(|| jsonx::from_str::<Vec<Server>>(black_box(&objects)).unwrap());
    });
    group.bench_function("serde_json", |b| {
        b.iter(|| serde_json::from_str::<Vec<Server>>(black_box(&objects)).unwrap());
    });
    group.finish();
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Record {
    #[serde(with = "jsonx::ip")]
    addr: IpAddr,
    #[serde(with = "jsonx::ipport")]
    listen: SocketAddr,
    blob: Bytes,
    #[serde(with = "jsonx::datetime")]
    ts: DateTime,
}

/// JSONX-specific syntax with no `serde_json` counterpart — measured alone so
/// the cost of the extended features is still visible.
fn bench_jsonx_only(c: &mut Criterion) {
    let typed_ints = array(N, |i| format!("int({i})"));
    let extended = array(N, |i| {
        format!(
            r#"{{ts:datetime("2024-01-02T15:04:05Z"),addr:ip("10.0.0.{}"),listen:ipport("10.0.0.1:8080"),blob:bytes("aGVsbG8=")}}"#,
            i % 256
        )
    });
    let records = array(N, |i| {
        format!(
            r#"{{addr:ip("10.0.0.{}"),listen:ipport("[::1]:8080"),blob:bytes("aGVsbG8="),ts:datetime("2020-06-01T08:30:00Z")}}"#,
            i % 256
        )
    });

    let mut group = c.benchmark_group("jsonx_only");
    for (name, input) in [("typed_ints", &typed_ints), ("extended", &extended)] {
        group.throughput(Throughput::Bytes(input.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), input, |b, input| {
            b.iter(|| jsonx::from_str::<Value>(black_box(input)).unwrap());
        });
    }
    group.throughput(Throughput::Bytes(records.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("records"), &records, |b, input| {
        b.iter(|| jsonx::from_str::<Vec<Record>>(black_box(input)).unwrap());
    });
    group.finish();
}

criterion_group!(benches, bench_compare, bench_jsonx_only);
criterion_main!(benches);
