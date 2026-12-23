# 灵犀 X2 仿真与真机开发

```text
x2_simulation/
├── Dockerfile                # ROS 2 Humble、仿真、建图和导航依赖
├── run_docker.sh             # 启动容器并挂载项目
├── scripts/                  # 真机连接、调姿、识别、采集和回放入口
├── sim_mujoco/               # MuJoCo 程序、机器人模型和场景
├── mc/                       # 仿真用运控程序和配置
├── agibot_ws/
│   ├── maps/                 # 本机录包和地图，Docker 中共享
│   └── src/
│       ├── x2_loop/          # 真机逐帧建图、回环和离线二维投影
│       ├── map_deal/         # 地图后处理、区域编辑
│       └── sim_navigation/   # 虚拟雷达和仿真导航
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
├── test/
│   ├── real_robot/           # 真机查看地图、定位导航及诊断
│   │   └── config/           # 真机 RViz 和 Nav2 启动配置
│   └── tests/                # 离线验证
└── src/
    ├── x2_ota_nav/            # 真机机载地图、定位检查与官方单点导航
    ├── x2_pick_place/        # 上肢控制、视觉预览、商品标注与 YOLOE 训练
    ├── x2_wrist_cameras/     # PC2 双腕相机取帧
    └── document/             # 操作文档
```

编译在容器的 `/workspace/aimdk` 下进行。常用 Python 仿真按 AimDK 指南执行，构建范围由 `--base-paths src --packages-up-to py_examples` 指定。Colcon 生成的 `build/`、`install/` 和 `log/` 都在 `aimdk/` 下面，运行例程时加载 `/workspace/aimdk/install/local_setup.bash`。

项目里的 `aimdk/` 采用智元 AimDK v1.1.0 的发布目录结构。原版离线文档入口见 [AimDK 官方说明](aimdk/README.md)，完整下载包仍可在 [官方资料目录](<../../智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts/>) 查阅。

`aimdk/extra/` 中的 RL 扩展以普通项目目录管理。官方 `COLCON_IGNORE` 保留在该目录，部署扩展自带的 `aimdk_msgs` 随扩展单独构建。两套 RL 扩展各自的模型、环境依赖和启动方式见 [行走策略训练与验证](aimdk/extra/mc-rl/README.md) 和 [策略部署示例](aimdk/extra/x2_rl_deploy/README.md)。

## 导航入口

- 真机日常导航走 `src/x2_ota_nav`。在电脑侧设置目标，路径规划与避障由机器人机载导航执行。 [官方 OTA 导航](src/document/真机机载导航.md)
- 本地导航源码在 `agibot_ws/src`，包括 `sim_navigation`、`agibot_nav`、`lidar_localization_ros2` 和 `ndt_omp_ros2`。MuJoCo 的定位和导航仍使用这里的包。旧真机入口 `test/real_robot/real_navigation.py` 依赖当前工作树缺少的 `official_nav` 工作区。 [仿真导航](src/document/零售场仿真导航.md) · [真机本地建图](src/document/真机本地建图与二维投影.md)

## 数据目录

宿主机 `/home/robot/project/zhiyuan/x2_data` 与源码仓库并列，由 `run_docker.sh` 挂载到容器的 `/x2_data`。其中 `out/` 放相机原图、标签和预览图，`runs/` 存训练结果。当前保留的真机本地地图在 `agibot_ws/maps/shelf-07-start-v3/`。可在启动容器或宿主机脚本前设置 `X2_DATA_DIR` 指向另一处数据目录。

- [商品采集、标注和 YOLOE 训练](src/document/商品识别与模型训练.md)
- [真机建图与二维投影](src/document/真机本地建图与二维投影.md)
- [所有操作文档](src/document/操作文档索引.md)
