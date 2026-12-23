from setuptools import setup

package_name = 'x2_wrist_cameras'

setup(
    name=package_name,
    version='0.1.0',
    packages=[package_name],
    data_files=[
        ('share/ament_index/resource_index/packages', [f'resource/{package_name}']),
        (f'share/{package_name}', ['package.xml', 'README.md']),
    ],
    install_requires=['setuptools'],
    maintainer='jeff6',
    maintainer_email='jeff6@localhost.localdomain',
    description='Capture RGB snapshots from the X2 wrist cameras on PC2.',
    license='UNLICENSED',
    entry_points={'console_scripts': [
        'snapshot = x2_wrist_cameras.snapshot:main',
        'collect = x2_wrist_cameras.collect:main',
    ]},
)
