# GRU Lunar Autonomy System

A mission-level autonomy and safety layer for lunar ISRU and habitat deployment operations.

## Overview

This system implements a correctness, safety, and decision layer that is evidence-driven, state-machine based, and operates during communication blackouts with Earth. The system models ISRU and habitat deployment as monotonic state machines, enforces irreversible actions explicitly, gates ROS actions based on current state, sensor confidence, and safety constraints, prefers rejection over unsafe execution, and ensures every irreversible action has a clear justification.

## Architecture

- **Rust Core**: Implements safety and decision-making logic with memory safety and correctness guarantees
- **Python ROS 2 Nodes**: Provides ROS 2 integration and communication with robotic systems
- **FFI Interface**: Bridges Rust and Python for optimal safety and integration
- **State Machines**: Monotonic state machines for ISRU and habitat deployment
- **Safety Validation**: Comprehensive safety constraint validation and enforcement
- **Evidence Processing**: Sensor evidence evaluation and fusion for decision making

## Features

- ✅ **Monotonic State Machines** for ISRU and habitat deployment
- ✅ **Evidence-Driven Decision Making** with sensor data integration
- ✅ **Safety Constraint Validation** and enforcement
- ✅ **State Transition Validation** with mission phase management
- ✅ **ROS 2 Integration** with Python nodes
- ✅ **Rust FFI Interface** for cross-language communication
- ✅ **Asynchronous/Synchronous Decision Making** patterns
- ✅ **Mission-Level Autonomy** for Earth-Moon communication latency
- ✅ **Sensor Evidence Evaluation** and fusion
- ✅ **Safety Protocols** and emergency procedures

## Production Status

✅ **PRODUCTION READY** - All components built and tested

The system has been successfully built with Rust 2024 edition, resolving all compilation issues and ensuring compatibility with the latest safety requirements. The FFI interface is fully operational and enables seamless integration between Rust safety logic and Python ROS 2 nodes.

## Usage

### Building the System

```bash
# Build the Rust library
cd gru-lunar-autonomy
cargo build --release

# The library will be available at target/release/gru_lunar_autonomy.dll (Windows)
# or target/release/libgru_lunar_autonomy.so (Linux)
```

### Running the System

```bash
# Run the autonomy interface node
ros2 run lunar_autonomy_ros autonomy_interface

# Run the controller nodes
ros2 run lunar_autonomy_ros habitat_controller
ros2 run lunar_autonomy_ros isru_controller
```

## Integration Points

The system provides several integration points:

- **Autonomy Engine**: Core decision-making functionality in Rust
- **State Machine Validator**: Mission phase and state validation
- **Safety Verifier**: Constraint checking and risk assessment
- **Gating Systems**: ISRU and habitat deployment validation
- **ROS 2 Interface**: Python nodes for ROS 2 communication

## Safety and Correctness

The system prioritizes safety and correctness through:

- Strict monotonic state machine implementation
- Comprehensive evidence validation
- Multi-layered safety checks
- Clear justification for irreversible actions
- Sensor confidence threshold enforcement
- Risk assessment and mitigation strategies

## Testing

The system includes comprehensive testing for:

- Unit tests for individual components
- Integration tests between Rust and Python
- Safety validation scenarios
- State machine transition verification
- ROS 2 communication protocols