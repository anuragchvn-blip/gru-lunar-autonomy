//! Safety models for lunar autonomy system
//! Defines safety constraints, protocols, and verification mechanisms

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Safety constraint for action execution
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SafetyConstraint {
    /// Unique identifier for the constraint
    pub id: String,
    /// Description of the constraint
    pub description: String,
    /// Type of constraint
    pub constraint_type: SafetyConstraintType,
    /// Priority level (1 to 5, 5 being highest)
    pub priority: u8,
    /// Applicable mission phases
    pub applicable_phases: Vec<super::state::MissionPhase>,
    /// Associated hazard types
    pub associated_hazards: Vec<super::state::HazardType>,
    /// Enforcement mechanism
    pub enforcement: EnforcementMechanism,
    /// Override conditions (if any)
    pub override_conditions: Option<OverrideConditions>,
}

/// Types of safety constraints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SafetyConstraintType {
    /// Physical distance restrictions
    DistanceConstraint(DistanceConstraint),
    /// Environmental condition limits
    EnvironmentalConstraint(EnvironmentalConstraint),
    /// Resource consumption limits
    ResourceConstraint(ResourceConstraint),
    /// Timing and scheduling constraints
    TimingConstraint(TimingConstraint),
    /// Communication requirements
    CommunicationConstraint(CommunicationConstraint),
    /// Equipment usage limitations
    EquipmentConstraint(EquipmentConstraint),
}

/// Distance-based safety constraint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistanceConstraint {
    /// Minimum safe distance to hazards (in meters)
    pub min_hazard_distance: f64,
    /// Minimum distance between robots (in meters)
    pub min_robot_separation: f64,
    /// Exclusion zones around critical infrastructure
    pub exclusion_zones: Vec<ExclusionZone>,
    /// Safe approach distances for different operations
    pub approach_distances: HashMap<String, f64>,
}

/// Geographic exclusion zone
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExclusionZone {
    /// Center coordinates
    pub center: super::state::GeoCoordinate,
    /// Radius of the zone (in meters)
    pub radius: f64,
    /// Type of restriction
    pub restriction_type: RestrictionType,
    /// Valid time period
    pub valid_period: Option<(DateTime<Utc>, DateTime<Utc>)>,
}

/// Types of restrictions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestrictionType {
    /// Completely forbidden area
    Forbidden,
    /// Requires special authorization
    Restricted,
    /// Warning area with caution required
    Caution,
    /// Temporary restriction
    Temporary,
}

/// Environmental safety constraint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentalConstraint {
    /// Maximum allowable temperature (in Celsius)
    pub max_temperature: Option<f64>,
    /// Minimum solar illumination required (0.0 to 1.0)
    pub min_solar_illumination: Option<f64>,
    /// Maximum dust density allowed (0.0 to 1.0)
    pub max_dust_density: Option<f64>,
    /// Maximum radiation level allowed (0.0 to 1.0)
    pub max_radiation_level: Option<f64>,
    /// Minimum terrain stability required (0.0 to 1.0)
    pub min_terrain_stability: Option<f64>,
    /// Required communication window
    pub required_communication: Option<super::state::CommunicationWindow>,
}

/// Resource consumption safety constraint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceConstraint {
    /// Minimum fuel/reserve levels required
    pub minimum_reserves: HashMap<String, f64>,
    /// Maximum consumption rate allowed
    pub maximum_consumption_rate: HashMap<String, f64>,
    /// Critical resource thresholds
    pub critical_thresholds: HashMap<String, f64>,
    /// Resource allocation priorities
    pub allocation_priorities: Vec<ResourcePriority>,
}

/// Resource priority definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourcePriority {
    /// Resource type
    pub resource_type: String,
    /// Priority level (1 to 5, 5 being highest)
    pub priority: u8,
    /// Minimum allocation guarantee
    pub minimum_allocation: f64,
}

/// Timing-related safety constraint
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingConstraint {
    /// Maximum execution time allowed
    pub max_execution_time: Option<std::time::Duration>,
    /// Required time windows
    pub required_windows: Vec<(DateTime<Utc>, DateTime<Utc>)>,
    /// Minimum rest periods between operations
    pub rest_periods: HashMap<String, std::time::Duration>,
    /// Deadline requirements
    pub deadlines: Vec<TimingDeadline>,
}

/// Timing deadline specification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingDeadline {
    /// Description of the deadline
    pub description: String,
    /// Deadline timestamp
    pub deadline: DateTime<Utc>,
    /// Action type this applies to
    pub action_type: super::decisions::ActionType,
    /// Consequence of missing deadline
    pub consequence: DeadlineConsequence,
}

/// Consequences of missing deadlines
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeadlineConsequence {
    /// Mission failure
    MissionFailure,
    /// Resource loss
    ResourceLoss,
    /// Safety risk increase
    SafetyRiskIncrease,
    /// Communication opportunity lost
    CommunicationOpportunityLost,
    /// Minor setback
    MinorSetback,
}

/// Communication-related safety constraint
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunicationConstraint {
    /// Required communication frequency
    pub required_frequency: Option<std::time::Duration>,
    /// Maximum allowed communication blackout
    pub max_blackout_duration: Option<std::time::Duration>,
    /// Required acknowledgment timeout
    pub ack_timeout: std::time::Duration,
    /// Backup communication methods
    pub backup_methods: Vec<CommunicationMethod>,
}

/// Communication method specification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunicationMethod {
    /// Direct Earth communication
    DirectEarth,
    /// Relay satellite communication
    RelaySatellite,
    /// Local network between robots
    LocalNetwork,
    /// Delayed store-and-forward
    StoreAndForward,
}

/// Equipment usage safety constraint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentConstraint {
    /// Maximum continuous operation time
    pub max_continuous_operation: Option<std::time::Duration>,
    /// Required maintenance intervals
    pub maintenance_intervals: HashMap<String, std::time::Duration>,
    /// Operational temperature limits
    pub temperature_limits: HashMap<String, (f64, f64)>,
    /// Usage counters and limits
    pub usage_limits: HashMap<String, u64>,
}

/// How safety constraints are enforced
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnforcementMechanism {
    /// Prevent action if constraint violated
    Prevention,
    /// Allow action but require additional confirmation
    ConfirmationRequired,
    /// Monitor action and intervene if needed
    ActiveMonitoring,
    /// Log violation but allow action
    LoggingOnly,
}

/// Conditions under which constraints can be overridden
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverrideConditions {
    /// Emergency level required for override
    pub emergency_level: EmergencyLevel,
    /// Authorization required
    pub authorization_required: AuthorizationLevel,
    /// Minimum number of confirmations needed
    pub confirmations_needed: u8,
    /// Time limit for override validity
    pub validity_duration: std::time::Duration,
}

/// Emergency levels for override conditions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmergencyLevel {
    /// Normal operations, no overrides allowed
    Normal,
    /// Minor emergency, limited overrides
    Minor,
    /// Major emergency, expanded override authority
    Major,
    /// Critical emergency, all overrides permitted
    Critical,
}

/// Authorization levels for safety constraint overrides
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthorizationLevel {
    /// Autonomous system can authorize
    Autonomous,
    /// Ground control authorization required
    GroundControl,
    /// Mission commander authorization required
    MissionCommander,
    /// Multiple authority approval required
    MultiAuthority,
}

/// Safety protocol for handling different situations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SafetyProtocol {
    /// Protocol identifier
    pub id: String,
    /// Description of the protocol
    pub description: String,
    /// Trigger conditions for the protocol
    pub triggers: Vec<SafetyTrigger>,
    /// Steps to execute when protocol is triggered
    pub steps: Vec<SafetyStep>,
    /// Expected outcome
    pub expected_outcome: String,
    /// Recovery procedures
    pub recovery_procedures: Vec<RecoveryProcedure>,
}

/// Conditions that trigger safety protocols
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyTrigger {
    /// Hazard detected
    HazardDetected(super::state::HazardType),
    /// Critical resource level reached
    CriticalResourceLevel(String),
    /// Robot health below threshold
    RobotHealthCritical(String),
    /// Environmental condition exceeded
    EnvironmentalLimitExceeded,
    /// Communication lost
    CommunicationLost,
    /// Equipment failure detected
    EquipmentFailure(String),
    /// Multiple minor issues accumulating
    IssueAccumulation(u8),
}

/// Step in a safety protocol
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SafetyStep {
    /// Stop current operations
    StopOperations,
    /// Move to safe location
    MoveToSafeLocation(super::state::GeoCoordinate),
    /// Activate emergency systems
    ActivateEmergencySystems(Vec<String>),
    /// Initiate communication with ground control
    ContactGroundControl,
    /// Execute emergency procedure
    ExecuteEmergencyProcedure(String),
    /// Monitor situation
    MonitorSituation(std::time::Duration),
    /// Record incident data
    RecordIncidentData,
}

/// Recovery procedure after safety event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecoveryProcedure {
    /// Procedure identifier
    pub id: String,
    /// Description of the recovery procedure
    pub description: String,
    /// Precondition checks
    pub preconditions: Vec<RecoveryPrecondition>,
    /// Steps to execute
    pub steps: Vec<RecoveryStep>,
    /// Success criteria
    pub success_criteria: Vec<SuccessCriterion>,
    /// Fallback procedures
    pub fallbacks: Vec<FallbackProcedure>,
}

/// Precondition for a recovery procedure
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RecoveryPrecondition {
    /// System state check
    SystemStateCheck(super::state::SystemState),
    /// Resource availability check
    ResourceAvailable(String, f64),
    /// Equipment status check
    EquipmentStatusOk(String),
    /// Environmental condition check
    EnvironmentalConditionOk(super::state::EnvironmentalConditions),
    /// Communication status check
    CommunicationRestored,
}

/// Step in a recovery procedure
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RecoveryStep {
    /// Resume normal operations
    ResumeNormalOperations,
    /// Execute specific action
    ExecuteAction(String),
    /// Wait for conditions to improve
    WaitForConditions(std::time::Duration),
    /// Request assistance
    RequestAssistance(String),
    /// Switch to backup system
    SwitchToBackupSystem(String),
    /// Recalibrate equipment
    RecalibrateEquipment(String),
}

/// Criterion for determining recovery success
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SuccessCriterion {
    /// System state has returned to normal
    SystemStateNormal,
    /// Specific metrics have improved
    MetricsImproved(String),
    /// All hazards have been cleared
    HazardsCleared(Vec<super::state::HazardType>),
    /// Resources restored to acceptable levels
    ResourcesRestored(String),
    /// Communication restored
    CommunicationRestored,
}

/// Fallback procedure if primary recovery fails
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallbackProcedure {
    /// Description of the fallback
    pub description: String,
    /// Trigger condition for fallback
    pub trigger_condition: FallbackTrigger,
    /// Actions to take
    pub actions: Vec<RecoveryStep>,
    /// Expected outcome
    pub expected_outcome: String,
}

/// Trigger for activating a fallback procedure
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FallbackTrigger {
    /// Primary recovery taking too long
    Timeout(std::time::Duration),
    /// Recovery causing additional problems
    RecoveryCausingProblems,
    /// Critical failure during recovery
    CriticalFailureDuringRecovery,
    /// Recovery not showing expected progress
    NoProgress(std::time::Duration),
}