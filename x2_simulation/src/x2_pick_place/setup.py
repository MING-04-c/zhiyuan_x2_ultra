from setuptools import setup

name = "x2_pick_place"
setup(
    name=name,
    version="0.1.0",
    packages=[name],
    data_files=[
        ("share/ament_index/resource_index/packages", ["resource/" + name]),
        ("share/" + name, ["package.xml"]),
        (
            "share/x2_pick_place/models",
            ["ggcnn.onnx", "tools/LICENSE.ggcnn", "policy.json"],
        ),
        ("share/x2_pick_place/config", ["config/fixed_grasp.yaml", "config/right_reach.yaml"]),
    ],
    entry_points={
        "console_scripts": [
            "sim_pick = x2_pick_place.sim_pick:main",
            "grasp_rl = x2_pick_place.grasp_rl:main",
            "fixed_grasp = x2_pick_place.fixed_grasp:main",
        ]
    },
)
