# 灵犀 X2 导航交接 · 真机 FAST-LIO 建图漂移

## 给接手的 Chat

我在做智元灵犀 X2 Ultra 旗舰换新版（夹爪）零售场景导航。当前真机建图会漂移。请先读已有日志和代码，定位误差最早出现在哪一步，给出可验证的依据、最小修改和回归方法。保留真机与 MuJoCo 两套入口，尽量少改官方包。请勿自行启动真机运动、覆盖地图或停止现有节点。以下为 2026-12-15 的项目快照，真机具体漂移时刻和运动状态尚待确认。

宿主机根目录为 `/home/robot/project/zhiyuan/main/x2_simulation`，挂载到容器 `x2-sim` 的 `/workspace`。ROS 2 Humble，项目镜像 `lingxi-x2-ebv:latest`。下文文件路径相对项目根目录。先读 `document/real_mapping.py`、`document/real_robot.md` 和 `document/navigation.md`。核实运行的 install 与源码是否一致。

## 先查这份真机日志

`agibot_ws/maps/x2-real-retry-02/fast_lio.log` 有一次 IMU 初始化完成、1 条 ERROR、261 条 WARN。其中 257 条提示末点时间偏离 100 ms。可在项目根目录复核。

```bash
f=agibot_ws/maps/x2-real-retry-02/fast_lio.log
grep -nE 'loopback|IMU Initial Done|No point' "$f" | head
grep -c 'should be close' "$f"
grep 'should be close' "$f" | head -2
grep 'should be close' "$f" | tail -2
```

- 第 12 行启动约 26 ms 后出现 `Lidar loopback detected, clearing buffers`。检查首帧比较基准、前后 header 和是否有多个发布者。仅此一次，不能据此解释后续持续漂移。
- 第 14 行末点约 36.17 ms，结束前还有 54.83、54.84 ms。查看 `agibot_ws/src/spark-fast-lio/spark_fast_lio/src/spark_fast_lio.cpp` 约 978–1001 行。代码在部分分支用预处理后最后一个点的 curvature（毫秒）推算帧结束，偏离 80–120 ms 告警，过短时另有均值回退。末点未必是最晚点，告警阈值也不能证明设备实际扫描时长。
- 同目录有 lidar.log、imu.log、rviz.log、分段 PCD 和 map_merged.pcd。另有 `agibot_ws/maps/x2-real-01`。保留两次采集。合并后的地图无法还原原始逐点时间和 IMU 同步关系。
- 一键脚本仅在相邻位姿接收间隔小于 1 秒且距离超过 2 米时提示一次，缓慢漂移可能没有提示。尚未用同步原始数据确认根因。

## 真机实际数据流

当前一键入口 `document/real_mapping.py` 使用 ROS_DOMAIN_ID=0、ROS_LOCALHOST_ONLY=0、rmw_fastrtps_cpp。用胸前雷达配套的 IMU。若实际使用分终端手册，先用 ros2 node info 确认订阅，话题名会不同。

| 数据 | 一键脚本话题 |
|---|---|
| 原始点云 | /aima/hal/sensor/lidar_chest_front/lidar_pointcloud |
| 雷达 IMU | /aima/hal/sensor/lidar_chest_front/imu |
| 修正点云 | /x2_real/lidar_rectified |
| 修正 IMU | /x2_real/imu_rectified |
| 配准点云 | /x2_real/cloud_registered |
| 位姿 | /x2_real/odometry |

1. `agibot_ws/src/py_examples/py_examples/pcl_rectifier.py` 旋转 XYZ，保留原字段，假定 timestamp 为纳秒，追加 float32 time = (timestamp − t0) × 1e-9 秒。检查 t0 与保留的 header.stamp 是否同一时刻。`imu_rectifier.py` 旋转 IMU 向量。
2. 一键脚本加载 `agibot_ws/src/spark-fast-lio/spark_fast_lio/config/robosense-e1r.yaml`，再覆盖 timestamp_unit 为 0（秒，原 YAML 为 3），关闭重力对齐，map 为 x2_real_map，base 和 lidar 同为 lidar_chest_front，imu 为 lidar_imu_chest_front。日志里的雷达到自身单位变换不能证明雷达与 IMU 外参正确。
3. YAML 使用类型 2、6 线、10 Hz、blind 2.5 m、det_range 5 m、视场 120°、地图滤波 0.15 m，关闭在线外参估计。外参 T 为 [-0.1039, 0.0596, 0.0388]，R 见 YAML。以上是配置值，需对照实机设备、固件、标定和修正后的轴向。注意 YAML 写 blind_for_human_pilot，C++ 声明 blind_for_human_pilots，默认 1.5。核查实际参数和使用分支。
4. 官方教学截图的分终端流程为点云修正、IMU 修正、静态 map → odom 常驻，再启动 mapping_agibot.launch.yaml，采集后合并 PCD。项目一键入口使用独立坐标系和重映射，不要叠加两套节点。RViz 的 2D Pose Estimate 属于已有地图上的定位阶段。

## 下一轮排查顺序

在已运行真机建图的相同 ROS 环境中，新开终端。以下命令只观察数据和录包。先检查磁盘空间，录包输出用新目录，Ctrl+C 结束。

```bash
cd /workspace
source /opt/ros/humble/setup.bash
source agibot_ws/install/setup.bash
export ROS_DOMAIN_ID=0 ROS_LOCALHOST_ONLY=0 RMW_IMPLEMENTATION=rmw_fastrtps_cpp
ros2 node list | grep -E 'lio|rectif'
ros2 node info /x2_real/spark_fast_lio_node
ros2 param dump /x2_real/spark_fast_lio_node
raw=/aima/hal/sensor/lidar_chest_front
for t in "$raw/lidar_pointcloud" "$raw/imu" /x2_real/lidar_rectified /x2_real/imu_rectified; do
  ros2 topic info -v "$t"
done
df -h /workspace
ros2 bag record -o "/workspace/agibot_ws/maps/diag-$(date +%Y%m%d-%H%M%S)" \
  "$raw/lidar_pointcloud" "$raw/imu" /x2_real/lidar_rectified /x2_real/imu_rectified \
  /x2_real/odometry /tf /tf_static
```

节点名以实际列表为准。先核对 QoS、发布者数量和录包各话题消息数。请现场人员标注静止、转身、直行、停稳的时刻，分别比较静止位移、航向变化、墙面重影和回到起点的误差。优先离线回放到隔离环境。

1. 逐帧统计原始 timestamp 与修正 time 的最小、最大、末值、是否有序、帧间隔、header 与首末点差。再统计 preprocess.cpp 过滤后剩余点数、末值和最大值。若整帧跨度接近 100 ms 但末值只有 36–55 ms，重点查点序和过滤。若原始跨度也短，核对实际扫描方式和帧基准。不要直接把所有点写成 0.1 秒。
2. 对照雷达与 IMU 的 header 时间轴、回退、缺帧、每帧首尾 IMU 覆盖、接收延迟和 Python 处理积压。检查静止加速度模长、陀螺零偏、转身时角速度符号和单位。确认轴向、外参方向及是否重复旋转。
3. 时间和外参确认后，比较近距离过滤前后可用墙面、货架特征数。固定同一段包，每次只改一个参数。若 FAST-LIO 位姿已漂，先解决前端，再合并、投影。二维分辨率、Nav2 旋转速度和 NDT 初始位姿无法修复已经错位的三维扫描。

## 当前仿真复现流程（仅仿真）

与真机隔离运行。每个常驻进程独立终端，宿主机执行 `docker exec -it -e ROS_LOCALHOST_ONLY=1 x2-sim bash`。每个容器终端先执行以下准备命令，整轮使用同一个新目录名。

```bash
cd /workspace
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
nav=/workspace/agibot_ws/src/sim_navigation/run.sh
D=/workspace/agibot_ws/maps/test1-new-01
```

1. 修改启动文件或源码后执行一次 `"$nav" sim build`。test1 是原零售练习场，归档在 agibot_ws/maps/test1。新场景拼写为 realscence1，需同时更换场景参数、传感器场景和地图目录。
2. 终端 A 执行 `cd /workspace/sim_mujoco/bin && ./start_sim.sh -s -w test1`，选择 v1.4 夹爪模型。终端 B 执行 `cd /workspace/mc/bin && unset AGIBOT_SOFTWARE_HOME && ./em_run.sh -s`。
3. 终端 C 执行 `ros2 run py_examples set_mc_action SD`，等待站稳。终端 D 执行 `X2_SCENE=test1 "$nav" course sensors`。终端 E 执行 `"$nav" course mapping "$D"`，目录必须尚不存在，自动打开 RViz。
4. 静止等待 IMU Initial Done。终端 C 执行 `ros2 run py_examples set_mc_action LD`，用 `ros2 run py_examples get_mc_action` 确认 LOCOMOTION_DEFAULT，运行 `python3 /workspace/aimdk/src/py_examples/py_examples/keyboard.py` 采集。停稳后退出键盘，再 Ctrl+C 停建图，等最后一段写完。
5. 依次执行 `"$nav" course merge-pcd "$D"`、`"$nav" course project "$D"`。Open3D 合并为 map_merged.pcd，OctoMap 发布 /projected_map。另开终端执行 `"$nav" course save-map "$D"`，确认 projected_map.yaml 和 .pgm 后停投影。三维地图用于定位，二维栅格用于规划。
6. 保持仿真、运动控制和传感器运行。执行 `"$nav" course localize "$D"`，另开终端执行 `rviz2 -d /workspace/agibot_ws/src/sim_navigation/rviz/course_localization.rviz`。用 2D Pose Estimate 指定当前位置和朝向，检查实时点云与底图重合，`ros2 run tf2_ros tf2_echo map base_link` 检查定位。
7. 分终端启动 `"$nav" course navigation "$D"` 和 `"$nav" course drive`。确认 Nav2 激活、行走模式正常，再用 2D Goal Pose 指定目标。规划路径、速度桥、运动模式属于下游排查。

## 仿真过去也漂，哪些经验能迁移

过去仿真刚启动静止稳定，运动后停下仍漂，墙面重影、轨迹飞出场地。以下处理有仿真专用前提。

- sim_model.py 的 sensor_stamp 针对曾观察到的秒边界约 1 秒跳变做条件修正，并拒绝非单调或未来时间。真机先核对时钟来源，不能直接减一秒。
- sim_bridge.py 根据 MuJoCo 骨盆里程计、腰部运动和 URDF 推算胸前雷达姿态，10 Hz 瞬时射线扫描，204×128，视场 120°×90°。定位用 /lidar/points_rectified。建图用 /x2_sim/lio/points，帧头前移 0.1 秒、所有点相对时间 0.1 秒，表达同一时刻采样。真机需保留真实逐点时间。
- 仿真用 /aima/hal/imu/chest/state 做旋转和杆臂加速度补偿，输出 /imu/rectified。sim_mapping.launch.py 因虚拟共点使用单位旋转和零平移、128 线、30 m 探测距离。真机使用雷达配套 IMU，不能照搬。
- 项目修改的 FAST-LIO 可选订阅 /x2_sim/lidar_motion。可靠且新鲜的仿真运动数据持续低于 0.02 m/s、0.04 rad/s 达 0.30 秒时可做静止约束，抑制停下后继续积分。检查 mapping.stationary_odom_topic，默认空。真机零速度指令无法证明胸部静止。
- NDT 匹配质量和里程计一致性检查用于已有地图定位。门口虚拟墙、禁行区属于规划策略。两者都不参与原始建图时间同步。

请接手后先返回日志证据、已排除项、仍缺的数据和最小验证方案。避免一次同时修改时间、外参和滤波，导致无法判断哪项有效。
