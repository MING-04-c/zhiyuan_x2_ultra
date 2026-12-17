# X2 真机建图与二维投影

这份流程用原厂手柄和有线连接采集，在 `x2-sim` 容器内建图。现有 `shelf-07-occupancy` 是按这套二维投影参数生成的样例。

## 1. 采集和回环

接好网线，在宿主机桌面终端进入容器。首次启动容器见 [Docker 指南](DOCKER.md)。网口配置和真机话题见 [真机接线说明](real_robot.md)。

```bash
docker exec -it -w /workspace/agibot_ws/src/x2_loop x2-sim bash
```

以下命令在容器内执行。每轮用新的地图名，示例用 `shelf-08`。

```bash
source /opt/ros/humble/setup.bash
python3 x2_loop.py map shelf-08
```

1. 原地站稳，等终端显示「已开始录包」。检查 RViz 里的墙角和轨迹，校正雷达约 10 Hz，IMU 约 200 Hz。
2. 从能看到固定墙角的位置出发，用原厂手柄慢走、缓转。记录起点和朝向，尽量从各通道扫到货架侧边及两端。记下玻璃和镜面的位置。
3. 回到起点和原来的朝向，先用手柄停稳，再在采集终端按一次 Ctrl+C。等脚本出图结束。原始录包在 `shelf-08/bag`，逐帧图在 `shelf-08-frames`。回环通过时还会生成 `shelf-08-loop`。
4. 生成地图后检查 `processing.json` 的配对帧数、最大间隔和起终点位置差。遇到低频、有效点骤减或静止时轨迹持续走动，参照 [现场诊断](field_test.md) 检查对应时段。

## 2. 生成地面高度投影

在同一容器内运行。优先用通过回环并检查过的 `-loop` 图，只有逐帧图时用 `-frames`。脚本通过参考图的 `processing.json` 找原录包。

```bash
cd /workspace/agibot_ws/src/x2_loop
reference=shelf-08-loop
if [ ! -f "/workspace/agibot_ws/maps/$reference/projected_map.yaml" ]; then
  reference=shelf-08-frames
fi
python3 occupancy.py "$reference" -o shelf-08-occupancy --low 0.13 --high 1.50 &&
python3 /workspace/test/real_robot/real_mapping.py view shelf-08-occupancy --2d
```

二维网格为 5 cm。脚本先拟合地面，再用离地 0.13～1.50 米窗口统计每个三维体素被命中和被射线穿过的帧数。连续结构有独立保留规则。窗口高度来自本次离线实验，现场需核对低矮和悬空障碍。输出沿用输入的三维 PCD 和轨迹坐标。

## 3. 查看和复核

```bash
python3 /workspace/test/real_robot/real_mapping.py view shelf-07-occupancy --2d
```

| 文件 | 用途 |
| --- | --- |
| `comparison.png` | 左为原二维图，右为重投影 |
| `periods.png` | 按采集时间三等分，检查墙和货架在各时段的位置 |
| `projected_map.pgm`、`projected_map.yaml` | 二维占据地图，黑色为障碍、灰色为未知、白色为空闲 |
| `map_merged.pcd`、`trajectory.csv` | 三维地图及雷达位姿 |
| `processing.json` | 采集来源、拟合地面、格子变化和分时段对照 |

`shelf-07` 使用 2,475 对同步点云与位姿。回环版有 37,234 个障碍格，新版有 20,593 个。原来的 18,742 个障碍格转为未知，原黑格或灰格转为空闲的数量为零。已验证离线重投影，真机通行还需核对货架外沿、通道净宽、玻璃边界和未知区。区域编辑和定位见 [地图标注](real_robot.md#map-deal) 和 [真机定位与导航](real_robot.md#real-nav)。

## 4. 地图目录

容器里使用 `/workspace/agibot_ws/maps/`。日常查看以 `shelf-07-occupancy` 为入口，`shelf-07-loop` 用于回环基准对照，`shelf-07` 保留录包。旧版三排货架标注在 `shelf-02-layout`，位置基于当时地图和手画的轮廓。实验截图位于 `mapping_review/`，原始录包与成图的对应关系见各成图目录的 `processing.json`。新图继续使用不同目录名。
