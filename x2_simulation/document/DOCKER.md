# X2 仿真容器

## 启动容器

### 普通启动

在**电脑的普通终端**执行：

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
./run_docker.sh
```

### 使用 NVIDIA 显卡启动

先在电脑上[安装并配置 NVIDIA Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/install-guide.html)。装好后，在 **Docker 外面**用临时容器测试，看到 `RTX 3050` 再继续。

```bash
docker run --rm --runtime=nvidia --gpus all lingxi-x2-ebv:v1.0 nvidia-smi -L
```

在电脑的**图形桌面终端**执行下面整块命令。已有 `x2-sim` 在运行时，先按文末步骤退出旧容器。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation &&
docker run --rm -it --name x2-sim \
  --runtime=nvidia --gpus all \
  --network host --ipc host \
  -e NVIDIA_DRIVER_CAPABILITIES=compute,utility,graphics,display \
  -e DISPLAY -e QT_X11_NO_MITSHM=1 \
  -e XAUTHORITY=/tmp/x2-xauthority -e "XAUTHLOCALHOSTNAME=$(hostname)" \
  -v "$PWD:/workspace" \
  -v "${XAUTHORITY:-$HOME/.Xauthority}:/tmp/x2-xauthority:ro" \
  -v /tmp/.X11-unix:/tmp/.X11-unix:ro \
  -v x2-sim-data:/agibot/data/var \
  lingxi-x2-ebv:v1.0 bash
```

进入容器后执行 `glxinfo -B | grep 'OpenGL renderer'`。看到 `NVIDIA GeForce RTX 3050` 就可以用下方命令启动 MuJoCo。`llvmpipe` 表示当前仍在用 CPU 渲染。

### 另开一个容器终端

看到 `root@robotomen:/workspace#`，就已经进了容器。要再开一个容器终端，例如用来跑运控，在电脑上**另开一个普通终端**执行：

```bash
docker exec -it x2-sim bash
```

## 容器内常用命令

下面的命令都在**进入容器后**执行。

```bash
pwd             # 看自己在哪个目录
ls              # 看目录里有哪些文件
cd /workspace   # 回到项目目录
```

**启动仿真**。菜单出现后按回车，默认选 v1.4.0 OmniPicker 的 `x2_urdf_v1.4`。原来的模型还可以在菜单里选择。完整流程和 Python 示例见 [simulation](simulation.md)。

```bash
cd /workspace/sim_mujoco/bin
./start_sim.sh -s
```

**启动运控**。等仿真窗口打开后，在第二个容器终端执行，再选与仿真相同的名称。

```bash
cd /workspace/mc/bin
unset AGIBOT_SOFTWARE_HOME
./em_run.sh -s
```

**查询运控状态**。仿真和运控都启动后，在第三个容器终端执行。

```bash
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
ros2 run py_examples get_mc_action
```

### 电脑上更新代码后

**在电脑上保存，回到现有容器就可以用新文件。** 电脑上的 `/home/robot/project/zhiyuan/main/x2_simulation` 和容器里的 `/workspace` 是同一个工作目录，所有子目录里的新增、修改和删除都会立即可见。

**例如改了 MuJoCo 的 YAML 或 XML。** 在电脑的 VS Code 里保存。回到正在跑 MuJoCo 的容器终端，按 `Ctrl+C` 停掉旧仿真，然后运行：

```bash
cd /workspace/sim_mujoco/bin
./start_sim.sh -s
```

启动时选回你要用的模型，MuJoCo 就会读取保存后的配置。

- 改了 Python 例程逻辑，结束旧例程，再运行原来的 `ros2 run` 命令。
- 改了运控配置，结束旧运控，再运行 `./em_run.sh -s` 并选型号。
- 改了 ROS 消息、服务定义或 Python 命令入口，按 [AimDK 构建步骤](../example/README.md#在容器里构建)重新编译。

`find /workspace -type f -mmin -10` 只在你想查看最近改过哪些文件时使用。同步由目录挂载自动完成。

## 退出容器

如果终端里有程序正在运行，先按 **`Ctrl+C`** 停止，再输入 `exit` 并按回车。

- 退出 `docker exec` 打开的额外终端，容器继续运行。
- 退出启动容器时打开的第一个终端，整个容器关闭。项目文件和编译结果会保留，下次按上面的步骤启动。
