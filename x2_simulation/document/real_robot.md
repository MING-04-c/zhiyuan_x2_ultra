# 灵犀 X2 Ultra 真机键盘控制与建图

本指南使用电脑上的 `x2-sim` 容器运行 AimDK 和 Spark FAST-LIO。电脑通过网线读取真机传感器，并用键盘例程控制行走。采集结果保存在 `agibot_ws/maps/`，容器退出后仍保留。

## 1. 验证有线连接和真机状态

把网线插到机器人背部的二次开发网口。当前电脑使用 `eno1`，有线配置 `agibot-x2` 已设置为 `10.0.1.2/24`。在**宿主机终端**检查。

```bash
ip route get 10.0.1.41
ping -c 4 10.0.1.41
```

路由应显示 `dev eno1 src 10.0.1.2`。如果网线已插好而有线配置还未启用，可以执行 `nmcli connection up agibot-x2`。旗舰版开发计算单元的默认地址是 `10.0.1.41`。 [智元有线连接说明](https://x2-aimdk.agibot.com/zh-cn/latest/quick_start/prerequisites.html#网络连接)

先退出仍在运行的 MuJoCo、仿真运控、导航速度桥接和其他键盘节点。需要新开带 NVIDIA GPU 的容器时，在**宿主机图形桌面终端**执行：

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation &&
X2_USE_NVIDIA=1 ./run_docker.sh
```

已有容器时，可先在宿主机执行 `docker exec x2-sim glxinfo -B | grep 'OpenGL renderer'`。如果显示 NVIDIA 显卡，继续用现有容器即可。如果需要重建容器，等机器人停稳、建图结束并保存 PCD 后，再退出旧容器。显卡加速 RViz 的 OpenGL 渲染。本仓库的 Spark FAST-LIO 用 CPU 计算配准，GPU 启动选项不会改变建图算法。 [Docker 和 NVIDIA 启动说明](DOCKER.md#使用-nvidia-显卡启动)

下文每次新开容器终端，都在**宿主机的新终端**执行：

```bash
docker exec -it \
  -e ROS_DOMAIN_ID=0 -e ROS_LOCALHOST_ONLY=0 \
  -e RMW_IMPLEMENTATION=rmw_fastrtps_cpp \
  -w /workspace x2-sim bash
```

上面的命令显式设置了本机有线联调验证过的 ROS 2 环境。键盘、传感器、建图、查询和 RViz 终端都用同一套配置。更换机器人后，`ROS_DOMAIN_ID` 以机器人实际配置为准。

在**终端 A（键盘）**加载 AimDK，再查询一次运控状态。

```bash
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
timeout 10s ros2 run py_examples get_mc_action
```

读取到 `Mode name: STAND_DEFAULT` 和 `Mode status: 100` 时，继续目视确认机器人已站稳、双脚着地。如果程序循环打印 `Service unavailable`，先检查运控服务能否发现。

```bash
ros2 service list --no-daemon --spin-time 5 | grep -E 'GetMcAction|SetMcInputSource'
```

## 2. 先做一次低速键盘测试

清空机器人周围场地，安排一人操作键盘、一人在现场按机器人使用指南做好停机准备。保持电脑网线有余量，沿场地边缘理线，避免网线进入机器人脚下。机器人已稳定站立时，官方 AimDK v1.1.0 说明走跑和稳定站立会自动切换。 [官方 Python 例程](https://x2-aimdk.agibot.com/zh-cn/latest/example/Python.html)

回到**终端 A**启动 [键盘示例](../aimdk/src/py_examples/py_examples/keyboard.py)。

```bash
ros2 run py_examples keyboard
```

程序启动后应提示输入源已注册或启用。保持终端焦点，用小写键点按。首次只点按一次 `w`，确认能低速前进后立即按空格停车。

| 按键 | 操作 |
| --- | --- |
| `w` / `s` | 增加前进 / 后退速度 |
| `a` / `d` | 增加左移 / 右移速度 |
| `q` / `e` | 增加左转 / 右转速度 |
| 空格 | 把前进、横移和转向速度清零 |
| `Esc` | 结束键盘程序。先按空格并确认停稳 |

**松键后程序会继续发送当前速度。** 每次平移按键变化量为 `0.2 m/s`，转向为 `0.1 rad/s`。避免长按导致速度叠加。若注册输入源超时，先退出程序并检查 `SetMcInputSource` 服务。若注册成功但机器人不动，保持停车，先查询运控状态和当前输入源，按现场流程处理控制权。

```bash
timeout 10s ros2 run py_examples get_mc_action
timeout 10s ros2 run py_examples get_current_input_source
```

完成这次短距离测试后，先按空格停车，再按 `Esc`。保留终端 A，等建图初始化后再启动键盘。

## 3. 启动真机传感器和建图

**选一种启动方式。** 用一键脚本时，它会在整个采集期间保持点云和 IMU 校正进程运行，结束时统一关闭。下文的手动终端 B、C、D 是另一种启动方式。两种方式都要持续校正每一帧，`IMU Initial Done` 表示 FAST-LIO 完成启动初始化。

### 一键采集与 40 秒漂移诊断

在 Docker 里执行以下命令，省略目录名可按时间新建采集目录。

```bash
/workspace/document/real_mapping.py map
```

等 RViz 出现配准点云，在同一容器的新终端执行。脚本默认匹配一键入口的 `/x2_real/*` 话题。

```bash
source /opt/ros/humble/setup.bash
export ROS_DOMAIN_ID=0 ROS_LOCALHOST_ONLY=0 RMW_IMPLEMENTATION=rmw_fastrtps_cpp
python3 /workspace/document/check_lio.py
```

从“开始录包”起记下静止、转身、直行、停稳的实际时间。录制约 40 秒自动结束，建图仍在运行。诊断目录 `agibot_ws/maps/diag-*` 下的 `graph.txt` 记录发布者、QoS 和参数，`bag/` 保留原始包，`timing-*/` 存放分话题 CSV。传入已有的 `bag/` 路径可以重复离线分析，结果另存新目录。

先核对五路计数和发布者。检查原始时间是否为纳秒、是否与帧头同一时钟，再看修正点云的 `tail_gap_ms`（保留点最晚值减尾值）和 `filter_loss_ms`（整帧最晚值减保留点最晚值）。脚本按当前 E1R 的 2.5 m 盲区、1.5 m 人员过滤范围和预处理步长 1 估算。出现 `yaw_fallback=1` 时 C++ 会改用角度估时，脚本跳过该帧过滤后时间比较。结合 `imu_bracketed`、`max_imu_gap_ms` 和里程计 CSV 检查停稳时漂移，避免只凭 100 ms 警告修改参数。

### 手动分终端采集

让机器人保持站稳。以下实测真机发布的雷达点云和雷达 IMU 话题均带 `sensor`。先各读一帧头部确认数据，`timeout` 到时会自动退出。

```bash
timeout 8s ros2 topic echo /aima/hal/sensor/lidar_chest_front/lidar_pointcloud \
  --qos-profile sensor_data --once --field header
timeout 8s ros2 topic echo /aima/hal/sensor/lidar_chest_front/imu \
  --qos-profile sensor_data --once --field header
```

在**终端 B（点云校正）**运行：

```bash
source /opt/ros/humble/setup.bash
python3 /workspace/agibot_ws/src/py_examples/py_examples/pcl_rectifier.py
```

在**终端 C（IMU 校正）**运行：

```bash
source /opt/ros/humble/setup.bash
python3 /workspace/agibot_ws/src/py_examples/py_examples/imu_rectifier.py
```

这两个脚本直接使用源码，输出 `/lidar/points_rectified` 和 `/imu/rectified`。如果另一台真机把雷达 IMU 发布到 `/aima/hal/lidar_chest_front/imu`，给终端 C 的命令追加 `--ros-args -r /aima/hal/sensor/lidar_chest_front/imu:=/aima/hal/lidar_chest_front/imu`。以实际话题为准。

在**终端 D（建图）**加载项目已构建的 Spark FAST-LIO，每轮用一个新目录。示例用 `x2-real-01`。如果目录已存在，换一个名字再创建，避免混入旧分片。

```bash
source /opt/ros/humble/setup.bash
source /workspace/agibot_ws/install/sim_navigation/local_setup.bash
ros2 pkg prefix spark_fast_lio

map_dir=/workspace/agibot_ws/maps/x2-real-01
mkdir "$map_dir" &&
ros2 run spark_fast_lio spark_lio_mapping --ros-args \
  --params-file /workspace/agibot_ws/src/spark-fast-lio/spark_fast_lio/config/robosense-e1r.yaml \
  -r __ns:=/x2_real \
  -r lidar:=/lidar/points_rectified -r imu:=/imu/rectified \
  -p common.map_frame:=x2_real_map \
  -p common.lidar_frame:=lidar_chest_front \
  -p common.imu_frame:=lidar_imu_chest_front \
  -p common.base_frame:=lidar_chest_front \
  -p common.visualization_frame:=base \
  -p gravity_alignment.enable_gravity_alignment:=false \
  -p preprocess.timestamp_unit:=0 \
  -p "pcd_save.directory:=$map_dir"
```

如果找不到 `spark_fast_lio`，先按[仓库的构建步骤](navigation.md#已经打开了-x2-sim)构建工作区。只执行构建命令即可。

这条建图命令沿用仓库的 E1R 外参。点云校正脚本已把每点相对时间转换成秒，因此在启动时指定 `preprocess.timestamp_unit:=0`。建图输出用独立的 `x2_real_map` 帧保存，不需要给这轮三维采集另外发布 `map → odom`。

等终端出现 `IMU Initial Done`，确认 `/x2_real/cloud_registered` 有消息后，再开始走动采图。在另一个已加载 ROS 的容器终端可用以下命令只看头部。

```bash
timeout 8s ros2 topic echo /x2_real/cloud_registered sensor_msgs/msg/PointCloud2 \
  --qos-profile sensor_data --once --field header
```

### 在 RViz 查看配准点云

按本文的 `/x2_real` 命令启动 FAST-LIO 后，在**宿主机终端**执行下面一条。配置会自动加载 `x2_real_map`、最近 30 秒的配准点云和轨迹。

```bash
docker exec -it -e ROS_DOMAIN_ID=0 -e ROS_LOCALHOST_ONLY=0 \
  -e RMW_IMPLEMENTATION=rmw_fastrtps_cpp x2-sim \
  bash -c 'source /opt/ros/humble/setup.bash && exec rviz2 -d /workspace/document/real_robot_mapping.rviz'
```

如果使用了不同的建图启动命令，按第 1 节的命令进入同一个容器，在**准备启动 RViz 的这个终端**先运行上面的点云检查。收到一帧后，记下实际的 `frame_id`，再在同一个终端运行 `rviz2`。如果 RViz 已经从其他终端启动，先关闭旧窗口。

1. 在 **Global Options → Fixed Frame** 选择刚才收到的 `frame_id`。按本文的建图命令启动时应为 `x2_real_map`。
2. 点击 **Add → By topic**，在 `/x2_real/cloud_registered` 下选择 **PointCloud2**。展开其 **Topic** 属性，将 **Reliability Policy** 设为 **Best Effort**，**Durability Policy** 设为 **Volatile**。
3. 点云可见后，可添加 **Path** 并选择 `/x2_real/path`。查看配准点云本身只需要上一项。 [ROS 2 Humble 的 RViz 使用说明](https://repo.test.ros2.org/en/humble/Tutorials/Intermediate/RViz/RViz-User-Guide/RViz-User-Guide.html)

如果查询命令超时，先用下列命令查实际的配准点云话题。使用课程自带的 `mapping_agibot.launch.yaml` 时，默认话题是 `/rrghusky/cloud_registered`，查询和 RViz 都要选择实际话题。

```bash
ros2 topic list --no-daemon --spin-time 5 | grep -E '/cloud_registered$'
```

如果实际话题也收不到消息，先在建图终端确认是否出现 `IMU Initial Done`，再分别检查 `/lidar/points_rectified` 和 `/imu/rectified`。如果命令行能收到而 RViz 仍然空白，展开 **PointCloud2 → Status**。若提示坐标变换错误，核对 **Fixed Frame** 是否与消息头完全一致。若提示未收到消息，核对话题和 QoS，以及 RViz 是否从同一个查询终端启动。

## 4. 采集和保存地图

1. 回到终端 A，再次运行 `ros2 run py_examples keyboard`。从几何特征清楚的地方起步，慢走、慢转，优先扫到墙面、货架和通道。现场人员留意网线和走动空间。
2. 若 RViz 出现明显重影或 FAST-LIO 反复报告匹配失败，先按空格停稳，检查校正话题和点云对齐情况。
3. 采完在终端 A 按**空格**并确认停稳，然后按 `Esc`。回终端 D 按 `Ctrl+C` 正常结束建图。最后停止终端 B、C。
4. 在终端 D 检查分片并合并。该终端沿用启动建图时设置的 `map_dir`。

```bash
ls -lh "$map_dir"/scans_*.pcd
python3 /workspace/agibot_ws/merge_pcd.py "$map_dir"
ls -lh "$map_dir/map_merged.pcd"
```

`map_merged.pcd` 是这轮的三维地图。默认每 50 帧写一个分片。这里生成的地图可供后续点云定位使用。确认三维地图的墙面与现场一致后，在容器里用一键脚本投影成二维栅格：

```bash
/workspace/document/real_mapping.py project x2-real-01
```

脚本复用[课程的 OctoMap 和 Nav2 保存流程](../agibot_ws/README.md#8-生成-nav2-二维地图)，在仅本机可见的独立 ROS 域里运行。输出 `projected_map.pgm` 和 `projected_map.yaml`。要在一键建图完成后自动投影，启动时使用 `real_mapping.py map 新目录名 --2d`。对于还在排查漂移的地图，用 `project 地图目录名 --preview` 单独生成预览。

课程图里的 `map → odom` 静态变换用于课程启动文件默认的 `odom` 建图坐标。本文三维建图使用 `x2_real_map`。离线投影时，PCD 发布和 OctoMap 均使用 `map` 坐标，因此这条投影命令无需给真机 ROS 图额外发布 `map → odom`。

### 地图拉成长线时，先重采一小段

检查旧的 `x2-real-01` 时，前期点云集中在起点附近，末尾分片的点云中心已偏到离原点数公里的位置。这说明偏差已经写进 FAST-LIO 的分片，重新合并这些分片仍会把偏离的点写入地图。保留旧目录用于排查，下一轮用独立目录。

1. 确认机器人停稳。结束旧的 FAST-LIO 和旧 RViz，保留正在正常取数的雷达、IMU 校正节点。
2. 按第 3 节重启 FAST-LIO，把 `map_dir` 改成一个未使用的名字，例如 `/workspace/agibot_ws/maps/x2-real-retry-01`。在第 3 节的 RViz 配置中看配准点云与轨迹。
3. 等 `IMU Initial Done` 后先静止观察约 10 秒。检查墙边和货架是否叠在一起，并在另一个已加载 ROS 环境的终端查看定位值：

```bash
ros2 topic echo /x2_real/odometry --field pose.pose.position
```

4. 静止时轨迹稳定，再沿空旷处直走约 1 米，按空格停下。按现场情况选一段能看到墙角或立柱的路线，留出网线安全余量。先保存并检查这段地图，再扩大范围。
5. 若现实中停住后轨迹仍持续前移，或者短距离走动后墙面出现重影、视角突然翻转，停止这轮采集并保留 FAST-LIO 日志。优先核对雷达与 IMU 的时间戳、固定姿态下的点云方向，以及配置的外参是否适配这台真机。

## 5. 为什么 Wi-Fi 能 ping 却读不到运控

现场记录中，电脑连到机器人热点 `X220026C2Z0156` 时拿到 `192.168.88.174`。后来电脑切回 `CQU_WiFi`，此时去 `192.168.88.88` 的流量走了电脑的 `Meta` 虚拟接口。切换回来后，可以在宿主机用以下命令确认当前路径。

```bash
nmcli -t -f NAME,DEVICE connection show --active
ip route get 192.168.88.88
```

连机器人 AP 时，路由应显示 `dev wlp0s20f3`，源地址通常是电脑的 `192.168.88.x`。ping 只验证 IP 可达。`get_mc_action` 还依赖 ROS 2 DDS 找到 `/aimdk_5Fmsgs/srv/GetMcAction` 服务。热点下这个服务为何不可见，现场尚未单独验证。智元把无线热点用于 SSH 调试。电脑运行 AimDK 的跨机建图和控制按官方说明走有线。 [智元网络连接说明](https://x2-aimdk.agibot.com/zh-cn/latest/quick_start/prerequisites.html#网络连接)

## 本机验证记录

- 有线 `10.0.1.2 → 10.0.1.41` ping 成功，AimDK 读取到 `STAND_DEFAULT` 和状态 `100`。
- 已读取真机雷达点云和雷达 IMU。短时静态采集完成 FAST-LIO 初始化，写出了 PCD 分片并成功合并。
- 键盘行走、移动建图和最终地图覆盖范围需由现场操作人员验证。

### 真机建图告警和双窗口预览

在 Docker 桌面终端运行。省略地图目录名时自动使用时间命名。

```bash
python3 /workspace/document/real_mapping.py map --2d
```

采集时 RViz 显示三维建图。启动终端每 5 秒报告距各话题上次有效接收的秒数、里程计坐标和相对首次位置的高度变化。传感器检查、FAST-LIO 初始化和采集阶段都会显示节点告警。同类告警每 3 秒最多打印一次，完整节点日志保存在本轮地图目录。

IMU 超过 0.5 秒、其他话题超过 1.5 秒没有有效更新时提示。时间戳回退、IMU 帧间隔超过 0.2 秒、其他帧间隔超过 1 秒也会提示。监测端未及时收到消息有多种可能，不能单凭提示判断网络丢包。平地高度变化超过 0.5 米或一秒内相邻位姿跳变超过 2 米时请检查轨迹。这些提示不会控制机器人或自动停止建图。

停稳后按 Ctrl+C 结束采集。合并 PCD 和 OctoMap 投影成功后自动打开两个窗口。复看已有地图可运行以下命令，去掉 --2d 则只看三维点云。

```bash
python3 /workspace/document/real_mapping.py view retail-04-navfix --2d
```
