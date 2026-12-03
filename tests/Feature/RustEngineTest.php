<?php

use App\Services\RustEngine;

test('rust engine returns healthy status', function () {
    $status = app(RustEngine::class)->health();

    expect($status)
        ->toBeArray()
        ->and($status['service'])->toBe('obe-core')
        ->and($status['healthy'])->toBeTrue();
});
