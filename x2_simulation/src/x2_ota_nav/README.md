# X2 机载导航接口

真机操作按 [OTA 导航手册](../document/真机机载导航.md)。手册包含当前地图检查、重定位、RViz 取点、固定工位和任务控制。

本包通过 AimDK 的 `/aima/te/pnc_task_request` 发送任务，订阅 `/aima/pnc/pnc_task_response` 获取结果。定位、规划和避障在机器人上运行。 [智元导航接口](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/perception/navigation.html)

## Python 接入

Python 调用时初始化 rclpy 后使用 x2_ota_nav.client.Navigator().goto_station(station, config)，独立节点同步等待。仅 FINISHED 表示导航完成，抓取前另行复核工位。失败返回 FAILED。超时、定位中断或命令行 Ctrl+C 会请求停止并返回 UNKNOWN。通信中断时无法保证停车，紧急情况用原厂手柄或硬件急停。

同一用户目录的 go 互斥。结果未知或进程异常退出时，~/.ros/x2_ota_nav.pending 保存地图和任务编号。查询原任务并在机载端确认任务结束、机器人停稳后，手动移走该文件再启动新任务。

## 官方任务监控

在已加载环境的容器中，运行 `ros2 run x2_ota_nav task status` 查询一次。
实时监控在两个终端分别运行以下命令。

```bash
ros2 run x2_ota_nav task_monitor
rviz2 -d /workspace/src/x2_ota_nav/config/task_monitor.rviz
```

绿色箭头表示当前位姿，蓝线表示最近的实际轨迹。红箭头只显示观测到的同图二维 PNC 目标，十秒无匹配反馈即隐藏。监控启动前发布的目标可能不可见。黄色文字为任务状态，中文缺字时以终端日志为准。任务空闲时忽略缓存的导览字段。地图显示依赖 /map 与 RViz 的 OpenGL 渲染。

## 本地路线

若需要独立执行本地单点导航序列，在已有实测坐标的工位 YAML 副本中增加顶层字段，例如

```yaml
routes:
  测试路线: [shelf_01, delivery]
```

`ros2 run x2_ota_nav task start 测试路线 --config /workspace/route.yaml` 只预览。追加 `--execute` 会实际移动机器人，按顺序调用现有导航客户端，每个点必须返回 FINISHED 才继续。仅包含移动，不执行官方讲解或抓取动作。请先核实地图、工位及现场条件。若结果未知，请现场核对停车和任务状态。

## Docker 内的 Qt 任务窗口

在已启动且挂载显示器的 x2-sim 容器终端运行：

```bash
/workspace/scripts/mission_view.sh
```

窗口直接使用容器内 ROS 2 Humble 和 PyQt5。旧版镜像可以在 /x2_data/mission-qt 下使用解包的 Jammy python3-pyqt5、python3-pyqt5.sip 及中文字体。
默认数据库路径为 /x2_data/missions/library.sqlite。加 --offline 只打开缓存。

左侧按地图选择本地路线。新建路线时自动开启“添加点位”，点击地图并拖出朝向箭头。选中已有点后添加会插在该点之后。关闭“添加点位”即可拖动浏览。右侧可编辑坐标、讲解词和停留时间。保存只写入本地库。连线表示访问顺序，实际路径由机载导航规划。

默认窗口接入真机，打开时查询地图、任务列表和状态。选择本地路线后点击“开始”并确认后，按顺序向官方 PNC 下发各点，限速 0.2 m/s。开始前须排除运控异常并确保现场有人可以急停。每段启动前检查地图、定位和运控。导航中可暂停，收到暂停反馈后可恢复，恢复前重新检查运控。控制反馈超时会请求停止。暂停期间不计入单段 120 秒导航时限。

到点后通过 PlayTts 提交讲解。服务只确认受理，听完后由操作员点击“讲解结束，继续”。停留结束后自动进入下一点。导航暂停和恢复不控制语音或停留计时。停止会取消后续步骤，导航中会请求停止当前点。停止无法保证停稳或撤回已提交的语音，不能替代急停。结果未知时保留 ~/.ros/x2_ota_nav.pending 并阻止再次启动，须现场核实。

### 执行机载导览

窗口通过 /task_master/request 和 /task_master/response 的 UInt8MultiArray 传输 TaskEngineRequest 与 TaskEngineResponse。协议依据 X2 soc0 v1.1.4，依赖 Python protobuf。按地图查询官方列表，选择“官方保存”或“当前预设”条目后按任务 ID 查询详情。仅有历史记录的任务不能启动。地图虚线表示点位顺序。

点击“开始”并确认后，机载 TaskMaster 按原配置执行移动、讲解和动作，速度及停留时间由机载配置决定。启动和恢复前查询 GetMcAction。暂停、恢复、停止为全局指令，窗口仅在本窗口启动且当前任务与地图 ID 匹配时开放，操作前再次核对。切勿同时从其他客户端切换任务。状态回到空闲仅表示退出，执行结果以机载反馈为准。停止请求不能替代现场急停。

--read-only 只查看与编辑，--offline 只读缓存地图并编辑本地路线。新建与保存写入本地库。
