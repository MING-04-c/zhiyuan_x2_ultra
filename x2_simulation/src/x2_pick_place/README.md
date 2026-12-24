# X2 单臂抓取仿真

在 x2-sim 容器内运行，使用 Python MuJoCo 3.3.7、NumPy、SciPy 和 OpenCV。脚本独立载入 x2_urdf_v1.4/scene_test1.xml，在内存中添加托台、60 g 红盒、俯视 RGB-D 相机和侧视录像相机。全程离线。

```bash
cd /workspace
source /opt/ros/humble/setup.bash
colcon build --base-paths src --packages-select x2_pick_place
source install/local_setup.bash
ros2 run x2_pick_place sim_pick --video
ros2 run x2_pick_place sim_pick --offset-mm 25
```

输出在 log/x2_pick_place/<偏移量>mm/。同一偏移量重跑会刷新截图，带 --video 时刷新 pick.mp4。

按颜色分割单一红盒，用顶面深度和已知盒高求中心，求解右臂七关节预抓取、抓取和试提姿态。固定躯干，右臂按插值关节角运动。夹爪由模型位置执行器驱动，盒子由接触和重力决定运动。使用椭圆摩擦锥、调高的阻抗比和盒体扭转摩擦。保持 0.5 秒后，要求两侧指尖仍接触、盒子离开托台且中心升高至少 40 mm。

此实验只评估上述几何和接触条件。实机腕部相机标定、商品识别、全身平衡和抓取后的放置需要另行验证。

## 固定底座上半身阶段一

阶段一使用固定关节角序列验证上半身控制链。它不调用导航、视觉、底座对位或手眼标定。配置文件中的角度单位是度，夹爪开度范围是 0 到 1。阶段里没有填写的关节保持启动时的角度。

先在不执行的情况下查看配置展开结果：

```bash
ros2 run x2_pick_place fixed_grasp \
  --config /workspace/src/x2_pick_place/config/fixed_grasp.yaml
```

把 `fixed_grasp.yaml` 中的预抓取位、抓取位、抬升位和回撤位填成已经确认的关节角后，实际执行：

```bash
ros2 run x2_pick_place fixed_grasp \
  --config /workspace/src/x2_pick_place/config/fixed_grasp.yaml \
  --execute
```

执行器使用 `/mc/upper_body_command` 持续发送完整的双臂和双夹爪目标。右手抓取时左手开度会继续沿用启动时反馈。动作顺序由 YAML 中的 `phases` 决定，当前模板包含张爪、预抓取、抓取、闭爪、抬升和回撤六个阶段。

## 右腕蓝标瓶只读观测

在 x2_simulation 目录运行，依赖 Python 3、NumPy、SciPy、OpenCV 和 Tk。实时模式通过 SSH 登录 PC2，使用右腕 D405 和 pyrealsense2。退出按 Esc。下例的 60 和 20 需要换成实测瓶身直径、蓝标中心到期望夹持高度的向下距离（毫米）。省略 `--down-mm` 时使用蓝标高度。

```bash
python3 src/x2_pick_place/tools/wrist_bottle.py --diameter-mm 60 --down-mm 20 --record log/right_bottle_01
python3 src/x2_pick_place/tools/wrist_bottle.py --replay log/right_bottle_01
```

省略 `--record` 可只预览。录制到新目录，每个 NPZ 保存原始方向的彩色图、米制 XYZ、内参、时间信息、选择点（如有）、瓶身参数和变换。回放加 `--headless` 可逐帧打印结果。右腕显示旋转 180°，XYZ 保留光学系方向。左键选蓝标，右键恢复自动选择。黄框为蓝标，绿线和绿点为拟合轴和估计抓取点。紫色为深度空洞，青色十字是名义夹持中心。

适用直立圆柱瓶，需能看到蓝标和两侧弧形瓶壁。程序按实测半径拟合圆柱，提供 torso_from_tcp 时按躯干 +Z 判定瓶顶方向，缺少腕姿时沿用右腕原图光学 +Y 指向瓶顶的假设。蓝标框有效深度至少 60%，圆柱残差在 3 mm 内的点至少 72%，连续三帧各轴极差不超过 8 mm 才显示误差。这些是初始调试值。透明瓶壁、反光和遮挡需要实拍复核。

目标相对 TCP 的 XYZ 用夹爪基座轴表示，原点沿基座 +Z 偏移 135 mm。默认相机安装用 145 mm / 25° 草图。`--tcp-from-optical` 可传入实测光学系到 TCP 的变换。固定腕姿下可用 `--torso-from-tcp` 提供同姿态 TCP 到躯干的变换，移动后需重新提供。两个文件均为 4×4 空格分隔的刚体矩阵，平移单位米。回放使用录制时的参数。

## 右腕瓶身闭环离线演练

在宿主机 x2_simulation 目录运行。脚本用本地 lingxi-x2-ebv 镜像启动临时断网容器，挂载当前代码。指定 --out 时使用 .cache/servo 下的新文件名。

```bash
bash scripts/sim_bottle_servo.sh --axis y --bias-deg -15
bash scripts/sim_bottle_servo.sh --bias-deg 15 --response 0.8 --out .cache/servo/bottle_servo_01.json
bash scripts/sim_bottle_servo.sh --fault slip
```

从 right_reach.yaml 预抓取姿态开始，模拟直径 60 mm 的直立圆柱、蓝标和带噪深度。每步根据当前实测关节正解重新渲染三帧，经腕部测量、坐标变换和固定姿态 IK 求下一步。躯干 XYZ 分别为前、左、上。--axis x/y/z 只做指定轴对位；完整流程优先修正左右和高度，再逐步接近，每步最多 4 mm，各轴进入 2 mm 后模拟闭合和试提 20 mm。日志 trace 记录时间、关节指令和反馈、TCP、视觉误差、开度和步长。

--bias-deg 表示模拟右肘目标角减实测稳态角，初始实测姿态固定。--response 表示每次观测前实现的剩余位移比例。控制器沿用当前命令加上从实测姿态求出的关节增量。--fault 可选 depth、stall、empty、slip，分别模拟深度丢失、卡住、空夹和滑脱，预期以非零状态退出。夹爪间距和瓶子随动由场景设定，未模拟接触力、碰撞或遮挡。现场还需实测外参、开度与间距关系及实际响应。

## 右腕手眼和 TCP 离线标定

### 现场只读采样

在宿主机 x2_simulation 目录运行，脚本通过已挂载工作区的 x2-sim 容器读取数据。手眼组先固定躯干，让右腕看见静止的箱角、台阶等多层次表面，避免仅有平面。无需棋盘。登录 PC2 后，每次腕姿停稳输入一次 `train` 或 `test`，输入 `q` 退出。可用同一目录续采。程序只读取相机、机器人时钟和关节信息，换姿由操作者完成。

```bash
bash scripts/collect_wrist.sh log/right_cal_01 hand_eye
```

先采一帧，检查终端出现「已保存 hand_eye」和关节极差，再继续采不同姿态。手眼组保存米制 XYZ、彩色图和内参。支点组在实际夹持中心约束到同一固定点后另行采集，只读取关节。两组各建议 8–12 个不同腕姿，其中至少 2 个独立留出姿态用 `test`，其余用 `train`。两组都完成后再运行求解。

```bash
bash scripts/collect_wrist.sh log/right_cal_01 pivot
python3 src/x2_pick_place/tools/calibrate_wrist.py log/right_cal_01/poses.json --out log/right_fit_01
```

清单按机器人时钟记录最接近曝光的实测右臂角。采样检查前后各至少 150 ms，反馈间隔最大 50 ms，各关节实测极差上限暂定 0.15°。若 35 ms 内有运控目标，附记目标值和目标减实测的角度差。固定偏差仅供分析，求解使用实测值。缺少目标也可采样。停稳或深度检查失败时，可在当前窗口重采。

### 手动整理清单

已有录制数据也可手动配对曝光时刻的实测右臂关节角。每帧要看见同一片静态区域，可用 roi 排除夹爪、手臂和移动物体。支点组保持相同夹爪开度，用夹具将实际夹持中心约束在同一固定点，改变腕姿。若使用带偏移的探针，求得的是探针尖端位置。

每组建议 8–12 个以上不同姿态，绕两个以上方向旋转，至少 4 个 train 和 2 个 test。以下 poses.json 仅示意格式，需补齐独立数据。right_rad 顺序为肩 pitch、roll、yaw、肘、腕 yaw、pitch、roll，单位弧度。也可将 right_rad 换成 torso_from_wrist，即 right_wrist_roll_link 到 torso_link 的 4×4 矩阵。frame 路径相对清单解析，xyz 必须为同一彩色图网格下的米制逐像素点云。每帧可用 roi 按图像像素多边形选择静态场景。

```json
{
  "serial": "412622271105",
  "hand_eye": [
    {"split": "train", "frame": "right_bottle_01/1798030704213278709.npz", "right_rad": [0, -0.3, 0, -1.4, 0, 0.1, 0], "roi": [[80, 60], [540, 60], [540, 420], [80, 420]]}
  ],
  "pivot": [
    {"split": "test", "right_rad": [0, -0.4, 0, -1.5, 0, 0, 0.1]}
  ]
}
```

深度点云通过多帧 ICP 配准，再结合 URDF 腕姿拟合 T_wrist_camera。每对帧至少需 200 个有效点和 20% 静态场景重叠率。关节与 RGB-D 时间必须配对，场景在采集期间保持静止。ICP 以安装草图作为初值，建议采样时相邻腕姿小步变化，覆盖两个以上旋转方向。棋盘、已知尺寸物体和相机畸变参数都不参与求解。

```bash
python3 src/x2_pick_place/tools/calibrate_wrist.py log/poses.json --out log/right_fit_01
python3 src/x2_pick_place/tools/wrist_bottle.py --replay log/right_bottle_01 --tcp-from-optical log/right_fit_01/tcp_from_optical.txt --headless
```

report.json 统计 ICP 配准质量、训练和留出腕姿对的闭环残差、以及固定支点残差。初始筛选门槛为留出最大平移残差 ≤5 mm、旋转残差 ≤2°，支点最大残差 ≤5 mm。超限仅保存报告。通过后导出 wrist_from_optical.txt、wrist_from_tcp.txt 和 tcp_from_optical.txt。支点法求 TCP 平移，朝向沿用夹爪基座。深度场景配准残差是环境几何一致性指标，不是相机绝对精度保证。留出残差和真实夹持中心仍需实物复测。回放可用 --tcp-from-optical 加载新外参，可按录制时腕姿提供 --torso-from-tcp。

## 社区 X2 模型离线识别

在宿主机进入本包目录。已缓存的模型通过 SHA-256 校验后会复用。模型来自 [AgiBot-Community 的 X2 比赛项目](https://github.com/AgiBot-Community/raicom2026-agibot-X2/tree/a97761820b398b6cab12b632ce9f313c394eeb7e)，使用及分发前请核对上游授权。

```bash
bash tools/fetch_vision.sh
uv run --no-project --with onnxruntime==1.32.0 --with opencv-python-headless==5.1.0.95 python tools/snack_vision.py photo.jpg --out /tmp/x2_detection
```

默认 yoloe_task4.onnx 包含面包、塑料袋、药盒、纸杯等提示词。可加 `--model ~/.cache/x2_grasp/best.onnx` 切换到药盒、纸杯、小面包三类模型。输出 preview.png、实例掩膜及 detections.json。掩膜内部距边界最远的像素只是候选观测点。没有深度时三维点为 null。加 `--depth depth.npy --intrinsics FX FY CX CY` 传入同帧、与彩色图配准的浮点米制深度图和去畸变后的彩色内参，取局部有效深度中位数，输出相机系表面点。透明包装可能返回背景深度。尚未接手眼标定、真机或下述策略。

## MuJoCo 单步强化学习

在 x2-sim 容器内按前文构建并加载工作空间，再运行

```bash
M=$(ros2 pkg prefix --share x2_pick_place)/models
ros2 run x2_pick_place grasp_rl --model "$M/ggcnn.onnx" --policy "$M/policy.json" --out /workspace/log/x2_grasp_eval
ros2 run x2_pick_place grasp_rl --model "$M/ggcnn.onnx" --out /workspace/log/x2_grasp_train
```

第一条评估随包策略，第二条从头训练再评估。输出目录内同名文件会覆盖。每例保存初始深度、抓取质量图、候选像素以及更新后的深度 NPZ。JSONL 记录目标、成功与否、提升毫米数和奖励。训练日志的 method 是动作索引。训练只写输出目录内的 policy.json。

视觉使用 [GG-CNN Cornell v0.1](https://github.com/dougsm/ggcnn/releases/tag/v0.1) 的质量分支。转换可在安装 CPU PyTorch 2.8 和 onnx 1.17 的环境执行 `python tools/export_ggcnn.py ggcnn_weights_cornell.zip ggcnn.onnx`。原许可见 tools/LICENSE.ggcnn。俯视相机中央 300×300 区域按已知托台高度分割单件物体，在前景取质量峰值，反投影后按托台和顶面估计中心高度。固定侧向夹取，未用网络预测的角度和宽度。

策略是单步上下文赌博机。两帧间模拟横移，在接近前一次性决定抓点。首次抓点到第二帧深度中心的平面距离按 12、30 mm 分三档，动作沿差向量修正 0%、50%、100%、125%，每轴限制 50 mm。每档按动作平均回报选最大值，未覆盖的档回退到 100%。奖励为成功指示量加最多 0.1 的提升高度奖励。训练 12 组各试四个动作。评估中相同目标复用确定性仿真结果。

本机 9 组独立测试配置中，原红色中心 9/9，首次 GG-CNN 5/9，第二帧深度中心 9/9，学习策略 9/9。仅三组静止、六组横移，同一刚性盒，训练和评估共享几何与物理参数。结果不能用于推断实际商品成功率。抓取过程中没有再观测、滑落恢复或重抓。社区 YOLOE 仅在离线照片上单独验证。

## 真机相机预览和 YOLOE

在容器的 `/workspace` 执行 `./scripts/preview_snacks.sh` 看实时画面，或加 `--offline` 打开本地照片。采集、审核轮廓、训练和加载新权重的步骤集中在 [商品识别与 YOLOE 训练](../document/商品识别与模型训练.md)。

### 离线模型

工作空间 .cache/yoloe 中的 segment.onnx、text.onnx、bpe.gz 分别对应 YOLOE、MobileCLIP 和 CLIP 词表。模型按工作空间挂载到容器。导出脚本 tools/export_open_vocab.py 使用 PyTorch 2.8、Ultralytics 8.3.228 和 ONNX 1.17，输入为 Ultralytics assets v8.3.0 的 yoloe-11s-seg.pt 和 mobileclip_blt.ts。词表来自 OpenAI CLIP 的 clip/bpe_simple_vocab_16e6.txt.gz，存为 bpe.gz。各权重及词表遵循上游许可。

## 头前双目定位与腕部观察

在 `x2-sim` 容器的 `/workspace` 运行只读预览：

```bash
./scripts/preview_snacks.sh --grasp
```

点「双目取帧」，选左腕或右腕，再点击零食轮廓。程序配对时间差不超过 5 ms 的前视左右图，用出厂 `CameraInfo` 校正鱼眼并做视差匹配。在校正左目上用比赛 YOLOE 分割零食，将轮廓内部的有效深度反投影，并用采图时刻的 TF 转到 `torso_link`。观察位会以 200–320 mm 的距离让腕相机看向目标。缺腕相机 TF 时使用 145 mm / 25° 的安装估计。该路径按关节限位、X2 碰撞模型和双目可见点云检查，直达受阻时会试先抬高再靠近。点云只覆盖双目可见且有有效视差的区域。

需要由现场操作员试做抬手时，等机器人站稳后运行：

```bash
./scripts/preview_snacks.sh --execute-observation --community --wrist-source ssh --rgb-only
```

如果腕部彩色图由机载 ROS 发布，可改用 `--wrist-source ros`。打开「腕部观察」后点「双目取帧」，程序会从稳定站立自动切换到 URS，确认状态 100 后采集图像。先选一侧腕，再点击目标。点击会自动求解并在检查通过后发送对应侧的观察轨迹。全程沿用当前夹爪开度。Esc 或「停止发送」可中止发送。每次尝试前用新双目帧确认现场，程序会报告超时、模式不匹配、路径受阻和关节跟踪问题。到位后预览同侧的新腕图，按比赛模型对所选类别做复识别。同类别的结果仍需确认是同一件物品。诊断日志包含目标、轨迹结果和腕图状态，实时预览可点「诊断日志」查看。

「保存复核结果」保存叠加图、结果 JSON 和 NPZ。「打开 RGB-D」兼容已有的配准快照，供离线复核。若要看硬盒抓取候选，取消「腕部观察点」，输入实测盒厚并点击完整可见的硬盒。绿色标记是候选中心，蓝线是夹合轴，橙色箭头是接近方向。「几何示例」内置两组预置轮廓用于检查这套显示。

## 桌面盒装物品抓取闭环

第一版以站定的 X2、单侧 OmniPicker 和桌面上一只不透明硬质盒装物品为工况。抓取入口加载比赛任务 4 发布的 ONNX 权重。先用 `yoloe_task4.onnx` 检测，当前帧无检测结果时再试比赛项目的三类分割模型 `best.onnx`。预览保留检测类别和实例掩膜，供人工点选。启动脚本会按上游提交校验文件。 [YOLOE 权重](https://github.com/AIMA-Community/raicom2026-agibot-X2/blob/a97761820b398b6cab12b632ce9f313c394eeb7e/yoloe_task4.onnx) · [比赛专用权重](https://github.com/AIMA-Community/raicom2026-agibot-X2/blob/a97761820b398b6cab12b632ce9f313c394eeb7e/best.onnx)

```bash
./scripts/preview_snacks.sh --grasp
```

有真机相机时点「双目取帧」，也可离线打开已配准的 RGB-D 快照。识别结果标出模型名。取帧时要求盒面完整可见，填所见盒面到背面的实测厚度。点击要抓的硬盒，再保存复核结果。

```bash
ros2 run x2_pick_place sim_pick --closed-loop --target-shift-mm 25 --video
```

仿真使用俯视 RGB-D 对红盒做颜色分割。初次定位后将手臂置于预抓取位，再注入横移并重新取帧。位移不超过 40 mm 时用新目标重新求解接近和试提。保持后重新观测，要求视觉估计升高至少 40 mm 且水平漂移不超过 25 mm，同时用双侧指尖接触、物体高度和离开托台作仿真验收。日志目录保存抓前和试提后图像及 `closed_loop.json`。用 `--target-shift-mm 45` 可验证到接触前停止。阈值和固定侧夹姿态用于这个仿真工况。

### 小幅整机对位和直线夹取仿真

在容器 `/workspace` 运行：

```bash
python3 src/x2_pick_place/x2_pick_place/sim_pick.py --straight-pick \
  --front-offset-mm 18 --offset-mm 20 --target-shift-x-mm 10 --target-shift-mm 15 \
  --video --out /x2_data/out/straight_pick
```

先根据初次看到的目标按左右、前后分别移动，整机平移总量上限 60 mm。停稳后复测并转入腕部观察。腕图测得的小偏差逐轴修正，接近沿前后轴直线推进，闭爪时保持位姿，试提沿竖直轴抬升。夹爪保持水平侧夹姿态。报告记录整机位移、腕部修正、每段直线偏差和仿真夹取结果。整机定位在 MuJoCo 中用浮动基座平移验证动作顺序，真机对位和腕部度量的执行入口与验收范围见下节。

### 点选零食执行第 2–4 步

在 `x2-sim` 容器的 `/workspace` 中启动：

```bash
./scripts/preview_snacks.sh --execute-localization
```

只测试头部识别、整机对位、抬腕和腕图复识别时，用 `./scripts/preview_snacks.sh --execute-localization --rgb-only`。这个组合保留头部双目测距，腕部用 V4L2 彩色图，无需 pyrealsense2。到位后程序重新打开所选侧彩色流，在新图中标出同类实例，并提示人工核对。默认模式在缺少 SDK 时也走此流程。

前视双目连续 3 秒未收到两侧时间戳均前进的帧时，已取的执行快照失效。执行中会停止本轮指令发送。连续 12 秒没有新同步帧时预览重建本地 ROS 订阅，日志记录中断和重订阅。恢复后重新取帧、点选。

头部首次识别和移动后复拍都用双目深度选取近处操作区，切为最多三个横向重叠的视窗，分别送入比赛模型。预览用细矩形标出视窗，实例轮廓与点选仍在原图坐标。

在 PC2 登录弹窗中登录，打开「腕部观察」，点「双目取帧」，选左腕或右腕，再点击零食轮廓。点选会启动真实动作。Esc 停止发送。窗口显示阶段，预览的诊断日志记录对位反馈、失败阶段和结果。成功时显示同侧腕图的绿色轮廓及 `torso_link` 表面点 XYZ，保存复核结果可查看 `observation_plan.correction_m`（腕测减头测，单位米）。本入口到腕部复定位结束。原来的 `--execute-observation` 仍可单独测试抬腕。

2. 检查所选侧 SDK 的彩深帧、里程计和腕 TF 后，以躯干前方 500 mm、同侧 220 mm 为初始工作点，左右、前后逐轴对位。每轴 15 mm 内可跳过，要求平移向量限幅 45 mm，相对对位起点的实测平移超过 200 mm 或偏航绝对值超过 30° 时中止。分轴运动时，偏离本段轴线超过 60 mm 或越过本段目标超过 30 mm 时中止。停稳后及切换 URS 后，每轴位置误差须在 16 mm 以内。根据反馈切换站立、行走和 URS。停稳后重新取头部双目帧，按类别和里程计补偿后的位置关联同一实例。
3. 用复拍的目标、场景点和腕姿执行观察 IK。观察轨迹按时间推进，允许稳定的关节跟踪偏差。到位判定使用实测关节正解得到的腕相机指向，需连续稳定 0.35 秒且与目标预测方向相差不超过 35 mm，再进入腕部复识别。URS 状态、反馈时效、指令限位、轨迹超时和相机指向检查仍有效。
4. 用到位后 D405 的原始彩色图和同像素米制 XYZ 再次定位。通过 SSH 往返和只读 GetMcAction 测量相机主机、预览容器与机器人之间的时钟偏移。输出腕光学系与躯干系表面坐标，记录时间误差估计和外参来源。缺少显式彩色光学 TF 时采用 145 mm / 25° 安装估计。

PC2 的 Python 需可导入 `pyrealsense2`、`cv2` 和 `numpy`。头部复拍和腕部关联的初始距离门限分别为 65 mm、75 mm。对位以约 50 Hz 请求速度，每次按 `/aima/mc/common/state` 的 `speed_status` 读取对应轴和方向的速度边界。等待速度源确认时按剩余距离发送低速指令。确认本源且仍稳定站立时，前后请求 0.10 m/s、左右请求 0.80 m/s，按周期更新。进入行走或观测到本轴任一方向移动至少 8 mm 后，横移请求 0.80 m/s，前后按剩余距离请求 0.02–0.08 m/s。每轴 10 秒超时后停发运动指令并记录停稳位移。

随附 AimDK v1.1.0《走跑控制接口》给出的静止起步参考量级为前后约 0.1 m/s、横向约 0.5–0.7 m/s，实际门槛随基座模型和固件变化。速度接口为开环，无法保证落点精度。当前微移请求可能无法起步，45 mm 内的位移与制动距离仍待实测。手册建议高精度定位使用导航接口。实际腕部标定误差、抬手入镜与整机停稳需要现场验收。

### 真机阶段与反馈

| 阶段 | 使用的数据和动作 | 进入下一阶段的条件 |
| --- | --- | --- |
| 头部粗定位 | 比赛模型从校正后的左目图像输出实例掩膜，用双目视差反投影，取拍摄时刻的 TF 转到 `torso_link`。 | 目标唯一，深度、外参和可达性检查通过。 |
| 到预抓取位 | 从实测关节状态求解 TCP 位姿，检查整段路径的关节限位、夹爪开口和桌面净空。姿态要给同侧腕部 D405 留出视野，并处于实测有效测距范围。 | 手臂到位并停稳。 |
| 腕部精定位 | 把头部三维目标投影到同侧腕部图像作为搜索范围。用腕部同帧 RGB-D 的掩膜或局部盒面几何关联同一盒子，结合手眼外参和采集时关节反馈得到修正。 | 同一目标、有效深度、位置和角度修正均在工位容差内，修正后的路径检查通过。 |
| 接近并闭爪 | 预开到实测盒宽加净空对应的指间距。到夹取位后下发闭合开度，记录夹爪实际开度、速度、状态和故障码。 | 实际反馈稳定，处于由该盒实测得到的开度范围内。 |
| 试提和验收 | 小幅抬升并短暂停住。头部确认盒子实际离开桌面，腕部观察盒子相对夹爪是否滑动。 | 稳定持物开度与离桌证据同时成立。多帧仍遮挡时记为无法确认。 |

头部用双目视差，腕部用 RGB-D 配准，三维结果在同一躯干系比较。腕部目前已经能采图和原始 Z16 深度，现有采集桥以收到消息的时间写 ROS 时间戳。精定位入口改用 PC2 SDK 获取彩深配准和采集时间，手眼外参与夹爪 TCP 仍待实测标定。用同一个固定参考点在多个腕姿态下复测三维误差。 [腕部链路现状](../document/腕部视觉与取放.md) · [头部相机接口](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/hal/sensor.html)

真机执行设计为单一 AimDK 上肢发布者，在 URS 下持续维护双臂和双爪目标，按 `hand_sub_mode=1` 发左右开度。订阅 `/aima/hal/joint/hand/state` 读实际反馈。上肢接口的参数是开度目标。夹爪反馈中的力矩可作为诊断信息。X2 IK 的 MDI 用于人工核对末端位姿。 [AimDK 上肢控制](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/control_mod/upper_body_control.html) · [夹爪反馈](https://x2-aimdk.agibot.com/zh-cn/latest/Interface/control_mod/endeffector.html) · [X2 IK 模块指南](https://github.com/AIMA-Community/Agibot-X2-IK-upper-body-control/blob/main/docs/MODULE_GUIDE.md)

### 失败分类与重抓

| 观测结果 | 处理和可调参数 |
| --- | --- |
| 找不到目标、深度不足、腕头定位不一致 | 停在观察位重新取帧。优先核对深度有效比例、曝光、时间差和标定误差。目标有多个或外参缺失时等待人工重新选定或复测。 |
| 空夹，开度接近空闭基线，盒子仍在桌上 | 确认盒子仍受桌面支撑后张开，退回已验证的预抓取位。按新帧和新盒面重算中心。依据观测只修正一个最有证据的因素，例如横向偏差或接触深度。 |
| 盒子随爪抬起后滑动 | 若仍夹持，先放回确认过的支撑面，再张爪复看。优先试更居中的夹取位置或更缓的试提，重新验证盒宽与开度。 |
| 提升后视觉遮挡 | 保持当前夹持并复看，必要时人工确认。 |
| 碰撞迹象、夹爪故障、关节和夹爪反馈过期或路径超限 | 终止本次自动流程并保持现场处置权，待确认状态后重新开始。 |

初版拟只允许一次自动重抓，条件为机器人反馈正常、盒子已回到稳定支撑面、目标重新定位且路径复核通过。每次保存头腕图像时间、模型名、深度质量、三维残差、抓取参数、夹爪反馈和失败原因。先测空闭及夹标准盒的开度分布，再用实测定位误差和工位净空定位置、角度和试提门槛。每轮调整一个参数，复测相同摆位。比赛执行服务存在超时强制报成功的分支。 [比赛执行服务](https://github.com/AIMA-Community/raicom2026-agibot-X2/blob/a97761820b398b6cab12b632ce9f313c394eeb7e/src/grasping/grasping/x2_grasp_executor_server.py#L164)

后续现场验收包括同侧腕部手眼复测、无物体走位、夹爪开度标定、单次抓取和失败重抓。

### 145 mm / 25° 腕相机观察与抓取仿真

在 Docker 的 `/workspace` 执行以下命令。MuJoCo 用顶视 RGB-D 定位单个红盒，依据安装草图求右腕观察逆解，在腕部 RGB-D 中再次检出盒面、更新位置，然后夹持、试提并核对双指接触和视觉高度变化。

```bash
python3 src/x2_pick_place/x2_pick_place/sim_pick.py --wrist-guided --target-shift-mm 15 --video --out /x2_data/out/wrist_pick_demo
```

`pick.mp4` 记录观察和夹取动作，`wrist_detection.png` 是模拟腕相机确认图，`closed_loop.json` 记录修正量和抬升结果。观察阶段采用运动学插值；此路径未作真机碰撞验收。测试物体为已知尺寸的红盒，颜色分割用于验证几何和动作。真实头部 YOLOE 预览点选目标后优先采用相机 TF，缺少相机 TF 时使用同帧腕关节 TF 和安装草图估算腕相机光学坐标。
