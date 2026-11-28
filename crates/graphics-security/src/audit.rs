use std::sync::{Arc, Mutex};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditSeverity {
    Info,
    Warning,
    Violation,
    Critical,
}

#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub timestamp: SystemTime,
    pub severity: AuditSeverity,
    pub operation: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct SecurityAuditLog {
    events: Arc<Mutex<Vec<SecurityEvent>>>,
}

impl SecurityAuditLog {
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn record(&self, severity: AuditSeverity, operation: impl Into<String>, message: impl Into<String>) {
        if let Ok(mut lock) = self.events.lock() {
            lock.push(SecurityEvent {
                timestamp: SystemTime::now(),
                severity,
                operation: operation.into(),
                message: message.into(),
            });
        }
    }

    pub fn get_violations(&self) -> Vec<SecurityEvent> {
        if let Ok(lock) = self.events.lock() {
            lock.iter()
                .filter(|e| matches!(e.severity, AuditSeverity::Violation | AuditSeverity::Critical))
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn clear(&self) {
        if let Ok(mut lock) = self.events.lock() {
            lock.clear();
        }
    }
}
