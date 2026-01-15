//! Evidence collection and representation for lunar autonomy system
//! Defines structures for capturing, storing, and evaluating sensor data and other evidence
//! used for state estimation and decision making

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Source of evidence
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceSource {
    /// Visual sensors (cameras, lidar)
    VisualSensor(String),
    /// Environmental sensors
    EnvironmentalSensor(String),
    /// Robot telemetry
    RobotTelemetry(String),
    /// Ground penetrating radar
    GroundPenetratingRadar(String),
    /// Spectrometer
    Spectrometer(String),
    /// Command from Earth
    EarthCommand(String),
    /// Internal state prediction
    InternalPrediction,
}

/// Quality rating for evidence
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EvidenceQuality {
    /// High confidence evidence
    High,
    /// Medium confidence evidence
    Medium,
    /// Low confidence evidence
    Low,
    /// Unreliable evidence
    Unreliable,
}

/// Evidence collected by the system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    /// Unique identifier for this evidence
    pub id: String,
    /// Source of the evidence
    pub source: EvidenceSource,
    /// Type of evidence
    pub evidence_type: EvidenceType,
    /// The actual evidence data
    pub data: EvidenceData,
    /// Quality rating of the evidence
    pub quality: EvidenceQuality,
    /// Timestamp of evidence collection
    pub timestamp: DateTime<Utc>,
    /// Confidence in the evidence (0.0 to 1.0)
    pub confidence: f64,
    /// Validity period of the evidence
    pub validity_period: Option<std::time::Duration>,
    /// Associated metadata
    pub metadata: HashMap<String, String>,
}

/// Types of evidence that can be collected
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceType {
    /// Terrain mapping data
    TerrainMapping,
    /// Resource identification
    ResourceIdentification,
    /// Hazard detection
    HazardDetection,
    /// Robot status report
    RobotStatus,
    /// Environmental measurement
    EnvironmentalMeasurement,
    /// Communication status
    CommunicationStatus,
    /// Equipment status
    EquipmentStatus,
    /// Mission progress indicator
    MissionProgress,
}

/// Different types of evidence data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EvidenceData {
    /// Geospatial coordinates
    Coordinates {
        latitude: f64,
        longitude: f64,
        altitude: f64,
    },
    /// Resource concentration values
    ResourceConcentration {
        resource_type: String,
        concentration: f64,
        units: String,
    },
    /// Hazard information
    Hazard {
        hazard_type: String,
        severity: f64,
        location: (f64, f64, f64),
    },
    /// Environmental readings
    Environmental {
        temperature: f64,
        pressure: f64,
        radiation: f64,
    },
    /// Robot health metrics
    RobotHealth {
        health_percentage: f64,
        power_level: f64,
        component_status: HashMap<String, String>,
    },
    /// Boolean status
    Status(bool),
    /// Numeric measurement
    Measurement(f64),
    /// Textual observation
    Observation(String),
    /// Raw sensor data
    RawData(Vec<u8>),
    /// Structured data map
    Structured(HashMap<String, serde_json::Value>),
}

/// Evidence collection and evaluation context
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceContext {
    /// Current mission phase
    pub mission_phase: super::state::MissionPhase,
    /// Relevant system state
    pub system_state: Option<super::state::SystemState>,
    /// Sensor fusion parameters
    pub fusion_params: EvidenceFusionParams,
    /// Temporal context for evidence
    pub temporal_context: TemporalContext,
}

/// Parameters for evidence fusion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceFusionParams {
    /// Weight given to recent evidence
    pub recency_weight: f64,
    /// Threshold for conflicting evidence
    pub conflict_threshold: f64,
    /// Maximum age for evidence to be considered
    pub max_evidence_age: std::time::Duration,
    /// Confidence threshold for acceptance
    pub confidence_threshold: f64,
}

/// Temporal context for evidence evaluation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalContext {
    /// Current system time
    pub current_time: DateTime<Utc>,
    /// Communication delay to Earth (in seconds)
    pub earth_comm_delay: u64,
    /// Last synchronization time with Earth
    pub last_earth_sync: Option<DateTime<Utc>>,
    /// Expected data freshness
    pub expected_freshness: std::time::Duration,
}

/// Evidence evaluator for combining multiple sources
pub struct EvidenceEvaluator {
    /// Fusion parameters
    pub params: EvidenceFusionParams,
}

impl EvidenceEvaluator {
    /// Creates a new evidence evaluator with default parameters
    pub fn new() -> Self {
        Self {
            params: EvidenceFusionParams {
                recency_weight: 0.7,
                conflict_threshold: 0.8,
                max_evidence_age: std::time::Duration::from_secs(300), // 5 minutes
                confidence_threshold: 0.6,
            },
        }
    }

    /// Evaluates and combines evidence from multiple sources
    pub fn evaluate_evidence(&self, evidences: &[Evidence]) -> Option<Evidence> {
        if evidences.is_empty() {
            return None;
        }

        // Filter by quality and recency
        let filtered_evidences: Vec<&Evidence> = evidences
            .iter()
            .filter(|e| {
                self.is_evidence_valid(e) && 
                e.confidence >= self.params.confidence_threshold
            })
            .collect();

        if filtered_evidences.is_empty() {
            return None;
        }

        // Calculate weighted average based on quality and recency
        let mut total_weight = 0.0;
        let mut weighted_sum = 0.0;

        for evidence in &filtered_evidences {
            let quality_weight = match evidence.quality {
                EvidenceQuality::High => 1.0,
                EvidenceQuality::Medium => 0.7,
                EvidenceQuality::Low => 0.4,
                EvidenceQuality::Unreliable => 0.1,
            };
            
            let time_diff = (Utc::now() - evidence.timestamp).num_seconds() as f64;
            let recency_factor = (1.0 - (time_diff / self.params.max_evidence_age.as_secs_f64())).max(0.0);
            let weight = evidence.confidence * quality_weight * recency_factor.powf(self.params.recency_weight);

            total_weight += weight;
            // This is a simplified calculation - actual implementation would depend on evidence type
            weighted_sum += evidence.confidence * weight;
        }

        if total_weight > 0.0 {
            let combined_confidence = weighted_sum / total_weight;
            // Return a synthesized evidence combining the inputs
            Some(Evidence {
                id: format!("synthesized_{}", Utc::now().timestamp()),
                source: EvidenceSource::InternalPrediction,
                evidence_type: filtered_evidences[0].evidence_type.clone(),
                data: filtered_evidences[0].data.clone(), // Simplified - would need proper combination
                quality: self.determine_quality(combined_confidence),
                timestamp: Utc::now(),
                confidence: combined_confidence,
                validity_period: Some(std::time::Duration::from_secs(60)),
                metadata: HashMap::new(),
            })
        } else {
            None
        }
    }

    /// Determines evidence quality based on confidence
    fn determine_quality(&self, confidence: f64) -> EvidenceQuality {
        match confidence {
            c if c >= 0.8 => EvidenceQuality::High,
            c if c >= 0.6 => EvidenceQuality::Medium,
            c if c >= 0.3 => EvidenceQuality::Low,
            _ => EvidenceQuality::Unreliable,
        }
    }

    /// Checks if evidence is still valid based on age and other factors
    fn is_evidence_valid(&self, evidence: &Evidence) -> bool {
        let age = (Utc::now() - evidence.timestamp).num_seconds() as u64;
        let max_age = self.params.max_evidence_age.as_secs();
        
        age <= max_age
    }
}