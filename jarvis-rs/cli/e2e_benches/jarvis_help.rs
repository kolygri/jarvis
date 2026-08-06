#![allow(clippy::expect_used)]

use std::process::Command;

use divan::Bencher;

fn main() {
    divan::main();
}

/// Exercises the Bazel-backed end-to-end benchmark path with a cheap,
/// deterministic Jarvis invocation. Richer scenarios can add separate
/// benchmark binaries without making the shared harness depend on them.
#[divan::bench(sample_count = 20, sample_size = 1)]
fn jarvis_help(bencher: Bencher) {
    let jarvis = jarvis_utils_cargo_bin::cargo_bin("jarvis")
        .expect("jarvis binary should be available through Bazel runfiles");

    bencher.bench_local(move || {
        let output = Command::new(&jarvis)
            .arg("--help")
            .output()
            .expect("jarvis --help should run");
        assert!(output.status.success(), "jarvis --help should succeed");
    });
}
