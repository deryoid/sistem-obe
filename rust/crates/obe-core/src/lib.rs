use serde::{Deserialize, Serialize};

/// Health check payload returned by the Rust OBE engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineStatus {
    pub service: &'static str,
    pub version: &'static str,
    pub healthy: bool,
}

/// Returns the current engine status for health verification.
#[must_use]
pub fn status() -> EngineStatus {
    EngineStatus {
        service: "obe-core",
        version: env!("CARGO_PKG_VERSION"),
        healthy: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_healthy_status() {
        let current = status();
        assert_eq!(current.service, "obe-core");
        assert!(current.healthy);
    }
}
