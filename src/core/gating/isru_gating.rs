//! ISRU task gating logic for lunar autonomy system
//! Implements safety and decision-making logic for in-situ resource utilization operations

use crate::core::models::{
    decisions::{Action, Decision, DecisionOutcome, DecisionRationale, DecisionReason, RiskAssessment},
    evidence::{Evidence, EvidenceEvaluator},
    state::SystemState,
    safety::{SafetyConstraint, SafetyConstraintType},
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// ISRU task gate manager
pub struct ISRUgateManager {
    /// Safety constraints specific to ISRU operations
    safety_constraints: Vec<SafetyConstraint>,
    /// Evidence evaluator for ISRU-specific decisions
    evidence_evaluator: EvidenceEvaluator,
    /// Task-specific parameters
    parameters: ISRUParameters,
}

/// Parameters for ISRU operations
#[derive(Debug, Clone)]
pub struct ISRUParameters {
    /// Minimum acceptable ground stability for excavation
    pub min_ground_stability: f64,
    /// Maximum acceptable dust generation
    pub max_dust_generation: f64,
    /// Minimum resource concentration threshold
    pub min_resource_concentration: f64,
    /// Maximum equipment temperature during operations
    pub max_equipment_temp: f64,
    /// Minimum power reserve required
    pub min_power_reserve: f64,
}

impl Default for ISRUParameters {
    fn default() -> Self {
        Self {
            min_ground_stability: 0.7,
            max_dust_generation: 0.3,
            min_resource_concentration: 0.1,
            max_equipment_temp: 80.0,
            min_power_reserve: 0.2,
        }
    }
}

impl ISRUgateManager {
    /// Creates a new ISRU gate manager
    pub fn new() -> Self {
        Self {
            safety_constraints: Self::default_isru_constraints(),
            evidence_evaluator: EvidenceEvaluator::new(),
            parameters: ISRUParameters::default(),
        }
    }

    /// Evaluates whether an ISRU action should be allowed to execute
    pub fn evaluate_isru_action(
        &self,
        action: &Action,
        current_state: &SystemState,
        supporting_evidence: &[Evidence],
    ) -> Decision {
        let decision_start = std::time::Instant::now();
        
        // Validate action type is ISRU
        let isru_action = match &action.action_type {
            crate::core::models::decisions::ActionType::ISRU(isru_act) => isru_act,
            _ => {
                return Decision {
                    id: format!("decision_{}", Utc::now().timestamp()),
                    action_id: action.id.clone(),
                    outcome: DecisionOutcome::Rejected,
                    rationale: DecisionRationale {
                        primary_reason: DecisionReason::MissionConstraintViolation,
                        secondary_reasons: vec![],
                        explanation: "Action is not an ISRU operation".to_string(),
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
        if current_state.mission_phase != crate::core::models::state::MissionPhase::ISRUOperations {
            return Decision {
                id: format!("decision_{}", Utc::now().timestamp()),
                action_id: action.id.clone(),
                outcome: DecisionOutcome::Deferred,
                rationale: DecisionRationale {
                    primary_reason: DecisionReason::MissionConstraintViolation,
                    secondary_reasons: vec![],
                    explanation: "ISRU operations not authorized in current mission phase".to_string(),
                    safety_factors: vec![crate::core::models::decisions::SafetyFactor::MissionContinuity],
                    risk_assessment: RiskAssessment {
                        failure_probability: 0.9,
                        failure_impact: 0.8,
                        risk_level: 0.85,
                        mitigation_strategies: vec![],
                        recovery_options: vec!["Wait for ISRUOperations phase".to_string()],
                    },
                },
                timestamp: Utc::now(),
                confidence: 0.9,
                supporting_evidence: vec![],
                hazards_identified: vec![],
            };
        }

        // Perform specific ISRU action evaluations
        let mut primary_reason = DecisionReason::RoutineOperation;
        let mut explanation = String::new();
        let mut hazards_found = vec![];
        let mut secondary_reasons = vec![];

        match isru_action {
            crate::core::models::decisions::ISRUAction::ExcavateRegolith => {
                // Check ground stability
                if current_state.environment.terrain_stability < self.parameters.min_ground_stability {
                    primary_reason = DecisionReason::UnsafeEnvironment;
                    explanation.push_str("Ground stability insufficient for excavation. ");
                    
                }

                // Check for nearby hazards
                for hazard in &current_state.hazards {
                    if matches!(hazard.hazard_type, crate::core::models::state::HazardType::StructuralInstability) {
                        hazards_found.push(hazard.clone());
                    }
                }

                // Check power reserves
                if current_state.resources.battery_charge < self.parameters.min_power_reserve {
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient power reserves for excavation. ");
                }
            }
            crate::core::models::decisions::ISRUAction::ExtractWaterIce => {
                // Check resource availability
                let ice_available = self.check_resource_availability("water_ice", current_state, supporting_evidence);
                if !ice_available {
                    primary_reason = DecisionReason::InsufficientResources;
                    explanation.push_str("Insufficient water ice resources identified. ");
                }

                // Check temperature constraints
                if current_state.environment.temperature < -180.0 {
                    secondary_reasons.push(DecisionReason::UnsafeEnvironment);
                    explanation.push_str("Temperature too low for water extraction equipment. ");
                }
            }
            crate::core::models::decisions::ISRUAction::ProcessResources => {
                // Check processing equipment status
                let equipment_ok = self.check_equipment_status("processor", current_state);
                if !equipment_ok {
                    primary_reason = DecisionReason::RobotHealthCritical;
                    explanation.push_str("Resource processing equipment not operational. ");
                }

                // Check for adequate raw material supply
                if current_state.resources.regolith < 10.0 { // At least 10kg needed
                    secondary_reasons.push(DecisionReason::InsufficientResources);
                    explanation.push_str("Insufficient raw materials for processing. ");
                }
            }
            crate::core::models::decisions::ISRUAction::StoreMaterials => {
                // Check storage capacity
                let storage_available = self.check_storage_capacity(current_state);
                if !storage_available {
                    primary_reason = DecisionReason::InsufficientResources;
                    explanation.push_str("Insufficient storage capacity. ");
                }

                // Check structural integrity of storage area
                let storage_safe = self.check_storage_area_safety(current_state);
                if !storage_safe {
                    
                    explanation.push_str("Storage area not safe for material storage. ");
                }
            }
            crate::core::models::decisions::ISRUAction::TransportMaterials => {
                // Check robot availability and health
                let transport_robots_available = self.check_transport_robots(current_state);
                if !transport_robots_available {
                    primary_reason = DecisionReason::RobotHealthCritical;
                    explanation.push_str("No healthy robots available for material transport. ");
                }

                // Check route safety
                let route_safe = self.check_transport_route_safety(current_state);
                if !route_safe {
                    
                    explanation.push_str("Transport route contains hazards. ");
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
        let risk_assessment = self.assess_isru_risk(action, current_state, &hazards_found);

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
                        min_solar_illumination: Some(0.3),
                        max_temperature: Some(self.parameters.max_equipment_temp),
                        max_dust_density: Some(self.parameters.max_dust_generation),
                        max_radiation_level: None,
                        required_communication_window: None,
                    }),
                    robot_requirements: Some(crate::core::models::decisions::RobotRequirements {
                        min_robot_health: Some(0.7),
                        min_power_level: Some(self.parameters.min_power_reserve),
                        required_robot_type: None,
                        required_components: vec!["excavator_arm".to_string(), "processing_unit".to_string()],
                    }),
                    time_window: None,
                    safety_margins: Some(crate::core::models::decisions::SafetyMargins {
                        hazard_distance_margin: Some(10.0),
                        resource_reserve_margin: Some(0.1),
                        time_buffer: Some(30),
                    }),
                    monitoring_requirements: vec![
                        crate::core::models::decisions::MonitoringRequirement::PositionTracking,
                        crate::core::models::decisions::MonitoringRequirement::EnvironmentalMonitoring,
                        crate::core::models::decisions::MonitoringRequirement::RobotHealthMonitoring,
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
                explanation: if explanation.is_empty() { "ISRU action approved".to_string() } else { explanation },
                safety_factors: vec![
                    crate::core::models::decisions::SafetyFactor::PhysicalSafety,
                    crate::core::models::decisions::SafetyFactor::ResourcePreservation,
                ],
                risk_assessment,
            },
            timestamp: Utc::now(),
            confidence: final_confidence,
            supporting_evidence: supporting_evidence.iter().map(|e| e.id.clone()).collect(),
            hazards_identified: hazards_found,
        }
    }

    /// Checks if specific resources are available based on evidence and state
    fn check_resource_availability(
        &self,
        resource_type: &str,
        state: &SystemState,
        evidence: &[Evidence],
    ) -> bool {
        // First check state-based resource availability
        match resource_type {
            "water_ice" => state.resources.water_ice > 50.0, // At least 50kg needed
            "regolith" => state.resources.regolith > 100.0, // At least 100kg needed
            _ => true, // Other resources are checked differently
        }
    }

    /// Checks if equipment is operational
    fn check_equipment_status(&self, equipment_type: &str, state: &SystemState) -> bool {
        // For now, check robot health as proxy for equipment status
        state.robot_status.values().any(|robot| {
            robot.health > 0.7 && 
            robot.component_health.get(equipment_type).map_or(false, |&health| health > 0.8)
        })
    }

    /// Checks if storage capacity is available
    fn check_storage_capacity(&self, state: &SystemState) -> bool {
        // Check if we're below 90% of storage capacity
        let current_utilization = (state.resources.oxygen + state.resources.hydrogen + state.resources.metals) / 1000.0; // Assume 1000kg max
        current_utilization < 0.9
    }

    /// Checks safety of storage area
    fn check_storage_area_safety(&self, state: &SystemState) -> bool {
        // Check for hazards near storage area (simplified check)
        !state.hazards.iter().any(|hazard| {
            matches!(hazard.hazard_type, crate::core::models::state::HazardType::StructuralInstability)
        })
    }

    /// Checks if transport robots are available
    fn check_transport_robots(&self, state: &SystemState) -> bool {
        state.robot_status.values().any(|robot| {
            robot.status == crate::core::models::state::RobotOperationalStatus::Operational &&
            robot.health > 0.8
        })
    }

    /// Checks if transport route is safe
    fn check_transport_route_safety(&self, state: &SystemState) -> bool {
        // Check for hazards along potential routes
        !state.hazards.iter().any(|hazard| {
            hazard.severity > 0.5 // Only consider significant hazards
        })
    }

    /// Assesses risk for ISRU operations
    fn assess_isru_risk(
        &self,
        action: &Action,
        state: &SystemState,
        hazards: &[crate::core::models::state::Hazard],
    ) -> RiskAssessment {
        let mut failure_probability = 0.1; // Base probability
        
        // Increase probability based on hazards
        for hazard in hazards {
            failure_probability += hazard.severity * 0.2;
        }
        
        // Adjust based on environmental conditions
        if state.environment.dust_density > 0.5 {
            failure_probability += 0.15;
        }
        
        if state.environment.radiation_level > 0.7 {
            failure_probability += 0.1;
        }
        
        // Cap at 0.95
        failure_probability = failure_probability.min(0.95);
        
        // Failure impact depends on action irreversibility
        let failure_impact = if action.is_irreversible { 0.9 } else { 0.5 };
        
        RiskAssessment {
            failure_probability,
            failure_impact,
            risk_level: (failure_probability + failure_impact) / 2.0,
            mitigation_strategies: vec![
                "Continuous monitoring".to_string(),
                "Immediate stop on anomaly detection".to_string(),
                "Redundant systems activation".to_string(),
            ],
            recovery_options: vec![
                "Return to safe state".to_string(),
                "Request ground control assistance".to_string(),
                "Activate emergency protocols".to_string(),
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
                    if let Some(max_temp) = env_constraint.max_temperature {
                        if state.environment.temperature > max_temp {
                            violations.push(constraint.clone());
                        }
                    }
                    
                    if let Some(min_illum) = env_constraint.min_solar_illumination {
                        if state.environment.solar_illumination < min_illum {
                            violations.push(constraint.clone());
                        }
                    }
                    
                    if let Some(max_dust) = env_constraint.max_dust_density {
                        if state.environment.dust_density > max_dust {
                            violations.push(constraint.clone());
                        }
                    }
                }
                SafetyConstraintType::ResourceConstraint(res_constraint) => {
                    for (resource, threshold) in &res_constraint.critical_thresholds {
                        let current_level = match resource.as_str() {
                            "battery" => state.resources.battery_charge,
                            "oxygen" => state.resources.oxygen / 1000.0, // Normalize
                            "hydrogen" => state.resources.hydrogen / 1000.0, // Normalize
                            _ => continue,
                        };
                        
                        if current_level < *threshold {
                            violations.push(constraint.clone());
                        }
                    }
                }
                _ => {} // Other constraint types not checked here
            }
        }
        
        violations
    }

    /// Creates default ISRU safety constraints
    fn default_isru_constraints() -> Vec<SafetyConstraint> {
        vec![
            SafetyConstraint {
                id: "isru_env_temp_max".to_string(),
                description: "Maximum temperature for ISRU operations".to_string(),
                constraint_type: SafetyConstraintType::EnvironmentalConstraint(
                    crate::core::models::safety::EnvironmentalConstraint {
                        max_temperature: Some(85.0),
                        min_solar_illumination: Some(0.1),
                        max_dust_density: Some(0.8),
                        max_radiation_level: Some(0.9),
                        min_terrain_stability: Some(0.5),
                        required_communication: None,
                    }
                ),
                priority: 4,
                applicable_phases: vec![crate::core::models::state::MissionPhase::ISRUOperations],
                associated_hazards: vec![crate::core::models::state::HazardType::ThermalStress],
                enforcement: crate::core::models::safety::EnforcementMechanism::Prevention,
                override_conditions: None,
            },
            SafetyConstraint {
                id: "isru_resource_min".to_string(),
                description: "Minimum resource reserves for ISRU operations".to_string(),
                constraint_type: SafetyConstraintType::ResourceConstraint(
                    crate::core::models::safety::ResourceConstraint {
                        minimum_reserves: HashMap::from([("battery".to_string(), 0.15)]),
                        maximum_consumption_rate: HashMap::from([("battery".to_string(), 0.05)]),
                        critical_thresholds: HashMap::from([("battery".to_string(), 0.1)]),
                        allocation_priorities: vec![
                            crate::core::models::safety::ResourcePriority {
                                resource_type: "battery".to_string(),
                                priority: 5,
                                minimum_allocation: 0.1,
                            }
                        ],
                    }
                ),
                priority: 5,
                applicable_phases: vec![crate::core::models::state::MissionPhase::ISRUOperations],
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
    fn test_isru_gate_manager_creation() {
        let manager = ISRUgateManager::new();
        assert!(!manager.safety_constraints.is_empty());
    }

    #[test]
    fn test_excavation_rejection_low_stability() {
        let manager = ISRUgateManager::new();
        
        // Create a test state with low terrain stability
        let mut state = SystemState {
            mission_phase: crate::core::models::state::MissionPhase::ISRUOperations,
            timestamp: Utc::now(),
            confidence: 0.9,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.3, // Below threshold
                communication_window: crate::core::models::state::CommunicationWindow::Direct,
            },
            resources: crate::core::models::state::ResourceInventory {
                water_ice: 100.0,
                regolith: 500.0,
                oxygen: 50.0,
                hydrogen: 10.0,
                metals: 5.0,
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

        // Create an excavation action
        let action = Action {
            id: "test_excavation".to_string(),
            action_type: crate::core::models::decisions::ActionType::ISRU(
                crate::core::models::decisions::ISRUAction::ExcavateRegolith
            ),
            description: "Test excavation".to_string(),
            estimated_duration: Some(60),
            required_resources: HashMap::new(),
            required_robots: vec!["excavator1".to_string()],
            is_irreversible: false,
            failure_consequences: vec!["Equipment damage".to_string()],
            prerequisites: vec![],
        };

        let decision = manager.evaluate_isru_action(&action, &state, &[]);
        
        // Should be rejected due to low terrain stability
        assert!(matches!(decision.outcome, DecisionOutcome::Rejected));
        assert!(matches!(decision.rationale.primary_reason, DecisionReason::UnsafeEnvironment));
    }
}