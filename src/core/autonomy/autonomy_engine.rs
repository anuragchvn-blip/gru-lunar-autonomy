//! Main autonomy engine for lunar operations
//! Coordinates ISRU and habitat deployment operations with safety constraints and decision making

use crate::core::{
    models::{
        decisions::{Action, Decision},
        evidence::Evidence,
        state::SystemState,
    },
    gating::{ISRUgateManager, HabitatGateManager},
    state_machine::StateTransitionValidator,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tokio::sync::Mutex;
use async_trait::async_trait;

/// Main autonomy engine that coordinates all lunar operations
pub struct AutonomyEngine {
    /// ISRU gate manager
    isru_gate: ISRUgateManager,
    /// Habitat gate manager
    habitat_gate: HabitatGateManager,
    /// State transition validator
    state_validator: StateTransitionValidator,
    /// Currently executing actions
    active_actions: Mutex<HashMap<String, ActiveAction>>,
    /// History of decisions
    decision_history: Mutex<Vec<Decision>>,
    /// System configuration
    config: AutonomyConfig,
}

/// Configuration for the autonomy engine
#[derive(Debug, Clone)]
pub struct AutonomyConfig {
    /// Maximum number of concurrent actions
    pub max_concurrent_actions: usize,
    /// Decision timeout in seconds
    pub decision_timeout: u64,
    /// Evidence staleness threshold in seconds
    pub evidence_staleness_threshold: u64,
    /// Safety margin multiplier
    pub safety_margin_multiplier: f64,
    /// Emergency response level
    pub emergency_response_level: EmergencyResponseLevel,
}

/// Emergency response levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmergencyResponseLevel {
    /// Normal operations
    Normal,
    /// Enhanced monitoring
    EnhancedMonitoring,
    /// Reduced operations
    ReducedOperations,
    /// Safe mode
    SafeMode,
    /// Emergency shutdown
    EmergencyShutdown,
}

/// Represents an actively executing action
#[derive(Debug, Clone)]
pub struct ActiveAction {
    /// Action being executed
    pub action: Action,
    /// Start time of execution
    pub start_time: DateTime<Utc>,
    /// Current progress (0.0 to 1.0)
    pub progress: f64,
    /// Current status
    pub status: ActionStatus,
    /// Associated decision
    pub decision: Decision,
}

/// Status of an action
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionStatus {
    /// Action is queued for execution
    Queued,
    /// Action is currently executing
    Executing,
    /// Action completed successfully
    Completed,
    /// Action failed
    Failed,
    /// Action was cancelled
    Cancelled,
    /// Action suspended for safety reasons
    Suspended,
}

impl Default for AutonomyConfig {
    fn default() -> Self {
        Self {
            max_concurrent_actions: 3,
            decision_timeout: 30, // 30 seconds
            evidence_staleness_threshold: 60, // 60 seconds
            safety_margin_multiplier: 1.2,
            emergency_response_level: EmergencyResponseLevel::Normal,
        }
    }
}

impl AutonomyEngine {
    /// Creates a new autonomy engine instance
    pub fn new(config: Option<AutonomyConfig>) -> Self {
        Self {
            isru_gate: ISRUgateManager::new(),
            habitat_gate: HabitatGateManager::new(),
            state_validator: StateTransitionValidator::new(),
            active_actions: Mutex::new(HashMap::new()),
            decision_history: Mutex::new(Vec::new()),
            config: config.unwrap_or_default(),
        }
    }

    /// Evaluates an action for execution
    pub async fn evaluate_action(&self, action: &Action, state: &SystemState, evidence: &[Evidence]) -> Decision {
        match &action.action_type {
            crate::core::models::decisions::ActionType::ISRU(_) => {
                self.isru_gate.evaluate_isru_action(action, state, evidence)
            }
            crate::core::models::decisions::ActionType::Habitat(_) => {
                self.habitat_gate.evaluate_habitat_action(action, state, evidence)
            }
            _ => {
                // For other action types, we'll use a general evaluation
                self.evaluate_general_action(action, state, evidence).await
            }
        }
    }

    /// Evaluates a general action that doesn't fall under ISRU or Habitat categories
    async fn evaluate_general_action(&self, action: &Action, state: &SystemState, evidence: &[Evidence]) -> Decision {
        use crate::core::models::decisions::{DecisionOutcome, DecisionRationale, DecisionReason, RiskAssessment};
        
        // For general actions, we apply general safety constraints
        let mut primary_reason = DecisionReason::RoutineOperation;
        let mut explanation = String::new();
        let mut hazards_found = vec![];
        let mut secondary_reasons = vec![];

        // Check for hazards
        for hazard in &state.hazards {
            if hazard.severity > 0.7 {
                hazards_found.push(hazard.clone());
                if matches!(hazard.hazard_type, 
                    crate::core::models::state::HazardType::EquipmentMalfunction |
                    crate::core::models::state::HazardType::StructuralInstability) {
                    primary_reason = DecisionReason::UnsafeEnvironment;
                    explanation.push_str("High severity hazards detected. ");
                }
            }
        }

        // Check environmental conditions
        if state.environment.radiation_level > 0.8 {
            primary_reason = DecisionReason::UnsafeEnvironment;
            explanation.push_str("Radiation levels too high. ");
        }

        if state.environment.dust_density > 0.8 {
            secondary_reasons.push(DecisionReason::UnsafeEnvironment);
            explanation.push_str("Dust density too high. ");
        }

        // Check power reserves
        if state.resources.battery_charge < 0.1 {
            secondary_reasons.push(DecisionReason::InsufficientResources);
            explanation.push_str("Critical power levels. ");
        }

        // Assess risk
        let mut failure_probability = 0.1;
        for hazard in &hazards_found {
            failure_probability += hazard.severity * 0.15;
        }
        
        failure_probability = failure_probability.min(0.95);
        let failure_impact = if action.is_irreversible { 0.9 } else { 0.4 };
        
        let risk_assessment = RiskAssessment {
            failure_probability,
            failure_impact,
            risk_level: (failure_probability + failure_impact) / 2.0,
            mitigation_strategies: vec![
                "Continuous monitoring".to_string(),
                "Immediate stop on anomaly detection".to_string(),
            ],
            recovery_options: vec![
                "Return to safe state".to_string(),
                "Request ground control assistance".to_string(),
            ],
        };

        // Determine outcome
        let outcome = if matches!(primary_reason, DecisionReason::UnsafeEnvironment) || 
                     !secondary_reasons.is_empty() && action.is_irreversible {
            DecisionOutcome::Rejected
        } else {
            DecisionOutcome::Approved
        };

        Decision {
            id: format!("general_decision_{}", Utc::now().timestamp()),
            action_id: action.id.clone(),
            outcome,
            rationale: DecisionRationale {
                primary_reason,
                secondary_reasons,
                explanation: if explanation.is_empty() { "General action approved".to_string() } else { explanation },
                safety_factors: vec![crate::core::models::decisions::SafetyFactor::PhysicalSafety],
                risk_assessment,
            },
            timestamp: Utc::now(),
            confidence: 0.8, // Lower confidence for general evaluation
            supporting_evidence: evidence.iter().map(|e| e.id.clone()).collect(),
            hazards_identified: hazards_found,
        }
    }

    /// Attempts to execute an action after evaluation
    pub async fn execute_action(&self, action: Action, state: &SystemState, evidence: &[Evidence]) -> Result<String, String> {
        // First evaluate the action
        let decision = self.evaluate_action(&action, state, evidence).await;

        // Add decision to history
        {
            let mut history = self.decision_history.lock().await;
            history.push(decision.clone());
            // Keep only recent decisions to prevent unlimited growth
            if history.len() > 1000 {
                history.drain(0..500);
            }
        }

        // Check the decision outcome
        match decision.outcome {
            crate::core::models::decisions::DecisionOutcome::Approved => {
                // Check if we can execute more actions
                {
                    let active = self.active_actions.lock().await;
                    if active.len() >= self.config.max_concurrent_actions {
                        return Err("Maximum concurrent actions reached".to_string());
                    }
                }

                // Add action to active actions
                let mut active = self.active_actions.lock().await;
                active.insert(
                    action.id.clone(),
                    ActiveAction {
                        action: action.clone(),
                        start_time: Utc::now(),
                        progress: 0.0,
                        status: ActionStatus::Executing,
                        decision: decision.clone(),
                    },
                );
                
                Ok(format!("Action {} approved and started execution", action.id))
            }
            crate::core::models::decisions::DecisionOutcome::Rejected => {
                Err(format!("Action {} was rejected: {}", action.id, decision.rationale.explanation))
            }
            crate::core::models::decisions::DecisionOutcome::Deferred => {
                Err(format!("Action {} was deferred: {}", action.id, decision.rationale.explanation))
            }
            crate::core::models::decisions::DecisionOutcome::ConditionallyApproved(ref constraints) => {
                // For conditionally approved actions, we need to check if constraints are met
                if self.constraints_met(&constraints, state) {
                    // Check concurrent action limit
                    {
                        let active = self.active_actions.lock().await;
                        if active.len() >= self.config.max_concurrent_actions {
                            return Err("Maximum concurrent actions reached".to_string());
                        }
                    }

                    // Add to active actions
                    let mut active = self.active_actions.lock().await;
                    active.insert(
                        action.id.clone(),
                        ActiveAction {
                            action: action.clone(),
                            start_time: Utc::now(),
                            progress: 0.0,
                            status: ActionStatus::Executing,
                            decision: decision.clone(),
                        },
                    );
                    
                    Ok(format!("Conditionally approved action {} started execution", action.id))
                } else {
                    Err(format!("Action {} conditionally approved but constraints not met", action.id))
                }
            }
        }
    }

    /// Checks if execution constraints are met
    fn constraints_met(&self, constraints: &crate::core::models::decisions::ExecutionConstraints, state: &SystemState) -> bool {
        // Check environmental conditions
        if let Some(env_reqs) = &constraints.environmental_conditions {
            if let Some(min_illum) = env_reqs.min_solar_illumination {
                if state.environment.solar_illumination < min_illum {
                    return false;
                }
            }
            
            if let Some(max_temp) = env_reqs.max_temperature {
                if state.environment.temperature > max_temp {
                    return false;
                }
            }
            
            if let Some(max_dust) = env_reqs.max_dust_density {
                if state.environment.dust_density > max_dust {
                    return false;
                }
            }
            
            if let Some(max_rad) = env_reqs.max_radiation_level {
                if state.environment.radiation_level > max_rad {
                    return false;
                }
            }
        }

        // Check robot requirements
        if let Some(robot_reqs) = &constraints.robot_requirements {
            if let Some(min_health) = robot_reqs.min_robot_health {
                let healthy_enough = state.robot_status.values().any(|robot| robot.health >= min_health);
                if !healthy_enough {
                    return false;
                }
            }
            
            if let Some(min_power) = robot_reqs.min_power_level {
                let powered_enough = state.robot_status.values().any(|robot| robot.power_level >= min_power);
                if !powered_enough {
                    return false;
                }
            }
        }

        // Check time window if specified
        if let Some((start, end)) = &constraints.time_window {
            let now = Utc::now();
            if now < *start || now > *end {
                return false;
            }
        }

        true
    }

    /// Updates the progress of an active action
    pub async fn update_action_progress(&self, action_id: &str, progress: f64, status: ActionStatus) -> Result<(), String> {
        let mut active = self.active_actions.lock().await;
        
        if let Some(active_action) = active.get_mut(action_id) {
            active_action.progress = progress;
            active_action.status = status;
            Ok(())
        } else {
            Err(format!("Action {} not found in active actions", action_id))
        }
    }

    /// Completes an action
    pub async fn complete_action(&self, action_id: &str) -> Result<ActiveAction, String> {
        let mut active = self.active_actions.lock().await;
        
        if let Some(action) = active.remove(action_id) {
            Ok(action)
        } else {
            Err(format!("Action {} not found in active actions", action_id))
        }
    }

    /// Gets the status of an action
    pub async fn get_action_status(&self, action_id: &str) -> Option<ActiveAction> {
        let active = self.active_actions.lock().await;
        active.get(action_id).cloned()
    }

    /// Gets all active actions
    pub async fn get_active_actions(&self) -> Vec<ActiveAction> {
        let active = self.active_actions.lock().await;
        active.values().cloned().collect()
    }

    /// Validates a state transition
    pub async fn validate_state_transition(
        &self,
        from_state: &SystemState,
        to_state: &SystemState,
    ) -> Result<bool, String> {
        self.state_validator.validate_transition(from_state, to_state).await
    }

    /// Updates the emergency response level
    pub async fn set_emergency_level(&mut self, level: EmergencyResponseLevel) {
        self.config.emergency_response_level = level;
    }

    /// Gets the current emergency response level
    pub fn get_emergency_level(&self) -> &EmergencyResponseLevel {
        &self.config.emergency_response_level
    }

    /// Gets recent decision history
    pub async fn get_recent_decisions(&self, count: usize) -> Vec<Decision> {
        let history = self.decision_history.lock().await;
        let start = if history.len() > count { history.len() - count } else { 0 };
        history[start..].to_vec()
    }

    /// Synchronous method to make a decision (for FFI use)
    pub fn make_decision_sync(&self, action: &Action, state: &SystemState) -> Result<Decision, String> {
        use tokio::runtime::Runtime;
        
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        let decision = rt.block_on(async {
            self.evaluate_action(action, state, &[]).await
        });
        
        Ok(decision)
    }
}

#[async_trait]
pub trait AutonomousSystem {
    /// Process incoming sensor data and update state
    async fn process_sensor_data(&self, evidence: &[Evidence], current_state: &mut SystemState) -> Result<(), String>;
    
    /// Plan next actions based on current state
    async fn plan_next_actions(&self, state: &SystemState) -> Vec<Action>;
    
    /// Execute planned actions
    async fn execute_planned_actions(&self, actions: Vec<Action>, state: &SystemState) -> Vec<Result<String, String>>;
    
    /// Handle emergency situations
    async fn handle_emergency(&self, state: &SystemState) -> Result<Vec<Action>, String>;
}

#[async_trait]
impl AutonomousSystem for AutonomyEngine {
    async fn process_sensor_data(&self, evidence: &[Evidence], current_state: &mut SystemState) -> Result<(), String> {
        // Process each piece of evidence and update state accordingly
        for ev in evidence {
            match &ev.data {
                crate::core::models::evidence::EvidenceData::Environmental { temperature, pressure, radiation } => {
                    current_state.environment.temperature = *temperature;
                    current_state.environment.radiation_level = *radiation;
                }
                crate::core::models::evidence::EvidenceData::Coordinates { latitude, longitude, altitude } => {
                    // Could update robot positions or hazard locations based on evidence
                }
                crate::core::models::evidence::EvidenceData::ResourceConcentration { resource_type, concentration, .. } => {
                    match resource_type.as_str() {
                        "water_ice" => current_state.resources.water_ice = *concentration,
                        "regolith" => current_state.resources.regolith = *concentration,
                        "oxygen" => current_state.resources.oxygen = *concentration,
                        "hydrogen" => current_state.resources.hydrogen = *concentration,
                        "metals" => current_state.resources.metals = *concentration,
                        _ => {}
                    }
                }
                crate::core::models::evidence::EvidenceData::Hazard { hazard_type, severity, location } => {
                    // Add hazard to state if not already present
                    let hazard_type_enum = match hazard_type.as_str() {
                        "micrometeorite" => crate::core::models::state::HazardType::Micrometeorite,
                        "dust_storm" => crate::core::models::state::HazardType::DustStorm,
                        "equipment_malfunction" => crate::core::models::state::HazardType::EquipmentMalfunction,
                        "structural_instability" => crate::core::models::state::HazardType::StructuralInstability,
                        "radiation" => crate::core::models::state::HazardType::Radiation,
                        "thermal_stress" => crate::core::models::state::HazardType::ThermalStress,
                        "communication_loss" => crate::core::models::state::HazardType::CommunicationLoss,
                        _ => crate::core::models::state::HazardType::EquipmentMalfunction, // Default
                    };
                    let hazard_exists = current_state.hazards.iter().any(|h| {
                        format!("{:?}", h.hazard_type) == format!("{:?}", hazard_type_enum) && 
                        (h.location.latitude - location.0).abs() < 0.001 // Approximate location match
                    });
                    
                    if !hazard_exists {
                        use crate::core::models::state::Hazard;
                        use crate::core::models::state::HazardType;
                        
                        current_state.hazards.push(Hazard {
                            hazard_type: hazard_type_enum,
                            severity: *severity,
                            confidence: ev.confidence,
                            location: crate::core::models::state::GeoCoordinate {
                                latitude: location.0,
                                longitude: location.1,
                                altitude: location.2,
                            },
                            duration: None,
                        });
                    }
                }
                _ => {
                    // Other evidence types can be processed as needed
                }
            }
        }
        
        Ok(())
    }

    async fn plan_next_actions(&self, state: &SystemState) -> Vec<Action> {
        let mut actions = Vec::new();
        
        // Planning logic depends on current mission phase
        match &state.mission_phase {
            crate::core::models::state::MissionPhase::SiteSurvey => {
                // Plan survey actions
                actions.push(Action {
                    id: format!("survey_{}", Utc::now().timestamp()),
                    action_type: crate::core::models::decisions::ActionType::Survey(
                        crate::core::models::decisions::SurveyAction::MapTerrain
                    ),
                    description: "Map current terrain".to_string(),
                    estimated_duration: Some(30),
                    required_resources: HashMap::new(),
                    required_robots: vec!["surveyor1".to_string()],
                    is_irreversible: false,
                    failure_consequences: vec!["Incomplete map data".to_string()],
                    prerequisites: vec![],
                });
            }
            crate::core::models::state::MissionPhase::ISRUOperations => {
                // Plan ISRU actions based on resource availability
                if state.resources.water_ice < 100.0 {
                    actions.push(Action {
                        id: format!("extract_ice_{}", Utc::now().timestamp()),
                        action_type: crate::core::models::decisions::ActionType::ISRU(
                            crate::core::models::decisions::ISRUAction::ExtractWaterIce
                        ),
                        description: "Extract water ice".to_string(),
                        estimated_duration: Some(120),
                        required_resources: HashMap::new(),
                        required_robots: vec!["miner1".to_string()],
                        is_irreversible: false,
                        failure_consequences: vec!["Equipment damage".to_string()],
                        prerequisites: vec![],
                    });
                }
            }
            crate::core::models::state::MissionPhase::HabitatDeployment => {
                // Plan habitat actions
                actions.push(Action {
                    id: format!("deploy_foundation_{}", Utc::now().timestamp()),
                    action_type: crate::core::models::decisions::ActionType::Habitat(
                        crate::core::models::decisions::HabitatAction::DeployFoundation
                    ),
                    description: "Deploy habitat foundation".to_string(),
                    estimated_duration: Some(240),
                    required_resources: HashMap::new(),
                    required_robots: vec!["constructor1".to_string()],
                    is_irreversible: true,
                    failure_consequences: vec!["Habitat failure".to_string()],
                    prerequisites: vec![],
                });
            }
            crate::core::models::state::MissionPhase::Operations => {
                // Plan maintenance and operations actions
                actions.push(Action {
                    id: format!("maintenance_{}", Utc::now().timestamp()),
                    action_type: crate::core::models::decisions::ActionType::Maintenance(
                        crate::core::models::decisions::MaintenanceAction::CalibrateSensors
                    ),
                    description: "Calibrate sensors".to_string(),
                    estimated_duration: Some(15),
                    required_resources: HashMap::new(),
                    required_robots: vec!["maintainer1".to_string()],
                    is_irreversible: false,
                    failure_consequences: vec!["Reduced sensing capability".to_string()],
                    prerequisites: vec![],
                });
            }
            crate::core::models::state::MissionPhase::Emergency => {
                // Plan emergency actions
                actions.push(Action {
                    id: format!("emergency_shutdown_{}", Utc::now().timestamp()),
                    action_type: crate::core::models::decisions::ActionType::Emergency(
                        crate::core::models::decisions::EmergencyAction::SafeShutdown
                    ),
                    description: "Initiate safe shutdown".to_string(),
                    estimated_duration: Some(10),
                    required_resources: HashMap::new(),
                    required_robots: vec!["all_robots".to_string()],
                    is_irreversible: false,
                    failure_consequences: vec!["System damage".to_string()],
                    prerequisites: vec![],
                });
            }
        }
        
        actions
    }

    async fn execute_planned_actions(&self, actions: Vec<Action>, state: &SystemState) -> Vec<Result<String, String>> {
        let mut results = Vec::new();
        
        for action in actions {
            let evidence = Vec::new(); // In a real system, we'd have current evidence
            let result = self.execute_action(action, state, &evidence).await;
            results.push(result);
        }
        
        results
    }

    async fn handle_emergency(&self, state: &SystemState) -> Result<Vec<Action>, String> {
        let mut emergency_actions = Vec::new();
        
        // Check for critical hazards
        let critical_hazards: Vec<_> = state.hazards.iter()
            .filter(|h| h.severity > 0.8)
            .collect();
        
        if !critical_hazards.is_empty() {
            emergency_actions.push(Action {
                id: format!("safe_shutdown_{}", Utc::now().timestamp()),
                action_type: crate::core::models::decisions::ActionType::Emergency(
                    crate::core::models::decisions::EmergencyAction::SafeShutdown
                ),
                description: "Initiate safe shutdown due to critical hazards".to_string(),
                estimated_duration: Some(10),
                required_resources: HashMap::new(),
                required_robots: vec!["all_robots".to_string()],
                is_irreversible: false,
                failure_consequences: vec!["System damage".to_string()],
                prerequisites: vec![],
            });
        }
        
        // Check for critical resource depletion
        if state.resources.battery_charge < 0.05 {
            emergency_actions.push(Action {
                id: format!("power_conservation_{}", Utc::now().timestamp()),
                action_type: crate::core::models::decisions::ActionType::Emergency(
                    crate::core::models::decisions::EmergencyAction::ActivateBackupSystems
                ),
                description: "Activate backup systems due to critical power".to_string(),
                estimated_duration: Some(5),
                required_resources: HashMap::new(),
                required_robots: vec!["all_robots".to_string()],
                is_irreversible: false,
                failure_consequences: vec!["Complete power loss".to_string()],
                prerequisites: vec![],
            });
        }
        
        Ok(emergency_actions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_autonomy_engine_creation() {
        let engine = AutonomyEngine::new(None);
        assert_eq!(engine.get_emergency_level(), &EmergencyResponseLevel::Normal);
    }

    #[tokio::test]
    async fn test_action_evaluation_isru() {
        let engine = AutonomyEngine::new(None);
        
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

        let state = SystemState {
            mission_phase: crate::core::models::state::MissionPhase::ISRUOperations,
            timestamp: Utc::now(),
            confidence: 0.9,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.9, // High stability
                communication_window: crate::core::models::state::CommunicationWindow::Direct,
            },
            resources: crate::core::models::state::ResourceInventory {
                water_ice: 100.0,
                regolith: 1000.0,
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

        let evidence = vec![];
        let decision = engine.evaluate_action(&action, &state, &evidence).await;
        
        // Should be approved for excavation in ISRU phase with good conditions
        assert!(matches!(decision.outcome, crate::core::models::decisions::DecisionOutcome::Approved));
    }
}