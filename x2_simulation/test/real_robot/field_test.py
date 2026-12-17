#!/usr/bin/env python3
"""X2 field trials. Starts sensor processing only, never a velocity bridge."""
import argparse
import csv
from datetime import datetime
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from statistics import median

import check_lio as diag
from real_mapping import ENVIRONMENT, MAPS, load_mapping_environment, map_session

CASES = {"still": "全程站稳，观察静止漂移", "walk": "远离玻璃，手柄短距离直行后停稳",
         "turn": "远离玻璃，手柄缓慢转向后停稳", "covered": "遮挡玻璃，沿标记路线平行经过",
         "glass": "同一路线同一朝向，玻璃未遮挡，保持间距"}
LABELS = ["原始雷达", "原始 IMU", "校正雷达", "校正 IMU", "LIO 里程计"]
HERE = Path(__file__).resolve()


def unique(prefix):
    MAPS.mkdir(exist_ok=True)
    return Path(tempfile.mkdtemp(prefix=datetime.now().strftime(prefix + "-%Y%m%d-%H%M%S-"), dir=MAPS))


def probe():
    root = unique("probe")
    print("接口检查目录", root, flush=True)
    commands = {
        "topics": ["ros2", "topic", "list", "--no-daemon", "--spin-time", "5", "-t"],
        "odom_tf": ["timeout", "6", "ros2", "run", "tf2_ros", "tf2_echo", "odom", "base_link"],
        "lidar_tf": ["timeout", "6", "ros2", "run", "tf2_ros", "tf2_echo", "base_link", "lidar_chest_front"],
    }
    for name, cmd in commands.items():
        result = subprocess.run(cmd, capture_output=True, text=True, timeout=16)
        text = result.stdout + result.stderr
        (root / (name + ".txt")).write_text(text)
        if name == "topics":
            if result.returncode:
                raise RuntimeError(text)
            for line in text.splitlines():
                if re.search("imu|joint|odom|motion|lidar|/tf|pose", line, re.I):
                    print(line)
        else:
            print(name, "发现变换，请核对时间和方向" if "Translation:" in text
                  else "本次未确认，请查文件（不等于硬件缺失）")
    print("可用空间 %.1f GiB" % (shutil.disk_usage(MAPS).free / 2**30))


def raw_trial():
    """Collect timing only, without rosbag, RViz, rectifiers or SLAM."""
    import time
    import rclpy
    from rclpy.qos import qos_profile_sensor_data
    from sensor_msgs.msg import PointCloud2, Imu

    root = unique("raw")
    print("原始数据基线目录", root, "保持静止，等待两路数据，随后采样 40 秒。", flush=True)
    rclpy.init(args=[])
    node = rclpy.create_node("x2_field_raw_monitor")
    streams = {diag.RAW: [], diag.RAW_IMU: []}

    def sample(topic, msg):
        stamp = msg.header.stamp.sec * 10**9 + msg.header.stamp.nanosec
        empty = topic == diag.RAW and (not msg.data or not msg.width or not msg.height)
        streams[topic].append(dict(received_ns=time.monotonic_ns(), stamp_ns=stamp,
                                   invalid=int(stamp <= 0 or empty)))

    try:
        for msg, topic in ((PointCloud2, diag.RAW), (Imu, diag.RAW_IMU)):
            node.create_subscription(msg, topic, lambda m,t=topic: sample(t,m), qos_profile_sensor_data)
        deadline = time.monotonic()+15
        while not all(streams.values()) and time.monotonic()<deadline:
            rclpy.spin_once(node, timeout_sec=.2)
        if not all(streams.values()):
            raise RuntimeError("未收到 " + "、".join(k for k,v in streams.items() if not v))
        for rows in streams.values():
            rows.clear()
        start = time.monotonic_ns()
        while time.monotonic_ns()-start < 40e9:
            rclpy.spin_once(node, timeout_sec=.1)
    finally:
        node.destroy_node()
        rclpy.try_shutdown()
    end = time.monotonic_ns()
    lines = []
    for topic, rows in streams.items():
        with (root/(topic.split("/")[-1]+".csv")).open("w",newline="") as f:
            w = csv.DictWriter(f, fieldnames=["received_ns","stamp_ns","invalid"])
            w.writeheader()
            w.writerows(rows)
        valid = [r for r in rows if not r["invalid"]]
        gaps = max_gap([{"received_ns":start},*valid,{"received_ns":end}], "received_ns")
        back = sum(b["stamp_ns"]<a["stamp_ns"] for a,b in zip(valid,valid[1:]))
        lines.append(f'{topic} 有效 {len(valid)}，无效 {len(rows)-len(valid)}，回退 {back}，'
                     f'最长帧头间隔 {max_gap(valid,"stamp_ns"):.1f} ms，最长接收空档 {gaps:.1f} ms')
    print(*lines,sep="\n")
    (root/"raw.txt").write_text("\n".join(lines)+"\n")


def capture(session, node):
    root = session.directory / "diag"
    print("待录包，保持静止。以 Recording... 为计时起点。", flush=True)
    with subprocess.Popen([sys.executable, "-u", "-c",
                           "from check_lio import record; from pathlib import Path; import sys; record(Path(sys.argv[1]))",
                           str(root)], cwd=HERE.parent, start_new_session=True) as child:
        try:
            if not session.wait_until(node, lambda: child.poll() is not None, 130):
                raise RuntimeError("录包未按时完成")
        finally:
            if child.poll() is None:
                print("提前结束测试，等待本轮录包关闭数据库。", flush=True)
                child.wait()
        if child.returncode:
            raise RuntimeError(f"录包未完成，请检查 {root}")
    print("录包结束，自动结束本轮建图。", flush=True)


def max_gap(rows, key):
    return max(((int(b[key])-int(a[key]))/1e6 for a,b in zip(rows, rows[1:])), default=0)


def norm(row, keys):
    return math.hypot(*(float(row[k]) for k in keys))


def report(output, case, log=None):
    data = []
    issues = []
    lines = ["# X2 现场记录 · " + case, "",
             "话题 | 总帧 | 无效点云 | 有效帧回退 | 最长帧头间隔 ms | 最长接收间隔 ms",
             "---|---:|---:|---:|---:|---:"]
    stats = {"组别": case}
    for topic, label in zip(diag.TOPICS, LABELS):
        with (output / (topic.strip("/").replace("/", "_")+".csv")).open() as stream:
            rows = list(csv.DictReader(stream))
        valid = [r for r in rows if not r.get("invalid") and int(r["stamp_ns"]) > 0]
        data.append(valid)
        if len(valid) < 2:
            raise RuntimeError(f"{label} 有效数据不足，不能判定")
        bad = len(rows)-len(valid)
        back = sum(int(b["stamp_ns"]) < int(a["stamp_ns"]) for a,b in zip(valid, valid[1:]))
        gap = max_gap(valid, "stamp_ns")
        recv = max_gap(valid, "received_ns")
        lines.append(f"{label} | {len(rows)} | {bad if '雷达' in label else '—'} | {back} | {gap:.1f} | {recv:.1f}")
        stats[label+"最大间隔ms"] = round(gap,1)
        if back or max(gap,recv) > (200 if "IMU" in label else 1000):
            issues.append(label+" 回退或断续")
        if bad:
            issues.append(f"{label} 无效帧 {bad}")
        if int(valid[-1]["received_ns"])-int(valid[0]["received_ns"]) < 35e9:
            issues.append(label+" 覆盖不足 35 秒")
    raw, _, cloud, imu, odom = data
    t0 = min(int(r[0]["received_ns"]) for r in data)
    def elapsed(r):
        return (int(r["received_ns"])-t0)/1e9
    def delta(r):
        return tuple(float(r[k])-float(odom[0][k]) for k in ("x","y","z","yaw_deg"))
    poses = [delta(r) for r in odom]
    if not all(math.isfinite(v) for p in poses for v in p):
        raise RuntimeError("位姿含非有限数，不能判定")
    xy = max(math.hypot(x,y) for x,y,_,_ in poses)
    z = max(abs(p[2]) for p in poses)
    yaw = max(abs((p[3]+180)%360-180) for p in poses)
    if case == "still" and (xy > .1 or z > .1 or yaw > 3):
        issues.append("静止漂移超出本次筛查线")
    if z > .5:
        issues.append("平地高度变化过大")
    if any(math.dist(a[:3], b[:3]) > 2 for a,b in zip(poses, poses[1:])):
        issues.append("相邻位姿跳变超过 2 m")
    kept = median(100*int(r["kept"])/int(r["count"]) for r in cloud)
    bracket = 100*sum(r["imu_bracketed"]=="1" for r in cloud)/len(cloud)
    def accel(r):
        return norm(r, ("ax","ay","az"))
    def gyro(r):
        return norm(r, ("wx","wy","wz"))
    peak = max(imu, key=accel)
    stats.update({"原始有效帧":len(raw), "有效校正帧":len(cloud), "估计保留%":round(kept,1),
                  "IMU包围%":round(bracket,1), "最大XY米":round(xy,3), "最大Z差米":round(z,3),
                  "最大航向差度":round(yaw,2), "加速度峰值":round(accel(peak),2),
                  "角速度峰值":round(max(map(gyro,imu)),2)})
    lines += ["", f"相对首个位姿的最大变化为水平 {xy:.3f} m、高度 {z:.3f} m、航向 {yaw:.2f}°。运动组包含真实运动。",
              f"校正 IMU 加速度模长峰值 {accel(peak):.2f} m/s²（含重力，约第 {elapsed(peak):.1f} 秒），角速度模长峰值 {max(map(gyro,imu)):.2f} rad/s。",
              f"校正点云按当前近距过滤规则估算保留比例中位数 {kept:.1f}%，扫描首尾有 IMU 样本包围的比例 {bracket:.1f}%。包围不保证中间连续。"]
    if log and log.is_file():
        text = log.read_text(errors="replace")
        for term in ("No Effective Points", "loopback", "No point,"):
            stats[term] = text.count(term)
            lines.append(f"- 全轮含初始化 {term} 共 {text.count(term)} 次")
        if stats["loopback"] or stats["No Effective Points"] or stats["No point,"]:
            issues.append("请核对建图日志中的回退或无有效点告警")
    stats["复核"] = "、".join(issues) or "未触发筛查线，仍需目视核图"
    lines += ["", "**"+stats["复核"]+"**", "", "逐秒表按录包接收时刻分桶。空值表示该秒未录到对应数据。"]
    with (output/"seconds.csv").open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["秒", *LABELS, "加速度模峰值", "角速度模峰值", "末帧相对Z米"])
        buckets = {}
        for idx, stream in enumerate(data):
            for r in stream:
                buckets.setdefault(int(elapsed(r)), [[] for _ in data])[idx].append(r)
        for sec in range(min(buckets),max(buckets)+1):
            group = buckets.get(sec,[[] for _ in data])
            w.writerow([sec, *map(len,group), max(map(accel,group[3]), default=""),
                        max(map(gyro,group[3]), default=""), delta(group[4][-1])[2] if group[4] else ""])
    with (output/"summary.csv").open("w", newline="") as f:
        w = csv.DictWriter(f,fieldnames=list(stats))
        w.writeheader()
        w.writerow(stats)
    text = "\n".join(lines)+"\n"
    (output/"report.md").write_text(text)
    print(text, "报告目录", output)


def compare():
    rows = []
    for path in sorted(MAPS.glob("field-*/diag/timing-*/summary.csv")):
        with path.open() as f:
            rows.append({"目录":path.parents[2].name, **next(csv.DictReader(f))})
    if not rows:
        raise RuntimeError("没有现场报告，先运行 run")
    target = unique("comparison")/"comparison.csv"
    with target.open("w",newline="") as f:
        w = csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for r in rows for k in r)))
        w.writeheader()
        w.writerows(rows)
    for r in rows:
        print(r["目录"], "估计保留%",r["估计保留%"],"最大Z差米",r["最大Z差米"],r["复核"])
    print(target)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="action",required=True)
    sub.add_parser("raw",help="只读雷达和 IMU 时间，静止 40 秒")
    sub.add_parser("probe",help="保存接口清单和 TF 查询结果")
    sub.add_parser("compare",help="汇总现场各轮报告")
    sub.add_parser("run",help="同步建图和诊断录包").add_argument("case", choices=CASES)
    old = sub.add_parser("analyze",help="重新分析已有诊断包")
    old.add_argument("bag",type=Path)
    old.add_argument("--case",choices=CASES,default="unknown")
    args = p.parse_args()
    if args.action == "compare":
        return compare()
    if not Path("/.dockerenv").exists():
        p.error("请在 Docker 内运行")
    os.environ.update(ENVIRONMENT)
    if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
        load_mapping_environment(__file__)
    if args.action == "raw":
        return raw_trial()
    if args.action == "probe":
        return probe()
    if args.action == "analyze":
        return report(diag.analyze(args.bag), args.case, args.bag.parent.parent/"fast_lio.log")
    if shutil.disk_usage(MAPS).free < 2*2**30:
        raise RuntimeError("可用空间不足 2 GiB")
    name = datetime.now().strftime(f"field-%Y%m%d-%H%M%S-{args.case}")
    folder = MAPS/name
    if folder.exists():
        raise RuntimeError("同名目录已存在，请稍后重试")
    print(CASES[args.case], "。不发送运动指令。录包前后各留约 10 秒静止。", flush=True)
    map_session(folder, capture)
    bag = folder/"diag/bag"
    if not (bag/"metadata.yaml").is_file():
        raise RuntimeError(f"未取得完整录包，请检查 {folder}")
    report(diag.analyze(bag), args.case, folder/"fast_lio.log")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, RuntimeError, subprocess.SubprocessError) as exc:
        sys.exit(f"测试未完成：{exc}")
