# 灵犀 X2 Ultra 真机建图、NDT 定位与 Nav2 导航

日常手柄采集、回环和二维出图见[真机建图与二维投影](mapping.md)。

[手柄现场测试单与自动诊断](field_test.md) · [地图后处理与标注](#map-deal) · [定位和导航](#real-nav)

本指南使用电脑上的 `x2-sim` 容器运行 AimDK 和 Spark FAST-LIO。电脑通过网线读取真机传感器，采集时使用原厂手柄，键盘例程可跳过。已有地图直接看[一键定位和导航](#real-nav)。采集结果保存在 `agibot_ws/maps/`，容器退出后仍保留。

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

## 2. 可选的低速键盘测试（使用手柄请跳过）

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
/workspace/test/real_robot/real_mapping.py map --2d
```

采集时 RViz 显示三维建图。启动终端每 5 秒显示最近 5 秒的校正雷达、IMU 和里程计接收频率，以及最新一帧的预过滤点数、时间差和位姿。预过滤点数按 1 米近距和 1 米人员区域参数估算。雷达帧末相对 IMU 滞后取最新 IMU 时间戳减去点云帧头与最大逐点相对时间之和，正数表示雷达较晚到达监测端或传感器时钟存在偏差。

以下阈值用于现场排查。同类告警每 3 秒最多打印一次。告警只提示操作员，手柄负责运动和停车。

- 校正雷达低于 8 Hz、帧末与 IMU 相差超过 250 ms、预过滤后少于 500 点或低于最近 20 帧中位数的 25%。
- IMU 或里程计超过 0.5 秒无更新，其他话题超过 1.5 秒无更新。另检查时间戳回退和帧间隔。
- 相对初始高度变化超过 0.5 米、相邻位姿相差超过 2 米或估计速度超过 1.5 米/秒。

若有线连接只有 100 Mbps，可单独做一次减少重复订阅的对照。原厂手柄保持静止，等 RViz 稳定后观察 180 秒，按 Ctrl+C 保存。

```bash
python3 /workspace/test/real_robot/real_mapping.py map --single-source
```

此模式保留点云和 IMU 校正、FAST-LIO 与 RViz。监测端不再直接订阅两路真机原始数据，启动检查只验证校正输出。原始空帧看 lidar.log，监测端接收空档不一定代表 FAST-LIO 同样漏收。对照期间不要并行运行录包、raw 或额外的话题订阅。此选项不切换网卡速率，不修改内核。正式导出时可同时加 `--2d`。

以下录包操作用于默认模式。等 RViz 出现配准点云，在同一容器的新终端执行。脚本默认匹配一键入口的 `/x2_real/*` 话题。

```bash
source /opt/ros/humble/setup.bash
export ROS_DOMAIN_ID=0 ROS_LOCALHOST_ONLY=0 RMW_IMPLEMENTATION=rmw_fastrtps_cpp
python3 /workspace/test/real_robot/check_lio.py
```

从“开始录包”起记下静止、转身、直行、停稳的实际时间。录制约 40 秒自动结束，建图仍在运行。诊断目录 `agibot_ws/maps/diag-*` 下的 `graph.txt` 记录发布者、QoS 和参数，`bag/` 保留原始包，`timing-*/` 存放分话题 CSV。传入已有的 `bag/` 路径可以重复离线分析，结果另存新目录。

先核对五路计数和发布者。检查原始时间是否为纳秒、是否与帧头同一时钟，再看修正点云的 `tail_gap_ms`（保留点最晚值减尾值）和 `filter_loss_ms`（整帧最晚值减保留点最晚值）。脚本优先读取录包旁 graph.txt 中的过滤参数，缺失时按当前真机配置估算。出现 `yaw_fallback=1` 时 C++ 会改用角度估时，脚本跳过该帧过滤后时间比较。结合 `imu_bracketed`、`max_imu_gap_ms` 和里程计 CSV 检查停稳时漂移，避免只凭 100 ms 警告修改参数。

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
  -p preprocess.blind:=1.0 -p preprocess.blind_for_human_pilots:=1.0 \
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
  bash -c 'source /opt/ros/humble/setup.bash && exec rviz2 -d /workspace/test/real_robot/config/real_robot_mapping.rviz'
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

使用手柄时，在原地检查轨迹后再缓慢采集。停稳后在一键脚本终端按 Ctrl+C，等待合并和投影结束。若选用手动分终端流程，跳过键盘相关步骤，从终端 D 结束建图并合并。

以下为手动键盘流程。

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
/workspace/test/real_robot/real_mapping.py project x2-real-01
```

脚本复用[课程的 OctoMap 和 Nav2 保存流程](../agibot_ws/README.md#8-生成-nav2-二维地图)，在仅本机可见的独立 ROS 域里运行。输出 `projected_map.pgm` 和 `projected_map.yaml`。要在一键建图完成后自动投影，启动时使用 `real_mapping.py map 新目录名 --2d`。对于还在排查漂移的地图，用 `project 地图目录名 --preview` 单独生成预览。

课程图里的 `map → odom` 静态变换用于课程启动文件默认的 `odom` 建图坐标。本文三维建图使用 `x2_real_map`。离线投影时，PCD 发布和 OctoMap 均使用 `map` 坐标，因此这条投影命令无需给真机 ROS 图额外发布 `map → odom`。

### 区分雷达配准与 IMU 预测

修复后的 Spark FAST-LIO 在建图命名空间下分别发布两路 Odometry。真机和仿真共用这个节点。

- `/x2_real/odometry` 随雷达配准输出，时间取扫描结束时刻。建图 TF 只随此话题发布。正常频率接近有效配准频率，比较新旧报告时不要用旧版混合输出的约 200 Hz 作为目标。
- `/x2_real/odometry_predicted` 是 IMU 预积分预测，供高频诊断。它不发布 TF，也不能直接替代 Nav2 需要的底盘里程计。
- 两路分别拒绝重复和倒退的输出时间戳，保留原始采样时间。若传感器时钟重置且持续出现 `Skipping non-increasing`，先核对时钟，再重启本轮建图。检查原始消息间隔和 FAST-LIO 日志，不能仅靠输出时间递增判定定位准确。

若需要复测，在宿主机 `x2_simulation` 目录执行下面的断网回放。使用含校正点云和 IMU 的实录包，只读挂载项目，不写地图。

```bash
docker run --rm --network none -v "$PWD:/workspace:ro" -w /workspace lingxi-x2-ebv:latest bash -c '
source /opt/ros/humble/setup.bash
source agibot_ws/install/sim_navigation/local_setup.bash
python3 -B test/tests/test_lio_timestamps.py agibot_ws/maps/field-20261216-072446-still/diag/bag'
```

### 地图拉成长线时，先重采一小段

检查旧的 `x2-real-01` 时，前期点云集中在起点附近，末尾分片的点云中心已偏到离原点数公里的位置。这说明偏差已经写进 FAST-LIO 的分片，重新合并这些分片仍会把偏离的点写入地图。保留旧目录用于排查，下一轮用独立目录。

1. 确认机器人停稳。结束旧的 FAST-LIO 和旧 RViz，保留正在正常取数的雷达、IMU 校正节点。
2. 按第 3 节重启 FAST-LIO，把 `map_dir` 改成一个未使用的名字，例如 `/workspace/agibot_ws/maps/x2-real-retry-01`。在第 3 节的 RViz 配置中看配准点云与轨迹。
3. 等 `IMU Initial Done` 后先静止观察约 10 秒。检查墙边和货架是否叠在一起，并在另一个已加载 ROS 环境的终端查看定位值：

```bash
ros2 topic echo /x2_real/odometry --field pose.pose.position
```

4. 静止时轨迹稳定，再沿空旷处直走约 1 米，用手柄停稳。按现场情况选一段能看到墙角或立柱的路线，留出网线安全余量。先保存并检查这段地图，再扩大范围。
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

<a id="map-deal"></a>
## 地图后处理和区域标注

在图形 Docker 容器里操作。地图存放在 `/workspace/agibot_ws/maps`，工具按目录名读取。运行 `list` 可以看已有地图、栅格尺寸、分辨率和版本来源。

```bash
cd /workspace/agibot_ws/src/map_deal
python3 map_deal.py list
```

### 清理点云并重新投影

`x2-real-0-clean` 已生成，可以直接进入标注。以下命令示范如何从原始地图另存第二版。

```bash
python3 map_deal.py clean x2-real-0 -o x2-real-0-clean-v2
python3 /workspace/test/real_robot/real_mapping.py view x2-real-0-clean --2d
```

省略 `-o` 时自动加 `-clean`。同名输出会被拒绝。默认删除非有限点、Z 低于 −2 m 的点，以及 12 cm 半径内少于 3 个其他邻点的点。可用 `--min-z`、`--radius`、`--neighbors` 调整。Z 使用建图坐标，换楼层或有坡道时先核对高度。

工具复用 OctoMap，按 −0.65 至 0.50 m 高度范围生成 5 cm 栅格。若有原始二维图，会按世界坐标对齐，原障碍和未知格禁止直接变成空闲。对空闲掩膜做 3×3 开运算，把细射线退回未知。对照 `preview.png` 和 `processing.json` 检查门口、细杆、玻璃边缘。过滤可能移除稀疏实物，重复的反射和漂移重影可能保留。若墙线明显错位，先复核采集和配准。

### 画玻璃、通行区和禁行区

```bash
cd /workspace/agibot_ws/src/map_deal
python3 map_deal.py edit x2-real-0-clean -o x2-real-0-nav
```

用英文输入法按小写字母。先选类型，左键依次点顶点，按 Enter 完成一条线或一个多边形，再画下一处。

| 按键 | 操作 |
|---|---|
| G | 按实物两端画玻璃折线，至少两点，蓝色线写为障碍。玻璃门开口两侧分开画 |
| A | 绿色优先通行多边形，至少三点。多个区域取并集。已知空地在区内代价为 0，区外为 15。自动清除区内底图黑格，保留灰格、玻璃和禁行区。未画 A 时无偏好 |
| I | 左键点起始区中心，再点机器人正前方的圆周点，第二次点击自动确认。灰格可吸附到上下左右相邻的空闲格，按 I 重画。箭头指定朝向，长度指定半径。最后一个起始区生效 |
| C | 仅清除圈内底图黑格，黄色表示已清除。只圈现场确认的误点，灰格不变 |
| V | 仅将圈内现场核实的灰格标为空闲，紫色表示已确认。黑格不变 |
| F | 红色禁行多边形，至少三点。禁行区和玻璃优先于通行区 |
| 右键或 U | 撤销上一个顶点，当前没有顶点时撤销上一处标注 |
| + / −、0、B | 以鼠标位置为中心缩放、复位、对照底图 |
| S、Esc | 完成当前形状后保存新版本，或放弃退出 |

从已更新绿色区域的地图设置起始区，保存后可直接测试定位和规划。

```bash
python3 /workspace/agibot_ws/src/map_deal/map_deal.py edit shelf-07-green -o shelf-07-start
python3 /workspace/test/real_robot/real_navigation.py shelf-07-start
```

按 I 画起始区，两次点击后按 S 保存。启动时让机器人处在圆内，朝向与箭头一致。NDT 从中心和箭头朝向开始匹配，半径用于检查匹配位置。未标注、中心无效、25 秒内未完成匹配或解算位置落在圆外或非空闲格时，根据终端提示用 RViz 的 2D Pose Estimate 设置实际位姿。未标注的老图可直接手动定位。重新编辑旧图会按新规则清除绿色区域内的底图黑格，保存前用 B 对照实物，货架等真实障碍用 F 标出。

C 和 V 都用左键画多边形，回车完成。玻璃和禁行区始终覆盖手工修正。实时雷达仍可在相同位置标记障碍，三维定位点云不变。

```bash
python3 /workspace/agibot_ws/src/map_deal/map_deal.py edit shelf-07-preferred -o shelf-07-reviewed
```

按 S 保存后可运行 `python3 /workspace/test/real_robot/real_navigation.py shelf-07-reviewed`。

保存后 `zones.json` 记录 map 坐标系中的米制顶点，`base.pgm` 保留标注前底图，`preview.png` 为彩色核对图。NDT 使用该版本的三维 PCD，RViz 显示 `projected_map.pgm`。画过 A 时，Nav2 使用同目录 `planning.yaml` 和 `planning.pgm` 的分级代价，障碍膨胀和实时障碍仍然生效。重新编辑时用 `edit x2-real-0-nav -o x2-real-0-nav-v2`，可以撤销已保存的形状。先确认起点、目标和途中通道都在同一片连通空闲区内。

旧版本的区外黑格已经写入地图。可在容器内从原始底图恢复区外空地，保留已有标注，另存为新版本。已生成的版本直接运行第二条即可。

```bash
python3 /workspace/agibot_ws/src/map_deal/map_deal.py rebuild shelf-07-nav -o shelf-07-preferred
python3 /workspace/test/real_robot/real_navigation.py shelf-07-preferred
```

<a id="real-nav"></a>
## 一键定位和导航

在图形 Docker 容器内运行，脚本会加载 Humble 和已有的导航工作区。无需手动启动建图、静态 map → odom、键盘或速度桥。先结束同一 ROS 域中的仿真和上轮采集，避免话题冲突。脚本使用域 0、Fast DDS 和系统时间。

### 课程 A 静止对照

在容器内运行以下命令。先用 Ctrl+C 结束上一轮导航或定位，两种模式共用雷达、TF 和 Nav2 服务，只能单独运行。

```bash
python3 /workspace/test/real_robot/course_navigation.py shelf-07-start
```

1. 脚本持续校正雷达，加载原三维 PCD 和标注后的二维图，并尝试用保存的起始区初始化。若实际站位不同或自动匹配失败，用 RViz 的 **2D Pose Estimate** 从机身中心向正前方拖动。
2. 看到 **定位成功 · 导航就绪** 后，核对箭头是否符合现场位置和朝向。连续输出位姿不保证匹配正确。用 **2D Goal Pose** 点选目标，查看 /plan 和终端的路径点数。
3. A 只请求 ComputePathToPose，不跟踪路径、不注册运控、不接受 --walk。没有路径时检查起终点、通道宽度、代价地图和传感器提示。切换回 B 前先 Ctrl+C。

A 采用本地课程的 TF 结构。NDT 直接发布 map → base_link，静态 map → odom 为单位变换。腿部里程计通过 /x2_real/course_odom 提供机身速度，不发布 TF，不参与 NDT 初值预测。若已有节点给 odom 或 base_link 发布父变换，A 会拒绝启动。原 real_navigation.py 完整模式 B 使用动态 odom → base_link 和 NDT 的 map → odom。两者都在电脑上运行，均不调用机载导航任务。

### 选择现场地图

以下示例使用上一步按 S 保存的标注版。仅检查或定位时也可以选 `x2-real-0-clean`。标注版会在全局和局部代价地图中加载静态层。

```bash
cd /workspace/test/real_robot
MAP=x2-real-0-nav
python3 real_navigation.py "$MAP" --check
```

`--check` 只检查文件，不启动 ROS。三维底图使用 `map_merged.pcd`，二维导航使用同一次采集的 `projected_map.yaml` 和 `projected_map.pgm`。若只有可靠的三维图，运行 `python3 real_mapping.py project "$MAP"` 补投影。用 `python3 real_mapping.py view "$MAP" --2d` 对照检查。文件齐全不代表定位精度合格。

### 手柄验证定位

```bash
python3 real_navigation.py "$MAP" --localize
```

NDT 使用三维 PCD 和胸前雷达匹配。存在二维地图时 RViz 默认俯视显示所选地图的 `/x2_real/grid`，Nav2 的全局和局部代价地图订阅 `/x2_real/nav_map`，保留机器人自带的 `/map`。黑色代表占用或禁行，白色代表空闲，灰色代表未知。脚本为旧版三值图临时修正空闲阈值，保留灰色未知格。只有 PCD 时显示三维底图。看到底图后，点 **2D Pose Estimate**，在实际位置按住并朝机器人正前方拖动。如需对照，勾选 **Live lidar**，确认实时点云与固定墙角、货架对齐，停稳时没有持续漂移。此模式输出 `map → x2_ndt_lidar`，表示校正后的雷达位姿，不能当作底盘里程计。使用手柄时仍由现场人员控制。Ctrl+C 结束本轮，再启动完整流程。

### 一键启动 NDT 和 Nav2

```bash
python3 real_navigation.py "$MAP"
```

1. 默认没有 `/odom` 发布者且 `base_link` 没有父坐标系时，脚本自动订阅 `/aima/mc/leg_odometry`，按消息时间查找 `base_link → lidar_imu_chest_front`，换算机身位姿并发布 `/odom` 和动态 TF。使用约 0.1 秒的位姿差分估计机身速度。完整导航使用 `x2_rectified_lidar` 表示旋转后的点云。脚本检查校正点云、持续更新的 `/odom`、动态 `odom → base_link` 和 `base_link → lidar_chest_front`。若里程计话题不同，添加 `--odom /实际话题`。必须是 `nav_msgs/msg/Odometry`，帧名分别为 `odom` 与 `base_link`。雷达外参要与已旋转校正的点云一致。
2. 有起始区时先等待自动匹配，需要手动定位时在 RViz 用 **2D Pose Estimate** 指定位置和朝向。NDT 使用里程计先验，发布 `/pcl_pose` 与动态 `map → odom`。等待连续匹配和 TF 更新后脚本自动启动 Nav2。无图形环境可加 `--headless`，由同域外部 RViz 指定初始位姿。
3. 看到“【定位成功】”后，等终端显示“【定位成功 · 导航就绪】可以点目标”，核对三维点云、二维地图、代价地图和当前位置。用 **2D Goal Pose** 在可通行区域指定目标，查看 `/plan`。测试速度只输出到 `/x2_real/nav_cmd_vel`。默认模式不注册 AIMDK 控制源，不接管手柄，未接运控时机器人不会跟随路径，长时间停在原地可能触发 Nav2 进度超时。
4. Ctrl+C 退出本轮节点。未接运控的规划测试中，传感器和 Nav2 启动超时后持续等待并提示。规划输入的时间戳偏差上限为 3 秒。连续接收间隔上限为定位 2 秒、雷达和里程计 1 秒。超时暂停接受 RViz 目标，请求取消脚本提交的目标，保留 RViz。数据恢复稳定 1 秒且原目标已结束后再点新目标。不自动重发。外部直接发送的 Nav2 action 不受此脚本管理。脚本没有提供硬件急停功能。真机跟随路径前，还需按实际机身和夹爪尺寸验证 footprint、障碍高度、外参和速度桥。不要直接套用仿真的运控命令。

### 启动失败时

| 终端提示 | 检查方法 |
|---|---|
| 缺少或过期 | 在加载 ROS 环境的终端执行 `ros2 topic list -t \| grep Odometry`、`ros2 topic hz /odom`，核对电脑和机器人时钟。脚本要求数据时间戳距本机时钟小于 1 秒，18 秒内需连续收到至少 3 帧 |
| 缺少 TF | 用 `ros2 run tf2_ros tf2_echo odom base_link` 和 `ros2 run tf2_ros tf2_echo base_link lidar_chest_front` 检查。缺少真机里程计或外参时先用仅定位模式，切勿用静态零变换冒充动态里程计 |
| 等待连续 NDT 匹配 | 核对地图、初始朝向、点云帧和 TF。检查点云能否与底图重合，必要时重新指定初始位姿 |
| 已有发布者 | 排查同域内的建图、旧定位、静态 TF 或仿真节点。脚本不会关闭已有节点 |

离线验证使用断网 Docker、仿真底图和构造的输入，验证了仅定位、Nav2 生命周期及路径计算。真机里程计来源、TF、实景匹配和运动执行仍需现场验证。


### 真机时间同步与运行模式

导航脚本默认使用 `test/real_robot/config/x2_receive.xml`，已设置的 `FASTRTPS_DEFAULT_PROFILES_FILE` 优先。带区域标注的地图使用 `map` 坐标系的局部滚动窗口，控制器在路径坐标系内计算。定位跳变时局部窗口也会受影响，现场要核对障碍物与实物是否对齐。

完整导航将点云按原始时间戳与机身外参、动态里程计 TF 配对，最多等待 0.3 秒，向 `/x2_real/ndt_cloud` 发送最新可用帧。若 TF 持续落后，定位仍可能中断。纯定位模式直接使用校正点云。

终端显示「仅规划」时只验证路径和速度。结束该轮后可用下面的行走命令。使用 --walk 时，若定位和 Nav2 已就绪，但行走数据超时、起终点非空闲或距离超过 1 米，点击目标只请求 ComputePathToPose 预览。预览不会自动转为行走，恢复后需要重选近目标。

### 有人值守的短距离行走测试

默认不接运控。先在默认模式验证定位和路径，确认定位无持续偏差、起终点与路径符合现场，核实机身和夹爪实际占地、避障范围及手柄停机操作。若仍有 NDT 偏差拒绝、TF 丢失或漂移，保留默认模式。清空测试场地，避免网线拖入脚下，安排现场人员掌握原厂停机方式。结束旧脚本后在交互式图形容器内运行。

```bash
python3 /workspace/test/real_robot/real_navigation.py shelf-07-start --walk
```

1. 机器人先稳定站立。确认自动定位结果或用 2D Pose Estimate 设置初始位置。脚本检查 STAND_DEFAULT 和状态 100，注册独立 AimDK 输入源（优先级 30，超时字段 300 ms），不切换动作模式。参见[官方输入源说明](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/control_mod/MC_control.html)。
2. 等可以点目标的提示，选择 1 米内空闲位置。出现路径和非零速度后，将焦点切回启动终端，持续按住 W 允许跟随。需要系统键盘连发。空格取消，Ctrl+C 退出。许可依赖终端收到的重复字符，无法检测真实松键瞬间，按键或速度停止更新约 0.25 秒后请求停车并取消任务。软件停车不替代现场急停。
3. 前进上限 0.15 m/s，转向上限 0.18 rad/s，按比例缩小，不强制抬高小速度。低于固件起步阈值可能不动。禁止横移、倒退，隔离恢复行为速度。行走模式要求雷达、定位、里程计与机身 TF 时间差小于 1 秒，雷达、定位及里程计距上次有效接收均须小于 0.4 秒。仅离线模拟验证，不能保证网络断开后真机的制动时间。
