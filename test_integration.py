#!/usr/bin/env python3
"""
Test script to demonstrate the integration between Rust and Python for the lunar autonomy system.
"""

import json
import sys
import os
import ctypes
from typing import Dict, Any, Optional

def test_rust_integration():
    """Test the integration with the Rust library."""
    print("Testing Rust-Python integration...")
    
    # Try to load the Rust library
    lib_paths = [
        './target/release/gru_lunar_autonomy.dll',      # Release build Windows
        './target/debug/gru_lunar_autonomy.dll',       # Debug build Windows
        './target/release/libgru_lunar_autonomy.so',   # Release build Linux
        './target/debug/libgru_lunar_autonomy.so',    # Debug build Linux
        './target/release/libgru_lunar_autonomy.dylib', # Release build macOS
        './target/debug/libgru_lunar_autonomy.dylib',  # Debug build macOS
    ]
    
    rust_lib = None
    for lib_path in lib_paths:
        if os.path.exists(lib_path):
            print(f"Found Rust library at: {lib_path}")
            try:
                rust_lib = ctypes.CDLL(lib_path)
                break
            except OSError as e:
                print(f"Failed to load library {lib_path}: {e}")
                continue
    
    if not rust_lib:
        print("Could not find Rust library. Make sure to build it first with 'cargo build --release'")
        print("Available library paths checked:")
        for path in lib_paths:
            print(f"  - {path} ({'exists' if os.path.exists(path) else 'missing'})")
        return False
    
    # Define function signatures
    rust_lib.init_autonomy_engine.argtypes = []
    rust_lib.init_autonomy_engine.restype = ctypes.c_void_p
    
    rust_lib.process_action_request.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p]
    rust_lib.process_action_request.restype = ctypes.c_char_p
    
    rust_lib.free_c_string.argtypes = [ctypes.c_void_p]
    rust_lib.free_c_string.restype = None
    
    rust_lib.free_autonomy_engine.argtypes = [ctypes.c_void_p]
    rust_lib.free_autonomy_engine.restype = None
    
    # Test the integration
    print("\nInitializing autonomy engine...")
    engine = rust_lib.init_autonomy_engine()
    if not engine:
        print("Failed to initialize autonomy engine")
        return False
    
    print("Engine initialized successfully")
    
    # Prepare test data
    test_action = {
        "id": "test-action-1",
        "action_type": {
            "ISRU": "ExcavateRegolith"
        },
        "description": "Test excavation operation",
        "estimated_duration": 300,
        "required_resources": {
            "power": 0.5,
            "time": 300
        },
        "required_robots": ["excavator_1"],
        "is_irreversible": True,
        "failure_consequences": ["Resource loss"],
        "prerequisites": []
    }
    
    test_state = {
        "mission_phase": "ISRUOperations",
        "timestamp": "2023-01-01T00:00:00Z",
        "confidence": 0.85,
        "environment": {
            "solar_illumination": 0.6,
            "temperature": -20.0,
            "dust_density": 0.1,
            "radiation_level": 0.2,
            "terrain_stability": 0.9,
            "communication_window": "Direct"
        },
        "resources": {
            "water_ice": 0.0,
            "regolith": 0.0,
            "oxygen": 0.0,
            "hydrogen": 0.0,
            "metals": 0.0,
            "battery_charge": 0.8,
            "solar_efficiency": 0.75
        },
        "hazards": [],
        "robot_status": {},
        "objectives": [],
        "health_indicators": {
            "overall_health": 1.0,
            "decision_confidence": 0.8,
            "data_quality": 0.9,
            "communication_reliability": 1.0,
            "time_sync_accuracy": 0.01
        }
    }
    
    print(f"\nTest action: {json.dumps(test_action, indent=2)}")
    print(f"\nTest state: {json.dumps(test_state, indent=2)[:200]}...")
    
    # Convert to JSON strings and encode
    action_json = json.dumps(test_action).encode('utf-8')
    state_json = json.dumps(test_state).encode('utf-8')
    
    print("\nProcessing action request...")
    result_cstr = rust_lib.process_action_request(engine, action_json, state_json)
    
    if result_cstr:
        result_str = ctypes.cast(result_cstr, ctypes.c_char_p).value.decode('utf-8')
        decision = json.loads(result_str)
        
        print(f"\nDecision received: {json.dumps(decision, indent=2)}")
        
        # Free the returned string
        rust_lib.free_c_string(result_cstr)
    else:
        print("\nNo decision received from Rust engine")
    
    # Clean up
    rust_lib.free_autonomy_engine(engine)
    print("\nIntegration test completed successfully!")
    
    return True

def test_python_only():
    """Test the Python-only functionality."""
    print("\nTesting Python-only functionality...")
    
    # Import and test the autonomy interface
    try:
        from ros_nodes.autonomy_interface import AutonomyInterfaceNode
        import rclpy
        
        print("Successfully imported autonomy interface")
        return True
    except ImportError as e:
        print(f"Could not import autonomy interface: {e}")
        return False

def main():
    """Main test function."""
    print("=" * 60)
    print("GRU Lunar Autonomy System - Integration Test")
    print("=" * 60)
    
    success = True
    
    # Test Rust integration
    try:
        success &= test_rust_integration()
    except Exception as e:
        print(f"Error during Rust integration test: {e}")
        success = False
    
    # Test Python functionality
    try:
        success &= test_python_only()
    except Exception as e:
        print(f"Error during Python functionality test: {e}")
        success = False
    
    print("\n" + "=" * 60)
    if success:
        print("All tests passed! The system is ready.")
    else:
        print("Some tests failed. Please check the output above.")
        sys.exit(1)
    print("=" * 60)

if __name__ == "__main__":
    main()