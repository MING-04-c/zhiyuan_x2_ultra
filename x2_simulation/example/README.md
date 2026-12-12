# AimDK 常用仿真例程

用官方 Python 例程查询运控模式、切换动作和发送速度。示例源码来自本机下载的 AimDK v1.1.0，当前仿真容器使用 x86_64，因此在容器中从源码构建 `aimdk_msgs` 和 `py_examples`。[智元 X2 仿真与例程](https://x2-aimdk.agibot.com/zh-cn/latest/sim_contents.html)

## 准备源码

在宿主机执行一次，将两个源码包放到 `aimdk/src/`。`cp -an` 保留这个工作区里已有的文件。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
sdk='/home/robot/project/zhiyuan/智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts'
mkdir -p aimdk/src
cp -an -- aimdk_msgs "$sdk/src/py_examples" aimdk/src/
```

后续在宿主机编辑 `aimdk/src/py_examples/py_examples/` 下的 Python 文件。需要改示例使用的消息定义时，编辑 `aimdk/src/aimdk_msgs/interface/` 下的对应文件。

## 在容器里构建

先按 [Docker 指南](../document/DOCKER.md#启动容器)启动 `x2-sim`。在宿主机另开一个终端，以自己的 UID 和 GID 进入容器，生成的构建文件就能直接在宿主机编辑和清理。

```bash
docker exec -it --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -w /workspace/aimdk x2-sim bash
```

在这个容器终端执行。`pwd` 应显示 `/workspace/aimdk`。如果提示目录不存在，先回宿主机完成[准备源码](#准备源码)。`--base-paths src` 将构建范围限定在 AimDK 的源码目录。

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

源码可在宿主机查看。[官方 Python 示例包入口](<../../../智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts/src/py_examples/setup.py>)、[官方 C++ 示例包构建入口](<../../../智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts/src/examples/CMakeLists.txt>)
