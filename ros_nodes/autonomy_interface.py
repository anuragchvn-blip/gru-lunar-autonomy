#!/usr/bin/env python3
"""
ROS 2 Node for Lunar Autonomy Interface

This node serves as the interface between ROS 2 Python nodes and the 
Rust-based autonomy system for lunar ISRU and habitat deployment.
"""

import rclpy
from rclpy.node import Node
from std_msgs.msg import String, Bool, Float64
from geometry_msgs.msg import Point
from sensor_msgs.msg import NavSatFix, BatteryState
from builtin_interfaces.msg import Time
import json
import threading
from queue import Queue
import time
from typing import Dict, Any, Optional
import ctypes
import os


class AutonomyInterfaceNode(Node):
    """
    ROS 2 Node that interfaces with the Rust autonomy system.
    Handles communication between ROS 2 ecosystem and Rust decision engine.
    """
    
    def __init__(self):
        super().__init__('autonomy_interface')
        
        # Publishers for system status and decisions
        self.decision_publisher = self.create_publisher(String, 'autonomy/decision', 10)
        self.system_state_publisher = self.create_publisher(String, 'autonomy/system_state', 10)
        self.status_publisher = self.create_publisher(String, 'autonomy/status', 10)
        
        # Subscribers for sensor data and commands
        self.sensor_subscriber = self.create_subscription(
            String, 'sensor/evidence', self.evidence_callback, 10)
        self.command_subscriber = self.create_subscription(
            String, 'autonomy/command', self.command_callback, 10)
        self.nav_subscriber = self.create_subscription(
            NavSatFix, 'sensor/gps', self.gps_callback, 10)
        self.battery_subscriber = self.create_subscription(
            BatteryState, 'sensor/battery', self.battery_callback, 10)
        
        # Timer for periodic state updates
        self.timer = self.create_timer(1.0, self.update_system_state)
        
        # Internal state tracking
        self.current_state = self.initialize_system_state()
        self.pending_commands = Queue()
        self.rust_process_lock = threading.Lock()
        
        self.get_logger().info('Lunar Autonomy Interface Node initialized')

    def initialize_system_state(self) -> Dict[str, Any]:
        """Initialize the system state with default values."""
        return {
            "mission_phase": "SiteSurvey",
            "timestamp": self.get_clock().now().to_msg(),
            "confidence": 0.5,
            "environment": {
                "solar_illumination": 0.5,
                "temperature": -20.0,
                "dust_density": 0.1,
                "radiation_level": 0.2,
                "terrain_stability": 0.8,
                "communication_window": "Direct"
            },
            "resources": {
                "water_ice": 0.0,
                "regolith": 0.0,
                "oxygen": 0.0,
                "hydrogen": 0.0,
                "metals": 0.0,
                "battery_charge": 1.0,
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

    def evidence_callback(self, msg: String):
        """Handle incoming sensor evidence data."""
        try:
            evidence_data = json.loads(msg.data)
            self.process_evidence(evidence_data)
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in evidence: {msg.data}")

    def command_callback(self, msg: String):
        """Handle incoming autonomy commands."""
        try:
            command_data = json.loads(msg.data)
            self.pending_commands.put(command_data)
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in command: {msg.data}")

    def gps_callback(self, msg: NavSatFix):
        """Handle GPS/navigation data."""
        # Update location in system state
        location_update = {
            "type": "location_update",
            "latitude": msg.latitude,
            "longitude": msg.longitude,
            "altitude": msg.altitude
        }
        self.update_system_state_from_sensor(location_update)

    def battery_callback(self, msg: BatteryState):
        """Handle battery state data."""
        # Update battery charge in system state
        battery_update = {
            "type": "battery_update",
            "charge": msg.percentage,
            "voltage": msg.voltage,
            "current": msg.current
        }
        self.update_system_state_from_sensor(battery_update)

    def process_evidence(self, evidence_data: Dict[str, Any]):
        """Process incoming evidence and update system state."""
        # Update internal state based on evidence
        self.update_system_state_from_sensor(evidence_data)
        
        # If this is an action request, send to Rust autonomy engine
        if evidence_data.get("type") == "action_request":
            decision = self.query_rust_autonomy(evidence_data)
            if decision:
                decision_msg = String()
                decision_msg.data = json.dumps(decision)
                self.decision_publisher.publish(decision_msg)

    def update_system_state_from_sensor(self, sensor_data: Dict[str, Any]):
        """Update system state based on sensor data."""
        sensor_type = sensor_data.get("type", "unknown")
        
        if sensor_type == "location_update":
            # Update robot position in state
            robot_id = sensor_data.get("robot_id", "default")
            self.current_state["robot_status"].setdefault(robot_id, {})
            self.current_state["robot_status"][robot_id]["position"] = {
                "latitude": sensor_data["latitude"],
                "longitude": sensor_data["longitude"],
                "altitude": sensor_data["altitude"]
            }
        elif sensor_type == "battery_update":
            self.current_state["resources"]["battery_charge"] = sensor_data["charge"]
        elif sensor_type == "environmental":
            # Update environmental conditions
            env_updates = sensor_data.get("values", {})
            self.current_state["environment"].update(env_updates)
        elif sensor_type == "resource_detection":
            # Update resource inventory
            resource_updates = sensor_data.get("resources", {})
            self.current_state["resources"].update(resource_updates)
        elif sensor_type == "hazard_detected":
            # Add hazard to system state
            hazard = sensor_data.get("hazard", {})
            self.current_state["hazards"].append(hazard)

    def update_system_state(self):
        """Periodically publish system state."""
        self.current_state["timestamp"] = self.get_clock().now().to_msg().__str__()
        
        state_msg = String()
        state_msg.data = json.dumps(self.current_state)
        self.system_state_publisher.publish(state_msg)
        
        # Process any pending commands
        while not self.pending_commands.empty():
            cmd = self.pending_commands.get_nowait()
            self.handle_command(cmd)

    def handle_command(self, command: Dict[str, Any]):
        """Handle commands received from higher-level autonomy."""
        cmd_type = command.get("type", "unknown")
        
        if cmd_type == "execute_action":
            decision = self.query_rust_autonomy(command)
            if decision:
                decision_msg = String()
                decision_msg.data = json.dumps(decision)
                self.decision_publisher.publish(decision_msg)
        elif cmd_type == "change_phase":
            new_phase = command.get("phase")
            if new_phase:
                self.current_state["mission_phase"] = new_phase
        elif cmd_type == "request_state":
            state_msg = String()
            state_msg.data = json.dumps(self.current_state)
            self.system_state_publisher.publish(state_msg)

    def query_rust_autonomy(self, action_request: Dict[str, Any]) -> Optional[Dict[str, Any]]:
        """
        Query the Rust autonomy engine for a decision on an action using FFI.
        """
        with self.rust_process_lock:
            try:
                # Load the Rust library
                lib_path = os.path.join(os.path.dirname(__file__), '..', 'target', 'release', 'gru_lunar_autonomy.dll')
                if not os.path.exists(lib_path):
                    # Try debug build
                    lib_path = os.path.join(os.path.dirname(__file__), '..', 'target', 'debug', 'gru_lunar_autonomy.dll')
                    
                if not os.path.exists(lib_path):
                    self.get_logger().warn(f"Rust library not found at {lib_path}. Using simulation.")
                    action = action_request.get("action", {})
                    return self.make_simple_decision(action)
                
                # Load the Rust library
                rust_lib = ctypes.CDLL(lib_path)
                
                # Define function signatures
                rust_lib.init_autonomy_engine.argtypes = []
                rust_lib.init_autonomy_engine.restype = ctypes.c_void_p
                
                rust_lib.process_action_request.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p]
                rust_lib.process_action_request.restype = ctypes.c_char_p
                
                rust_lib.free_c_string.argtypes = [ctypes.c_void_p]
                rust_lib.free_c_string.restype = None
                
                # Initialize the autonomy engine
                engine = rust_lib.init_autonomy_engine()
                if not engine:
                    raise RuntimeError("Failed to initialize Rust autonomy engine")
                
                # Prepare action and state data
                action = action_request.get("action", {})
                action_json = json.dumps(action).encode('utf-8')
                state_json = json.dumps(self.current_state).encode('utf-8')
                
                # Call the Rust function
                result_cstr = rust_lib.process_action_request(engine, action_json, state_json)
                
                if result_cstr:
                    result_str = ctypes.cast(result_cstr, ctypes.c_char_p).value.decode('utf-8')
                    decision = json.loads(result_str)
                    
                    # Free the returned string in Rust
                    rust_lib.free_c_string(result_cstr)
                    
                    return decision
                else:
                    self.get_logger().error("Rust autonomy engine returned null result")
                    return self.make_simple_decision(action)
                    
            except Exception as e:
                self.get_logger().error(f"Error querying Rust autonomy: {e}")
                # Fallback to simulation
                action = action_request.get("action", {})
                return self.make_simple_decision(action)

    def make_simple_decision(self, action: Dict[str, Any]) -> Dict[str, Any]:
        """Make a simple decision based on action and current state (simulation)."""
        action_type = action.get("type", "unknown")
        is_irreversible = action.get("irreversible", False)
        
        # Basic decision logic
        decision = {
            "id": f"decision_{int(time.time())}",
            "action_id": action.get("id", "unknown"),
            "outcome": "Approved",  # Default to approved
            "rationale": {
                "primary_reason": "RoutineOperation",
                "explanation": "Action approved based on current conditions",
                "risk_assessment": {
                    "failure_probability": 0.1,
                    "failure_impact": 0.5,
                    "risk_level": 0.3
                }
            },
            "timestamp": str(self.get_clock().now()),
            "confidence": 0.8
        }
        
        # Apply basic safety checks
        if self.current_state["environment"]["radiation_level"] > 0.8:
            decision["outcome"] = "Rejected"
            decision["rationale"]["primary_reason"] = "UnsafeEnvironment"
            decision["rationale"]["explanation"] = "High radiation levels detected"
        elif self.current_state["resources"]["battery_charge"] < 0.1:
            decision["outcome"] = "Rejected" 
            decision["rationale"]["primary_reason"] = "InsufficientResources"
            decision["rationale"]["explanation"] = "Critically low battery charge"
        elif is_irreversible and self.current_state["confidence"] < 0.7:
            decision["outcome"] = "Rejected"
            decision["rationale"]["primary_reason"] = "LowSensorConfidence"
            decision["rationale"]["explanation"] = "Insufficient confidence for irreversible action"
        
        return decision


def main(args=None):
    """Main function to run the autonomy interface node."""
    rclpy.init(args=args)
    
    autonomy_node = AutonomyInterfaceNode()
    
    try:
        rclpy.spin(autonomy_node)
    except KeyboardInterrupt:
        autonomy_node.get_logger().info('Node interrupted by user')
    finally:
        autonomy_node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()