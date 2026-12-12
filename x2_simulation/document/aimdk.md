# AimDK 常用仿真例程

用 Python 例程查询运控模式、切换动作和发送速度。项目的 AimDK 工作区在 `aimdk/`，包含来自官方 AimDK v1.1.0 的 `aimdk_msgs`、`py_examples`，以及项目里的仿真夹爪示例。容器使用 x86_64，构建结果安装到 `aimdk/install/`。[智元 X2 仿真与例程](https://x2-aimdk.agibot.com/zh-cn/latest/sim_contents.html)

## 源码在哪里

控制示例在 [aimdk/src/py_examples/py_examples](../aimdk/src/py_examples/py_examples/)，消息和服务定义在 [aimdk/src/aimdk_msgs/interface](../aimdk/src/aimdk_msgs/interface/)。在宿主机编辑即可，容器里的对应目录在 `/workspace/aimdk/src/`。

工作区沿用 SDK 的目录布局。RL 扩展在 `/workspace/aimdk/extra/`，官方离线材料在 `/workspace/aimdk/docs/`。[官方 SDK 使用说明](../aimdk/README.md)

如果缺少 Python 仿真所需的两个官方源码包，可以在宿主机从已解压的资料补齐。`cp -an` 保留工作区中已有的文件。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
sdk='/home/robot/project/zhiyuan/智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts'
mkdir -p aimdk/src
cp -an -- "$sdk/src/aimdk_msgs" "$sdk/src/py_examples" aimdk/src/
```

## 在容器里构建

先按 [Docker 指南](DOCKER.md#启动容器)启动 `x2-sim`。在宿主机另开一个终端，以自己的 UID 和 GID 进入容器，生成的构建文件就能直接在宿主机编辑和清理。

```bash
docker exec -it --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -w /workspace/aimdk x2-sim bash
```

在这个容器终端执行。`pwd` 应显示 `/workspace/aimdk`。`--base-paths src` 将扫描范围限定在 AimDK 的源码目录，`--packages-up-to py_examples` 只构建 Python 示例和它依赖的 `aimdk_msgs`。

```bash
source /opt/ros/humble/setup.bash &&
CMAKE_BUILD_PARALLEL_LEVEL=2 colcon build --base-paths src --executor sequential \
  --symlink-install --packages-up-to py_examples --cmake-args -DBUILD_TESTING=OFF &&
source install/local_setup.bash &&
ros2 pkg executables py_examples
```

## 查询模式、站立和行走

等 MuJoCo 和 `mc` 都启动后，在上面的例程终端执行。新开容器终端时，在运行例程前加载环境。

```bash
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
ros2 run py_examples get_mc_action
```

查询输出中的 `Mode name` 和 `Mode status` 可用于确认与运控通信。接下来可以在仿真里试站立和步态切换。

```bash
ros2 run py_examples set_mc_action SD
ros2 run py_examples set_mc_action LD
ros2 run py_examples mc_locomotion_velocity
```

按速度例程提示，为前向、横向和转向分别输入 `0.2`、`0`、`0`，每个值输入后按回车。例程发送约 5 秒的前进指令，随后将速度清零。按 `Ctrl+C` 退出例程。[官方运动验证步骤](https://x2-aimdk.agibot.com/zh-cn/latest/sim_contents.html)

## 其他官方源码包

- `examples` 是官方 C++ 示例，依赖 `aimdk_msgs`、Ruckig 和 OpenCV 等库。官方构建配置使用 ARM64 OpenCV 路径。在当前 x86-64 容器里构建这个包前，需要核对 OpenCV 路径和依赖。[C++ 构建配置](../aimdk/src/examples/CMakeLists.txt)
- `ruckig` 是按关节速度、加速度等限制生成轨迹的 C++ 库。Python 示例 `motocontrol.py` 需要单独的 Python `ruckig` 模块，当前镜像尚未安装。[C++ 库构建配置](../aimdk/src/ruckig/CMakeLists.txt)
- `robotop` 提供状态、日志和通信诊断终端。它有单独的安装要求。[robotop 官方说明](../aimdk/src/robotop/README.md)
