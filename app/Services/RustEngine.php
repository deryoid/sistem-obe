<?php

namespace App\Services;

use Illuminate\Support\Facades\Process;
use JsonException;
use RuntimeException;

class RustEngine
{
    /**
     * Create a new Rust engine service instance.
     */
    public function __construct(
        private ?string $binaryPath = null,
        private ?string $manifestPath = null,
        private ?int $timeout = null,
    ) {
        $configuredBinaryPath = config('rust.binary_path');
        $configuredManifestPath = config('rust.manifest_path');
        $configuredTimeout = config('rust.timeout', 10);

        $this->binaryPath ??= is_string($configuredBinaryPath) ? $configuredBinaryPath : null;
        $this->manifestPath ??= is_string($configuredManifestPath) ? $configuredManifestPath : null;
        $this->timeout ??= is_numeric($configuredTimeout) ? (int) $configuredTimeout : 10;
    }

    /**
     * Check the health status of the Rust engine.
     *
     * @return array{service: string, version: string, healthy: bool}
     */
    public function health(): array
    {
        /** @var array{service: string, version: string, healthy: bool} $decoded */
        $decoded = $this->run(['health']);

        return $decoded;
    }

    /**
     * Execute a Rust CLI command and decode its JSON output.
     *
     * @param  list<string>  $arguments
     * @return array<string, mixed>
     */
    public function run(array $arguments): array
    {
        $command = $this->buildCommand($arguments);

        $result = Process::timeout($this->timeout ?? 10)->run($command);

        if ($result->failed()) {
            $errorMessage = trim($result->errorOutput() ?: $result->output());

            throw new RuntimeException(
                sprintf('Rust engine command failed: %s', $errorMessage)
            );
        }

        try {
            $decoded = json_decode(trim($result->output()), true, 512, JSON_THROW_ON_ERROR);
        } catch (JsonException $exception) {
            throw new RuntimeException(
                sprintf('Invalid JSON returned by Rust engine: %s', $exception->getMessage()),
                previous: $exception,
            );
        }

        if (! is_array($decoded)) {
            throw new RuntimeException('Rust engine returned a non-object JSON payload.');
        }

        /** @var array<string, mixed> $decoded */
        return $decoded;
    }

    /**
     * Build the command array for executing the Rust binary or Cargo fallback.
     *
     * @param  list<string>  $arguments
     * @return list<string>
     */
    private function buildCommand(array $arguments): array
    {
        if ($this->binaryPath !== null && is_file($this->binaryPath) && is_executable($this->binaryPath)) {
            return [$this->binaryPath, ...$arguments];
        }

        return [
            'cargo',
            'run',
            '--quiet',
            '--manifest-path',
            $this->manifestPath ?? base_path('rust/Cargo.toml'),
            '--bin',
            'obe-cli',
            '--',
            ...$arguments,
        ];
    }
}
