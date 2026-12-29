// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Binary entry point.

use clap::Parser;
use dfe_transform_elastic::cli::App;

// Every binary gets a global allocator; hyperi-ci enables this feature on
// spike/alpha/beta/release. Local dev stays on the system allocator.
#[cfg(feature = "jemalloc")]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

// A build at the x86-64-v3 floor refuses an older CPU with a message instead of SIGILL.
scalo::require_cpu_floor!();

fn main() {
    let app = App::parse();

    // The listing and emit subcommands need neither config nor a runtime, so
    // they are handled before scalo's lifecycle tries to load one.
    if let Some(code) = app.handle_local_command() {
        std::process::exit(code);
    }

    let runtime = match scalo::runtime::multi_thread().build() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("fatal: runtime: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = runtime.block_on(Box::pin(scalo::cli::run_app(app))) {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    }
}
