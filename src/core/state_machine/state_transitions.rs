//! State transition logic for lunar autonomy system
//! Defines valid state transitions and transition validation

use crate::core::models::{
    state::{MissionPhase, SystemState, HazardType},
    decisions::Action,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Validates state transitions for the lunar autonomy system
pub struct StateTransitionValidator {
    /// Valid transitions for each mission phase
    valid_transitions: HashMap<MissionPhase, Vec<MissionPhase>>,
    /// Transition constraints
    transition_constraints: TransitionConstraints,
}

/// Constraints for state transitions
#[derive(Debug, Clone)]
struct TransitionConstraints {
    /// Minimum confidence required for transitions
    min_confidence: f64,
    /// Required environmental conditions for each phase
    environmental_requirements: HashMap<MissionPhase, EnvironmentalRequirements>,
    /// Required resource thresholds for each phase
    resource_requirements: HashMap<MissionPhase, ResourceThresholds>,
    /// Hazard tolerance for each phase
    hazard_tolerance: HashMap<MissionPhase, HazardTolerance>,
}

/// Environmental requirements for mission phases
#[derive(Debug, Clone)]
struct EnvironmentalRequirements {
    /// Minimum solar illumination
    min_solar_illumination: Option<f64>,
    /// Maximum acceptable temperature
    max_temperature: Option<f64>,
    /// Minimum terrain stability
    min_terrain_stability: Option<f64>,
    /// Maximum dust density
    max_dust_density: Option<f64>,
    /// Maximum radiation level
    max_radiation_level: Option<f64>,
}

/// Resource thresholds for mission phases
#[derive(Debug, Clone)]
struct ResourceThresholds {
    /// Minimum battery charge
    min_battery_charge: f64,
    /// Minimum oxygen level
    min_oxygen: f64,
    /// Minimum hydrogen level
    min_hydrogen: f64,
}

/// Hazard tolerance for mission phases
#[derive(Debug, Clone)]
struct HazardTolerance {
    /// Maximum acceptable hazard severity
    max_hazard_severity: f64,
    /// Tolerated hazard types
    tolerated_hazards: Vec<HazardType>,
}

impl Default for StateTransitionValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl StateTransitionValidator {
    /// Creates a new state transition validator
    pub fn new() -> Self {
        let mut valid_transitions = HashMap::new();
        
        // Define valid transitions between mission phases
        valid_transitions.insert(
            MissionPhase::SiteSurvey,
            vec![
                MissionPhase::ISRUOperations,
                MissionPhase::HabitatDeployment,
                MissionPhase::Emergency,
            ]
        );
        
        valid_transitions.insert(
            MissionPhase::ISRUOperations,
            vec![
                MissionPhase::Operations,
                MissionPhase::Emergency,
            ]
        );
        
        valid_transitions.insert(
            MissionPhase::HabitatDeployment,
            vec![
                MissionPhase::Operations,
                MissionPhase::Emergency,
            ]
        );
        
        valid_transitions.insert(
            MissionPhase::Operations,
            vec![
                MissionPhase::Emergency,
            ]
        );
        
        valid_transitions.insert(
            MissionPhase::Emergency,
            vec![
                MissionPhase::SiteSurvey,
                MissionPhase::ISRUOperations,
                MissionPhase::HabitatDeployment,
                MissionPhase::Operations,
            ]
        );
        
        // Set up transition constraints
        let mut environmental_requirements = HashMap::new();
        environmental_requirements.insert(
            MissionPhase::SiteSurvey,
            EnvironmentalRequirements {
                min_solar_illumination: Some(0.2),
                max_temperature: Some(80.0),
                min_terrain_stability: Some(0.5),
                max_dust_density: Some(0.8),
                max_radiation_level: Some(0.9),
            }
        );
        
        environmental_requirements.insert(
            MissionPhase::ISRUOperations,
            EnvironmentalRequirements {
                min_solar_illumination: Some(0.3),
                max_temperature: Some(75.0),
                min_terrain_stability: Some(0.7),
                max_dust_density: Some(0.6),
                max_radiation_level: Some(0.7),
            }
        );
        
        environmental_requirements.insert(
            MissionPhase::HabitatDeployment,
            EnvironmentalRequirements {
                min_solar_illumination: Some(0.4),
                max_temperature: Some(70.0),
                min_terrain_stability: Some(0.8),
                max_dust_density: Some(0.5),
                max_radiation_level: Some(0.6),
            }
        );
        
        environmental_requirements.insert(
            MissionPhase::Operations,
            EnvironmentalRequirements {
                min_solar_illumination: Some(0.2),
                max_temperature: Some(75.0),
                min_terrain_stability: Some(0.6),
                max_dust_density: Some(0.7),
                max_radiation_level: Some(0.8),
            }
        );
        
        environmental_requirements.insert(
            MissionPhase::Emergency,
            EnvironmentalRequirements {
                min_solar_illumination: Some(0.1),
                max_temperature: Some(85.0),
                min_terrain_stability: Some(0.3),
                max_dust_density: Some(0.9),
                max_radiation_level: Some(0.95),
            }
        );
        
        let mut resource_requirements = HashMap::new();
        resource_requirements.insert(
            MissionPhase::SiteSurvey,
            ResourceThresholds {
                min_battery_charge: 0.15,
                min_oxygen: 50.0,
                min_hydrogen: 5.0,
            }
        );
        
        resource_requirements.insert(
            MissionPhase::ISRUOperations,
            ResourceThresholds {
                min_battery_charge: 0.2,
                min_oxygen: 60.0,
                min_hydrogen: 10.0,
            }
        );
        
        resource_requirements.insert(
            MissionPhase::HabitatDeployment,
            ResourceThresholds {
                min_battery_charge: 0.25,
                min_oxygen: 70.0,
                min_hydrogen: 15.0,
            }
        );
        
        resource_requirements.insert(
            MissionPhase::Operations,
            ResourceThresholds {
                min_battery_charge: 0.15,
                min_oxygen: 80.0,
                min_hydrogen: 20.0,
            }
        );
        
        resource_requirements.insert(
            MissionPhase::Emergency,
            ResourceThresholds {
                min_battery_charge: 0.1,
                min_oxygen: 30.0,
                min_hydrogen: 3.0,
            }
        );
        
        let mut hazard_tolerance = HashMap::new();
        hazard_tolerance.insert(
            MissionPhase::SiteSurvey,
            HazardTolerance {
                max_hazard_severity: 0.7,
                tolerated_hazards: vec![
                    HazardType::DustStorm,
                    HazardType::ThermalStress,
                ],
            }
        );
        
        hazard_tolerance.insert(
            MissionPhase::ISRUOperations,
            HazardTolerance {
                max_hazard_severity: 0.5,
                tolerated_hazards: vec![
                    HazardType::ThermalStress,
                ],
            }
        );
        
        hazard_tolerance.insert(
            MissionPhase::HabitatDeployment,
            HazardTolerance {
                max_hazard_severity: 0.4,
                tolerated_hazards: vec![],
            }
        );
        
        hazard_tolerance.insert(
            MissionPhase::Operations,
            HazardTolerance {
                max_hazard_severity: 0.6,
                tolerated_hazards: vec![
                    HazardType::ThermalStress,
                    HazardType::EquipmentMalfunction,
                ],
            }
        );
        
        hazard_tolerance.insert(
            MissionPhase::Emergency,
            HazardTolerance {
                max_hazard_severity: 1.0,
                tolerated_hazards: vec![
                    HazardType::Micrometeorite,
                    HazardType::DustStorm,
                    HazardType::EquipmentMalfunction,
                    HazardType::StructuralInstability,
                    HazardType::Radiation,
                    HazardType::ThermalStress,
                    HazardType::CommunicationLoss,
                ],
            }
        );
        
        Self {
            valid_transitions,
            transition_constraints: TransitionConstraints {
                min_confidence: 0.6,
                environmental_requirements,
                resource_requirements,
                hazard_tolerance,
            },
        }
    }

    /// Validates a transition from one state to another
    pub async fn validate_transition(
        &self,
        from_state: &SystemState,
        to_state: &SystemState,
    ) -> Result<bool, String> {
        // Check if the transition is in our valid transitions table
        let valid_next_phases = self.valid_transitions.get(&from_state.mission_phase);
        
        if let Some(valid_phases) = valid_next_phases {
            if !valid_phases.contains(&to_state.mission_phase) {
                return Err(format!(
                    "Invalid transition from {:?} to {:?}",
                    from_state.mission_phase,
                    to_state.mission_phase
                ));
            }
        } else {
            return Err(format!(
                "No valid transitions defined from phase {:?}",
                from_state.mission_phase
            ));
        }

        // Validate transition constraints
        self.validate_transition_constraints(from_state, &to_state.mission_phase)?;

        // Check for irreversible actions that might prevent transitions
        self.check_irreversible_action_constraints(from_state, to_state)?;

        Ok(true)
    }

    /// Validates transition constraints
    fn validate_transition_constraints(
        &self,
        from_state: &SystemState,
        to_phase: &MissionPhase,
    ) -> Result<(), String> {
        // Check confidence level
        if from_state.confidence < self.transition_constraints.min_confidence {
            return Err(format!(
                "State confidence {:.2} below minimum required {:.2} for transition",
                from_state.confidence,
                self.transition_constraints.min_confidence
            ));
        }

        // Check environmental requirements
        if let Some(env_reqs) = self.transition_constraints.environmental_requirements.get(to_phase) {
            if let Some(min_illum) = env_reqs.min_solar_illumination {
                if from_state.environment.solar_illumination < min_illum {
                    return Err(format!(
                        "Solar illumination {:.2} below required {:.2} for phase {:?}",
                        from_state.environment.solar_illumination,
                        min_illum,
                        to_phase
                    ));
                }
            }

            if let Some(max_temp) = env_reqs.max_temperature {
                if from_state.environment.temperature > max_temp {
                    return Err(format!(
                        "Temperature {:.2}°C above maximum allowed {:.2}°C for phase {:?}",
                        from_state.environment.temperature,
                        max_temp,
                        to_phase
                    ));
                }
            }

            if let Some(min_stability) = env_reqs.min_terrain_stability {
                if from_state.environment.terrain_stability < min_stability {
                    return Err(format!(
                        "Terrain stability {:.2} below minimum required {:.2} for phase {:?}",
                        from_state.environment.terrain_stability,
                        min_stability,
                        to_phase
                    ));
                }
            }

            if let Some(max_dust) = env_reqs.max_dust_density {
                if from_state.environment.dust_density > max_dust {
                    return Err(format!(
                        "Dust density {:.2} above maximum allowed {:.2} for phase {:?}",
                        from_state.environment.dust_density,
                        max_dust,
                        to_phase
                    ));
                }
            }

            if let Some(max_rad) = env_reqs.max_radiation_level {
                if from_state.environment.radiation_level > max_rad {
                    return Err(format!(
                        "Radiation level {:.2} above maximum allowed {:.2} for phase {:?}",
                        from_state.environment.radiation_level,
                        max_rad,
                        to_phase
                    ));
                }
            }
        }

        // Check resource requirements
        if let Some(res_reqs) = self.transition_constraints.resource_requirements.get(to_phase) {
            if from_state.resources.battery_charge < res_reqs.min_battery_charge {
                return Err(format!(
                    "Battery charge {:.2} below minimum required {:.2} for phase {:?}",
                    from_state.resources.battery_charge,
                    res_reqs.min_battery_charge,
                    to_phase
                ));
            }

            if from_state.resources.oxygen < res_reqs.min_oxygen {
                return Err(format!(
                    "Oxygen level {:.2}kg below minimum required {:.2}kg for phase {:?}",
                    from_state.resources.oxygen,
                    res_reqs.min_oxygen,
                    to_phase
                ));
            }

            if from_state.resources.hydrogen < res_reqs.min_hydrogen {
                return Err(format!(
                    "Hydrogen level {:.2}kg below minimum required {:.2}kg for phase {:?}",
                    from_state.resources.hydrogen,
                    res_reqs.min_hydrogen,
                    to_phase
                ));
            }
        }

        // Check hazard tolerance
        if let Some(hazard_tol) = self.transition_constraints.hazard_tolerance.get(to_phase) {
            for hazard in &from_state.hazards {
                if hazard.severity > hazard_tol.max_hazard_severity &&
                   !hazard_tol.tolerated_hazards.contains(&hazard.hazard_type) {
                    return Err(format!(
                        "Hazard {:?} with severity {:.2} exceeds tolerance {:.2} for phase {:?}",
                        hazard.hazard_type,
                        hazard.severity,
                        hazard_tol.max_hazard_severity,
                        to_phase
                    ));
                }
            }
        }

        Ok(())
    }

    /// Checks for constraints related to irreversible actions
    fn check_irreversible_action_constraints(
        &self,
        from_state: &SystemState,
        to_state: &SystemState,
    ) -> Result<(), String> {
        // Check if transitioning away from a phase after irreversible actions
        if matches!(from_state.mission_phase, MissionPhase::HabitatDeployment) &&
           matches!(to_state.mission_phase, MissionPhase::SiteSurvey) {
            // Check if habitat foundation has been deployed (irreversible)
            let has_deployed_foundation = from_state.objectives.iter()
                .any(|obj| obj.description.contains("foundation") && obj.progress > 0.9);
                
            if has_deployed_foundation {
                return Err(
                    "Cannot return to SiteSurvey phase after foundation deployment (irreversible action)".to_string()
                );
            }
        }

        // Check if transitioning away from a phase after other irreversible actions
        if matches!(from_state.mission_phase, MissionPhase::ISRUOperations) &&
           matches!(to_state.mission_phase, MissionPhase::SiteSurvey) {
            // Check if significant excavation has occurred (irreversible)
            let has_significant_excavation = from_state.objectives.iter()
                .any(|obj| obj.description.contains("excavate") && obj.progress > 0.5);
                
            if has_significant_excavation {
                return Err(
                    "Cannot return to SiteSurvey phase after significant excavation (irreversible action)".to_string()
                );
            }
        }

        Ok(())
    }

    /// Validates an action in the context of current state and potential transitions
    pub fn validate_action_for_state(
        &self,
        action: &Action,
        current_state: &SystemState,
    ) -> Result<(), String> {
        // Check if action is appropriate for current phase
        match (&current_state.mission_phase, &action.action_type) {
            (MissionPhase::SiteSurvey, crate::core::models::decisions::ActionType::ISRU(_)) => {
                return Err("ISRU actions not allowed during SiteSurvey phase".to_string());
            }
            (MissionPhase::SiteSurvey, crate::core::models::decisions::ActionType::Habitat(_)) => {
                return Err("Habitat actions not allowed during SiteSurvey phase".to_string());
            }
            (MissionPhase::ISRUOperations, crate::core::models::decisions::ActionType::Habitat(_)) => {
                return Err("Habitat actions not allowed during ISRUOperations phase".to_string());
            }
            (MissionPhase::HabitatDeployment, crate::core::models::decisions::ActionType::ISRU(_)) => {
                return Err("ISRU actions not allowed during HabitatDeployment phase".to_string());
            }
            _ => {} // Other combinations are allowed
        }

        // Check if action is irreversible and current confidence is too low
        if action.is_irreversible && current_state.confidence < 0.7 {
            return Err(format!(
                "Irreversible action '{}' not allowed with low confidence {:.2}",
                action.description,
                current_state.confidence
            ));
        }

        // Check resource availability for the action
        for (resource, amount) in &action.required_resources {
            let available = match resource.as_str() {
                "battery" => current_state.resources.battery_charge * 100.0, // Convert to percentage
                "oxygen" => current_state.resources.oxygen,
                "hydrogen" => current_state.resources.hydrogen,
                _ => 0.0,
            };

            if available < *amount {
                return Err(format!(
                    "Insufficient resource '{}': need {}, have {}",
                    resource, amount, available
                ));
            }
        }

        Ok(())
    }

    /// Gets valid next phases for a given current phase
    pub fn get_valid_next_phases(&self, current_phase: &MissionPhase) -> Vec<MissionPhase> {
        self.valid_transitions.get(current_phase)
            .cloned()
            .unwrap_or_else(|| vec![])
    }

    /// Checks if a specific transition is valid
    pub fn is_valid_transition(&self, from_phase: &MissionPhase, to_phase: &MissionPhase) -> bool {
        if let Some(valid_next_phases) = self.valid_transitions.get(from_phase) {
            valid_next_phases.contains(to_phase)
        } else {
            false
        }
    }
}

/// Transition event for logging and audit purposes
#[derive(Debug, Clone)]
pub struct TransitionEvent {
    /// Timestamp of the transition
    pub timestamp: DateTime<Utc>,
    /// Phase transitioned from
    pub from_phase: MissionPhase,
    /// Phase transitioned to
    pub to_phase: MissionPhase,
    /// Entity that initiated the transition
    pub initiator: String,
    /// Reason for the transition
    pub reason: String,
    /// Validation result
    pub validation_result: TransitionValidationResult,
}

/// Result of transition validation
#[derive(Debug, Clone)]
pub struct TransitionValidationResult {
    /// Whether the transition was valid
    pub is_valid: bool,
    /// Error messages if any
    pub errors: Vec<String>,
    /// Warning messages if any
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_validator_creation() {
        let validator = StateTransitionValidator::new();
        assert!(!validator.valid_transitions.is_empty());
    }

    #[tokio::test]
    async fn test_valid_transition() {
        let validator = StateTransitionValidator::new();
        
        let from_state = SystemState {
            mission_phase: MissionPhase::SiteSurvey,
            timestamp: Utc::now(),
            confidence: 0.8,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.5,
                temperature: 20.0,
                dust_density: 0.3,
                radiation_level: 0.4,
                terrain_stability: 0.7,
                communication_window: crate::core::models::state::CommunicationWindow::Direct,
            },
            resources: crate::core::models::state::ResourceInventory {
                water_ice: 100.0,
                regolith: 1000.0,
                oxygen: 100.0,
                hydrogen: 20.0,
                metals: 10.0,
                battery_charge: 0.8,
                solar_efficiency: 0.8,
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

        let to_state = SystemState {
            mission_phase: MissionPhase::ISRUOperations,
            ..from_state.clone()
        };

        let result = validator.validate_transition(&from_state, &to_state).await;
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    async fn test_invalid_transition() {
        let validator = StateTransitionValidator::new();
        
        let from_state = SystemState {
            mission_phase: MissionPhase::ISRUOperations,
            timestamp: Utc::now(),
            confidence: 0.8,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.5,
                temperature: 20.0,
                dust_density: 0.3,
                radiation_level: 0.4,
                terrain_stability: 0.7,
                communication_window: crate::core::models::state::CommunicationWindow::Direct,
            },
            resources: crate::core::models::state::ResourceInventory {
                water_ice: 100.0,
                regolith: 1000.0,
                oxygen: 100.0,
                hydrogen: 20.0,
                metals: 10.0,
                battery_charge: 0.8,
                solar_efficiency: 0.8,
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

        let to_state = SystemState {
            mission_phase: MissionPhase::SiteSurvey, // Invalid transition
            ..from_state.clone()
        };

        let result = validator.validate_transition(&from_state, &to_state).await;
        assert!(result.is_err());
    }
}