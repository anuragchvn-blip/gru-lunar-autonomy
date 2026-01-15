//! FFI interface for the lunar autonomy system
//! Allows Python ROS 2 nodes to call Rust-based decision making functions

use std::ffi::{CString, CStr};
use std::os::raw::c_char;

// Re-export the main functionality
use crate::{
    core::autonomy::AutonomyEngine,
    core::models::{
        decisions::{Action},
        state::{SystemState},
    },
};

/// Initialize the autonomy engine
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_autonomy_engine() -> *mut AutonomyEngine {
    let engine = AutonomyEngine::new(None);
    Box::into_raw(Box::new(engine))
}

/// Free the autonomy engine
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_autonomy_engine(engine: *mut AutonomyEngine) {
    if !engine.is_null() {
        let _ = unsafe { Box::from_raw(engine) };
    }
}

/// Process an action request and return a decision as JSON string
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_action_request(
    engine: *mut AutonomyEngine,
    action_json: *const c_char,
    state_json: *const c_char,
) -> *mut c_char {
    if engine.is_null() || action_json.is_null() || state_json.is_null() {
        return std::ptr::null_mut();
    }

    let action_str = unsafe { CStr::from_ptr(action_json).to_string_lossy() };
    let state_str = unsafe { CStr::from_ptr(state_json).to_string_lossy() };

    let action: Result<Action, _> = serde_json::from_str(&action_str);
    let state: Result<SystemState, _> = serde_json::from_str(&state_str);

    if let (Ok(action), Ok(state)) = (action, state) {
        let engine_ref = unsafe { &mut *engine };
        
        // Process the action and get a decision
        let decision = match engine_ref.make_decision_sync(&action, &state) {
            Ok(decision) => decision,
            Err(_) => {
                // Return a default reject decision if processing fails
                create_default_reject_decision(&action)
            }
        };

        match serde_json::to_string(&decision) {
            Ok(json_str) => {
                match CString::new(json_str) {
                    Ok(c_string) => c_string.into_raw(),
                    Err(_) => std::ptr::null_mut(),
                }
            }
            Err(_) => std::ptr::null_mut(),
        }
    } else {
        std::ptr::null_mut()
    }
}

/// Helper function to create a default reject decision
fn create_default_reject_decision(action: &Action) -> crate::core::models::decisions::Decision {
    use crate::core::models::decisions::{Decision, DecisionOutcome, DecisionRationale, DecisionReason, RiskAssessment};
    use chrono::Utc;

    Decision {
        id: format!("default-reject-{}", Utc::now().timestamp()),
        action_id: action.id.clone(),
        outcome: DecisionOutcome::Rejected,
        rationale: DecisionRationale {
            primary_reason: DecisionReason::LowSensorConfidence,
            secondary_reasons: vec![],
            explanation: "Default rejection due to processing error".to_string(),
            safety_factors: vec![],
            risk_assessment: RiskAssessment {
                failure_probability: 0.9,
                failure_impact: 0.9,
                risk_level: 0.9,
                mitigation_strategies: vec![],
                recovery_options: vec![],
            },
        },
        timestamp: Utc::now(),
        confidence: 0.1,
        supporting_evidence: vec![],
        hazards_identified: vec![],
    }
}

/// Process sensor evidence and update state
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_sensor_evidence(
    engine: *mut AutonomyEngine,
    evidence_json: *const c_char,
    current_state_json: *const c_char,
) -> *mut c_char {
    if engine.is_null() || evidence_json.is_null() || current_state_json.is_null() {
        return std::ptr::null_mut();
    }

    let _evidence_str = unsafe { CStr::from_ptr(evidence_json).to_string_lossy() };
    let state_str = unsafe { CStr::from_ptr(current_state_json).to_string_lossy() };

    // Parse the evidence and current state
    // In a real implementation, we'd process these properly
    // For now, return the state as-is
    match CString::new(state_str.into_owned()) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Update the system state
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_system_state(
    engine: *mut AutonomyEngine,
    state_json: *const c_char,
) -> bool {
    if engine.is_null() || state_json.is_null() {
        return false;
    }

    let state_str = unsafe { CStr::from_ptr(state_json).to_string_lossy() };
    let state: Result<SystemState, _> = serde_json::from_str(&state_str);

    if let Ok(_state) = state {
        // In a real implementation, we would update the internal state
        // For now, just return true to indicate success
        true
    } else {
        false
    }
}

/// Free a C string allocated by Rust
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_c_string(s: *mut c_char) {
    if !s.is_null() {
        let _ = unsafe { CString::from_raw(s) };
    }
}