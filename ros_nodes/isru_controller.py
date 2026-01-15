#!/usr/bin/env python3
"""
ROS 2 Node for ISRU Operations Control

This node manages ISRU (In-Situ Resource Utilization) operations based on
decisions from the Rust autonomy system.
"""

import rclpy
from rclpy.node import Node
from std_msgs.msg import String, Bool, Float64
from geometry_msgs.msg import Twist, Point
from sensor_msgs.msg import JointState
from builtin_interfaces.msg import Time
import json
import time
from typing import Dict, Any, Optional


class ISRUControllerNode(Node):
    """
    ROS 2 Node that controls ISRU operations based on autonomy decisions.
    Interfaces with mining, processing, and storage equipment.
    """
    
    def __init__(self):
        super().__init__('isru_controller')
        
        # Publishers for ISRU equipment control
        self.excavation_cmd_pub = self.create_publisher(Twist, 'excavator/cmd_vel', 10)
        self.processing_cmd_pub = self.create_publisher(String, 'processor/cmd', 10)
        self.storage_cmd_pub = self.create_publisher(String, 'storage/cmd', 10)
        self.isru_status_pub = self.create_publisher(String, 'isru/status', 10)
        
        # Subscribers for autonomy decisions and sensor feedback
        self.decision_sub = self.create_subscription(
            String, 'autonomy/decision', self.decision_callback, 10)
        self.excavation_feedback_sub = self.create_subscription(
            String, 'excavator/feedback', self.excavation_feedback_callback, 10)
        self.processing_feedback_sub = self.create_subscription(
            String, 'processor/feedback', self.processing_feedback_callback, 10)
        self.resource_inventory_sub = self.create_subscription(
            String, 'sensor/resource_inventory', self.resource_inventory_callback, 10)
        
        # Timer for periodic status updates
        self.timer = self.create_timer(0.5, self.update_status)
        
        # ISRU system state
        self.excavator_status = {
            "operational": True,
            "position": Point(x=0.0, y=0.0, z=0.0),
            "power_level": 1.0,
            "health": 1.0,
            "current_task": "idle"
        }
        
        self.processor_status = {
            "operational": True,
            "input_rate": 0.0,
            "output_rate": 0.0,
            "power_level": 1.0,
            "health": 1.0,
            "current_material": "none"
        }
        
        self.storage_status = {
            "operational": True,
            "capacity_used": 0.0,
            "material_type": "mixed",
            "accessibility": True
        }
        
        self.resource_inventory = {
            "water_ice": 0.0,
            "regolith": 0.0,
            "oxygen": 0.0,
            "hydrogen": 0.0,
            "metals": 0.0
        }
        
        self.active_operations = []
        
        self.get_logger().info('ISRU Controller Node initialized')

    def decision_callback(self, msg: String):
        """Handle autonomy decisions for ISRU operations."""
        try:
            decision_data = json.loads(msg.data)
            
            # Check if this decision is for ISRU operations
            action_id = decision_data.get("action_id", "")
            if "isru" in action_id.lower() or decision_data.get("action", {}).get("type", "").startswith("isru"):
                self.execute_isru_decision(decision_data)
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in decision: {msg.data}")

    def execute_isru_decision(self, decision: Dict[str, Any]):
        """Execute ISRU operations based on autonomy decision."""
        action = decision.get("action", {})
        outcome = decision.get("outcome", "Rejected")
        
        if outcome != "Approved" and "ConditionallyApproved" not in outcome:
            self.get_logger().info(f"ISRU action {action.get('id')} not approved: {outcome}")
            return
        
        action_type = action.get("type", "unknown")
        
        if action_type == "excavate_regolith":
            self.start_excavation(action)
        elif action_type == "extract_water_ice":
            self.start_water_extraction(action)
        elif action_type == "process_resources":
            self.start_processing(action)
        elif action_type == "store_materials":
            self.start_storage(action)
        elif action_type == "transport_materials":
            self.start_transport(action)
        else:
            self.get_logger().warning(f"Unknown ISRU action type: {action_type}")

    def start_excavation(self, action: Dict[str, Any]):
        """Start excavation operation."""
        if not self.excavator_status["operational"]:
            self.get_logger().error("Excavator not operational")
            return
            
        # Get excavation parameters
        target_location = action.get("target_location", {"x": 0.0, "y": 0.0, "z": 0.0})
        duration = action.get("duration", 300)  # 5 minutes default
        
        # Send excavation command
        cmd = Twist()
        cmd.linear.x = target_location.get("x", 0.0)
        cmd.linear.y = target_location.get("y", 0.0)
        cmd.linear.z = target_location.get("z", 0.0)
        cmd.angular.z = 1.0  # Excavation speed
        
        self.excavation_cmd_pub.publish(cmd)
        
        # Update status
        self.excavator_status["current_task"] = "excavating"
        self.excavator_status["target_location"] = target_location
        
        self.get_logger().info(f"Started excavation at {target_location} for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "excavation",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_water_extraction(self, action: Dict[str, Any]):
        """Start water extraction operation."""
        if not self.excavator_status["operational"]:
            self.get_logger().error("Excavator not operational for water extraction")
            return
            
        # Get extraction parameters
        target_location = action.get("target_location", {"x": 0.0, "y": 0.0, "z": 0.0})
        duration = action.get("duration", 600)  # 10 minutes default
        
        # Send extraction command
        cmd = Twist()
        cmd.linear.x = target_location.get("x", 0.0)
        cmd.linear.y = target_location.get("y", 0.0)
        cmd.linear.z = target_location.get("z", 0.0)
        cmd.angular.z = 0.5  # Extraction speed
        
        self.excavation_cmd_pub.publish(cmd)
        
        # Update status
        self.excavator_status["current_task"] = "extracting_water"
        self.excavator_status["target_location"] = target_location
        
        self.get_logger().info(f"Started water extraction at {target_location} for {duration}s")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "water_extraction",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_processing(self, action: Dict[str, Any]):
        """Start resource processing operation."""
        if not self.processor_status["operational"]:
            self.get_logger().error("Processor not operational")
            return
            
        # Get processing parameters
        input_material = action.get("input_material", "regolith")
        output_material = action.get("output_material", "processed_regolith")
        duration = action.get("duration", 1200)  # 20 minutes default
        
        # Send processing command
        cmd_msg = String()
        cmd = {
            "command": "start_processing",
            "input_material": input_material,
            "output_material": output_material,
            "duration": duration
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.processing_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.processor_status["current_material"] = input_material
        self.processor_status["input_rate"] = 1.0  # kg/min
        self.processor_status["output_rate"] = 0.8  # kg/min (accounting for losses)
        
        self.get_logger().info(f"Started processing {input_material} -> {output_material}")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "processing",
            "start_time": time.time(),
            "duration": duration,
            "completed": False
        })

    def start_storage(self, action: Dict[str, Any]):
        """Start material storage operation."""
        if not self.storage_status["operational"]:
            self.get_logger().error("Storage system not operational")
            return
            
        # Get storage parameters
        material_type = action.get("material_type", "unknown")
        quantity = action.get("quantity", 10.0)  # kg
        
        # Send storage command
        cmd_msg = String()
        cmd = {
            "command": "store_materials",
            "material_type": material_type,
            "quantity": quantity
        }
        cmd_msg.data = json.dumps(cmd)
        
        self.storage_cmd_pub.publish(cmd_msg)
        
        # Update status
        self.storage_status["material_type"] = material_type
        self.storage_status["capacity_used"] = min(1.0, self.storage_status["capacity_used"] + quantity/1000.0)  # Assuming 1000kg capacity
        
        self.get_logger().info(f"Started storing {quantity}kg of {material_type}")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "storage",
            "start_time": time.time(),
            "duration": 60,  # 1 minute for storage
            "completed": False
        })

    def start_transport(self, action: Dict[str, Any]):
        """Start material transport operation."""
        # In a real system, this would control transport robots
        material_type = action.get("material_type", "unknown")
        quantity = action.get("quantity", 10.0)
        destination = action.get("destination", {"x": 0.0, "y": 0.0, "z": 0.0})
        
        self.get_logger().info(f"Started transporting {quantity}kg of {material_type} to {destination}")
        
        # Add to active operations
        self.active_operations.append({
            "id": action.get("id"),
            "type": "transport",
            "start_time": time.time(),
            "duration": 300,  # 5 minutes for transport
            "completed": False
        })

    def excavation_feedback_callback(self, msg: String):
        """Handle excavation equipment feedback."""
        try:
            feedback = json.loads(msg.data)
            
            # Update excavator status
            self.excavator_status.update(feedback.get("status", {}))
            
            # Check if excavation is complete
            if feedback.get("completed", False):
                self.on_excavation_complete(feedback)
                
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in excavation feedback: {msg.data}")

    def processing_feedback_callback(self, msg: String):
        """Handle processing equipment feedback."""
        try:
            feedback = json.loads(msg.data)
            
            # Update processor status
            self.processor_status.update(feedback.get("status", {}))
            
            # Check if processing is complete
            if feedback.get("completed", False):
                self.on_processing_complete(feedback)
                
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in processing feedback: {msg.data}")

    def resource_inventory_callback(self, msg: String):
        """Handle resource inventory updates."""
        try:
            inventory = json.loads(msg.data)
            self.resource_inventory.update(inventory)
        except json.JSONDecodeError:
            self.get_logger().error(f"Invalid JSON in resource inventory: {msg.data}")

    def on_excavation_complete(self, feedback: Dict[str, Any]):
        """Handle completion of excavation operation."""
        self.excavator_status["current_task"] = "idle"
        extracted_material = feedback.get("extracted_material", {})
        
        # Update resource inventory
        for material, amount in extracted_material.items():
            if material in self.resource_inventory:
                self.resource_inventory[material] += amount
        
        self.get_logger().info(f"Excavation complete, extracted: {extracted_material}")

    def on_processing_complete(self, feedback: Dict[str, Any]):
        """Handle completion of processing operation."""
        processed_material = feedback.get("processed_material", {})
        
        # Update resource inventory
        for material, amount in processed_material.items():
            if material in self.resource_inventory:
                self.resource_inventory[material] += amount
        
        self.get_logger().info(f"Processing complete, produced: {processed_material}")

    def update_status(self):
        """Publish periodic ISRU system status."""
        status = {
            "excavator": self.excavator_status,
            "processor": self.processor_status,
            "storage": self.storage_status,
            "resource_inventory": self.resource_inventory,
            "active_operations": self.active_operations,
            "timestamp": str(self.get_clock().now())
        }
        
        status_msg = String()
        status_msg.data = json.dumps(status)
        self.isru_status_pub.publish(status_msg)
        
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
    """Main function to run the ISRU controller node."""
    rclpy.init(args=args)
    
    isru_node = ISRUControllerNode()
    
    try:
        rclpy.spin(isru_node)
    except KeyboardInterrupt:
        isru_node.get_logger().info('ISRU Controller interrupted by user')
    finally:
        isru_node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()