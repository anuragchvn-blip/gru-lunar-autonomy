# Running and Testing the Lunar Autonomy System

## Overview

This document explains how the Rust-based lunar autonomy system integrates with Python ROS 2 nodes and how to run and test the system.

## Architecture

The system consists of two main parts:

1. **Rust Core**: Implements the safety and decision-making logic using Rust for memory safety and correctness
2. **Python ROS 2 Nodes**: Implements the ROS 2 interface and communication with robotic systems

The two components communicate via FFI (Foreign Function Interface) to combine Rust's safety guarantees with Python's ROS 2 ecosystem.

## How the Integration Works

### Rust FFI Interface

The Rust library exposes C-compatible functions that can be called from Python:

```rust
/// Initialize the autonomy engine
#[no_mangle]
pub unsafe extern "C" fn init_autonomy_engine() -> *mut AutonomyEngine {
    let engine = AutonomyEngine::new(None);
    Box::into_raw(Box::new(engine))
}

/// Process an action request and return a decision as JSON string
#[no_mangle]
pub unsafe extern "C" fn process_action_request(
    engine: *mut AutonomyEngine,
    action_json: *const c_char,
    state_json: *const c_char,
) -> *mut c_char {
    // Implementation details...
}
```

### Python ROS 2 Integration

The Python node loads the compiled Rust library and calls these functions:

```python
import ctypes
import json

# Load the Rust library
rust_lib = ctypes.CDLL('./target/release/gru_lunar_autonomy.dll')

# Define function signatures
rust_lib.init_autonomy_engine.argtypes = []
rust_lib.init_autonomy_engine.restype = ctypes.c_void_p

rust_lib.process_action_request.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p]
rust_lib.process_action_request.restype = ctypes.c_char_p

# Initialize and use the engine
engine = rust_lib.init_autonomy_engine()
action_json = json.dumps(action_data).encode('utf-8')
state_json = json.dumps(state_data).encode('utf-8')
result_cstr = rust_lib.process_action_request(engine, action_json, state_json)
```

## Building the System (Production Ready)

### Prerequisites

- Rust toolchain (tested with Rust 1.70+)
- Python 3.8+
- ROS 2 installation (Humble Hawksbill or newer)

### Steps

1. **Build the Rust Library**:
   ```bash
   cd gru-lunar-autonomy
   cargo build --release
   ```

2. **Setup Python Environment**:
   ```bash
   cd ros_nodes
   pip install -e .
   ```

3. **Run the ROS 2 Nodes**:
   ```bash
   # Terminal 1: Launch ROS 2 daemon
   ros2 daemon start
   
   # Terminal 2: Run the autonomy interface
   ros2 run lunar_autonomy_ros autonomy_interface
   
   # Terminal 3: Run other controllers as needed
   ros2 run lunar_autonomy_ros habitat_controller
   ros2 run lunar_autonomy_ros isru_controller
   ```

## Testing the System

### Manual Testing

1. **Using the Test Script**:
   ```bash
   python test_integration.py
   ```

2. **Sending Test Messages via ROS 2**:
   ```bash
   # Send a test action request
   ros2 topic pub /autonomy/command std_msgs/String "data: '{\"type\": \"execute_action\", \"action\": {\"id\": \"test-1\", \"type\": \"ISRU\", \"action_type\": \"DigRegolith\", \"irreversible\": true}}'"
   
   # Monitor decisions
   ros2 topic echo /autonomy/decision
   ```

### Automated Testing

1. **Unit Tests**:
   ```bash
   # Run Rust tests
   cargo test
   
   # Run Python tests (if any)
   python -m pytest tests/
   ```

2. **Integration Tests**:
   The test script `test_integration.py` performs integration tests between Rust and Python components.

## Troubleshooting

### Common Issues

1. **Library Loading Failures**:
   - Ensure the Rust library is built in the correct location (`./target/release/`)
   - Check that the library file name matches the expected pattern for your platform
   - Verify that all dependencies are installed

2. **ROS 2 Communication Issues**:
   - Ensure ROS 2 daemon is running
   - Check that topic names match between publishers and subscribers
   - Verify that message types are compatible

3. **Memory Management**:
   - Ensure all allocated C strings are freed using the provided free functions
   - Check for memory leaks in long-running processes

### Debugging Tips

1. **Enable Logging**:
   ```bash
   RUST_LOG=debug ros2 run lunar_autonomy_ros autonomy_interface
   ```

2. **Check System State**:
   ```bash
   ros2 service call /autonomy/get_state lunar_autonomy_ros/SystemState
   ```

3. **Monitor Performance**:
   ```bash
   ros2 run plotjuggler plotjuggler
   ```

## Safety and Validation

### Decision Making Process

1. **Sensor Evidence Collection**: Collect data from multiple sensors
2. **State Validation**: Validate current system state against safety constraints
3. **Action Evaluation**: Evaluate proposed actions for safety and feasibility
4. **Decision Generation**: Generate approve/reject decision with rationale
5. **Evidence Logging**: Log all decisions and supporting evidence

### Safety Constraints

- Environmental limits (radiation, temperature, dust)
- Resource availability (power, materials, time)
- Communication windows with Earth
- Irreversibility checks for critical operations
- Hazard identification and avoidance

## Performance Considerations

- The Rust engine handles all safety-critical decision making
- Python nodes handle ROS 2 communication and coordination
- FFI calls should be minimized and batched where possible
- Memory allocation/deallocation should be carefully managed