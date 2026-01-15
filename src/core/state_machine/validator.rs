//! Validator for lunar autonomy state machines
//! Provides validation services for state transitions and system integrity

use crate::core::{
    models::{
        state::{MissionPhase, SystemState, HazardType},
        decisions::{Action, Decision},
        safety::{SafetyConstraint, SafetyProtocol},
    },
    state_machine::StateTransitionValidator,
};
use std::collections::HashMap;

/// Main validator for the lunar autonomy system
pub struct SystemValidator {
    /// State transition validator
    pub state_validator: StateTransitionValidator,
    /// Safety constraint validator
    pub constraint_validator: crate::core::validation::ConstraintValidator,
    /// Safety protocol validator
    pub protocol_validator: crate::core::validation::SafetyVerifier,
}

impl SystemValidator {
    /// Creates a new system validator
    pub fn new() -> Self {
        Self {
            state_validator: StateTransitionValidator::new(),
            constraint_validator: crate::core::validation::ConstraintValidator,
            protocol_validator: crate::core::validation::SafetyVerifier,
        }
    }

    /// Validates the overall system state for consistency and safety
    pub fn validate_system_state(&self, state: &SystemState) -> ValidationResult {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Validate basic state consistency
        if state.confidence < 0.0 || state.confidence > 1.0 {
            issues.push("State confidence must be between 0.0 and 1.0".to_string());
        }

        // Validate environmental conditions
        if state.environment.solar_illumination < 0.0 || state.environment.solar_illumination > 1.0 {
            issues.push("Solar illumination must be between 0.0 and 1.0".to_string());
        }

        if state.environment.dust_density < 0.0 || state.environment.dust_density > 1.0 {
            issues.push("Dust density must be between 0.0 and 1.0".to_string());
        }

        if state.environment.radiation_level < 0.0 || state.environment.radiation_level > 1.0 {
            issues.push("Radiation level must be between 0.0 and 1.0".to_string());
        }

        if state.environment.terrain_stability < 0.0 || state.environment.terrain_stability > 1.0 {
            issues.push("Terrain stability must be between 0.0 and 1.0".to_string());
        }

        // Validate resource levels
        if state.resources.battery_charge < 0.0 || state.resources.battery_charge > 1.0 {
            issues.push("Battery charge must be between 0.0 and 1.0".to_string());
        }

        // Validate health indicators
        if state.health_indicators.overall_health < 0.0 || state.health_indicators.overall_health > 1.0 {
            issues.push("Overall health must be between 0.0 and 1.0".to_string());
        }

        if state.health_indicators.decision_confidence < 0.0 || state.health_indicators.decision_confidence > 1.0 {
            issues.push("Decision confidence must be between 0.0 and 1.0".to_string());
        }

        if state.health_indicators.data_quality < 0.0 || state.health_indicators.data_quality > 1.0 {
            issues.push("Data quality must be between 0.0 and 1.0".to_string());
        }

        if state.health_indicators.communication_reliability < 0.0 || state.health_indicators.communication_reliability > 1.0 {
            issues.push("Communication reliability must be between 0.0 and 1.0".to_string());
        }

        // Validate hazard severities
        for hazard in &state.hazards {
            if hazard.severity < 0.0 || hazard.severity > 1.0 {
                issues.push(format!("Hazard {:?} has invalid severity {}", hazard.hazard_type, hazard.severity));
            }
        }

        // Validate robot statuses
        for (robot_id, robot_status) in &state.robot_status {
            if robot_status.health < 0.0 || robot_status.health > 1.0 {
                issues.push(format!("Robot {} has invalid health {}", robot_id, robot_status.health));
            }

            if robot_status.power_level < 0.0 || robot_status.power_level > 1.0 {
                issues.push(format!("Robot {} has invalid power level {}", robot_id, robot_status.power_level));
            }

            for (component, &health) in &robot_status.component_health {
                if health < 0.0 || health > 1.0 {
                    issues.push(format!("Robot {} component {} has invalid health {}", robot_id, component, health));
                }
            }
        }

        // Validate mission objectives
        for objective in &state.objectives {
            if objective.progress < 0.0 || objective.progress > 1.0 {
                issues.push(format!("Objective {} has invalid progress {}", objective.id, objective.progress));
            }

            if objective.priority < 1 || objective.priority > 5 {
                issues.push(format!("Objective {} has invalid priority {}", objective.id, objective.priority));
            }
        }

        // Check for critical conditions
        if state.resources.battery_charge < 0.1 {
            warnings.push("Critically low battery charge".to_string());
        }

        if state.resources.oxygen < 10.0 {
            warnings.push("Low oxygen reserves".to_string());
        }

        if state.environment.radiation_level > 0.8 {
            warnings.push("High radiation levels".to_string());
        }

        if state.environment.dust_density > 0.7 {
            warnings.push("High dust density".to_string());
        }

        ValidationResult {
            is_valid: issues.is_empty(),
            issues,
            warnings,
        }
    }

    /// Validates an action within the context of the current system state
    pub fn validate_action(&self, action: &Action, state: &SystemState, constraints: &[SafetyConstraint]) -> ValidationResult {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Validate action ID
        if action.id.is_empty() {
            issues.push("Action must have a non-empty ID".to_string());
        }

        // Validate action description
        if action.description.is_empty() {
            issues.push("Action must have a description".to_string());
        }

        // Check if action is appropriate for current mission phase
        match (&state.mission_phase, &action.action_type) {
            (MissionPhase::SiteSurvey, crate::core::models::decisions::ActionType::ISRU(_)) => {
                issues.push("ISRU actions not allowed during SiteSurvey phase".to_string());
            }
            (MissionPhase::SiteSurvey, crate::core::models::decisions::ActionType::Habitat(_)) => {
                issues.push("Habitat actions not allowed during SiteSurvey phase".to_string());
            }
            (MissionPhase::ISRUOperations, crate::core::models::decisions::ActionType::Habitat(_)) => {
                issues.push("Habitat actions not allowed during ISRUOperations phase".to_string());
            }
            (MissionPhase::HabitatDeployment, crate::core::models::decisions::ActionType::ISRU(_)) => {
                issues.push("ISRU actions not allowed during HabitatDeployment phase".to_string());
            }
            _ => {} // Other combinations are allowed
        }

        // Check resource requirements
        for (resource, required_amount) in &action.required_resources {
            let available = match resource.as_str() {
                "battery" => state.resources.battery_charge * 100.0, // Convert to percentage
                "oxygen" => state.resources.oxygen,
                "hydrogen" => state.resources.hydrogen,
                "water_ice" => state.resources.water_ice,
                "regolith" => state.resources.regolith,
                "metals" => state.resources.metals,
                _ => 0.0,
            };

            if available < *required_amount {
                issues.push(format!(
                    "Insufficient resource '{}': need {}, have {}",
                    resource, required_amount, available
                ));
            }
        }

        // Check robot availability
        for required_robot in &action.required_robots {
            if !state.robot_status.contains_key(required_robot) {
                issues.push(format!("Required robot '{}' not available", required_robot));
            } else if let Some(robot_status) = state.robot_status.get(required_robot) {
                if robot_status.health < 0.5 {
                    warnings.push(format!("Robot '{}' has low health ({:.2})", required_robot, robot_status.health));
                }
                if robot_status.power_level < 0.2 {
                    warnings.push(format!("Robot '{}' has low power ({:.2})", required_robot, robot_status.power_level));
                }
            }
        }

        // Check if irreversible action is safe
        if action.is_irreversible && state.confidence < 0.8 {
            issues.push(format!(
                "Irreversible action '{}' not allowed with low system confidence ({:.2})",
                action.description, state.confidence
            ));
        }

        // Validate against safety constraints
        let constraint_result = crate::core::validation::ConstraintValidator::validate_action_against_constraints(
            action,
            state,
            constraints,
        );

        // Clone the results to avoid move issues
        if constraint_result.has_violations() {
            for (constraint_id, violation) in &constraint_result.violations {
                issues.push(format!("Constraint '{}' violation: {}", constraint_id, violation));
            }
        }

        if constraint_result.has_warnings() {
            for (constraint_id, warning) in &constraint_result.warnings {
                warnings.push(format!("Constraint '{}' warning: {}", constraint_id, warning));
            }
        }

        ValidationResult {
            is_valid: issues.is_empty(),
            issues,
            warnings,
        }
    }

    /// Validates a decision for safety and appropriateness
    pub fn validate_decision(&self, decision: &Decision, action: &Action, state: &SystemState) -> DecisionValidationResult {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Validate decision confidence
        if decision.confidence < 0.0 || decision.confidence > 1.0 {
            issues.push("Decision confidence must be between 0.0 and 1.0".to_string());
        }

        // Check if decision is appropriate for current state
        if state.confidence < 0.5 && decision.confidence > 0.9 {
            warnings.push("High confidence decision made with low system confidence".to_string());
        }

        // Validate decision outcome makes sense
        match &decision.outcome {
            crate::core::models::decisions::DecisionOutcome::Approved => {
                if action.is_irreversible && state.confidence < 0.8 {
                    issues.push("Irreversible action approved with insufficient system confidence".to_string());
                }
            }
            crate::core::models::decisions::DecisionOutcome::Rejected => {
                // Check if rejection was appropriate
                if state.confidence > 0.9 && action.is_irreversible && decision.rationale.primary_reason == crate::core::models::decisions::DecisionReason::LowSensorConfidence {
                    warnings.push("Irreversible action rejected despite high system confidence".to_string());
                }
            }
            crate::core::models::decisions::DecisionOutcome::Deferred => {
                // Check if deferral is appropriate
                if state.confidence > 0.9 && action.estimated_duration.map_or(false, |dur| dur < 60) {
                    warnings.push("Short-duration action deferred despite high confidence".to_string());
                }
            }
            crate::core::models::decisions::DecisionOutcome::ConditionallyApproved(constraints) => {
                // Check if conditions are reasonable
                if let Some(env_constraints) = &constraints.environmental_conditions {
                    if env_constraints.min_solar_illumination.map_or(false, |min| min > 0.95) {
                        warnings.push("Conditional approval requires extremely high solar illumination".to_string());
                    }
                }
            }
        }

        // Check risk assessment validity
        let risk = &decision.rationale.risk_assessment;
        if risk.failure_probability < 0.0 || risk.failure_probability > 1.0 {
            issues.push("Failure probability must be between 0.0 and 1.0".to_string());
        }

        if risk.failure_impact < 0.0 || risk.failure_impact > 1.0 {
            issues.push("Failure impact must be between 0.0 and 1.0".to_string());
        }

        if risk.risk_level < 0.0 || risk.risk_level > 1.0 {
            issues.push("Risk level must be between 0.0 and 1.0".to_string());
        }

        DecisionValidationResult {
            is_valid: issues.is_empty(),
            issues,
            warnings,
        }
    }

    /// Validates safety protocols against the current system state
    pub async fn validate_safety_protocols(&self, protocols: &[SafetyProtocol], state: &SystemState) -> ProtocolValidationResult {
        let verification_result = crate::core::validation::SafetyVerifier::verify_safety_protocols(protocols, state);
        
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Check if any protocols have critical issues
        if !verification_result.all_valid() {
            issues.push("Some safety protocols have validation issues".to_string());
        }

        ProtocolValidationResult {
            is_valid: issues.is_empty(),
            issues,
            warnings,
        }
    }

    /// Performs comprehensive system validation
    pub fn validate_comprehensive(&self, state: &SystemState, action: Option<&Action>, decision: Option<&Decision>) -> ComprehensiveValidationResult {
        let state_result = self.validate_system_state(state);
        let action_result = if let Some(act) = action {
            self.validate_action(act, state, &[])
        } else {
            ValidationResult { is_valid: true, issues: vec![], warnings: vec![] }
        };
        
        let decision_result = if let Some(dec) = decision {
            self.validate_decision(dec, 
                action.unwrap_or(&Action {
                    id: "dummy".to_string(),
                    action_type: crate::core::models::decisions::ActionType::Survey(
                        crate::core::models::decisions::SurveyAction::MapTerrain
                    ),
                    description: "dummy".to_string(),
                    estimated_duration: Some(10),
                    required_resources: HashMap::new(),
                    required_robots: vec![],
                    is_irreversible: false,
                    failure_consequences: vec![],
                    prerequisites: vec![],
                }), 
                state)
        } else {
            DecisionValidationResult { is_valid: true, issues: vec![], warnings: vec![] }
        };

        ComprehensiveValidationResult {
            state_validation: state_result.clone(),
            action_validation: action_result.clone(),
            decision_validation: decision_result.clone(),
            is_system_valid: state_result.is_valid,
            is_action_valid: action.is_none() || action_result.is_valid,
            is_decision_valid: decision.is_none() || decision_result.is_valid,
            is_completely_valid: state_result.is_valid && 
                                 (action.is_none() || action_result.is_valid) && 
                                 (decision.is_none() || decision_result.is_valid),
        }
    }
}

/// Result of validation
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationResult {
    /// Whether the validation passed
    pub is_valid: bool,
    /// Issues found during validation
    pub issues: Vec<String>,
    /// Warnings found during validation
    pub warnings: Vec<String>,
}

impl ValidationResult {
    /// Returns true if there are any issues
    pub fn has_issues(&self) -> bool {
        !self.issues.is_empty()
    }

    /// Returns true if there are any warnings
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// Gets a summary of the validation result
    pub fn summary(&self) -> String {
        let mut summary = String::new();

        if self.is_valid {
            summary.push_str("Validation PASSED\n");
        } else {
            summary.push_str("Validation FAILED\n");
        }

        if !self.issues.is_empty() {
            summary.push_str(&format!("Issues ({}):\n", self.issues.len()));
            for issue in &self.issues {
                summary.push_str(&format!("  - {}\n", issue));
            }
        }

        if !self.warnings.is_empty() {
            summary.push_str(&format!("Warnings ({}):\n", self.warnings.len()));
            for warning in &self.warnings {
                summary.push_str(&format!("  - {}\n", warning));
            }
        }

        summary
    }
}

/// Result of decision validation
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionValidationResult {
    /// Whether the decision validation passed
    pub is_valid: bool,
    /// Issues found during validation
    pub issues: Vec<String>,
    /// Warnings found during validation
    pub warnings: Vec<String>,
}

/// Result of protocol validation
#[derive(Debug, Clone, PartialEq)]
pub struct ProtocolValidationResult {
    /// Whether the protocol validation passed
    pub is_valid: bool,
    /// Issues found during validation
    pub issues: Vec<String>,
    /// Warnings found during validation
    pub warnings: Vec<String>,
}

/// Comprehensive validation result
#[derive(Debug, Clone, PartialEq)]
pub struct ComprehensiveValidationResult {
    /// State validation result
    pub state_validation: ValidationResult,
    /// Action validation result
    pub action_validation: ValidationResult,
    /// Decision validation result
    pub decision_validation: DecisionValidationResult,
    /// Whether the system state is valid
    pub is_system_valid: bool,
    /// Whether the action is valid (if provided)
    pub is_action_valid: bool,
    /// Whether the decision is valid (if provided)
    pub is_decision_valid: bool,
    /// Whether everything is valid
    pub is_completely_valid: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_creation() {
        let validator = SystemValidator::new();
        assert!(validator.state_validator.get_valid_next_phases(&MissionPhase::SiteSurvey).len() > 0);
    }

    #[test]
    fn test_system_state_validation() {
        use crate::core::models::state::{EnvironmentalConditions, ResourceInventory, SystemHealth, CommunicationWindow, RobotStatus, RobotOperationalStatus, GeoCoordinate};
        use std::collections::HashMap;

        let state = SystemState {
            mission_phase: MissionPhase::SiteSurvey,
            timestamp: chrono::Utc::now(),
            confidence: 0.9,
            environment: EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.9,
                communication_window: CommunicationWindow::Direct,
            },
            resources: ResourceInventory {
                water_ice: 100.0,
                regolith: 1000.0,
                oxygen: 100.0,
                hydrogen: 20.0,
                metals: 10.0,
                battery_charge: 0.8,
                solar_efficiency: 0.9,
            },
            hazards: vec![],
            robot_status: HashMap::new(),
            objectives: vec![],
            health_indicators: SystemHealth {
                overall_health: 0.9,
                decision_confidence: 0.8,
                data_quality: 0.85,
                communication_reliability: 0.95,
                time_sync_accuracy: Some(0.1),
            },
        };

        let validator = SystemValidator::new();
        let result = validator.validate_system_state(&state);
        
        assert!(result.is_valid);
        assert!(!result.has_issues());
    }
}