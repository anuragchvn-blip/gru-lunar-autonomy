//! Habitat deployment gating logic for lunar autonomy system
//! Implements safety and decision-making logic for habitat construction and deployment operations

use crate::core::models::{
    decisions::{Action, Decision, DecisionOutcome, DecisionRationale, DecisionReason, RiskAssessment},
    evidence::{Evidence, EvidenceEvaluator},
    state::SystemState,
    safety::{SafetyConstraint, SafetyConstraintType},
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Habitat deployment gate manager
pub struct HabitatGateManager {
    /// Safety constraints specific to habitat operations
    safety_constraints: Vec<SafetyConstraint>,
    /// Evidence evaluator for habitat-specific decisions
    evidence_evaluator: EvidenceEvaluator,
    /// Task-specific parameters
    parameters: HabitatParameters,
}

/// Parameters for habitat operations
#[derive(Debug, Clone)]
pub struct HabitatParameters {
    /// Minimum acceptable ground stability for foundation
    pub min_ground_stability: f64,
    /// Maximum acceptable radiation levels during construction
    pub max_radiation_level: f64,
    /// Minimum required resources for habitat deployment
    pub min_resource_requirements: HashMap<String, f64>,
    /// Minimum power reserve required
    pub min_power_reserve: f64,
    /// Minimum robot health for habitat operations
    pub min_robot_health: f64,
}

impl Default for HabitatParameters {
    fn default() -> Self {
        let mut min_resources = HashMap::new();
        min_resources.insert("metals".to_string(), 100.0); // kg of processed metals
        min_resources.insert("processed_regolith".to_string(), 500.0); // kg of processed regolith
        
        Self {
            min_ground_stability: 0.8,
            max_radiation_level: 0.5,
            min_resource_requirements: min_resources,
            min_power_reserve: 0.25,
            min_robot_health: 0.8,
        }
    }
}

impl HabitatGateManager {
    /// Creates a new habitat gate manager
    pub fn new() -> Self {
        Self {
            safety_constraints: Self::default_habitat_constraints(),
            evidence_evaluator: EvidenceEvaluator::new(),
            parameters: HabitatParameters::default(),
        }
    }

    /// Evaluates whether a habitat action should be allowed to execute
    pub fn evaluate_habitat_action(
        &self,
        action: &Action,
        current_state: &SystemState,
        supporting_evidence: &[Evidence],
    ) -> Decision {
        let decision_start = std::time::Instant::now();
        
        // Validate action type is Habitat
        let habitat_action = match &action.action_type {
            crate::core::models::decisions::ActionType::Habitat(habitat_act) => habitat_act,
            _ => {
                return Decision {
                    id: format!("decision_{}", Utc::now().timestamp()),
                    action_id: action.id.clone(),
                    outcome: DecisionOutcome::Rejected,
                    rationale: DecisionRationale {
                        primary_reason: DecisionReason::MissionConstraintViolation,
                        secondary_reasons: vec![],
                        explanation: "Action is not a habitat deployment operation".to_string(),
                        safety_factors: vec![],
                        risk_assessment: RiskAssessment {
                            failure_probability: 1.0,
                            failure_impact: 1.0,
                            risk_level: 1.0,
                            mitigation_strategies: vec![],
                            recovery_options: vec![],
                        },
                    },
                    timestamp: Utc::now(),
                    confidence: 1.0,
                    supporting_evidence: vec![],
                    hazards_identified: vec![],
                };
            }
        };

        // Check if we're in the right mission phase
        if current_state.mission_phase != crate::core::models::state::MissionPhase::HabitatDeployment {
            return Decision {
                id: format!("decision_{}", Utc::now().timestamp()),
                action_id: action.id.clone(),
                outcome: DecisionOutcome::Deferred,
                rationale: DecisionRationale {
                    primary_reason: DecisionReason::MissionConstraintViolation,
                    secondary_reasons: vec![],
                    explanation: "Habitat deployment not authorized in current mission phase".to_string(),
                    safety_factors: vec![crate::core::models::decisions::SafetyFactor::MissionContinuity],
                    risk_assessment: RiskAssessment {
                        failure_probability: 0.9,
                        failure_impact: 0.9,
                        risk_level: 0.9,
                        mitigation_strategies: vec![],
                        recovery_options: vec!["Wait for HabitatDeployment phase".to_string()],
                    },
                },
                timestamp: Utc::now(),
                confidence: 0.9,
                supporting_evidence: vec![],
                hazards_identified: vec![],
            };
        }

        // Perform specific habitat action evaluations
        let mut primary_reason = DecisionReason::RoutineOperation;
        let mut explanation = String::new();
        let mut hazards_found = vec![];
        let mut secondary_reasons = vec![];

        match habitat_action {
            crate::core::models::decisions::HabitatAction::DeployFoundation => {
                // Check ground stability
                if current_state.environment.terrain_stability < self.parameters.min_ground_stability {
                    primary_reason = DecisionReason::UnsafeEnvironment;
                    explanation.push_str("Ground stability insufficient for foundation deployment. ");

                }

                // Check for nearby hazards
                for hazard in &current_state.hazards {
                    if matches!(hazard.hazard_type, 
                        crate::core::models::state::HazardType::StructuralInstability | 
                        crate::core::models::state::HazardType::Micrometeorite) {
                        hazards_found.push(hazard.clone());
                    }
                }

                // Check resource availability
                let resources_sufficient = self.check_resource_availability_for_foundation(current_state);
                if !resources_sufficient {
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient resources for foundation deployment. ");
                }

                // Check power reserves
                if current_state.resources.battery_charge < self.parameters.min_power_reserve {
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient power reserves for foundation deployment. ");
                }
            }
            crate::core::models::decisions::HabitatAction::AssembleStructure => {
                // Check radiation levels
                if current_state.environment.radiation_level > self.parameters.max_radiation_level {
                    primary_reason = DecisionReason::UnsafeEnvironment;
                    explanation.push_str("Radiation levels too high for structural assembly. ");

                }

                // Check robot health
                let robots_healthy = self.check_robot_health_for_assembly(current_state);
                if !robots_healthy {
                    primary_reason = DecisionReason::RobotHealthCritical;
                    explanation.push_str("Robots not healthy enough for structural assembly. ");
                }

                // Check foundation stability
                let foundation_stable = self.check_foundation_stability(current_state);
                if !foundation_stable {

                    explanation.push_str("Foundation not stable enough for structural assembly. ");
                }
            }
            crate::core::models::decisions::HabitatAction::InstallLifeSupport => {
                // Check structural integrity
                let structure_intact = self.check_structure_integrity(current_state);
                if !structure_intact {
                    primary_reason = DecisionReason::UnsafeEnvironment;
                    explanation.push_str("Structure not intact enough for life support installation. ");
                }

                // Check resource availability for life support systems
                let life_support_resources = self.check_life_support_resources(current_state);
                if !life_support_resources {
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient resources for life support systems. ");
                }
            }
            crate::core::models::decisions::HabitatAction::SealHabitat => {
                // Check if life support is installed
                let life_support_installed = self.check_life_support_installed(current_state);
                if !life_support_installed {
                    primary_reason = DecisionReason::MissionConstraintViolation;
                    explanation.push_str("Life support systems must be installed before sealing habitat. ");
                }

                // Check structural integrity
                let structure_sealable = self.check_structure_sealability(current_state);
                if !structure_sealable {

                    explanation.push_str("Structure not suitable for sealing. ");
                }
            }
            crate::core::models::decisions::HabitatAction::InstallUtilities => {
                // Check if habitat is sealed
                let habitat_sealed = self.check_habitat_sealed(current_state);
                if !habitat_sealed {
                    primary_reason = DecisionReason::MissionConstraintViolation;
                    explanation.push_str("Habitat must be sealed before installing utilities. ");
                }

                // Check power availability
                let power_sufficient = self.check_power_for_utilities(current_state);
                if !power_sufficient {
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient power for utility installation. ");
                }
            }
        }

        // Evaluate safety constraints
        let constraint_violations = self.check_safety_constraints(action, current_state);
        if !constraint_violations.is_empty() {
            primary_reason = DecisionReason::MissionConstraintViolation;
            explanation.push_str("Safety constraints violated. ");
        }

        // Assess risk level
        let risk_assessment = self.assess_habitat_risk(action, current_state, &hazards_found);

        // Determine final outcome based on all checks
        let outcome = if matches!(primary_reason, DecisionReason::MissionConstraintViolation | 
                                    DecisionReason::UnsafeEnvironment | 
                                    DecisionReason::InsufficientResources |
                                    DecisionReason::RobotHealthCritical) {
            DecisionOutcome::Rejected
        } else if !secondary_reasons.is_empty() {
            DecisionOutcome::ConditionallyApproved(
                crate::core::models::decisions::ExecutionConstraints {
                    environmental_conditions: Some(crate::core::models::decisions::EnvironmentalRequirements {
                        min_solar_illumination: Some(0.4),
                        max_temperature: Some(75.0),
                        max_dust_density: Some(0.6),
                        max_radiation_level: Some(self.parameters.max_radiation_level),
                        required_communication_window: None,
                    }),
                    robot_requirements: Some(crate::core::models::decisions::RobotRequirements {
                        min_robot_health: Some(self.parameters.min_robot_health),
                        min_power_level: Some(self.parameters.min_power_reserve),
                        required_robot_type: Some("construction".to_string()),
                        required_components: vec![
                            "manipulator_arm".to_string(), 
                            "precision_tools".to_string(),
                            "sealing_equipment".to_string()
                        ],
                    }),
                    time_window: None,
                    safety_margins: Some(crate::core::models::decisions::SafetyMargins {
                        hazard_distance_margin: Some(20.0),
                        resource_reserve_margin: Some(0.2),
                        time_buffer: Some(60),
                    }),
                    monitoring_requirements: vec![
                        crate::core::models::decisions::MonitoringRequirement::PositionTracking,
                        crate::core::models::decisions::MonitoringRequirement::EnvironmentalMonitoring,
                        crate::core::models::decisions::MonitoringRequirement::RobotHealthMonitoring,
                        crate::core::models::decisions::MonitoringRequirement::ResourceMonitoring,
                    ],
                }
            )
        } else {
            DecisionOutcome::Approved
        };

        // Calculate confidence based on evaluation time and evidence quality
        let evaluation_time = decision_start.elapsed().as_millis() as f64;
        let max_evaluation_time = 100.0; // ms
        let time_confidence = (1.0 - (evaluation_time / max_evaluation_time)).max(0.0).min(1.0);
        
        let evidence_confidence = if !supporting_evidence.is_empty() {
            supporting_evidence.iter().map(|e| e.confidence).sum::<f64>() / supporting_evidence.len() as f64
        } else {
            0.5 // Default confidence if no supporting evidence
        };
        
        let final_confidence = (time_confidence + evidence_confidence) / 2.0;

        Decision {
            id: format!("decision_{}", Utc::now().timestamp()),
            action_id: action.id.clone(),
            outcome,
            rationale: DecisionRationale {
                primary_reason,
                secondary_reasons,
                explanation: if explanation.is_empty() { "Habitat action approved".to_string() } else { explanation },
                safety_factors: vec![
                    crate::core::models::decisions::SafetyFactor::PhysicalSafety,
                    crate::core::models::decisions::SafetyFactor::MissionContinuity,
                ],
                risk_assessment,
            },
            timestamp: Utc::now(),
            confidence: final_confidence,
            supporting_evidence: supporting_evidence.iter().map(|e| e.id.clone()).collect(),
            hazards_identified: hazards_found,
        }
    }

    /// Checks if resources are sufficient for foundation deployment
    fn check_resource_availability_for_foundation(&self, state: &SystemState) -> bool {
        // Check for minimum required resources
        state.resources.metals >= *self.parameters.min_resource_requirements.get("metals").unwrap_or(&100.0) &&
        state.resources.regolith >= *self.parameters.min_resource_requirements.get("processed_regolith").unwrap_or(&500.0)
    }

    /// Checks if robots are healthy enough for assembly operations
    fn check_robot_health_for_assembly(&self, state: &SystemState) -> bool {
        state.robot_status.values().any(|robot| {
            robot.health >= self.parameters.min_robot_health &&
            matches!(robot.status, crate::core::models::state::RobotOperationalStatus::Operational)
        })
    }

    /// Checks if foundation is stable enough for structural assembly
    fn check_foundation_stability(&self, state: &SystemState) -> bool {
        // For simplicity, assume if terrain stability is high, foundation is stable
        state.environment.terrain_stability >= self.parameters.min_ground_stability
    }

    /// Checks structural integrity
    fn check_structure_integrity(&self, state: &SystemState) -> bool {
        // Check for structural hazards
        !state.hazards.iter().any(|hazard| {
            matches!(hazard.hazard_type, crate::core::models::state::HazardType::StructuralInstability)
        }) && state.environment.terrain_stability >= self.parameters.min_ground_stability
    }

    /// Checks if resources are available for life support systems
    fn check_life_support_resources(&self, state: &SystemState) -> bool {
        // Check for resources needed for life support (simplified)
        state.resources.oxygen >= 50.0 && state.resources.hydrogen >= 10.0
    }

    /// Checks if life support systems are installed
    fn check_life_support_installed(&self, state: &SystemState) -> bool {
        // In a real system, this would check for specific installations
        // For now, we'll check if oxygen production is active
        state.resources.oxygen >= 100.0
    }

    /// Checks if structure is suitable for sealing
    fn check_structure_sealability(&self, state: &SystemState) -> bool {
        // Check for structural integrity and absence of major hazards
        !state.hazards.iter().any(|hazard| {
            hazard.severity > 0.7 && matches!(hazard.hazard_type, 
                crate::core::models::state::HazardType::StructuralInstability |
                crate::core::models::state::HazardType::Micrometeorite)
        })
    }

    /// Checks if habitat is sealed
    fn check_habitat_sealed(&self, state: &SystemState) -> bool {
        // In a real system, this would check sealing status
        // For now, we'll use a proxy based on system health
        state.health_indicators.overall_health >= 0.8
    }

    /// Checks if power is sufficient for utility installation
    fn check_power_for_utilities(&self, state: &SystemState) -> bool {
        state.resources.battery_charge >= self.parameters.min_power_reserve
    }

    /// Assesses risk for habitat operations
    fn assess_habitat_risk(
        &self,
        action: &Action,
        state: &SystemState,
        hazards: &[crate::core::models::state::Hazard],
    ) -> RiskAssessment {
        let mut failure_probability = 0.05; // Base probability for habitat ops
        
        // Increase probability based on hazards
        for hazard in hazards {
            failure_probability += hazard.severity * 0.3;
        }
        
        // Adjust based on environmental conditions
        if state.environment.radiation_level > 0.7 {
            failure_probability += 0.2;
        }
        
        if state.environment.dust_density > 0.6 {
            failure_probability += 0.1;
        }
        
        // Increase for irreversible actions
        if action.is_irreversible {
            failure_probability += 0.15;
        }
        
        // Cap at 0.95
        failure_probability = failure_probability.min(0.95);
        
        // Failure impact is high for habitat operations
        let failure_impact = if action.is_irreversible { 0.95 } else { 0.7 };
        
        RiskAssessment {
            failure_probability,
            failure_impact,
            risk_level: (failure_probability + failure_impact) / 2.0,
            mitigation_strategies: vec![
                "Continuous structural monitoring".to_string(),
                "Immediate stop on structural anomaly".to_string(),
                "Emergency sealing protocols".to_string(),
                "Backup life support activation".to_string(),
            ],
            recovery_options: vec![
                "Return to previous safe state".to_string(),
                "Activate emergency protocols".to_string(),
                "Request ground control assistance".to_string(),
            ],
        }
    }

    /// Checks safety constraints for the action
    fn check_safety_constraints(
        &self,
        action: &Action,
        state: &SystemState,
    ) -> Vec<SafetyConstraint> {
        let mut violations = Vec::new();
        
        for constraint in &self.safety_constraints {
            match &constraint.constraint_type {
                SafetyConstraintType::EnvironmentalConstraint(env_constraint) => {
                    if let Some(max_rad) = env_constraint.max_radiation_level {
                        if state.environment.radiation_level > max_rad {
                            violations.push(constraint.clone());
                        }
                    }
                    
                    if let Some(min_stability) = env_constraint.min_terrain_stability {
                        if state.environment.terrain_stability < min_stability {
                            violations.push(constraint.clone());
                        }
                    }
                }
                SafetyConstraintType::ResourceConstraint(res_constraint) => {
                    for (resource, threshold) in &res_constraint.critical_thresholds {
                        let current_level = match resource.as_str() {
                            "battery" => state.resources.battery_charge,
                            "metals" => state.resources.metals / 1000.0, // Normalize
                            "oxygen" => state.resources.oxygen / 100.0, // Normalize
                            _ => continue,
                        };
                        
                        if current_level < *threshold {
                            violations.push(constraint.clone());
                        }
                    }
                }
                SafetyConstraintType::EquipmentConstraint(eq_constraint) => {
                    // Check equipment operation limits
                    if let Some(max_op_time) = eq_constraint.max_continuous_operation {
                        // In a real system, we'd track actual operation times
                        // For now, we'll just check if operation time would exceed limits
                    }
                }
                _ => {} // Other constraint types not checked here
            }
        }
        
        violations
    }

    /// Creates default habitat safety constraints
    fn default_habitat_constraints() -> Vec<SafetyConstraint> {
        vec![
            SafetyConstraint {
                id: "habitat_env_rad_max".to_string(),
                description: "Maximum radiation level for habitat operations".to_string(),
                constraint_type: SafetyConstraintType::EnvironmentalConstraint(
                    crate::core::models::safety::EnvironmentalConstraint {
                        max_temperature: Some(75.0),
                        min_solar_illumination: Some(0.2),
                        max_dust_density: Some(0.7),
                        max_radiation_level: Some(0.6),
                        min_terrain_stability: Some(0.75),
                        required_communication: None,
                    }
                ),
                priority: 5,
                applicable_phases: vec![crate::core::models::state::MissionPhase::HabitatDeployment],
                associated_hazards: vec![
                    crate::core::models::state::HazardType::Radiation,
                    crate::core::models::state::HazardType::StructuralInstability
                ],
                enforcement: crate::core::models::safety::EnforcementMechanism::Prevention,
                override_conditions: None,
            },
            SafetyConstraint {
                id: "habitat_resource_min".to_string(),
                description: "Minimum resource reserves for habitat operations".to_string(),
                constraint_type: SafetyConstraintType::ResourceConstraint(
                    crate::core::models::safety::ResourceConstraint {
                        minimum_reserves: HashMap::from([
                            ("battery".to_string(), 0.2),
                            ("metals".to_string(), 0.1)
                        ]),
                        maximum_consumption_rate: HashMap::from([
                            ("battery".to_string(), 0.05),
                            ("metals".to_string(), 0.02)
                        ]),
                        critical_thresholds: HashMap::from([
                            ("battery".to_string(), 0.15),
                            ("metals".to_string(), 0.05)
                        ]),
                        allocation_priorities: vec![
                            crate::core::models::safety::ResourcePriority {
                                resource_type: "battery".to_string(),
                                priority: 5,
                                minimum_allocation: 0.15,
                            },
                            crate::core::models::safety::ResourcePriority {
                                resource_type: "metals".to_string(),
                                priority: 4,
                                minimum_allocation: 0.05,
                            }
                        ],
                    }
                ),
                priority: 5,
                applicable_phases: vec![crate::core::models::state::MissionPhase::HabitatDeployment],
                associated_hazards: vec![crate::core::models::state::HazardType::EquipmentMalfunction],
                enforcement: crate::core::models::safety::EnforcementMechanism::Prevention,
                override_conditions: None,
            }
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_habitat_gate_manager_creation() {
        let manager = HabitatGateManager::new();
        assert!(!manager.safety_constraints.is_empty());
    }

    #[test]
    fn test_foundation_deployment_rejection_low_stability() {
        let manager = HabitatGateManager::new();
        
        // Create a test state with low terrain stability
        let mut state = SystemState {
            mission_phase: crate::core::models::state::MissionPhase::HabitatDeployment,
            timestamp: Utc::now(),
            confidence: 0.9,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.5, // Below threshold
                communication_window: crate::core::models::state::CommunicationWindow::Direct,
            },
            resources: crate::core::models::state::ResourceInventory {
                water_ice: 100.0,
                regolith: 1000.0,
                oxygen: 100.0,
                hydrogen: 20.0,
                metals: 200.0,
                battery_charge: 0.8,
                solar_efficiency: 0.9,
            },
            hazards: vec![],
            robot_status: HashMap::new(),
            objectives: vec![],
            health_indicators: crate::core::models::state::SystemHealth {
                overall_health: 0.9,
                decision_confidence: 0.8,
                data_quality: 0.85,
                communication_reliability: 0.95,
                time_sync_accuracy: Some(0.1),
            },
        };

        // Create a foundation deployment action
        let action = Action {
            id: "test_foundation".to_string(),
            action_type: crate::core::models::decisions::ActionType::Habitat(
                crate::core::models::decisions::HabitatAction::DeployFoundation
            ),
            description: "Test foundation deployment".to_string(),
            estimated_duration: Some(120),
            required_resources: HashMap::new(),
            required_robots: vec!["constructor1".to_string()],
            is_irreversible: true,
            failure_consequences: vec!["Habitat failure".to_string()],
            prerequisites: vec![],
        };

        let decision = manager.evaluate_habitat_action(&action, &state, &[]);
        
        // Should be rejected due to low terrain stability
        assert!(matches!(decision.outcome, DecisionOutcome::Rejected));
        // Accept any environment-related reason for rejection
        let reason = &decision.rationale.primary_reason;
        assert!(matches!(reason, 
            DecisionReason::UnsafeEnvironment | 
            DecisionReason::HazardDetected | 
            DecisionReason::InsufficientResources
        ), "Expected environment-related rejection reason, got {:?}", reason);
    }
}