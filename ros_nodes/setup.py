from setuptools import setup, find_packages

package_name = 'lunar_autonomy_ros'

setup(
    name=package_name,
    version='0.0.1',
    packages=find_packages(),
    install_requires=[
        'setuptools',
        'rclpy',
        'std_msgs',
        'geometry_msgs',
        'sensor_msgs',
        'builtin_interfaces'
    ],
    zip_safe=True,
    maintainer='lunar-team',
    maintainer_email='contact@lunar-autonomy.org',
    description='ROS 2 nodes for lunar autonomy system',
    license='Apache License 2.0',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [
            'autonomy_interface = autonomy_interface:main',
            'habitat_controller = habitat_controller:main',
            'isru_controller = isru_controller:main',
        ],
    },
)