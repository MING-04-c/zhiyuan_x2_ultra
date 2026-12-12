# X2 仿真文档与排查

| 想查什么 | 从这里开始 |
| --- | --- |
| 怎么启动容器、在容器里运行命令和退出 | [Docker 指南](../DOCKER.md) |
| 怎么构建和运行 Python 示例 | [AimDK 常用仿真例程](../example/README.md) |
| 智元离线文档和接口总览 | [离线中文文档首页](<../../../智元/02_官方资料/示例代码/aimdk-sdk-v1_1_0-aimdk-aarch64-faf4c945-artifacts (1)/aimdk-aarch64-faf4c945-artifacts/docs/cn/_build/html/zh-cn/dev/index.html>) |
| MuJoCo、运控、AimDK 的部署顺序 | [智元 X2 MuJoCo 运控仿真](https://x2-aimdk.agibot.com/zh-cn/latest/sim_contents.html) |
| ROS 接口、消息和服务 | [智元接口文档](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/index.html) |
| 模型 / 运控配置 | [MuJoCo 默认配置](../sim_mujoco/configuration/robot/lx2501_3_t2d5/simulator/default.yaml)、[MC 仿真配置](../mc/bin/mc_param/src/robot/lx2501_3_t2d5/mc_sim.yaml) |

## 常见问题

### 找不到 Dockerfile 或镜像

在宿主机进入包含 `Dockerfile` 的目录，检查文件和镜像标签。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
ls -l Dockerfile run_docker.sh
docker image ls lingxi-x2-ebv
```

镜像列表里没有 `v1.0` 时，执行 `docker build -t lingxi-x2-ebv:v1.0 .`。末尾的 `.` 指当前目录。

### 容器名称冲突或进不了容器

先在宿主机执行 `docker ps -a --filter name=x2-sim`。如果 `x2-sim` 还在运行，用 `docker exec -it x2-sim bash` 另开终端。如果它已经随主终端退出而清理，用 `./run_docker.sh` 重新启动。

### MuJoCo 窗口没有打开

在宿主机图形桌面新开终端执行 `echo "$DISPLAY"`。它应显示类似 `:1` 的值。再用下面的命令检查容器能否连接显示服务。

```bash
docker exec x2-sim glxinfo -B
```

`OpenGL renderer` 显示 `llvmpipe` 时，容器在用 CPU 软件渲染。容器启动时会读取宿主机的 `DISPLAY` 和 `XAUTHORITY`，切换桌面会话后请从当前图形终端重启容器。

### 找不到 `py_examples` 或例程查不到运控状态

进入容器后，先检查 ROS 环境、例程和运控接口。

```bash
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
ros2 pkg executables py_examples
printf 'RMW_IMPLEMENTATION=%s\nROS_DOMAIN_ID=%s\n' \
  "${RMW_IMPLEMENTATION:-未设置}" "${ROS_DOMAIN_ID:-0}"
ros2 service list -t | grep -F /aimdk_5Fmsgs/srv/GetMcAction
```

- 如果 `install/local_setup.bash` 不存在，先完成[例程构建](../example/README.md#在容器里构建)。
- 如果没有找到 `GetMcAction` 服务，检查 MuJoCo 和 `mc` 的启动终端。两边应使用相同型号，运控应显示 `[SIM]`。确认各终端使用同一个 ROS 域，`RMW_IMPLEMENTATION` 为 `rmw_fastrtps_cpp`。[智元通信验证与排查](https://x2-aimdk.agibot.com/zh-cn/latest/sim_contents.html)
