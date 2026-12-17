# X2 逐帧建图与离线回环

日常手柄采集、回环和二维出图见[真机建图与二维投影](../../../document/mapping.md)。

在带图形界面的 x2-sim 容器内执行。使用现有 Humble、SPARK-FAST-LIO 和 RViz。新依赖只安装到 `agibot_ws/build/x2_loop`，首次执行自动准备，也可先运行 `python3 x2_loop.py check`。此目录由 colcon 跳过。

## 采集

```bash
cd /workspace/agibot_ws/src/x2_loop
python3 x2_loop.py map shelf-01
```

1. 每轮换一个新名字。与原建图入口共用 ROS 话题、域 0 和采集锁，两套采集分开运行。
2. 保持静止，等到“已开始录包”且 RViz 轨迹稳定。终端显示校正时间、帧间隔和位姿告警。录包同时订阅原始雷达、IMU、校正数据、TF、去畸变点云和雷达里程计，注意磁盘和数据中断提示。
3. 用原厂手柄按现场条件采集。首轮选择有明显墙角的起点，记下朝向。经过三排货架的端头，最后回到同一位置和朝向，停稳后按一次 Ctrl+C。等待“查看成图”。保存过程中原脚本会打印中间目录 live 的提示，最终结果以带后缀的目录为准。
4. 先检查配对时间最长间隔、Z 高度变化及墙角重影，再对照实测货架间距与最窄通道。若货架位置发生错配，检查 loops.json 中的候选记录，使用逐帧版复核。

真机采集和 replay 的 FAST-LIO 使用 1 米近距过滤和 1 米人员区域过滤。建图时根据已发现的雷达发布端选择 RELIABLE 或 BEST_EFFORT。每 5 秒查看校正雷达、IMU 和里程计频率，目标约为 10、200 和 10 Hz。预过滤点数是按当前参数估算的候选点数。雷达帧末相对 IMU 的时间差用于发现积压，具体告警条件见[真机文档](../../../document/real_robot.md)。旧录包的 replay 读取已校正话题，采集时丢失的点云需从原始话题另行恢复。

## 查看与重新处理

```bash
python3 /workspace/test/real_robot/real_mapping.py view shelf-07-frames --2d
# 终端显示回环通过且生成了 -loop 时
python3 /workspace/test/real_robot/real_mapping.py view shelf-07-loop --2d
python3 /workspace/test/real_robot/real_navigation.py shelf-07-loop --check
```

`maps/shelf-01/bag` 保存 rosbag2，`live` 保存原始采集过程的日志与 PCD 分片。两个版本都有雷达坐标系轨迹 trajectory.csv、同一轨迹生成的 map_merged.pcd、projected_map.pgm/yaml、preview.png 和 processing.json。可以直接使用现有 map_deal.py edit 标注。旧版 clean 会按合并点云重新投影，逐帧版请直接 edit。

```bash
cd /workspace/agibot_ws/src/x2_loop
# 直接使用同一份去畸变点云和里程计，另存一版
python3 x2_loop.py build shelf-01 -o shelf-02 --range 10
# 本地 ROS 域 95，仅重播校正后的雷达与 IMU，重新运行 FAST-LIO
python3 x2_loop.py replay shelf-01 -o shelf-03
```

build 和 replay 也接受录包目录的绝对路径。若采集已保存而后处理被中断，用 build 指定新的输出前缀。旧版只有合并 PCD 的地图缺少每帧雷达位置。

## 参数和结果

- 雷达点云 /x2_real/cloud_registered_lidar 与 /x2_real/odometry 按纳秒时间戳精确配对。逐帧从当时雷达位置使用 OctoMap computeRayKeys 投射三维射线，再按 5 cm 列统计观测次数。同一帧同一列只计一次。两帧命中为障碍，至少三帧穿过且零命中为空闲，其余未知。
- 默认量程上限 `--range 12` 米仅用于二维图。障碍高度 `--low -0.65 --high 0.5` 米使用初始雷达地图坐标，需结合地面高度核对。三维图使用 5 cm 体素降采样。
- 离线后端使用 KISS-Matcher 1.0.2 Python 接口、Open3D ICP 和 GTSAM 4.2。候选间隔至少 15 秒、累计关键帧路程至少 5 米、估计距离不超过 1.5 米、姿态差不超过 35°。配准要求至少 25 个内点、双向重叠至少 55%、误差不超过 10 cm、相对里程计修正至多 80 cm 和 15°。这些是第一轮试验值，重复货架仍可能误匹配。
- 优化采用 Pose3 位姿图，把关键帧修正插值到所有同步帧后重新生成三维和二维图。无可信候选时只生成 -frames。起终点距离仅在实地返回相同位置时有参考价值。

## 货架离线对照

在 Humble 容器中执行。只读已有录包、轨迹和参考地图，不启动 ROS 节点。已有输出不会覆盖。

```bash
source /opt/ros/humble/setup.bash
cd /workspace/agibot_ws/src/x2_loop
python3 voxel_review.py shelf-02-loop -o shelf-02-voxel-v2
python3 /workspace/test/real_robot/real_mapping.py view shelf-02-voxel-v2 --2d
```

直接查看已有结果可打开 `agibot_ws/maps/shelf-02-voxel/comparison.png`。左上为参考图，右上为相同 Z 范围的三维占据投影，左下为按拟合地面选高度的投影，右下为左下相对左上的变化。蓝色表示障碍变未知，红色表示新增障碍，橙色表示空闲变未知。灰色未知区域不能当通道。

- 参考目录须为 x2_loop 的 frames 或 loop 结果。processing.json 中的 source 指向原始录包。逐帧时间戳必须与 trajectory.csv 完全相同。沿用参考图的量程、XY 边界和分辨率，边界外不输出。轨迹和 PCD 原样复制。
- 每帧先排除超量程及高度窗外的端点（下限向下放宽 65 cm 以保留地面射线），OctoMap 以 5 cm 体素去重，命中优先，按默认概率更新。任一窗内体素至少两帧命中且最终仍占据则整列为障碍。整列无命中且至少一个体素被三帧穿过才候选为空闲。再把参考图中所有非空闲的候选空闲格改为未知。processing.json 的 raw 和 published 分别记录限制前后的逐格变化。
- fixed.png 使用原 Z 窗口。floor.png 和 projected_map.pgm 使用离地高度，默认 `--low 0.13 --high 1.50` 米是实验值，未按机器人实际外廓验收。保留 XY，用点到平面的有符号距离替换 Z。地面取轨迹水平距离 3 m 内、原 Z 在 -1.50 至 -0.45 m 的点，拟合单个近水平面。多层、坡道或拟合错误时不适用。
- 仅供复核。低矮物、玻璃和货架空隙都可能漏检。导航前请核对实物外沿、净宽及禁行区，避免规划穿过未知区域。不要用旧 clean 命令重投影此结果。

## 温和恢复货架边缘

在 Docker 内复用严格版和原始录包。已生成的结果直接用最后一行查看。

```bash
source /opt/ros/humble/setup.bash
cd /workspace/agibot_ws/src/x2_loop
python3 gentle_review.py shelf-02-voxel -o shelf-02-gentle-edge-v2
python3 /workspace/test/real_robot/real_mapping.py view shelf-02-gentle-edge --2d
```

输出目录中的 comparison.png 从左到右为原图、严格版、温和版。restored.png 用橙红标出恢复的格子。最终对照使用 shelf-02-gentle-edge。

仅复查原图为障碍而严格版为未知的格子。保留原有离地高度窗和量程，统计同列独立命中帧数。至少三帧且满足以下任一条件才考虑恢复。

- 垂直方向连续三个 5 cm 高度格有回波。
- 中间体素与某一方向两侧相邻列的体素均至少两帧命中，允许两侧上下偏差一个高度格。

恢复范围限制在原图紧邻白格的障碍边界或严格版障碍 10 cm 内，不迭代扩张。保留严格版所有白格和黑格。结构重复的反射仍可能留下，不能据此确认真实货架尺寸或玻璃位置。三维 PCD 不变。

## shelf-02 三排货架标注版

`shelf_layout.py` 仅匹配 shelf-02-gentle-edge。三排矩形来自用户截图估计，未实测，不能复用到其他坐标系。末端单独的横线未作为第四排。红框内全部设为障碍，附近框外仅把上一轮启发式补入的黑格退回未知。未增加白格，未修改定位点云。

```bash
python3 /workspace/test/real_robot/real_mapping.py view shelf-02-layout --2d
# 调整 ROWS 后另存
python3 /workspace/agibot_ws/src/x2_loop/shelf_layout.py -o shelf-02-layout-v2
```

comparison.png 中红色为矩形边线，蓝色为回退到未知的格子。shelves.png 是单独的二值货架图层，白色表示货架。processing.json 保存每排四角的地图坐标，单位米。标注版仅供复核，不代表通道可通行。

## 按地面高度和命中比例重新投影

在 Docker 中使用已有的 -loop 或 -frames 目录及其原始录包。查看已生成的 shelf-07 结果直接执行最后一行。

```bash
source /opt/ros/humble/setup.bash
cd /workspace/agibot_ws/src/x2_loop
python3 occupancy.py shelf-07-loop -o shelf-07-occupancy-v2
python3 /workspace/test/real_robot/real_mapping.py view shelf-07-occupancy --2d
```

输出目录名必须是新名称。默认沿用输入的 XY 范围、5 cm 分辨率、量程和三维定位点云。按拟合平面的有符号距离选择离地高度，实验参数为 `--low 0.13 --high 1.50` 米。单平面模型适用于平地。按实际机身外廓核对低矮和悬空障碍。

- 每个体素每帧最多计一次，同帧命中优先于穿过。命中比例采用 (命中帧数 + 1) / (命中帧数 + 穿过帧数 + 2)。至少 3 帧命中、首末间隔至少 0.5 秒且比例达到 0.50，判为稳定障碍。
- 至少 2 帧命中、间隔至少 0.2 秒且比例达到 0.30 的体素，在竖直方向连续三个高度格或沿水平直线两侧有相邻支持时也可保留。任一高度有障碍即标黑。原图白格中至少一个体素被穿过 3 帧且比例不高于 0.25，整列均无上述弱命中时保留白色。其余为未知。
- comparison.png 左为原图、右为重投影。periods.png 按采集时长三等分，黑色代表至少两帧命中且命中不少于穿过的体素投影，白色仅表示有观测。processing.json 记录三值变化及共同观测区内黑格到另一时段最近黑格的双向距离统计。该距离受观测角度和覆盖范围影响。
