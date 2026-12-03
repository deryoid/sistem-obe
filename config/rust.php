<?php

return [
    'binary_path' => env(
        'RUST_BINARY_PATH',
        env('APP_ENV', 'local') === 'production'
            ? base_path('rust/target/release/obe-cli')
            : base_path('rust/target/debug/obe-cli'),
    ),

    'manifest_path' => env('RUST_MANIFEST_PATH', base_path('rust/Cargo.toml')),

    'timeout' => (int) env('RUST_TIMEOUT', 10),
];
