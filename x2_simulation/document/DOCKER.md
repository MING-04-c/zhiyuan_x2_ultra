# X2 仿真容器

## 首次构建

仿真、建图、Open3D 点云合并和导航共用一个镜像。首次安装或修改 Dockerfile 后，在宿主机执行以下命令。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
docker build -t lingxi-x2-ebv:latest .
```

## 启动容器

### 普通启动

在**电脑的普通终端**执行：

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation &&
./run_docker.sh
```

### 使用 NVIDIA 显卡启动

先在电脑上[安装并配置 NVIDIA Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/install-guide.html)。装好后，在 **Docker 外面**用临时容器测试，看到 `RTX 3050` 再继续。

```bash
docker run --rm --runtime=nvidia --gpus all lingxi-x2-ebv:latest nvidia-smi -L
```

在电脑的**图形桌面终端**执行下面整块命令。已有 `x2-sim` 在运行时，先按文末步骤退出旧容器。

```bash
docker run --rm -it --name x2-sim \
  --runtime=nvidia --gpus all \
  --network host --ipc host \
  -e NVIDIA_DRIVER_CAPABILITIES=compute,utility,graphics,display \
  -e DISPLAY -e QT_X11_NO_MITSHM=1 \
  -e XAUTHORITY=/tmp/x2-xauthority -e "XAUTHLOCALHOSTNAME=$(hostname)" \
  --mount type=bind,source=/home/robot/project/zhiyuan/main/x2_simulation,target=/workspace \
  -v "${XAUTHORITY:-$HOME/.Xauthority}:/tmp/x2-xauthority:ro" \
  -v /tmp/.X11-unix:/tmp/.X11-unix:ro \
  -v x2-sim-data:/agibot/data/var \
  lingxi-x2-ebv:latest bash
```

进入容器后执行 `glxinfo -B | grep 'OpenGL renderer'`。看到 `NVIDIA GeForce RTX 3050` 就可以用下方命令启动 MuJoCo。`llvmpipe` 表示当前仍在用 CPU 渲染。

### 检查项目目录

看到 `root@robotomen:/workspace#` 后，在**容器内**执行 `ls /workspace`。应直接看到 `sim_mujoco`、`mc` 和 `aimdk`。

如果看到的是一层 `x2_simulation`，说明宿主机的 `main` 被挂载到了 `/workspace`。这会让仿真和运控的 `cd` 命令报错，也会导致 `/workspace/aimdk/install/local_setup.bash` 找不到。先在原终端按 `Ctrl+C` 停止正在运行的运控和仿真，再在**宿主机终端**执行 `docker stop x2-sim`，然后用上面的启动命令创建容器。NVIDIA 命令使用了 `x2_simulation` 的绝对挂载路径。

### 另开一个容器终端

看到 `root@robotomen:/workspace#`，就已经进了容器。要再开一个容器终端，例如用来跑运控，在电脑上**另开一个普通终端**执行：

```bash
docker exec -it -e ROS_LOCALHOST_ONLY=1 x2-sim bash
```

## 容器内常用命令

下面的命令都在**进入容器后**执行。

```bash
pwd             # 看自己在哪个目录
ls              # 看目录里有哪些文件
cd /workspace   # 回到项目目录
```

### 第一个容器终端启动仿真

下面两种场景选一个。启动菜单按回车，默认选带 OmniPicker 双夹爪的 `x2_urdf_v1.4`。完整流程见 [仿真指南](simulation.md)。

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

要在零售场里跑虚拟雷达、建图和 Nav2，按[建图与导航](navigation.md#1-准备导航容器)启动对应节点。

### 第二个容器终端启动运控

等仿真窗口打开后，另开一个终端进入同一个容器。执行下面的命令，再选与仿真相同的型号。零售练习场选 `x2_urdf_v1.4`。

```bash
cd /workspace/mc/bin &&
unset AGIBOT_SOFTWARE_HOME &&
ROS_LOCALHOST_ONLY=1 ./em_run.sh -s
```

### 第三个容器终端查询运控状态

仿真和运控都启动后，在第三个容器终端执行下面的命令。

```bash
source /opt/ros/humble/setup.bash &&
source /workspace/aimdk/install/local_setup.bash &&
ros2 run py_examples get_mc_action
```

### 电脑上更新代码后

**在电脑上保存，回到现有容器就可以用新文件。** 电脑上的 `/home/robot/project/zhiyuan/main/x2_simulation` 和容器里的 `/workspace` 是同一个工作目录，所有子目录里的新增、修改和删除都会立即可见。

**例如改了 MuJoCo 的 YAML 或 XML。** 在电脑的 VS Code 里保存。回到正在跑 MuJoCo 的容器终端，按 `Ctrl+C` 停掉旧仿真，再用[同一个场景的启动命令](#第一个容器终端启动仿真)重启。零售练习场的命令带 `-w test1`。

- 改了 Python 例程逻辑，结束旧例程，再运行原来的 `ros2 run` 命令。
- 改了运控配置，结束旧运控，再运行 `./em_run.sh -s` 并选型号。
- 改了 ROS 消息、服务定义或 Python 命令入口，按 [AimDK 构建步骤](aimdk.md#在容器里构建)重新编译。

`find /workspace -type f -mmin -10` 只在你想查看最近改过哪些文件时使用。同步由目录挂载自动完成。

## 退出容器

如果终端里有程序正在运行，先按 **`Ctrl+C`** 停止，再输入 `exit` 并按回车。

- 退出 `docker exec` 打开的额外终端，容器继续运行。
- 退出启动容器时打开的第一个终端，整个容器关闭。项目文件和编译结果会保留，下次按上面的步骤启动。
