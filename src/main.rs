//! Lunar Autonomy System
//! A mission-level autonomy and safety layer for lunar ISRU and habitat deployment

use gru_lunar_autonomy::{
    core::{
        autonomy::AutonomyEngine,
        models::{
            decisions::{Action, ActionType, ISRUAction, HabitatAction},
            state::{MissionPhase, SystemState, EnvironmentalConditions, ResourceInventory, CommunicationWindow, SystemHealth},
        },
    },
};
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    println!("Initializing Lunar Autonomy System...");

    // Create initial system state
    let initial_state = create_initial_system_state();
    
    // Initialize the autonomy engine
    let autonomy_engine = AutonomyEngine::new(None);
    
    println!("Lunar Autonomy System initialized successfully!");
    println!("Current mission phase: {:?}", initial_state.mission_phase);
    
    // Example: Plan and execute an ISRU action
    let isru_action = Action {
        id: "excavate_regolith_001".to_string(),
        action_type: ActionType::ISRU(ISRUAction::ExcavateRegolith),
        description: "Excavate regolith for processing".to_string(),
        estimated_duration: Some(300), // 5 minutes
        required_resources: HashMap::new(),
        required_robots: vec!["excavator_01".to_string()],
        is_irreversible: false,
        failure_consequences: vec!["Equipment damage".to_string()],
        prerequisites: vec![],
    };
    
    // Evaluate the action
    let decision = autonomy_engine.evaluate_action(&isru_action, &initial_state, &[]).await;
    println!("Decision for action {}: {:?}", isru_action.id, decision.outcome);
    
    // Try to execute the action
    match autonomy_engine.execute_action(isru_action, &initial_state, &[]).await {
        Ok(result) => println!("{}", result),
        Err(error) => println!("Action execution failed: {}", error),
    }
    
    // Example: Plan and execute a habitat action
    let habitat_action = Action {
        id: "deploy_foundation_001".to_string(),
        action_type: ActionType::Habitat(HabitatAction::DeployFoundation),
        description: "Deploy habitat foundation".to_string(),
        estimated_duration: Some(1800), // 30 minutes
        required_resources: HashMap::new(),
        required_robots: vec!["constructor_01".to_string()],
        is_irreversible: true, // Foundation deployment is irreversible!
        failure_consequences: vec!["Habitat failure".to_string()],
        prerequisites: vec![],
    };
    
    // Evaluate the habitat action (this should likely be rejected initially)
    let habitat_decision = autonomy_engine.evaluate_action(&habitat_action, &initial_state, &[]).await;
    println!("Decision for action {}: {:?}", habitat_action.id, habitat_decision.outcome);
    
    // Show active actions
    let active_actions = autonomy_engine.get_active_actions().await;
    println!("Active actions: {}", active_actions.len());
    
    // Show recent decisions
    let recent_decisions = autonomy_engine.get_recent_decisions(5).await;
    println!("Recent decisions: {}", recent_decisions.len());
    
    println!("Lunar Autonomy System demonstration completed.");
}

/// Creates an initial system state for demonstration
fn create_initial_system_state() -> SystemState {
    SystemState {
        mission_phase: MissionPhase::SiteSurvey,
        timestamp: chrono::Utc::now(),
        confidence: 0.85,
        environment: EnvironmentalConditions {
            solar_illumination: 0.75,
            temperature: -25.0,
            dust_density: 0.15,
            radiation_level: 0.4,
            terrain_stability: 0.85,
            communication_window: CommunicationWindow::Direct,
        },
        resources: ResourceInventory {
            water_ice: 50.0,
            regolith: 1000.0,
            oxygen: 25.0,
            hydrogen: 5.0,
            metals: 2.0,
            battery_charge: 0.88,
            solar_efficiency: 0.75,
        },
        hazards: vec![],
        robot_status: {
            let mut robots = HashMap::new();
            robots.insert("excavator_01".to_string(), create_robot_status("excavator_01"));
            robots.insert("constructor_01".to_string(), create_robot_status("constructor_01"));
            robots
        },
        objectives: vec![],
        health_indicators: SystemHealth {
            overall_health: 0.92,
            decision_confidence: 0.85,
            data_quality: 0.88,
            communication_reliability: 0.95,
            time_sync_accuracy: Some(0.05),
        },
    }
}

/// Creates a sample robot status
fn create_robot_status(id: &str) -> gru_lunar_autonomy::core::models::state::RobotStatus {
    use gru_lunar_autonomy::core::models::state::{RobotOperationalStatus, GeoCoordinate};
    
    gru_lunar_autonomy::core::models::state::RobotStatus {
        id: id.to_string(),
        status: RobotOperationalStatus::Operational,
        health: 0.95,
        current_task: None,
        power_level: 0.85,
        position: GeoCoordinate {
            latitude: 0.0,
            longitude: 0.0,
            altitude: 0.0,
        },
        component_health: {
            let mut components = HashMap::new();
            components.insert("drill".to_string(), 0.9);
            components.insert("sensors".to_string(), 0.95);
            components.insert("navigation".to_string(), 0.98);
            components
        },
    }
}