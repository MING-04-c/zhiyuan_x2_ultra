# 零售场仿真建图与导航

本文的旧场景名为 `test1`。已归档的导航地图位于 `/workspace/agibot_ws/maps/test1`，取自 `retail-04-navfix`，历史采集索引在 `test1/history`。

新场景 `realscence1` 需要单独建图。仿真使用 `-w realscence1`，在另一个容器终端用下面的命令启动对应雷达。相机命令同样加上 `X2_SCENE=realscence1`。后续采集可用新目录 `/workspace/agibot_ws/maps/realscence1-01`。

```bash
cd /workspace
X2_SCENE=realscence1 ./agibot_ws/src/sim_navigation/run.sh course sensors
```

智元课程先用 **FAST-LIO 生成三维点云地图**，再用 **OctoMap 转成二维栅格**。项目的 `course` 模式走的是这条流程。 [智元课程配套说明](../agibot_ws/README.md#8-生成-nav2-二维地图)

| 成果 | 怎么得到 | 什么时候用 |
| --- | --- | --- |
| `map_merged.pcd` 三维地图 | FAST-LIO 扫描并写出 `scans_*.pcd`，再用 `course merge-pcd` 合并 | NDT 用它匹配实时雷达点云。定位 RViz 里显示为 **Saved PCD map** |
| `projected_map.yaml` 和 `projected_map.pgm` 二维地图 | `course project` 把三维地图投影到 `/projected_map`，再用 `course save-map` 保存 | Nav2 读取这对文件规划路径，运行时以 `/map` 发布 |

**更换传感器配置后，用新目录重新采集。** 以下命令用 `retail-03` 演示。如果目录已存在，换一个名字，并在后面的命令里统一使用。

已经采集完地图时，可以直接用同一目录下的 PCD、PGM 和 YAML，从第 5 节开始。需要复查这次地图时，三份文件都用 `/workspace/agibot_ws/maps/test1` 里的版本。

## 1. 准备导航容器

### 已经打开了 `x2-sim`

重新采集前，依次在旧的速度桥接、Nav2、NDT、投影、建图和传感器终端按 `Ctrl+C` 停止仍在运行的程序。可以保留 MuJoCo 和运控。之后一定要重新启动 `course sensors`，这样它才会使用更新后的雷达代码。

在**容器内**更新导航软件。看到 `Summary: 5 packages finished` 可以继续。

```bash
cd /workspace
./agibot_ws/src/sim_navigation/run.sh sim build
```

### 首次构建或更新镜像

仿真、建图和导航共用 `lingxi-x2-ebv:latest`。在宿主机项目目录下执行以下命令。已有镜像时可跳过构建。

```bash
cd /home/robot/project/zhiyuan/main/x2_simulation
docker build -t lingxi-x2-ebv:latest .
./run_docker.sh
```

使用 NVIDIA 显卡时，将最后一条命令换成 Docker 指南里的 GPU 启动命令。进入容器后按上面的步骤编译导航软件。 [NVIDIA 启动命令](DOCKER.md#使用-nvidia-显卡启动)

### 另开终端

后文每次提到「另开容器终端」，都先在**宿主机的新终端**执行这条命令。它进入同一个容器并定位到 `/workspace`。

```bash
docker exec -it -e ROS_LOCALHOST_ONLY=1 -w /workspace x2-sim bash
```

如果缺少 `/workspace/aimdk/install/local_setup.bash`，先按 AimDK 指南构建。站立、键盘控制、速度桥接和传感器都会用到 AimDK。 [AimDK 构建步骤](aimdk.md#在容器里构建)

## 2. 启动零售场、运控和传感器

**终端 1** 启动零售场。菜单按回车选 `x2_urdf_v1.4`。如果窗口显示暂停，在 MuJoCo 里按空格继续。

```bash
cd /workspace/sim_mujoco/bin
ROS_LOCALHOST_ONLY=1 ./start_sim.sh -s -w test1
```

**终端 2** 启动运控，也选 `x2_urdf_v1.4`。

```bash
cd /workspace/mc/bin
unset AGIBOT_SOFTWARE_HOME
ROS_LOCALHOST_ONLY=1 ./em_run.sh -s
```

**终端 3** 切到 `SD` 平衡站立。等机器人站稳后再采集。如果要在场地起点重新开始，切到 `SD` 后在 MuJoCo 窗口点 **Reset**，观察机器人重新站稳。 [仿真站立和恢复](simulation.md#4-用-python-跑站立示例)

```bash
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
ros2 run py_examples set_mc_action SD
```

**终端 4** 启动虚拟雷达和 IMU，保持运行到导航结束。课程 PPT 里的 `pcl_rectifier` 和 `imu_rectifier` 用于真机原始数据，仿真的雷达和 IMU 由这个桥接提供。

```bash
./agibot_ws/src/sim_navigation/run.sh course sensors
```

虚拟雷达按官方 v1.4 URDF 装在 `torso_link`，跟着腰关节转动。桥接将胸部 IMU 的角速度和加速度换算到雷达安装点。两路数据用课程对应的点云和 IMU 格式送给 FAST-LIO。等 `course sensors` 有输出后可以用下面的命令核对帧率和位置。

```bash
source /opt/ros/humble/setup.bash
ros2 topic hz /lidar/points_rectified
# 按 Ctrl+C 后检查腰关节转动时的安装位姿
ros2 run tf2_ros tf2_echo base_link x2_sim_lidar
```

要同时看相机，在另一个容器终端运行 `./agibot_ws/src/sim_navigation/run.sh course cameras`。激光建图只需保留 `course sensors`。 [相机规格与标定](#旗舰焕新版的相机和其他传感器)

真机课件在建图阶段还发布了静态 `map → odom`。仿真建图窗口使用 FAST-LIO 的 `x2_lio_map`，仿真 `/odom` 同时服务于自身的身体位姿。进入第 5 节后由 NDT 发布动态 `map → odom`，全程使用这一条定位结果供 Nav2 查询。

## 3. 采集三维地图并合并 PCD

本轮用 `/workspace/agibot_ws/maps/retail-03`。**一轮采集用一个新目录。** 以下各步骤都用同一个目录，如果换了名字，就把后续命令里的 `retail-03` 一并替换。

**终端 5** 启动 FAST-LIO。建图 RViz 会自动打开，显示当前扫描、最近 60 秒的配准点云和轨迹。这个窗口用来看扫描覆盖。

```bash
./agibot_ws/src/sim_navigation/run.sh course mapping /workspace/agibot_ws/maps/retail-03
```

看到 `IMU Initial Done` 后，在**终端 3** 切到 `LD`，确认状态是 `LOCOMOTION_DEFAULT`，再运行键盘例程。

```bash
ros2 run py_examples set_mc_action LD
ros2 run py_examples get_mc_action
python3 /workspace/aimdk/src/py_examples/py_examples/keyboard.py
```

让键盘焦点留在例程终端。用 `w` / `s` 前后移动，`q` / `e` 左右转。**松键会保持当前速度，按空格清零。** 慢走、慢转，扫到柜台、货架、通道和起点周围。采完后在键盘终端按空格停车、按 `Esc` 退出；在终端 5 按 `Ctrl+C`，等 FAST-LIO 写完最后一批 PCD。

仿真同时用底座速度和腰关节速度判断雷达是否停稳，再保持 FAST-LIO 最近一次配准的位姿。运动时如果当前扫描找不到有效匹配，会跳过这一帧的地图更新。转向后如果反复出现 `Scan did not match the map`，先停稳，检查墙和货架是否仍能对齐。

再用终端 5 合并。本步结束时，应出现 `Saved ... points to .../map_merged.pcd`。这行只确认文件写入。若收尾时出现连续的配准警告，先在下一节同时查看三维点云和二维投影，确认场地边界、货架和柜台的位置。

```bash
./agibot_ws/src/sim_navigation/run.sh course merge-pcd /workspace/agibot_ws/maps/retail-03
```

## 4. 转成二维地图并保存

**终端 5** 启动投影。OctoMap 将 PCD 转成俯视二维栅格 `/projected_map`，并把识别出的地面与障碍分开。保留这个终端，直到地图保存成功。

```bash
./agibot_ws/src/sim_navigation/run.sh course project /workspace/agibot_ws/maps/retail-03
```

课程中的 OctoMap 在计算射线前会过滤超高点。零售场仿真也使用这一设置，默认上限是地图坐标的 `z = 0.50 m`。如果换了场景或建图原点，按实际障碍高度传入 `max_height:=...`。这个参数作用于二维投影输入，NDT 仍然读取原始 PCD 文件。

**终端 6** 打开专门看投影的 RViz。左侧 **Projected 2D map** 已选好了 `/projected_map`。浅色是可通行区域，深色是障碍，灰色是未知区域。需要排查重影或场外点时，用 **Add → By topic → `/cloud_pcd` → PointCloud2** 查看合并的三维点云。确认起点和通道已扫到，边界与场景相符，再保存。

```bash
source /opt/ros/humble/setup.bash
rviz2 -d /workspace/agibot_ws/src/sim_navigation/rviz/course_projection.rviz
```

也可在一个加载了 ROS 环境的容器终端检查分辨率和长宽。场地模型约 **7.2 × 5.4 米**，隔离仿真测试生成了约 **7.3 × 5.6 米** 的栅格。实际范围随扫描覆盖和地图朝向变化。

```bash
source /opt/ros/humble/setup.bash
timeout 8s ros2 topic echo /projected_map --once --field info --qos-durability transient_local
```

在另一个容器终端保存。看到 `Map saved successfully` 且两个文件都存在，再到投影终端按 `Ctrl+C`。

```bash
./agibot_ws/src/sim_navigation/run.sh course save-map /workspace/agibot_ws/maps/retail-03
ls -lh /workspace/agibot_ws/maps/retail-03/projected_map.{yaml,pgm}
```

## 5. 用三维点云地图定位

如果已有同一次采集的 `map_merged.pcd`、`projected_map.yaml` 和 `projected_map.pgm`，可以启动第 2 节的仿真、运控和传感器后，直接从这里继续。本节和第 6 节都用已验证文件齐全的 `test1`。如果刚完成一次新采集，定位和导航都换成那次采集目录。

确认机器人停稳。在**终端 5**启动 NDT，等终端出现 `NDT is active` 再到 RViz 设置初始位姿。保存的 PCD 会先显示在 RViz，定位激活后才会用实时扫描匹配它。

```bash
./agibot_ws/src/sim_navigation/run.sh course localize /workspace/agibot_ws/maps/test1
```

在**终端 6**打开定位视图。若 RViz 还开着，可通过 **File → Open Config** 加载同一个 `.rviz` 文件。

```bash
source /opt/ros/humble/setup.bash
rviz2 -d /workspace/agibot_ws/src/sim_navigation/rviz/course_localization.rviz
```

1. 确认左侧 **Fixed Frame** 是 `map`，**Saved PCD map** 已经显示。这张底图是 NDT 用的三维点云。
2. 在 RViz 右侧把 **Views → Type** 切成 **TopDownOrtho**，按柜台、货架和入口判断机器人目前站在哪。点 **2D Pose Estimate**，在两脚之间对应的地面位置按下鼠标，沿机器人胸口实际朝向拖一下。这个位姿是 NDT 第一次匹配的起点。勾选 **Live lidar**，检查青色扫描是否与墙和货架对齐。
3. 在另一个容器终端执行下面的检查。位置能持续输出，且实时扫描对齐后，再启动 Nav2。

```bash
source /opt/ros/humble/setup.bash
ros2 run tf2_ros tf2_echo map base_link
```

`Setting estimate pose` 表示 RViz 发出了初始位姿。仿真 NDT 首次匹配成功后，以 MuJoCo 的相对里程计预测下一帧位姿。遇到匹配误差过大或位姿偏离预测的扫描，定位会跳过这一帧。若终端持续出现 `Ignoring NDT pose inconsistent with odometry`，先停下，在 RViz 重新设置初始位姿。确认实时点云贴合底图，并且 `map → base_link` 持续更新后，再发导航目标。

若终端提示 `initialpose_frame_id does not match global_frame_id`，把 RViz 的 **Fixed Frame** 改为 `map`，再发一次 **2D Pose Estimate**。课程模式由 NDT 发布 `map → odom`，因此这一轮用 `course sensors`。

## 6. 用二维地图导航

**另开终端**启动 Nav2，等待出现 `Managed nodes are active`。它读取第 4 节保存的 YAML 和 PGM，并在 `/map` 发布地图。

```bash
./agibot_ws/src/sim_navigation/run.sh course navigation /workspace/agibot_ws/maps/test1
```

**先只验规划。** 停止仍在运行的 `course drive` 和键盘例程。在定位 RViz 勾选 **Navigation grid**、**Global costmap** 和 **Planned path**。地图的白色区域表示建图时可通行，**Global costmap** 还显示实时障碍及其周围的避障区域。发一个近处的 **2D Goal Pose**，确认 `/plan` 出现在空地上，再从另一个容器终端观察 Nav2 的速度输出。

```bash
source /opt/ros/humble/setup.bash
ros2 topic echo /cmd_vel geometry_msgs/msg/Twist
```

`linear.x` 是前进速度，`angular.z` 是转向速度。测试目标可能因机器人尚未执行速度而报 `Failed to make progress`。确认规划和速度输出正常后，若试算目标还在执行，先在导航终端按 `Ctrl+C` 并重启 `course navigation`，等 Nav2 重新激活。机器人切到 `LD` 后，再开一个容器终端启动速度桥接。

```bash
./agibot_ws/src/sim_navigation/run.sh course drive
```

重新点 **2D Goal Pose**，在机器人前方约半米、全局代价地图显示可通行的位置按住鼠标，朝希望到达时面向的方向拖一下。观察机器人是否沿规划路径移动。课程仿真只在已知区域规划。掉头时如果出现 `Collision Ahead - Exiting Spin`，先核对定位和代价地图，再在空旷处验证转向。只看二维地图时，可收起 **Saved PCD map** 和 **Live lidar**。

结束时先停止速度桥接，再停止 Nav2、NDT 和传感器。地图留在宿主机的 `x2_simulation/agibot_ws/maps/` 下。

## 旗舰焕新版的相机和其他传感器

MuJoCo 运行后，在容器的 `/workspace` 打开相机桥接。

```bash
./agibot_ws/src/sim_navigation/run.sh course cameras
```

在另一个容器终端运行 `source /opt/ros/humble/setup.bash` 和 `rviz2`。在 RViz 点 **Add → Image**，选择下表的话题。只有订阅图像时才会开始渲染。表中的帧率为配置目标，多个高分辨率话题同时渲染时，实际帧率取决于显卡和容器负载。

| 传感器 | 仿真输出 | 话题（省略 `/aima/hal/sensor/`） |
| --- | --- | --- |
| 前视双目 RGB | 左、右各 `2048 × 1536`，`10 Hz` | `stereo_head_front_left/rgb_image`、`stereo_head_front_right/rgb_image` |
| 后视 RGB | `2048 × 1536`，`10 Hz`，按焕新版模拟 90° 安装旋转 | `rgb_head_rear/rgb_image` |
| 前视交互 RGB | `2608 × 1960`，`30 Hz`，仿真提供此旧接口 | `rgb_head_front_center/rgb_image` |
| Gemini 335 RGB-D | 彩色和深度各 `1280 × 720`，`30 Hz`，深度为毫米 | `rgbd_head_front/rgb_image`、`rgbd_head_front/depth_image` |
| 胸部 E1R 雷达 | `120° × 90°`，`10 Hz`，每帧最多 26,112 条射线，范围 `0.10–30 m` | `/lidar/points_rectified`（课程处理后的接口，全名） |
| 虚拟雷达 IMU | `200 Hz`，胸部传感器数据换算到雷达原点 | `/imu/rectified`（课程处理后的接口，全名） |
| GNSS | `1 Hz`，零售场内始终报告无定位 | `gnss` |

相机提供对应的 `CameraInfo`，RGB 流可用 `/compressed` 订阅 JPEG。相机随头部和腰部转动。雷达按公开 E1R 规格生成理想化扫描，实际回波点数随场景变化。相机模组内置 IMU 和头部电容触摸目前没有仿真。 [智元传感器规格](https://x2-aimdk.agibot.com/zh-cn/latest/about_agibot_X2/sensor_fov.html) · [AimDK 话题与频率](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/hal/sensor.html) · [E1R 规格](https://robosense-robotics.github.io/product-manual/E1R/)

### 读取真机相机内参

默认用官方 URDF 的模组安装位置和规格视场角。单台相机的焦距、主点、畸变和双目基线需要用这台真机的出厂标定替换。AimDK 文档列出的真机文件是 `/agibot/data/param/protected/factory_calib/factory_calibration_params.yml`。把文件的副本放到宿主机项目目录里，然后在容器中用副本启动。

```bash
./agibot_ws/src/sim_navigation/run.sh course cameras \
  -p calibration_file:=/workspace/factory_calibration_params.yml
```

桥接读取文件中的 `stereo_left`、`stereo_right`、`head_rear_rgb` 和 `head_rgbd_rgb` 的分辨率、`K`、`D`，以及 `stereo_left` 的 `R_l_r`、`t_l_r`。相机模组相对机身的位置仍用 URDF，RGB-D 彩色与深度之间的偏移目前为标称近似值。 [智元出厂标定字段](https://x2-aimdk.agibot.com/zh-cn/latest/about_agibot_X2/coordinate_system.html)

## 常见问题

| 看到的情况 | 怎么处理 |
| --- | --- |
| RViz 只有网格，FAST-LIO 没有 `IMU Initial Done` | 检查 MuJoCo 是否暂停、`course sensors` 是否在运行。用 `ros2 topic hz /lidar/points_rectified` 和 `ros2 topic hz /imu/rectified` 分别检查点云和 IMU。 |
| `Map missing: .../map_merged.pcd` | 停止采集并等待最后一批 PCD 写完，然后对同一个目录执行 `course merge-pcd`。看到保存成功后再投影。 |
| 缺少 Open3D | 临时修复可在当前容器执行 `python3 -m pip install 'numpy<2' 'open3d-cpu==0.19.0'`；要把依赖带到新容器，用第 1 节的 Dockerfile 重建统一镜像。 |
| 投影刚启动时提示 `octree is empty` | 保持投影运行，按第 4 节检查 `/projected_map`。有有效宽高后在 RViz 检查地图并保存。 |
| 定位视图报 `Frame [map] does not exist` | 重新编译并重启 `course localize`，打开 `course_localization.rviz`。确认 **Saved PCD map** 出现后再设置初始位姿。 |
| 底图可见，但 Nav2 一直等待 `map → odom` | 先用 `ros2 lifecycle get /lidar_localization` 查定位状态。如果显示 `inactive`，执行 `ros2 lifecycle set /lidar_localization activate`。等定位变为 `active` 后重新点 **2D Pose Estimate**，确认 `tf2_echo map base_link` 持续输出，再启动 Nav2。 |
| 机器人一动墙面就拉开，采集途中出现 `IMU loopback` | FAST-LIO 遇到了倒退的 IMU 时间戳，已配准的分片可能产生偏移。重启 `course sensors` 加载仿真时间戳修正，再用一个新目录采集。 |
| 圆弧远远超出场地，或者通道被地面遮满 | 重新编译、重启 `course sensors`，换新目录采集再投影。场地布局修改后，也要重启 MuJoCo 和传感器再建图。 |

快速测试 Nav2 时可用 `sim` 模式，它采用 MuJoCo 位姿。复现智元课程时使用 `course` 模式。部署真机时按传感器和 TF 的实际配置操作。 [真机配套手册](../agibot_ws/README.md#5-建图前检查)
