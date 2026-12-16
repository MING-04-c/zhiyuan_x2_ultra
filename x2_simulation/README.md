# X2 仿真

```text
x2_simulation/
├── Dockerfile                # ROS 2 Humble、仿真、建图和导航依赖
├── run_docker.sh             # 启动容器并挂载项目
├── sim_mujoco/               # MuJoCo 程序、机器人模型和场景
├── mc/                       # 仿真用运控程序和配置
├── agibot_ws/
│   └── src/                  # 官方建图和导航源码
│       ├── map_deal/         # 地图管理、点云过滤、区域编辑
│       └── sim_navigation/   # 本项目的虚拟雷达和仿真导航入口
├── aimdk/                    # 按官方 SDK 布局组织的 ROS 2 工作区
│   ├── src/
│   │   ├── aimdk_msgs/       # ROS 消息和服务接口
│   │   ├── py_examples/      # Python 示例，包括键盘和仿真夹爪
│   │   ├── examples/         # 官方 C++ 示例
│   │   ├── robotop/          # 机器人状态、日志和诊断终端
│   │   └── ruckig/           # C++ 轨迹生成库，供官方示例使用
│   ├── extra/
│   │   ├── mc-rl/            # 行走策略训练、验证和部署
│   │   └── x2_rl_deploy/     # 自训练策略的部署示例
│   ├── docs/                 # 官方离线文档
│   ├── README.md / README.en.md / run_docs.sh
│   └── topics_and_services / version
├── test/                     # 真机建图、诊断、定位和导航入口
└── document/                 # Docker、仿真和 AimDK 操作说明
```

编译在容器的 `/workspace/aimdk` 下进行。常用 Python 仿真按 AimDK 指南执行，构建范围由 `--base-paths src --packages-up-to py_examples` 指定。Colcon 生成的 `build/`、`install/` 和 `log/` 都在 `aimdk/` 下面，运行例程时加载 `/workspace/aimdk/install/local_setup.bash`。

项目里的 `aimdk/` 采用智元 AimDK v1.1.0 的发布目录结构。原版离线文档入口见 [AimDK 官方说明](aimdk/README.md)，完整下载包仍可在 [官方资料目录](<../../智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts/>) 查阅。

`aimdk/extra/` 中的 RL 扩展以普通项目目录管理。官方 `COLCON_IGNORE` 保留在该目录，部署扩展自带的 `aimdk_msgs` 随扩展单独构建。两套 RL 扩展各自的模型、环境依赖和启动方式见 [行走策略训练与验证](aimdk/extra/mc-rl/README.md) 和 [策略部署示例](aimdk/extra/x2_rl_deploy/README.md)。

- [启动 Docker 容器](document/DOCKER.md)
- [启动仿真和运行控制示例](document/simulation.md)
- [编译 AimDK 工作区](document/aimdk.md)
- [仿真建图与导航](document/navigation.md)
- [真机建图、地图管理与区域标注](document/real_robot.md#map-deal)
- [真机定位与导航](document/real_robot.md#real-nav)
