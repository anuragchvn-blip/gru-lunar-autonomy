#!/usr/bin/env python3
"""
ROS 2 Node for Habitat Deployment Control

This node manages habitat construction and deployment operations based on
decisions from the Rust autonomy system.
"""

import rclpy
from rclpy.node import Node
from std_msgs.msg import String, Bool, Float64
from geometry_msgs.msg import Pose, Point, Quaternion
from sensor_msgs.msg import JointState
from builtin_interfaces.msg import Time
import json
import time
from typing import Dict, Any, Optional


class HabitatControllerNode(Node):
    """
    ROS 2 Node that controls habitat deployment operations based on autonomy decisions.
    Interfaces with construction equipment and habitat systems.
    """
    
    def __init__(self):
        super().__init__('habitat_controller')
        
        # Publishers for habitat equipment control
        self.construction_cmd_pub = self.create_publisher(Pose, 'constructor/cmd_pose', 10)
        self.foundation_cmd_pub = self.create_publisher(String, 'foundation/cmd', 10)
        self.structure_cmd_pub = self.create_publisher(String, 'structure/cmd', 10)
        self.life_support_cmd_pub = self.create_publisher(String, 'life_support/cmd', 10)
        self.habitat_status_pub = self.create_publisher(String, 'habitat/status', 10)
        
        # Subscribers for autonomy decisions and sensor feedback
        self.decision_sub = self.create_subscription(
            String, 'autonomy/decision', self.decision_callback, 10)
        self.construction_feedback_sub = self.create_subscription(
            String, 'constructor/feedback', self.construction_feedback_callback, 10)
        self.foundation_feedback_sub = self.create_subscription(
            String, 'foundation/feedback', self.foundation_feedback_callback, 10)
        self.structure_feedback_sub = self.create_subscription(
            String, 'structure/feedback', self.structure_feedback_callback, 10)
        
        # Timer for periodic status updates
        self.timer = self.create_timer(0.5, self.update_status)
        
        # Habitat system state
        self.constructor_status = {
            "operational": True,
            "position": Point(x=0.0, y=0.0, z=0.0),
            "power_level": 1.0,
            "health": 1.0,
            "current_task": "idle"
        }
        
        self.foundation_status = {
            "operational": True,
            "stability": 0.0,
            "integrity": 0.0,
            "construction_progress": 0.0
        }
        
        self.structure_status = {
            "operational": True,
            "integrity": 0.0,
            "construction_progress": 0.0,
            "sealed": False
        }
        
        self.life_support_status = {
            "operational": True,
            "oxygen_production": 0.0,
            "water_recycling": 0.0,
            "waste_management": 0.0
        }
        
        self.utilities_status = {
            "power_grid": True,
            "communications": True,
            "heating": True,
            "cooling": True
        }
        
        self.active_operations = []
        
        self.get_logger().info('Habitat Controller Node initialized')

    def decision_callback(self, msg: String):
        """Handle autonomy decisions for habitat operations."""
        try:
            decision_data = json.loads(msg.data)
            
            # Check if this decision is for habitat operations
            action_id = decision_data.get("action_id", "")
            if "habitat" in action_id.lower() or decision_data.get("action", {}).get("type", "").startswith("habitat"):
                self.execute_habitat_decision(decision_data)
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in decision: {msg.data}")

    def execute_habitat_decision(self, decision: Dict[str, Any]):
        """Execute habitat operations based on autonomy decision."""
        action = decision.get("action", {})
        outcome = decision.get("outcome", "Rejected")
        
        if outcome != "Approved" and "ConditionallyApproved" not in outcome:
            self.get_logger().info(f"Habitat action {action.get('id')} not approved: {outcome}")
            return
        
        action_type = action.get("type", "unknown")
        
        if action_type == "deploy_foundation":
            self.start_foundation_deployment(action)
        elif action_type == "assemble_structure":
            self.start_structure_assembly(action)
        elif action_type == "install_life_support":
            self.start_life_support_installation(action)
        elif action_type == "seal_habitat":
            self.start_habitat_sealing(action)
        elif action_type == "install_utilities":
            self.start_utilities_installation(action)
        else:
            self.get_logger().warning(f"Unknown habitat action type: {action_type}")

    def start_foundation_deployment(self, action: Dict[str, Any]):
        """Start foundation deployment operation."""
        if not self.constructor_status["operational"]:
            self.get_logger().error("Constructor not operational")
            return
            
        # Get deployment parameters
        location = action.get("location", {"x": 0.0, "y": 0.0, "z": 0.0})
        duration = action.get("duration", 3600)  # 1 hour default
        
        # Send foundation deployment command
        cmd = Pose()
        cmd.position.x = location.get("x", 0.0)
        cmd.position.y = location.get("y", 0.0)
        cmd.position.z = location.get("z", 0.0)
        cmd.orientation.w = 1.0  # Default orientation
        
        self.construction_cmd_pub.publish(cmd)
        
        # Update status
        self.constructor_status["current_task"] = "deploying_foundation"
        self.constructor_status["target_location"] = location
        
        self.get_logger().info(f"Started foundation deployment at {location} for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "foundation_deployment",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_structure_assembly(self, action: Dict[str, Any]):
        """Start structure assembly operation."""
        if not self.constructor_status["operational"]:
            self.get_logger().error("Constructor not operational")
            return
            
        if self.foundation_status["construction_progress"] < 1.0:
            self.get_logger().error("Foundation not complete, cannot start structure assembly")
            return
            
        # Get assembly parameters
        duration = action.get("duration", 7200)  # 2 hours default
        
        # Send structure assembly command
        cmd_msg = String()
        cmd = {
            "command": "start_assembly",
            "phase": "structure",
            "duration": duration
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.structure_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.constructor_status["current_task"] = "assembling_structure"
        self.structure_status["construction_progress"] = 0.0
        
        self.get_logger().info(f"Started structure assembly for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "structure_assembly",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_life_support_installation(self, action: Dict[str, Any]):
        """Start life support installation operation."""
        if not self.constructor_status["operational"]:
            self.get_logger().error("Constructor not operational")
            return
            
        if self.structure_status["construction_progress"] < 0.8:
            self.get_logger().error("Structure not ready for life support installation")
            return
            
        # Get installation parameters
        duration = action.get("duration", 5400)  # 1.5 hours default
        
        # Send life support installation command
        cmd_msg = String()
        cmd = {
            "command": "install_life_support",
            "duration": duration
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.life_support_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.constructor_status["current_task"] = "installing_life_support"
        self.life_support_status["operational"] = False  # Installing
        
        self.get_logger().info(f"Started life support installation for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "life_support_installation",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_habitat_sealing(self, action: Dict[str, Any]):
        """Start habitat sealing operation."""
        if not self.constructor_status["operational"]:
            self.get_logger().error("Constructor not operational")
            return
            
        if self.structure_status["construction_progress"] < 1.0:
            self.get_logger().error("Structure not complete, cannot seal habitat")
            return
            
        if not self.life_support_status["operational"]:
            self.get_logger().error("Life support not installed, cannot seal habitat")
            return
            
        # Get sealing parameters
        duration = action.get("duration", 1800)  # 30 minutes default
        
        # Send sealing command
        cmd_msg = String()
        cmd = {
            "command": "seal_habitat",
            "duration": duration
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.structure_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.constructor_status["current_task"] = "sealing_habitat"
        self.structure_status["sealed"] = False  # Will be set to True when complete
        
        self.get_logger().info(f"Started habitat sealing for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "habitat_sealing",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_utilities_installation(self, action: Dict[str, Any]):
        """Start utilities installation operation."""
        if not self.constructor_status["operational"]:
            self.get_logger().error("Constructor not operational")
            return
            
        if not self.structure_status["sealed"]:
            self.get_logger().error("Habitat not sealed, cannot install utilities")
            return
            
        # Get installation parameters
        utilities_list = action.get("utilities", [])
        duration = action.get("duration", 3600)  # 1 hour default
        
        # Send utilities installation command
        cmd_msg = String()
        cmd = {
            "command": "install_utilities",
            "utilities": utilities_list,
            "duration": duration
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.structure_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.constructor_status["current_task"] = "installing_utilities"
        
        self.get_logger().info(f"Started utilities installation for {duration}s: {utilities_list}")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "utilities_installation",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def construction_feedback_callback(self, msg: String):
        """Handle construction equipment feedback."""
        try:
            feedback = json.loads(msg.data)
            
            # Update constructor status
            self.constructor_status.update(feedback.get("status", {}))
            
            # Check if construction is complete
            if feedback.get("completed", False):
                self.on_construction_complete(feedback)
                
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in construction feedback: {msg.data}")

    def foundation_feedback_callback(self, msg: String):
        """Handle foundation equipment feedback."""
        try:
            feedback = json.loads(msg.data)
            
            # Update foundation status
            self.foundation_status.update(feedback.get("status", {}))
            
            # Check if foundation is complete
            if feedback.get("completed", False):
                self.on_foundation_complete(feedback)
                
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in foundation feedback: {msg.data}")

    def structure_feedback_callback(self, msg: String):
        """Handle structure equipment feedback."""
        try:
            feedback = json.loads(msg.data)
            
            # Update structure status
            self.structure_status.update(feedback.get("status", {}))
            
            # Check if structure operation is complete
            if feedback.get("completed", False):
                self.on_structure_complete(feedback)
                
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in structure feedback: {msg.data}")

    def on_construction_complete(self, feedback: Dict[str, Any]):
        """Handle completion of construction operation."""
        self.constructor_status["current_task"] = "idle"
        
        operation_type = feedback.get("operation_type", "unknown")
        self.get_logger().info(f"Construction operation {operation_type} complete")

    def on_foundation_complete(self, feedback: Dict[str, Any]):
        """Handle completion of foundation operation."""
        self.foundation_status["construction_progress"] = 1.0
        self.foundation_status["stability"] = 1.0
        self.foundation_status["integrity"] = 1.0
        
        self.get_logger().info("Foundation deployment complete")

    def on_structure_complete(self, feedback: Dict[str, Any]):
        """Handle completion of structure operation."""
        operation_type = feedback.get("operation_type", "unknown")
        
        if operation_type == "sealing":
            self.structure_status["sealed"] = True
        
        self.get_logger().info(f"Structure operation {operation_type} complete")

    def update_status(self):
        """Publish periodic habitat system status."""
        status = {
            "constructor": self.constructor_status,
            "foundation": self.foundation_status,
            "structure": self.structure_status,
            "life_support": self.life_support_status,
            "utilities": self.utilities_status,
            "active_operations": self.active_operations,
            "timestamp": str(self.get_clock().now())
        }
        
        status_msg = String()
        status_msg.data = json.dumps(status)
        self.habitat_status_pub.publish(status_msg)
        
        # Update active operations
        current_time = time.time()
        self.active_operations = [
            op for op in self.active_operations 
            if not op["completed"] and (current_time - op["start_time"]) < op["duration"]
        ]

        # Mark completed operations
        for op in self.active_operations:
            elapsed = current_time - op["start_time"]
            if elapsed >= op["duration"]:
                op["completed"] = True
                self.get_logger().info(f"Completed operation {op['id']} ({op['type']})")


def main(args=None):
    """Main function to run the Habitat controller node."""
    rclpy.init(args=args)
    
    habitat_node = HabitatControllerNode()
    
    try:
        rclpy.spin(habitat_node)
    except KeyboardInterrupt:
        habitat_node.get_logger().info('Habitat Controller interrupted by user')
    finally:
        habitat_node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()