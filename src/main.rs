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

#[tokio::main]
async fn main() {
    let app = App::parse();

    // The listing and emit subcommands need neither config nor a runtime, so
    // they are handled before scalo's lifecycle tries to load one.
    if let Some(code) = app.handle_local_command() {
        std::process::exit(code);
    }

<<<<<<< HEAD
    // Boxed because clippy's large_futures rejects this future at 16480 bytes.
=======
>>>>>>> origin/main
    if let Err(e) = Box::pin(scalo::cli::run_app(app)).await {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    }
}
