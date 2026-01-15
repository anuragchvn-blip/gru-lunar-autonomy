//! State representations for lunar autonomy system
//! Defines the various states that the system can be in during ISRU and habitat deployment missions

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Mission phases representing the overall mission state
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MissionPhase {
    /// Initial deployment and site survey
    SiteSurvey,
    /// ISRU operations (mining, processing, storage)
    ISRUOperations,
    /// Habitat construction and deployment
    HabitatDeployment,
    /// Maintenance and ongoing operations
    Operations,
    /// Emergency/safe mode
    Emergency,
}

/// Core state of the lunar autonomy system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SystemState {
    /// Current mission phase
    pub mission_phase: MissionPhase,
    /// Timestamp of last state update
    pub timestamp: DateTime<Utc>,
    /// Confidence level in current state assessment (0.0 to 1.0)
    pub confidence: f64,
    /// Environmental conditions
    pub environment: EnvironmentalConditions,
    /// Resource inventory
    pub resources: ResourceInventory,
    /// Active hazards
    pub hazards: Vec<Hazard>,
    /// Robot fleet status
    pub robot_status: HashMap<String, RobotStatus>,
    /// Mission objectives and progress
    pub objectives: Vec<MissionObjective>,
    /// System health indicators
    pub health_indicators: SystemHealth,
}

/// Environmental conditions at the lunar site
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentalConditions {
    /// Solar illumination level (0.0 to 1.0)
    pub solar_illumination: f64,
    /// Temperature in Celsius
    pub temperature: f64,
    /// Dust density (0.0 to 1.0)
    pub dust_density: f64,
    /// Radiation level (0.0 to 1.0)
    pub radiation_level: f64,
    /// Terrain stability factor (0.0 to 1.0)
    pub terrain_stability: f64,
    /// Communication window status
    pub communication_window: CommunicationWindow,
}

/// Communication window status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CommunicationWindow {
    /// Direct line of sight to Earth
    Direct,
    /// Relay satellite available
    Relay,
    /// No communication possible
    Blocked,
}

/// Resource inventory at the lunar site
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceInventory {
    /// Water ice reserves (in kg)
    pub water_ice: f64,
    /// Regolith reserves (in kg)
    pub regolith: f64,
    /// Processed oxygen (in kg)
    pub oxygen: f64,
    /// Processed hydrogen (in kg)
    pub hydrogen: f64,
    /// Processed metals (in kg)
    pub metals: f64,
    /// Battery charge level (0.0 to 1.0)
    pub battery_charge: f64,
    /// Solar panel efficiency (0.0 to 1.0)
    pub solar_efficiency: f64,
}

/// Hazard classification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hazard {
    /// Hazard type
    pub hazard_type: HazardType,
    /// Severity level (0.0 to 1.0)
    pub severity: f64,
    /// Confidence in detection (0.0 to 1.0)
    pub confidence: f64,
    /// Location of the hazard
    pub location: GeoCoordinate,
    /// Estimated duration of hazard
    pub duration: Option<u64>, // in minutes
}

/// Types of hazards that can occur
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HazardType {
    /// Micrometeorite impact risk
    Micrometeorite,
    /// Dust storm
    DustStorm,
    /// Equipment malfunction
    EquipmentMalfunction,
    /// Structural instability
    StructuralInstability,
    /// Radiation exposure
    Radiation,
    /// Thermal stress
    ThermalStress,
    /// Communication loss
    CommunicationLoss,
}

/// Geographic coordinate
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoCoordinate {
    /// Latitude in degrees
    pub latitude: f64,
    /// Longitude in degrees
    pub longitude: f64,
    /// Altitude in meters
    pub altitude: f64,
}

/// Status of a robot in the fleet
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RobotStatus {
    /// Unique identifier for the robot
    pub id: String,
    /// Current operational status
    pub status: RobotOperationalStatus,
    /// Health percentage (0.0 to 1.0)
    pub health: f64,
    /// Current task
    pub current_task: Option<String>,
    /// Power level (0.0 to 1.0)
    pub power_level: f64,
    /// Position
    pub position: GeoCoordinate,
    /// Component health breakdown
    pub component_health: HashMap<String, f64>,
}

/// Operational status of a robot
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RobotOperationalStatus {
    /// Fully operational
    Operational,
    /// Degraded performance
    Degraded,
    /// Offline/unresponsive
    Offline,
    /// In maintenance
    Maintenance,
    /// Critical failure
    CriticalFailure,
}

/// Mission objective with progress tracking
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionObjective {
    /// Unique identifier for the objective
    pub id: String,
    /// Description of the objective
    pub description: String,
    /// Current progress (0.0 to 1.0)
    pub progress: f64,
    /// Priority level (1 to 5, 5 being highest)
    pub priority: u8,
    /// Dependencies on other objectives
    pub dependencies: Vec<String>,
    /// Estimated completion time in minutes
    pub estimated_completion_time: Option<u64>,
}

/// System health indicators
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemHealth {
    /// Overall system health (0.0 to 1.0)
    pub overall_health: f64,
    /// Decision confidence level (0.0 to 1.0)
    pub decision_confidence: f64,
    /// Data quality score (0.0 to 1.0)
    pub data_quality: f64,
    /// Communication reliability (0.0 to 1.0)
    pub communication_reliability: f64,
    /// Time synchronization accuracy
    pub time_sync_accuracy: Option<f64>,
}