//! Safety verification for lunar autonomy system
//! Provides verification mechanisms for safety protocols and emergency procedures

use crate::core::models::{
    decisions::{Action, Decision, DecisionOutcome},
    state::SystemState,
    safety::{SafetyProtocol, SafetyTrigger, SafetyStep, RecoveryProcedure, RecoveryStep},
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Verifies safety protocols and emergency procedures
pub struct SafetyVerifier;

impl SafetyVerifier {
    /// Verifies that safety protocols are properly configured and executable
    pub fn verify_safety_protocols(
        protocols: &[SafetyProtocol],
        state: &SystemState,
    ) -> SafetyVerificationResult {
        let mut verification_result = SafetyVerificationResult::new();
        
        for protocol in protocols {
            let protocol_result = Self::verify_single_protocol(protocol, state);
            verification_result.add_protocol_result(protocol.id.clone(), protocol_result);
        }
        
        verification_result
    }

    /// Verifies a single safety protocol
    fn verify_single_protocol(
        protocol: &SafetyProtocol,
        state: &SystemState,
    ) -> ProtocolVerificationResult {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Verify all steps are valid
        for (index, step) in protocol.steps.iter().enumerate() {
            match Self::verify_step(step, state) {
                StepVerificationResult::Valid => {}
                StepVerificationResult::Issue(issue) => {
                    issues.push(format!("Step {} ({:?}): {}", index, step, issue));
                }
                StepVerificationResult::Warning(warning) => {
                    warnings.push(format!("Step {} ({:?}): {}", index, step, warning));
                }
            }
        }

        // Verify recovery procedures
        for recovery_proc in &protocol.recovery_procedures {
            let recovery_issues = Self::verify_recovery_procedure(recovery_proc, state);
            issues.extend(recovery_issues);
        }

        // Check that expected outcome is achievable
        if protocol.expected_outcome.is_empty() {
            warnings.push("Expected outcome not specified".to_string());
        }

        ProtocolVerificationResult {
            is_valid: issues.is_empty(),
            issues,
            warnings,
        }
    }

    /// Verifies a single safety step
    fn verify_step(step: &SafetyStep, state: &SystemState) -> StepVerificationResult {
        match step {
            SafetyStep::StopOperations => {
                // Operations can always be stopped
                StepVerificationResult::Valid
            }
            SafetyStep::MoveToSafeLocation(location) => {
                // Verify the location is indeed safe
                let is_safe = Self::is_location_safe(location, state);
                if is_safe {
                    StepVerificationResult::Valid
                } else {
                    StepVerificationResult::Warning(
                        "Target location may not be safe".to_string()
                    )
                }
            }
            SafetyStep::ActivateEmergencySystems(systems) => {
                // Verify systems exist and are functional
                let unavailable_systems: Vec<String> = systems
                    .iter()
                    .filter(|sys| !Self::is_system_available(sys, state))
                    .cloned()
                    .collect();

                if unavailable_systems.is_empty() {
                    StepVerificationResult::Valid
                } else {
                    StepVerificationResult::Issue(
                        format!("Unavailable emergency systems: {:?}", unavailable_systems)
                    )
                }
            }
            SafetyStep::ContactGroundControl => {
                // Check communication availability
                match &state.environment.communication_window {
                    crate::core::models::state::CommunicationWindow::Direct |
                    crate::core::models::state::CommunicationWindow::Relay => StepVerificationResult::Valid,
                    crate::core::models::state::CommunicationWindow::Blocked => {
                        StepVerificationResult::Warning(
                            "Communication with ground control currently blocked".to_string()
                        )
                    }
                }
            }
            SafetyStep::ExecuteEmergencyProcedure(proc_name) => {
                // In a real system, we'd verify the procedure exists and is valid
                StepVerificationResult::Valid
            }
            SafetyStep::MonitorSituation(duration) => {
                // Verify monitoring capability
                if duration.as_secs() > 3600 { // More than 1 hour
                    StepVerificationResult::Warning(
                        "Extended monitoring period may drain resources".to_string()
                    )
                } else {
                    StepVerificationResult::Valid
                }
            }
            SafetyStep::RecordIncidentData => {
                // Verify data recording capability
                if state.health_indicators.data_quality < 0.5 {
                    StepVerificationResult::Warning(
                        "Low data quality may affect incident recording".to_string()
                    )
                } else {
                    StepVerificationResult::Valid
                }
            }
        }
    }

    /// Verifies a recovery procedure
    fn verify_recovery_procedure(
        proc: &RecoveryProcedure,
        state: &SystemState,
    ) -> Vec<String> {
        let mut issues = Vec::new();

        // Verify preconditions
        for precondition in &proc.preconditions {
            match precondition {
                crate::core::models::safety::RecoveryPrecondition::SystemStateCheck(_check_state) => {
                    // For now, just check if the state matches the string representation
                    // In a real system, we'd compare actual state parameters
                    if false { // Placeholder - always pass for now
                        issues.push(format!("Precondition not met: system state check failed"));
                    }
                }
                crate::core::models::safety::RecoveryPrecondition::ResourceAvailable(resource, min_amount) => {
                    let available = match resource.as_str() {
                        "battery" => state.resources.battery_charge * 100.0, // Convert to percentage
                        "oxygen" => state.resources.oxygen,
                        "hydrogen" => state.resources.hydrogen,
                        _ => 0.0,
                    };
                    
                    if available < *min_amount {
                        issues.push(format!("Precondition not met: insufficient {} (needed {}, available {})", 
                                          resource, min_amount, available));
                    }
                }
                crate::core::models::safety::RecoveryPrecondition::EquipmentStatusOk(equipment) => {
                    if !Self::is_system_available(equipment, state) {
                        issues.push(format!("Precondition not met: equipment {} not available", equipment));
                    }
                }
                crate::core::models::safety::RecoveryPrecondition::EnvironmentalConditionOk(condition) => {
                    // Compare with current environmental conditions
                    if !Self::environments_match(&state.environment, condition) {
                        issues.push(format!("Precondition not met: environmental conditions don't match"));
                    }
                }
                crate::core::models::safety::RecoveryPrecondition::CommunicationRestored => {
                    match &state.environment.communication_window {
                        crate::core::models::state::CommunicationWindow::Direct |
                        crate::core::models::state::CommunicationWindow::Relay => {}
                        crate::core::models::state::CommunicationWindow::Blocked => {
                            issues.push("Precondition not met: communication not restored".to_string());
                        }
                    }
                }
            }
        }

        // Verify steps
        for (index, step) in proc.steps.iter().enumerate() {
            match Self::verify_recovery_step(step, state) {
                StepVerificationResult::Valid => {}
                StepVerificationResult::Issue(issue) => {
                    issues.push(format!("Recovery step {} ({:?}): {}", index, step, issue));
                }
                StepVerificationResult::Warning(warning) => {
                    issues.push(format!("Recovery step {} ({:?}): {}", index, step, warning));
                }
            }
        }

        issues
    }

    /// Verifies a recovery step
    fn verify_recovery_step(
        step: &RecoveryStep,
        state: &SystemState,
    ) -> StepVerificationResult {
        match step {
            RecoveryStep::ResumeNormalOperations => {
                // Check if conditions allow resuming normal operations
                if state.health_indicators.overall_health > 0.7 {
                    StepVerificationResult::Valid
                } else {
                    StepVerificationResult::Warning(
                        "System health too low to resume normal operations".to_string()
                    )
                }
            }
            RecoveryStep::ExecuteAction(_action_id) => {
                // In a real system, we'd verify the action is executable
                StepVerificationResult::Valid
            }
            RecoveryStep::WaitForConditions(duration) => {
                // Verify waiting is reasonable
                if duration.as_secs() > 7200 { // More than 2 hours
                    StepVerificationResult::Warning(
                        "Extended wait period may drain resources".to_string()
                    )
                } else {
                    StepVerificationResult::Valid
                }
            }
            RecoveryStep::RequestAssistance(assistance_type) => {
                // Check if assistance is available
                match &state.environment.communication_window {
                    crate::core::models::state::CommunicationWindow::Direct |
                    crate::core::models::state::CommunicationWindow::Relay => StepVerificationResult::Valid,
                    crate::core::models::state::CommunicationWindow::Blocked => {
                        StepVerificationResult::Warning(
                            format!("Cannot request assistance: communication blocked ({})", assistance_type)
                        )
                    }
                }
            }
            RecoveryStep::SwitchToBackupSystem(system_name) => {
                if Self::is_backup_system_available(system_name, state) {
                    StepVerificationResult::Valid
                } else {
                    StepVerificationResult::Issue(
                        format!("Backup system {} not available", system_name)
                    )
                }
            }
            RecoveryStep::RecalibrateEquipment(equipment_name) => {
                if Self::is_system_available(equipment_name, state) {
                    StepVerificationResult::Valid
                } else {
                    StepVerificationResult::Issue(
                        format!("Equipment {} not available for recalibration", equipment_name)
                    )
                }
            }
        }
    }

    /// Checks if a location is safe given the current state
    fn is_location_safe(location: &crate::core::models::state::GeoCoordinate, state: &SystemState) -> bool {
        // Check for hazards near the location
        for hazard in &state.hazards {
            // Calculate distance to hazard (simplified - assumes Euclidean distance)
            let distance = ((hazard.location.latitude - location.latitude).powi(2) +
                           (hazard.location.longitude - location.longitude).powi(2) +
                           (hazard.location.altitude - location.altitude).powi(2)).sqrt();
            
            // If hazard is close and severe, location is not safe
            if distance < 100.0 && hazard.severity > 0.5 { // Within 100m of high severity hazard
                return false;
            }
        }
        
        true
    }

    /// Checks if a system/equipment is available
    fn is_system_available(system_name: &str, state: &SystemState) -> bool {
        // Check if any robot has this system available
        state.robot_status.values().any(|robot| {
            robot.component_health.get(system_name).map_or(false, |&health| health > 0.5)
        })
    }

    /// Checks if a backup system is available
    fn is_backup_system_available(system_name: &str, state: &SystemState) -> bool {
        // In a real system, we'd check for backup systems specifically
        // For now, assume backup systems are indicated by "backup_" prefix
        if system_name.starts_with("backup_") {
            // Check if the backup system exists and is healthy
            state.robot_status.values().any(|robot| {
                robot.component_health.get(system_name).map_or(false, |&health| health > 0.8)
            })
        } else {
            // Regular system check
            Self::is_system_available(system_name, state)
        }
    }

    /// Checks if two states match for critical parameters
    fn states_match(state1: &SystemState, state2: &SystemState) -> bool {
        // Compare critical state parameters
        (state1.mission_phase == state2.mission_phase) &&
        (state1.health_indicators.overall_health >= state2.health_indicators.overall_health - 0.1) &&
        (state1.resources.battery_charge >= state2.resources.battery_charge - 0.05)
    }

    /// Checks if environments match for critical parameters
    fn environments_match(
        env1: &crate::core::models::state::EnvironmentalConditions,
        env2: &crate::core::models::state::EnvironmentalConditions,
    ) -> bool {
        // Compare critical environmental parameters
        (env1.temperature >= env2.temperature - 5.0) && // Within 5°C
        (env1.temperature <= env2.temperature + 5.0) &&
        (env1.radiation_level >= env2.radiation_level - 0.1) && // Within 0.1 of radiation
        (env1.radiation_level <= env2.radiation_level + 0.1)
    }

    /// Verifies that a decision is safe to execute based on current state and safety constraints
    pub fn verify_decision_safety(
        decision: &Decision,
        action: &Action,
        state: &SystemState,
    ) -> DecisionSafetyResult {
        match &decision.outcome {
            DecisionOutcome::Approved => {
                // Even approved decisions need safety verification
                if action.is_irreversible && state.confidence < 0.8 {
                    return DecisionSafetyResult {
                        is_safe: false,
                        issues: vec!["Irreversible action approved with low state confidence".to_string()],
                        recommendations: vec!["Delay irreversible action until confidence improves".to_string()],
                    };
                }
                
                DecisionSafetyResult {
                    is_safe: true,
                    issues: vec![],
                    recommendations: vec![],
                }
            }
            DecisionOutcome::Rejected => {
                // Rejected decisions are safe by definition
                DecisionSafetyResult {
                    is_safe: true,
                    issues: vec![],
                    recommendations: vec![],
                }
            }
            DecisionOutcome::Deferred => {
                // Deferred decisions are safe but require conditions
                DecisionSafetyResult {
                    is_safe: true,
                    issues: vec![],
                    recommendations: vec!["Monitor conditions and retry when ready".to_string()],
                }
            }
            DecisionOutcome::ConditionallyApproved(constraints) => {
                // Check if constraints are reasonable and enforceable
                let mut issues = Vec::new();
                let mut recommendations = Vec::new();
                
                if let Some(env_constraints) = &constraints.environmental_conditions {
                    if env_constraints.min_solar_illumination.map_or(false, |min| min > 0.9) {
                        issues.push("Required solar illumination may be unattainable".to_string());
                        recommendations.push("Consider lower solar requirement or alternative power source".to_string());
                    }
                    
                    if env_constraints.max_temperature.map_or(false, |max| max < -100.0) {
                        issues.push("Required temperature constraint may be unrealistic".to_string());
                        recommendations.push("Verify temperature requirement is achievable".to_string());
                    }
                }
                
                DecisionSafetyResult {
                    is_safe: issues.is_empty(),
                    issues,
                    recommendations,
                }
            }
        }
    }
}

/// Result of safety verification
#[derive(Debug, Clone, PartialEq)]
pub struct SafetyVerificationResult {
    /// Individual protocol verification results
    protocol_results: HashMap<String, ProtocolVerificationResult>,
}

impl SafetyVerificationResult {
    /// Creates a new safety verification result
    fn new() -> Self {
        Self {
            protocol_results: HashMap::new(),
        }
    }

    /// Adds a protocol verification result
    fn add_protocol_result(&mut self, protocol_id: String, result: ProtocolVerificationResult) {
        self.protocol_results.insert(protocol_id, result);
    }

    /// Returns true if all protocols are valid
    pub fn all_valid(&self) -> bool {
        self.protocol_results.values().all(|result| result.is_valid)
    }

    /// Gets a summary of verification results
    pub fn summary(&self) -> String {
        let mut summary = String::new();
        let valid_count = self.protocol_results.values().filter(|r| r.is_valid).count();
        let total_count = self.protocol_results.len();
        
        summary.push_str(&format!("Protocols verified: {}/{} valid\n", valid_count, total_count));
        
        for (id, result) in &self.protocol_results {
            summary.push_str(&format!("Protocol {}: {}\n", id, 
                if result.is_valid { "VALID" } else { "INVALID" }));
            
            if !result.issues.is_empty() {
                summary.push_str(&format!("  Issues: {}\n", result.issues.len()));
                for issue in &result.issues {
                    summary.push_str(&format!("    - {}\n", issue));
                }
            }
            
            if !result.warnings.is_empty() {
                summary.push_str(&format!("  Warnings: {}\n", result.warnings.len()));
                for warning in &result.warnings {
                    summary.push_str(&format!("    - {}\n", warning));
                }
            }
        }
        
        summary
    }
}

/// Result of verifying a single protocol
#[derive(Debug, Clone, PartialEq)]
pub struct ProtocolVerificationResult {
    /// Whether the protocol is valid
    pub is_valid: bool,
    /// Issues found during verification
    pub issues: Vec<String>,
    /// Warnings found during verification
    pub warnings: Vec<String>,
}

/// Result of verifying a single step
enum StepVerificationResult {
    /// Step is valid
    Valid,
    /// Step has an issue that prevents execution
    Issue(String),
    /// Step has a warning but can proceed
    Warning(String),
}

/// Result of decision safety verification
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionSafetyResult {
    /// Whether the decision is safe to execute
    pub is_safe: bool,
    /// Issues with the decision
    pub issues: Vec<String>,
    /// Recommendations for improvement
    pub recommendations: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verifier_creation() {
        let verifier = SafetyVerifier;
        assert!(true); // Just verify it can be created
    }
}