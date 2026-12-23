from setuptools import setup

name = 'x2_ota_nav'
setup(
    name=name,
    version='0.1.0',
    packages=[name],
    package_data={name: ["web/*.html", "web/*.css", "web/*.js"]},
    data_files=[
        ('share/ament_index/resource_index/packages', ['resource/' + name]),
        ('share/' + name, ['package.xml']),
        ('share/' + name + '/config', ['config/stations.yaml', 'config/map_pick.rviz', 'config/task_monitor.rviz']),
    ],
    entry_points={'console_scripts': ['nav = x2_ota_nav.client:main', 'map_gui = x2_ota_nav.map_gui:main',
        'task_monitor = x2_ota_nav.task_monitor:main', 'task = x2_ota_nav.task:main', 'missions = x2_ota_nav.mission_gui:main', 'mission_web = x2_ota_nav.mission_web:main']},
)
