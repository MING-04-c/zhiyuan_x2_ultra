# 灵犀 X2 商品图片采集

在宿主机运行 `docker exec -it -w /workspace x2-sim bash`。容器内执行以下命令。初次安装或修改后重新构建，新终端加载两份环境脚本。

```bash
cd /workspace
source /opt/ros/humble/setup.bash
colcon build --base-paths src --packages-select x2_wrist_cameras
source install/local_setup.bash
```

## 采集方式

以下命令任选一条。采集右腕画面时把商品移到相机前，改变朝向、距离、光照和背景。预览窗口按 Q 或 Esc 退出，终端可按 Ctrl+C。

```bash
# 右腕手动采集，窗口获得焦点后按空格保存，每轮一张，最多 100 轮
ros2 run x2_wrist_cameras collect --side right --label oreo --manual --count 100
# 双腕自动采集，首次收到画面即保存，之后间隔至少一秒，30 轮共 60 张
ros2 run x2_wrist_cameras collect --side both --label oreo --interval 1 --count 30 --preview
# 头部彩色图，使用 X2 的 ROS 域
ROS_DOMAIN_ID=0 ROS_LOCALHOST_ONLY=0 ros2 run x2_wrist_cameras collect --side head --label shelf --count 30
# 原有的一次性抓拍
ros2 run x2_wrist_cameras snapshot --side left
```

腕部通过 SSH 连接 PC2，默认 `--host agi@10.0.1.41`。PC2 需有 Python 3、OpenCV、相机访问权限和可用的 V4L2 彩色接口。左腕 243223071283，右腕 412622271105，换机时核对 snapshot.py 的 CAMERAS。连续模式一次打开设备，退出后释放。双腕并发读取，各自记录 PC2 读帧后的主机时间，帧间无硬同步保证。头部订阅 `/aima/hal/sensor/rgbd_head_front/rgb_image/compressed`，时间来自 ROS 消息头。

## 数据位置

collect 默认写入数据目录的 `out/snacks/<商品名>/<时间_随机编号>/`，可通过 `--output-dir` 指定根目录。数据目录在容器里是 `/x2_data`，对应宿主机的 `/home/robot/project/zhiyuan/x2_data`。每轮包含 JPEG 原图与 metadata.json。预览文字仅在窗口显示。商品名用于整理采集批次，标注实例轮廓时以每张图的实际内容为准。保留一批独立拍摄的样本做验证。

本工具输出 RGB 识别训练素材。抓取测距还需同一设备的深度、相机参数、手眼外参与关节姿态。
