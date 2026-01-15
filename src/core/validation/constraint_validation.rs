//! Constraint validation for lunar autonomy system
//! Validates that actions meet safety constraints before execution

use crate::core::models::{
    decisions::Action,
    safety::{SafetyConstraint, SafetyConstraintType},
    state::SystemState,
};

/// Validates safety constraints against system state and proposed actions
pub struct ConstraintValidator;

impl ConstraintValidator {
    /// Validates that an action meets all applicable safety constraints
    pub fn validate_action_against_constraints(
        action: &Action,
        state: &SystemState,
        constraints: &[SafetyConstraint],
    ) -> ValidationResult {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        for constraint in constraints {
            // Check if constraint applies to current mission phase
            if !constraint.applicable_phases.is_empty() &&
               !constraint.applicable_phases.contains(&state.mission_phase) {
                continue;
            }

            // Check if constraint applies to this action type
            let constraint_applies = match &constraint.constraint_type {
                SafetyConstraintType::EnvironmentalConstraint(_) => true, // Always check environmental
                SafetyConstraintType::ResourceConstraint(_) => true,     // Always check resource
                SafetyConstraintType::DistanceConstraint(_) => {
                    matches!(
                        action.action_type,
                        crate::core::models::decisions::ActionType::ISRU(_) |
                        crate::core::models::decisions::ActionType::Habitat(_) |
                        crate::core::models::decisions::ActionType::Survey(_) |
                        crate::core::models::decisions::ActionType::Maintenance(_)
                    )
                }
                SafetyConstraintType::TimingConstraint(_) => true, // Always check timing
                SafetyConstraintType::CommunicationConstraint(_) => true, // Always check communication
                SafetyConstraintType::EquipmentConstraint(_) => {
                    matches!(
                        action.action_type,
                        crate::core::models::decisions::ActionType::ISRU(_) |
                        crate::core::models::decisions::ActionType::Habitat(_) |
                        crate::core::models::decisions::ActionType::Maintenance(_)
                    )
                }
            };

            if constraint_applies {
                match Self::check_constraint_violation(constraint, action, state) {
                    ConstraintCheckResult::Violated(reason) => violations.push((constraint.id.clone(), reason)),
                    ConstraintCheckResult::Warning(warning) => warnings.push((constraint.id.clone(), warning)),
                    ConstraintCheckResult::Compliant => {} // No action needed
                }
            }
        }

        ValidationResult {
            is_compliant: violations.is_empty(),
            violations,
            warnings,
        }
    }

    /// Checks if a specific constraint is violated by the action and state
    fn check_constraint_violation(
        constraint: &SafetyConstraint,
        action: &Action,
        state: &SystemState,
    ) -> ConstraintCheckResult {
        match &constraint.constraint_type {
            SafetyConstraintType::EnvironmentalConstraint(env_constraint) => {
                Self::check_environmental_constraint(env_constraint, state)
            }
            SafetyConstraintType::ResourceConstraint(res_constraint) => {
                Self::check_resource_constraint(res_constraint, state)
            }
            SafetyConstraintType::DistanceConstraint(dist_constraint) => {
                Self::check_distance_constraint(dist_constraint, state, action)
            }
            SafetyConstraintType::TimingConstraint(time_constraint) => {
                Self::check_timing_constraint(time_constraint, state, action)
            }
            SafetyConstraintType::CommunicationConstraint(comm_constraint) => {
                Self::check_communication_constraint(comm_constraint, state)
            }
            SafetyConstraintType::EquipmentConstraint(equip_constraint) => {
                Self::check_equipment_constraint(equip_constraint, state)
            }
        }
    }

    /// Checks environmental constraints
    fn check_environmental_constraint(
        constraint: &crate::core::models::safety::EnvironmentalConstraint,
        state: &SystemState,
    ) -> ConstraintCheckResult {
        if let Some(max_temp) = constraint.max_temperature {
            if state.environment.temperature > max_temp {
                return ConstraintCheckResult::Violated(
                    format!("Temperature {:.2}°C exceeds maximum allowed {:.2}°C", 
                           state.environment.temperature, max_temp)
                );
            }
        }

        if let Some(min_illum) = constraint.min_solar_illumination {
            if state.environment.solar_illumination < min_illum {
                return ConstraintCheckResult::Violated(
                    format!("Solar illumination {:.2} below minimum required {:.2}", 
                           state.environment.solar_illumination, min_illum)
                );
            }
        }

        if let Some(max_dust) = constraint.max_dust_density {
            if state.environment.dust_density > max_dust {
                return ConstraintCheckResult::Violated(
                    format!("Dust density {:.2} exceeds maximum allowed {:.2}", 
                           state.environment.dust_density, max_dust)
                );
            }
        }

        if let Some(max_rad) = constraint.max_radiation_level {
            if state.environment.radiation_level > max_rad {
                return ConstraintCheckResult::Violated(
                    format!("Radiation level {:.2} exceeds maximum allowed {:.2}", 
                           state.environment.radiation_level, max_rad)
                );
            }
        }

        if let Some(min_stability) = constraint.min_terrain_stability {
            if state.environment.terrain_stability < min_stability {
                return ConstraintCheckResult::Violated(
                    format!("Terrain stability {:.2} below minimum required {:.2}", 
                           state.environment.terrain_stability, min_stability)
                );
            }
        }

        if let Some(required_comm) = &constraint.required_communication {
            if &state.environment.communication_window != required_comm {
                return ConstraintCheckResult::Warning(
                    format!("Communication window {:?} does not match required {:?}", 
                           state.environment.communication_window, required_comm)
                );
            }
        }

        ConstraintCheckResult::Compliant
    }

    /// Checks resource constraints
    fn check_resource_constraint(
        constraint: &crate::core::models::safety::ResourceConstraint,
        state: &SystemState,
    ) -> ConstraintCheckResult {
        for (resource, threshold) in &constraint.critical_thresholds {
            let current_value = match resource.as_str() {
                "battery" => state.resources.battery_charge,
                "oxygen" => state.resources.oxygen / 1000.0, // Normalize to 0-1 scale
                "hydrogen" => state.resources.hydrogen / 100.0, // Normalize to 0-1 scale
                "water_ice" => state.resources.water_ice / 1000.0, // Normalize to 0-1 scale
                "regolith" => state.resources.regolith / 10000.0, // Normalize to 0-1 scale
                "metals" => state.resources.metals / 100.0, // Normalize to 0-1 scale
                _ => continue,
            };

            if current_value < *threshold {
                return ConstraintCheckResult::Violated(
                    format!("Resource '{}' value {:.2} below critical threshold {:.2}", 
                           resource, current_value, threshold)
                );
            }
        }

        ConstraintCheckResult::Compliant
    }

    /// Checks distance constraints
    fn check_distance_constraint(
        constraint: &crate::core::models::safety::DistanceConstraint,
        state: &SystemState,
        action: &Action,
    ) -> ConstraintCheckResult {
        // Check against known hazards
        for hazard in &state.hazards {
            // Calculate distance to hazard (simplified - assumes we know robot positions)
            // In a real system, we'd calculate actual distances
            if hazard.severity > 0.7 { // High severity hazards
                if constraint.min_hazard_distance > 0.0 {
                    return ConstraintCheckResult::Warning(
                        format!("Action near high-severity hazard of type {:?}", hazard.hazard_type)
                    );
                }
            }
        }

        ConstraintCheckResult::Compliant
    }

    /// Checks timing constraints
    fn check_timing_constraint(
        constraint: &crate::core::models::safety::TimingConstraint,
        state: &SystemState,
        action: &Action,
    ) -> ConstraintCheckResult {
        if let Some(max_duration) = &constraint.max_execution_time {
            if let Some(est_duration) = action.estimated_duration {
                let max_seconds = max_duration.as_secs();
                if est_duration as u64 > max_seconds {
                    return ConstraintCheckResult::Warning(
                        format!("Estimated action duration {}s exceeds maximum allowed {}s", 
                               est_duration, max_seconds)
                    );
                }
            }
        }

        ConstraintCheckResult::Compliant
    }

    /// Checks communication constraints
    fn check_communication_constraint(
        constraint: &crate::core::models::safety::CommunicationConstraint,
        state: &SystemState,
    ) -> ConstraintCheckResult {
        // Check communication status against constraints
        if let Some(max_blackout) = &constraint.max_blackout_duration {
            // In a real system, we'd track communication status over time
            // For now, just check current communication window
            if matches!(state.environment.communication_window, 
                       crate::core::models::state::CommunicationWindow::Blocked) {
                return ConstraintCheckResult::Warning("Communication currently blocked".to_string());
            }
        }

        ConstraintCheckResult::Compliant
    }

    /// Checks equipment constraints
    fn check_equipment_constraint(
        _constraint: &crate::core::models::safety::EquipmentConstraint,
        state: &SystemState,
    ) -> ConstraintCheckResult {
        // Check equipment status against constraints
        for (_, robot_status) in &state.robot_status {
            // Check robot health against constraints
            if robot_status.health < 0.5 {
                return ConstraintCheckResult::Warning(
                    format!("Robot {} health at {:.2}, below recommended threshold", 
                           robot_status.id, robot_status.health)
                );
            }

            // Check power levels
            if robot_status.power_level < 0.1 {
                return ConstraintCheckResult::Violated(
                    format!("Robot {} power level {:.2} critically low", 
                           robot_status.id, robot_status.power_level)
                );
            }
        }

        ConstraintCheckResult::Compliant
    }
}

/// Result of constraint checking
enum ConstraintCheckResult {
    /// Constraint is violated with a specific reason
    Violated(String),
    /// Constraint issue is a warning
    Warning(String),
    /// Constraint is satisfied
    Compliant,
}

/// Result of validation process
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationResult {
    /// Whether the action is compliant with all constraints
    pub is_compliant: bool,
    /// List of constraint violations
    pub violations: Vec<(String, String)>,
    /// List of warnings
    pub warnings: Vec<(String, String)>,
}

impl ValidationResult {
    /// Returns true if there are any violations
    pub fn has_violations(&self) -> bool {
        !self.violations.is_empty()
    }

    /// Returns true if there are any warnings
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// Gets a summary of violations and warnings
    pub fn summary(&self) -> String {
        let mut summary = String::new();
        
        if !self.violations.is_empty() {
            summary.push_str(&format!("Violations: {} items\n", self.violations.len()));
            for (id, reason) in &self.violations {
                summary.push_str(&format!("  {}: {}\n", id, reason));
            }
        }
        
        if !self.warnings.is_empty() {
            summary.push_str(&format!("Warnings: {} items\n", self.warnings.len()));
            for (id, reason) in &self.warnings {
                summary.push_str(&format!("  {}: {}\n", id, reason));
            }
        }
        
        if summary.is_empty() {
            summary.push_str("All constraints satisfied");
        }
        
        summary
    }
}