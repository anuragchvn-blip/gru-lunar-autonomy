//! Monotonic state machines for lunar autonomy system
//! Implements state machines for ISRU and habitat deployment that only move forward

use crate::core::models::{
    state::{MissionPhase, SystemState},
    decisions::Action,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Trait for monotonic state machines
pub trait MonotonicStateMachine {
    /// Get current state
    fn current_state(&self) -> &SystemState;
    
    /// Attempt to transition to a new state
    fn transition_to(&mut self, new_phase: MissionPhase) -> Result<(), StateTransitionError>;
    
    /// Check if a transition is valid
    fn can_transition_to(&self, new_phase: MissionPhase) -> bool;
    
    /// Process an action within the current state
    fn process_action(&mut self, action: Action) -> Result<(), StateProcessingError>;
}

/// ISRU Monotonic State Machine
pub struct ISRUStateMachine {
    /// Current system state
    current_state: SystemState,
    /// Valid transitions from each state
    valid_transitions: HashMap<MissionPhase, Vec<MissionPhase>>,
    /// History of state transitions
    transition_history: Vec<StateTransition>,
}

/// Habitat Monotonic State Machine
pub struct HabitatStateMachine {
    /// Current system state
    current_state: SystemState,
    /// Valid transitions from each state
    valid_transitions: HashMap<MissionPhase, Vec<MissionPhase>>,
    /// History of state transitions
    transition_history: Vec<StateTransition>,
}

/// State transition record
#[derive(Debug, Clone)]
pub struct StateTransition {
    /// From state
    pub from: MissionPhase,
    /// To state
    pub to: MissionPhase,
    /// Timestamp of transition
    pub timestamp: DateTime<Utc>,
    /// Reason for transition
    pub reason: String,
}

/// Error types for state transitions
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateTransitionError {
    /// Invalid transition attempted
    InvalidTransition(MissionPhase, MissionPhase),
    /// Transition blocked by safety constraints
    SafetyConstraintViolation(String),
    /// Missing prerequisites for transition
    MissingPrerequisites(Vec<String>),
    /// Insufficient resources for transition
    InsufficientResources(String),
}

/// Error types for state processing
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateProcessingError {
    /// Action not allowed in current state
    ActionNotAllowedInState(String),
    /// Action prerequisites not met
    PrerequisitesNotMet(Vec<String>),
    /// Action would violate safety constraints
    SafetyViolation(String),
    /// Action failed to execute
    ExecutionFailed(String),
}

impl ISRUStateMachine {
    /// Creates a new ISRU state machine
    pub fn new(initial_state: SystemState) -> Self {
        let mut valid_transitions = HashMap::new();
        
        // Define valid transitions for ISRU operations
        valid_transitions.insert(
            MissionPhase::SiteSurvey,
            vec![MissionPhase::ISRUOperations]
        );
        
        valid_transitions.insert(
            MissionPhase::ISRUOperations,
            vec![MissionPhase::Operations, MissionPhase::Emergency]
        );
        
        valid_transitions.insert(
            MissionPhase::Operations,
            vec![MissionPhase::Emergency]
        );
        
        valid_transitions.insert(
            MissionPhase::Emergency,
            vec![MissionPhase::ISRUOperations, MissionPhase::Operations]
        );
        
        // HabitatDeployment is not a valid transition from ISRU states
        // This maintains the separation between ISRU and Habitat operations
        
        Self {
            current_state: initial_state,
            valid_transitions,
            transition_history: Vec::new(),
        }
    }

    /// Validates ISRU-specific transition constraints
    fn validate_isru_transition(&self, new_phase: MissionPhase) -> Result<(), StateTransitionError> {
        match new_phase {
            MissionPhase::ISRUOperations => {
                // Ensure sufficient resources for ISRU operations
                if self.current_state.resources.battery_charge < 0.1 {
                    return Err(StateTransitionError::InsufficientResources(
                        "Battery charge too low for ISRU operations".to_string()
                    ));
                }
                
                // Check for critical hazards
                let critical_hazards: Vec<_> = self.current_state.hazards.iter()
                    .filter(|h| h.severity > 0.8)
                    .collect();
                
                if !critical_hazards.is_empty() {
                    return Err(StateTransitionError::SafetyConstraintViolation(
                        format!("Critical hazards present: {:?}", critical_hazards.iter().map(|h| &h.hazard_type).collect::<Vec<_>>())
                    ));
                }
            }
            MissionPhase::Operations => {
                // Ensure ISRU operations have progressed sufficiently
                let isru_objectives_completed = self.current_state.objectives.iter()
                    .filter(|obj| obj.description.contains("ISRU"))
                    .all(|obj| obj.progress >= 0.8);
                
                if !isru_objectives_completed {
                    return Err(StateTransitionError::MissingPrerequisites(
                        vec!["ISRU objectives not sufficiently completed".to_string()]
                    ));
                }
            }
            _ => {}
        }
        
        Ok(())
    }
}

impl HabitatStateMachine {
    /// Creates a new Habitat state machine
    pub fn new(initial_state: SystemState) -> Self {
        let mut valid_transitions = HashMap::new();
        
        // Define valid transitions for Habitat operations
        valid_transitions.insert(
            MissionPhase::SiteSurvey,
            vec![MissionPhase::HabitatDeployment]
        );
        
        valid_transitions.insert(
            MissionPhase::HabitatDeployment,
            vec![MissionPhase::Operations, MissionPhase::Emergency]
        );
        
        valid_transitions.insert(
            MissionPhase::Operations,
            vec![MissionPhase::Emergency]
        );
        
        valid_transitions.insert(
            MissionPhase::Emergency,
            vec![MissionPhase::HabitatDeployment, MissionPhase::Operations]
        );
        
        // ISRUOperations is not a valid transition from Habitat states
        // This maintains the separation between Habitat and ISRU operations
        
        Self {
            current_state: initial_state,
            valid_transitions,
            transition_history: Vec::new(),
        }
    }

    /// Validates Habitat-specific transition constraints
    fn validate_habitat_transition(&self, new_phase: MissionPhase) -> Result<(), StateTransitionError> {
        match new_phase {
            MissionPhase::HabitatDeployment => {
                // Ensure sufficient resources for habitat deployment
                if self.current_state.resources.battery_charge < 0.15 {
                    return Err(StateTransitionError::InsufficientResources(
                        "Battery charge too low for habitat deployment".to_string()
                    ));
                }
                
                // Check for structural hazards
                let structural_hazards: Vec<_> = self.current_state.hazards.iter()
                    .filter(|h| matches!(h.hazard_type, crate::core::models::state::HazardType::StructuralInstability))
                    .collect();
                
                if !structural_hazards.is_empty() {
                    return Err(StateTransitionError::SafetyConstraintViolation(
                        format!("Structural hazards present: {:?}", structural_hazards.iter().map(|h| &h.hazard_type).collect::<Vec<_>>())
                    ));
                }
            }
            MissionPhase::Operations => {
                // Ensure habitat deployment has progressed sufficiently
                let habitat_objectives_completed = self.current_state.objectives.iter()
                    .filter(|obj| obj.description.contains("habitat"))
                    .all(|obj| obj.progress >= 0.9);
                
                if !habitat_objectives_completed {
                    return Err(StateTransitionError::MissingPrerequisites(
                        vec!["Habitat deployment objectives not sufficiently completed".to_string()]
                    ));
                }
            }
            _ => {}
        }
        
        Ok(())
    }
}

impl MonotonicStateMachine for ISRUStateMachine {
    fn current_state(&self) -> &SystemState {
        &self.current_state
    }
    
    fn transition_to(&mut self, new_phase: MissionPhase) -> Result<(), StateTransitionError> {
        if !self.can_transition_to(new_phase.clone()) {
            return Err(StateTransitionError::InvalidTransition(
                self.current_state.mission_phase.clone(),
                new_phase
            ));
        }
        
        // Validate ISRU-specific constraints
        self.validate_isru_transition(new_phase.clone())?;
        
        // Record the transition
        let transition = StateTransition {
            from: self.current_state.mission_phase.clone(),
            to: new_phase.clone(),
            timestamp: Utc::now(),
            reason: format!("ISRU state transition from {:?} to {:?}", 
                          self.current_state.mission_phase, new_phase),
        };
        
        self.transition_history.push(transition);
        
        // Update the state
        self.current_state.mission_phase = new_phase;
        
        Ok(())
    }
    
    fn can_transition_to(&self, new_phase: MissionPhase) -> bool {
        // Check if the transition is valid according to our rules
        if let Some(valid_next_states) = self.valid_transitions.get(&self.current_state.mission_phase) {
            valid_next_states.contains(&new_phase)
        } else {
            false
        }
    }
    
    fn process_action(&mut self, action: Action) -> Result<(), StateProcessingError> {
        // Validate that the action is appropriate for ISRU operations
        match &action.action_type {
            crate::core::models::decisions::ActionType::ISRU(_) => {
                // ISRU actions are always allowed in ISRU context
            }
            crate::core::models::decisions::ActionType::Habitat(_) => {
                return Err(StateProcessingError::ActionNotAllowedInState(action.id.clone()));
            }
            _ => {
                // Other actions may be conditionally allowed
                if action.is_irreversible && self.current_state.confidence < 0.8 {
                    return Err(StateProcessingError::SafetyViolation(
                        "Irreversible action not allowed with low confidence".to_string()
                    ));
                }
            }
        }
        
        // Process the action (in a real system, this would execute the action)
        // For now, just update the state based on the action
        
        self.current_state.timestamp = Utc::now();
        
        Ok(())
    }
}

impl MonotonicStateMachine for HabitatStateMachine {
    fn current_state(&self) -> &SystemState {
        &self.current_state
    }
    
    fn transition_to(&mut self, new_phase: MissionPhase) -> Result<(), StateTransitionError> {
        if !self.can_transition_to(new_phase.clone()) {
            return Err(StateTransitionError::InvalidTransition(
                self.current_state.mission_phase.clone(),
                new_phase
            ));
        }
        
        // Validate Habitat-specific constraints
        self.validate_habitat_transition(new_phase.clone())?;
        
        // Record the transition
        let transition = StateTransition {
            from: self.current_state.mission_phase.clone(),
            to: new_phase.clone(),
            timestamp: Utc::now(),
            reason: format!("Habitat state transition from {:?} to {:?}", 
                          self.current_state.mission_phase, new_phase),
        };
        
        self.transition_history.push(transition);
        
        // Update the state
        self.current_state.mission_phase = new_phase;
        
        Ok(())
    }
    
    fn can_transition_to(&self, new_phase: MissionPhase) -> bool {
        // Check if the transition is valid according to our rules
        if let Some(valid_next_states) = self.valid_transitions.get(&self.current_state.mission_phase) {
            valid_next_states.contains(&new_phase)
        } else {
            false
        }
    }
    
    fn process_action(&mut self, action: Action) -> Result<(), StateProcessingError> {
        // Validate that the action is appropriate for Habitat operations
        match &action.action_type {
            crate::core::models::decisions::ActionType::Habitat(_) => {
                // Habitat actions are always allowed in Habitat context
            }
            crate::core::models::decisions::ActionType::ISRU(_) => {
                return Err(StateProcessingError::ActionNotAllowedInState(action.id.clone()));
            }
            _ => {
                // Other actions may be conditionally allowed
                if action.is_irreversible && self.current_state.confidence < 0.8 {
                    return Err(StateProcessingError::SafetyViolation(
                        "Irreversible action not allowed with low confidence".to_string()
                    ));
                }
            }
        }
        
        // Process the action (in a real system, this would execute the action)
        // For now, just update the state based on the action
        
        self.current_state.timestamp = Utc::now();
        
        Ok(())
    }
}

/// Global state machine that coordinates ISRU and Habitat operations
pub struct GlobalStateMachine {
    /// ISRU state machine
    isru_sm: ISRUStateMachine,
    /// Habitat state machine
    habitat_sm: HabitatStateMachine,
    /// Current global mission phase
    global_phase: MissionPhase,
    /// Valid global transitions
    global_transitions: HashMap<MissionPhase, Vec<MissionPhase>>,
}

impl GlobalStateMachine {
    /// Creates a new global state machine
    pub fn new(initial_state: SystemState) -> Self {
        let mut global_transitions = HashMap::new();
        
        // Define valid global transitions
        global_transitions.insert(
            MissionPhase::SiteSurvey,
            vec![MissionPhase::ISRUOperations, MissionPhase::HabitatDeployment]
        );
        
        global_transitions.insert(
            MissionPhase::ISRUOperations,
            vec![MissionPhase::Operations, MissionPhase::Emergency]
        );
        
        global_transitions.insert(
            MissionPhase::HabitatDeployment,
            vec![MissionPhase::Operations, MissionPhase::Emergency]
        );
        
        global_transitions.insert(
            MissionPhase::Operations,
            vec![MissionPhase::Emergency]
        );
        
        global_transitions.insert(
            MissionPhase::Emergency,
            vec![MissionPhase::ISRUOperations, MissionPhase::HabitatDeployment, MissionPhase::Operations]
        );
        
        Self {
            isru_sm: ISRUStateMachine::new(initial_state.clone()),
            habitat_sm: HabitatStateMachine::new(initial_state),
            global_phase: MissionPhase::SiteSurvey,
            global_transitions,
        }
    }
    
    /// Gets the ISRU state machine
    pub fn isru_state_machine(&self) -> &ISRUStateMachine {
        &self.isru_sm
    }
    
    /// Gets the mutable ISRU state machine
    pub fn isru_state_machine_mut(&mut self) -> &mut ISRUStateMachine {
        &mut self.isru_sm
    }
    
    /// Gets the Habitat state machine
    pub fn habitat_state_machine(&self) -> &HabitatStateMachine {
        &self.habitat_sm
    }
    
    /// Gets the mutable Habitat state machine
    pub fn habitat_state_machine_mut(&mut self) -> &mut HabitatStateMachine {
        &mut self.habitat_sm
    }
    
    /// Attempts a global state transition
    pub fn transition_global(&mut self, new_phase: MissionPhase) -> Result<(), StateTransitionError> {
        if !self.can_transition_to_global(new_phase.clone()) {
            return Err(StateTransitionError::InvalidTransition(
                self.global_phase.clone(),
                new_phase
            ));
        }
        
        // Update global phase
        self.global_phase = new_phase;
        
        Ok(())
    }
    
    /// Checks if a global transition is valid
    fn can_transition_to_global(&self, new_phase: MissionPhase) -> bool {
        if let Some(valid_next_states) = self.global_transitions.get(&self.global_phase) {
            valid_next_states.contains(&new_phase)
        } else {
            false
        }
    }
    
    /// Processes an action globally
    pub fn process_global_action(&mut self, action: Action) -> Result<(), StateProcessingError> {
        // Depending on the action type, delegate to appropriate state machine
        match &action.action_type {
            crate::core::models::decisions::ActionType::ISRU(_) => {
                self.isru_sm.process_action(action)
            }
            crate::core::models::decisions::ActionType::Habitat(_) => {
                self.habitat_sm.process_action(action)
            }
            _ => {
                // For other action types, we might allow them based on global state
                if action.is_irreversible && self.isru_sm.current_state().confidence < 0.8 && 
                   self.habitat_sm.current_state().confidence < 0.8 {
                    return Err(StateProcessingError::SafetyViolation(
                        "Irreversible action not allowed with low confidence in both subsystems".to_string()
                    ));
                }
                
                // Update both state machines timestamp
                {
                    let mut isru_state = self.isru_sm.current_state().clone();
                    isru_state.timestamp = Utc::now();
                }
                
                {
                    let mut habitat_state = self.habitat_sm.current_state().clone();
                    habitat_state.timestamp = Utc::now();
                }
                
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isru_state_machine_creation() {
        let state = SystemState {
            mission_phase: MissionPhase::SiteSurvey,
            timestamp: Utc::now(),
            confidence: 0.9,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.9,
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

        let isru_sm = ISRUStateMachine::new(state);
        assert_eq!(isru_sm.current_state().mission_phase, MissionPhase::SiteSurvey);
    }

    #[test]
    fn test_habitat_state_machine_creation() {
        let state = SystemState {
            mission_phase: MissionPhase::SiteSurvey,
            timestamp: Utc::now(),
            confidence: 0.9,
            environment: crate::core::models::state::EnvironmentalConditions {
                solar_illumination: 0.8,
                temperature: 20.0,
                dust_density: 0.2,
                radiation_level: 0.3,
                terrain_stability: 0.9,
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

        let habitat_sm = HabitatStateMachine::new(state);
        assert_eq!(habitat_sm.current_state().mission_phase, MissionPhase::SiteSurvey);
    }
}