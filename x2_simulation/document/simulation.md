# simulation

默认型号是 `x2_urdf_v1.4`，使用智元 X2 Ultra v1.4.0 本体和 OmniPicker 双夹爪。`x2_urdf_v1_3` 是之前的 v1.3.0 配置，`lx2501_3_t2d5` 是原厂仿真包里的配置。这套仿真的站立和行走继续沿用 T2.5 运控参数。[智元模型说明](https://x2-aimdk.agibot.com/zh-cn/latest/get_sdk/index.html)

## 1. 启动容器

在电脑的图形桌面终端，按 [Docker 指南](DOCKER.md#使用-nvidia-显卡启动)启动 `x2-sim`。如果容器已经开着，可以从现有的容器终端继续。

先在容器里执行 `ls /workspace`，确认能直接看到 `sim_mujoco`、`mc` 和 `aimdk`。如果只看到一层 `x2_simulation`，按 [Docker 挂载检查](DOCKER.md#检查项目目录)重新启动容器，再执行下面的仿真和运控命令。

## 2. 第一个终端启动 MuJoCo

在第一个**容器终端**选择一种场景启动。

**普通空场景**

```bash
cd /workspace/sim_mujoco/bin &&
ROS_LOCALHOST_ONLY=1 ./start_sim.sh -s
```

**realscence1 · 共享零售舱**，使用共享包 v0 的估算布局。X2 双夹爪机器人从主通道原点启动，按回车选择 `x2_urdf_v1.4`。

```bash
cd /workspace/sim_mujoco/bin &&
ROS_LOCALHOST_ONLY=1 ./start_sim.sh -s -w realscence1
```

**test1 · 原零售练习场**，包含收银台、货架和外围边框。旧参数 `-w retail` 也会进入 test1。

```bash
cd /workspace/sim_mujoco/bin &&
ROS_LOCALHOST_ONLY=1 ./start_sim.sh -s -w test1
```

菜单出现后，直接按 **回车**选默认的 `x2_urdf_v1.4`。等窗口打开，保留这个终端。窗口里可以用鼠标拖动视角、用滚轮缩放。如果界面显示仿真已暂停，按空格继续。

`ROS_LOCALHOST_ONLY=1` 是 ROS 2 Humble 的环境变量，让 ROS 话题和服务只在这台电脑上通信。仿真、运控和 Python 示例都用这个设置，仍然可以互相发现。它作用于 ROS 通信，MuJoCo 的窗口和显卡设置由 Docker 启动命令处理。[ROS 2 Humble 官方文档](https://repo.test.ros2.org/en/humble/Tutorials/Beginner-CLI-Tools/Configuring-ROS2-Environment.html#the-ros-localhost-only-variable)

## 3. 第二个终端启动运控

在电脑上**另开一个终端**，执行下面这条命令进入同一个容器：

```bash
docker exec -it -e ROS_LOCALHOST_ONLY=1 x2-sim bash
```

进容器后执行：

```bash
cd /workspace/mc/bin &&
unset AGIBOT_SOFTWARE_HOME &&
ROS_LOCALHOST_ONLY=1 ./em_run.sh -s
```

看到 `[SIM]` 后，按 **回车**选默认的 `x2_urdf_v1.4`。两边菜单要选同一个名称。保留运控终端，然后打开第三个终端来发控制指令。

## 4. 用 Python 跑站立示例

在电脑上开第三个终端，用上一步同一条 `docker exec` 命令进入容器。下面直接运行 AimDK 工作区中的两个 Python 文件。先确认能读回状态，再发送平衡站立，最后再查状态。

```bash
source /opt/ros/humble/setup.bash &&
source /workspace/aimdk/install/local_setup.bash &&
cd /workspace/aimdk/src/py_examples/py_examples &&
timeout 12s python3 get_mc_action.py
```

看到 `Mode name` 后，继续执行：

```bash
timeout 12s python3 set_mc_action.py SD
timeout 12s python3 get_mc_action.py
```

`SD` 是平衡站立。回读 `Mode name: STAND_DEFAULT` 和 `Mode status: 100` 表示运控已经进入站立模式。若第一条查询一直显示 `Service unavailable`，回到第二个终端确认运控还在运行，并确认三个终端都用了 `ROS_LOCALHOST_ONLY=1`。

如果提示找不到 `/workspace/aimdk/install/local_setup.bash`，先[检查项目挂载](DOCKER.md#检查项目目录)。确认 `aimdk` 直接位于 `/workspace` 下后，如果文件仍缺失，再按 [AimDK 构建步骤](aimdk.md#在容器里构建)编译。

## 5. 用 Python 跑夹爪示例

站立后，在第三个终端继续执行：

```bash
python3 /workspace/aimdk/src/py_examples/py_examples/simulation_claw.py
```

这个例程沿用 [hand_control.py](../aimdk/src/py_examples/py_examples/hand_control.py) 的 ROS 消息，向仿真专用话题发送指令。左右夹爪依次走 `0 → -0.65 → 0` 弧度，每步确认实际角度再继续。看 MuJoCo 窗口里的双夹爪，也可以看终端打印的角度。例程跑完会自动退出。

## 6. 用键盘遥控行走

等机器人在 MuJoCo 里站稳后，在**第三个容器终端**切换到行走模式。下面的命令沿用第 4 节已经加载好的 ROS 环境。

```bash
cd /workspace/aimdk/src/py_examples/py_examples &&
timeout 12s python3 set_mc_action.py LD &&
timeout 12s python3 get_mc_action.py
```

看到 `Mode name: LOCOMOTION_DEFAULT` 后，执行 [keyboard.py](../aimdk/src/py_examples/py_examples/keyboard.py)：

```bash
python3 keyboard.py
```

让键盘焦点留在运行例程的终端，用小写按键控制：

| 按键 | 操作 |
| --- | --- |
| `w` / `s` | 增加前进 / 后退速度 |
| `a` / `d` | 增加左移 / 右移速度 |
| `q` / `e` | 增加左转 / 右转速度 |
| 空格 | 把三个方向的速度都清零 |
| `Esc` | 退出键盘例程 |

每按一次方向键都会改变目标速度，松开后会继续用当前速度。结束时先按**空格**停下，再按 **`Esc`** 退出。

## 7. 重新加载和退出

改模型或 YAML 时，在电脑上保存，然后在容器里重启对应的程序。结束时，先在运控终端按 `Ctrl+C`，再在 MuJoCo 终端按 `Ctrl+C`。最后在打开容器的第一个终端输入 `exit`，即可关闭整个容器。

## 8. 打开零售练习场

场地按《场地指南-成都赛题3》里的主通道、货架端架和秤台照片做了简化。指南没有标注尺寸，仿真暂用 **7.2 × 5.4 米**的边框，入口宽 **1.6 米**。场内有两排货架、一座端架和一张台面高 **0.88 米**的收银台。机器人从主通道中央开始。

切换场景时，先在运控终端按 `Ctrl+C`，再在 MuJoCo 终端按 `Ctrl+C`。按第 2 节选对应的场景命令重启仿真。零售练习场回车选 `x2_urdf_v1.4`，然后按第 3 节启动运控并选同一型号。

要调整布局，在宿主机编辑 [scene_test1.xml](../sim_mujoco/configuration/robot/x2_urdf_v1.4/scene_test1.xml)，保存后重启仿真即可。移动整张收银台时，改 `retail_checkout` 这一行的 `pos="X Y Z"`。坐标单位是米，盒体的 `size` 是三个方向的半尺寸。

要在这个场景里运行虚拟雷达和 Nav2，见[建图与导航](navigation.md)。调整场地后，同时重启仿真和虚拟雷达桥接。场地布局变了也要重新建图。
