//! Decision models for lunar autonomy system
//! Defines structures for representing decisions, action gates, and decision rationales

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Decision outcome for an action
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DecisionOutcome {
    /// Action is approved for execution
    Approved,
    /// Action is rejected due to safety concerns
    Rejected,
    /// Action is deferred pending additional information
    Deferred,
    /// Action is conditionally approved with constraints
    ConditionallyApproved(ExecutionConstraints),
}

/// Constraints for conditional approval
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExecutionConstraints {
    /// Required environmental conditions
    pub environmental_conditions: Option<EnvironmentalRequirements>,
    /// Required robot status
    pub robot_requirements: Option<RobotRequirements>,
    /// Time window for execution
    pub time_window: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// Required safety margins
    pub safety_margins: Option<SafetyMargins>,
    /// Monitoring requirements during execution
    pub monitoring_requirements: Vec<MonitoringRequirement>,
}

/// Environmental requirements for action execution
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EnvironmentalRequirements {
    /// Minimum solar illumination required (0.0 to 1.0)
    pub min_solar_illumination: Option<f64>,
    /// Maximum acceptable temperature (in Celsius)
    pub max_temperature: Option<f64>,
    /// Maximum acceptable dust density (0.0 to 1.0)
    pub max_dust_density: Option<f64>,
    /// Maximum acceptable radiation level (0.0 to 1.0)
    pub max_radiation_level: Option<f64>,
    /// Required communication window status
    pub required_communication_window: Option<super::state::CommunicationWindow>,
}

/// Robot requirements for action execution
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RobotRequirements {
    /// Minimum required health percentage (0.0 to 1.0)
    pub min_robot_health: Option<f64>,
    /// Required power level (0.0 to 1.0)
    pub min_power_level: Option<f64>,
    /// Required robot type/class
    pub required_robot_type: Option<String>,
    /// Required component availability
    pub required_components: Vec<String>,
}

/// Safety margin requirements
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SafetyMargins {
    /// Distance to nearest hazard (in meters)
    pub hazard_distance_margin: Option<f64>,
    /// Resource reserve margin (0.0 to 1.0)
    pub resource_reserve_margin: Option<f64>,
    /// Time buffer for completion (in minutes)
    pub time_buffer: Option<u64>,
}

/// Monitoring requirement during action execution
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MonitoringRequirement {
    /// Continuous position tracking required
    PositionTracking,
    /// Environmental monitoring required
    EnvironmentalMonitoring,
    /// Resource consumption monitoring
    ResourceMonitoring,
    /// Robot health monitoring
    RobotHealthMonitoring,
    /// Communication status monitoring
    CommunicationMonitoring,
}

/// Decision made by the autonomy system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// Unique identifier for the decision
    pub id: String,
    /// ID of the action being decided upon
    pub action_id: String,
    /// Outcome of the decision
    pub outcome: DecisionOutcome,
    /// Rationale for the decision
    pub rationale: DecisionRationale,
    /// Timestamp of the decision
    pub timestamp: DateTime<Utc>,
    /// Confidence in the decision (0.0 to 1.0)
    pub confidence: f64,
    /// Evidence supporting the decision
    pub supporting_evidence: Vec<String>,
    /// Associated hazards identified
    pub hazards_identified: Vec<super::state::Hazard>,
}

/// Rationale for a decision
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionRationale {
    /// Primary reason for the decision
    pub primary_reason: DecisionReason,
    /// Secondary reasons
    pub secondary_reasons: Vec<DecisionReason>,
    /// Detailed explanation
    pub explanation: String,
    /// Safety factors considered
    pub safety_factors: Vec<SafetyFactor>,
    /// Risk assessment
    pub risk_assessment: RiskAssessment,
}

/// Reasons for decisions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionReason {
    /// Insufficient sensor confidence
    LowSensorConfidence,
    /// Hazard detected in area
    HazardDetected,
    /// Insufficient resources
    InsufficientResources,
    /// Robot health below threshold
    RobotHealthCritical,
    /// Environmental conditions unsafe
    UnsafeEnvironment,
    /// Action would violate mission constraints
    MissionConstraintViolation,
    /// Action is irreversible and risky
    IrreversibleActionRisk,
    /// Communication blackout period
    CommunicationBlackout,
    /// Action is critical for mission success
    MissionCritical,
    /// Action is routine and safe
    RoutineOperation,
}

/// Safety factors considered in decision
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyFactor {
    /// Physical safety of robots and equipment
    PhysicalSafety,
    /// Mission continuity
    MissionContinuity,
    /// Resource preservation
    ResourcePreservation,
    /// Communication preservation
    CommunicationPreservation,
    /// Data integrity
    DataIntegrity,
}

/// Risk assessment for an action
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskAssessment {
    /// Probability of failure (0.0 to 1.0)
    pub failure_probability: f64,
    /// Potential impact of failure (0.0 to 1.0)
    pub failure_impact: f64,
    /// Overall risk level (0.0 to 1.0)
    pub risk_level: f64,
    /// Mitigation strategies available
    pub mitigation_strategies: Vec<String>,
    /// Recovery options if action fails
    pub recovery_options: Vec<String>,
}

/// Action that can be executed by the system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Action {
    /// Unique identifier for the action
    pub id: String,
    /// Type of action
    pub action_type: ActionType,
    /// Description of the action
    pub description: String,
    /// Estimated duration in minutes
    pub estimated_duration: Option<u64>,
    /// Required resources
    pub required_resources: HashMap<String, f64>,
    /// Required robots
    pub required_robots: Vec<String>,
    /// Is this action irreversible?
    pub is_irreversible: bool,
    /// Potential consequences of failure
    pub failure_consequences: Vec<String>,
    /// Prerequisites for the action
    pub prerequisites: Vec<ActionPrerequisite>,
}

/// Types of actions in the system
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionType {
    /// ISRU operations
    ISRU(ISRUAction),
    /// Habitat construction/deployment
    Habitat(HabitatAction),
    /// Survey and mapping
    Survey(SurveyAction),
    /// Maintenance operations
    Maintenance(MaintenanceAction),
    /// Emergency procedures
    Emergency(EmergencyAction),
}

/// ISRU-specific actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ISRUAction {
    /// Excavate regolith
    ExcavateRegolith,
    /// Extract water ice
    ExtractWaterIce,
    /// Process resources
    ProcessResources,
    /// Store processed materials
    StoreMaterials,
    /// Transport materials
    TransportMaterials,
}

/// Habitat-specific actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HabitatAction {
    /// Deploy foundation
    DeployFoundation,
    /// Assemble structural components
    AssembleStructure,
    /// Install life support systems
    InstallLifeSupport,
    /// Seal habitat
    SealHabitat,
    /// Install utilities
    InstallUtilities,
}

/// Survey-specific actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurveyAction {
    /// Map terrain
    MapTerrain,
    /// Identify resources
    IdentifyResources,
    /// Detect hazards
    DetectHazards,
    /// Establish communication relay
    EstablishRelay,
    /// Set up temporary base
    SetUpTemporaryBase,
}

/// Maintenance-specific actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaintenanceAction {
    /// Repair equipment
    RepairEquipment,
    /// Replace components
    ReplaceComponents,
    /// Calibrate sensors
    CalibrateSensors,
    /// Refuel robots
    RefuelRobots,
    /// Update software
    UpdateSoftware,
}

/// Emergency-specific actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmergencyAction {
    /// Safe shutdown
    SafeShutdown,
    /// Emergency communication
    EmergencyCommunication,
    /// Evacuate personnel (if applicable)
    EvacuatePersonnel,
    /// Activate backup systems
    ActivateBackupSystems,
    /// Secure critical assets
    SecureAssets,
}

/// Prerequisite for an action
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionPrerequisite {
    /// Description of the prerequisite
    pub description: String,
    /// Type of prerequisite
    pub prerequisite_type: PrerequisiteType,
    /// Requirement value
    pub requirement: PrerequisiteRequirement,
    /// How to verify the prerequisite
    pub verification_method: VerificationMethod,
}

/// Types of prerequisites
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PrerequisiteType {
    /// Environmental condition
    Environmental,
    /// Resource availability
    Resource,
    /// Robot capability
    RobotCapability,
    /// Previous action completion
    PreviousAction,
    /// System state requirement
    SystemState,
}

/// Requirement specification for a prerequisite
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PrerequisiteRequirement {
    /// Minimum value required
    MinValue(f64),
    /// Maximum value allowed
    MaxValue(f64),
    /// Exact value required
    ExactValue(serde_json::Value),
    /// Range of acceptable values
    Range(f64, f64),
    /// Boolean condition
    Condition(bool),
    /// State match requirement
    StateMatch(String),
}

/// Method for verifying a prerequisite
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VerificationMethod {
    /// Sensor reading verification
    SensorReading,
    /// Robot status report
    RobotStatus,
    /// Internal state check
    InternalStateCheck,
    /// Command acknowledgment
    CommandAck,
    /// Manual verification
    ManualVerification,
}