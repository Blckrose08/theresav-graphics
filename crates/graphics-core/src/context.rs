use std::sync::Arc;
use graphics_memory::MemoryManager;
use graphics_security::{SecurityAuditLog, SecurityLimits, SecurityProfile};

#[derive(Debug, Clone)]
pub struct EngineContext {
    security_profile: SecurityProfile,
    security_limits: SecurityLimits,
    memory_manager: Arc<MemoryManager>,
    audit_log: SecurityAuditLog,
}

impl EngineContext {
    pub fn new(profile: SecurityProfile, custom_memory_limit: Option<u64>) -> Self {
        let mut limits = profile.default_limits();
        if let Some(custom_mem) = custom_memory_limit {
            // Memory limit tidak boleh melebihi batas profil jika dalam profil Strict/Hardened
            if profile == SecurityProfile::Standard || custom_mem <= limits.max_memory_bytes {
                limits.max_memory_bytes = custom_mem;
            }
        }

        let memory_manager = MemoryManager::new(limits.max_memory_bytes);
        let audit_log = SecurityAuditLog::new();

        Self {
            security_profile: profile,
            security_limits: limits,
            memory_manager,
            audit_log,
        }
    }

    pub fn security_profile(&self) -> SecurityProfile {
        self.security_profile
    }

    pub fn security_limits(&self) -> &SecurityLimits {
        &self.security_limits
    }

    pub fn memory_manager(&self) -> &Arc<MemoryManager> {
        &self.memory_manager
    }

    pub fn audit_log(&self) -> &SecurityAuditLog {
        &self.audit_log
    }
}

impl Default for EngineContext {
    fn default() -> Self {
        Self::new(SecurityProfile::Standard, None)
    }
}
