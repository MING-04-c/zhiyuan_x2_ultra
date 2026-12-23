"""Qt-side state for one selected map and its official tours."""
import time
from PyQt5 import QtWidgets as W


class TourPanel:
    def __init__(self, window):
        self.window = window
        self.live = window.live
        self.key = ''
        self.items = {}
        self.detail = None
        self.reading = None
        self.operation = None
        self.owned = None
        self.message = ''
        self.status = '等待机载连接'
        self.connected = False
        self.confirming = False
        self.summary = W.QPlainTextEdit()
        self.summary.setReadOnly(True)
        self.summary.setFixedWidth(328)
        self.summary.setPlaceholderText('选择官方导览查看讲解点')
        self.reload = W.QPushButton('刷新官方列表')
        self.reload.clicked.connect(self.query)
        self.reload.setEnabled(False)

    def enqueue(self, command, task=None):
        job = (command, self.key, task, self.window.floor.info, time.monotonic())
        self.live.tour_jobs.put(job)
        return job

    def query(self):
        if self.connected and self.key and not self.busy:
            self.items = {}
            self.detail = None
            if self.window.tour_id:
                self.window.floor.points = []
                self.summary.clear()
            self.status = '正在读取官方列表…'
            self.reading = self.enqueue('list')
            self.reload.setEnabled(False)
            self.window.controls()

    def select(self):
        self.message = ''
        self.detail = None
        self.summary.clear()
        if self.window.tour_id:
            self.window.floor.points = []
            self.window.floor.selected = -1
        task = self.window.tour_id
        if task in self.items and self.connected:
            self.reading = self.enqueue('detail', task)
            self.summary.setPlainText('正在读取官方任务详情…')
        elif task:
            self.summary.setPlainText('仅有状态记录，请刷新官方列表确认任务。')

    @property
    def busy(self):
        return bool(self.operation or self.owned)

    def update(self, state):
        connected = bool(state['map'] and hasattr(self.live, 'tour_jobs') and not self.live.tour_error)
        if self.key != self.window.key or connected != self.connected:
            self.key = self.window.key
            self.connected = connected
            self.items = {}
            self.detail = self.reading = None
            if self.window.tour_id and not self.busy:
                self.window.floor.points = []
                self.summary.clear()
            self.status = getattr(self.live, 'tour_error', '') or '等待机载连接'
            if connected and not self.busy:
                self.query()
        while hasattr(self.live, 'tour_results') and not self.live.tour_results.empty():
            job, result, error = self.live.tour_results.get()
            if job is self.reading:
                self.reading = None
                if error:
                    self.status = error
                    self.summary.setPlainText(error)
                elif job[0] == 'list':
                    self.items = result
                    self.status = f'本图官方任务  {len(result)} 条'
                    self.select()
                elif job[2] == self.window.tour_id:
                    self.detail = result[job[2]]
                    self.show_detail()
            elif job is self.operation and error:
                self.message = error
                if job[0] == 'start' and not self.owned:
                    self.message += ' · 请核对机器人是否启动'
                self.operation = None
        self.follow(state)
        self.reload.setEnabled(bool(connected and self.key and not self.busy and not self.reading
                                    and not self.window.runner and not self.confirming))

    def show_detail(self):
        task = self.detail
        lines = [task['name'], '任务 ID  ' + task['id'], '地图 ID  ' + task['map'], '',
                 f"讲解点  {len(task['sites'])} 个"]
        self.window.floor.points = []
        for site in task['sites']:
            name = site['name'] or site['id']
            lines.append(f"\n点位 {name}" if name.isdigit() else f"\n{site['id']}  ·  {name}")
            point = site['point']
            if point:
                self.window.floor.points.append(point)
                lines.append(f"X {point['x']:.2f} m   Y {point['y']:.2f} m   {point['yaw_deg']:.1f}°")
            lines.extend(site['actions'])
        self.summary.setPlainText('\n'.join(lines))

    def follow(self, state):
        active = state.get('active_tour')
        task = self.window.tour_id
        same = bool(active and active['map'] == self.key and active['id'] == task)
        if self.window.tour_id:
            target = active.get('target') if same else None
            self.window.floor.selected = next(
                (i for i, point in enumerate(self.window.floor.points)
                 if target and point.get('label') == target), -1)
            if same and self.detail and self.detail['sites']:
                total = len(self.detail['sites'])
                self.window.bar.setRange(0, total)
                self.window.bar.setValue(max(0, total - active['remaining']))
        if self.operation:
            command = self.operation[0]
            if command == 'start' and same:
                self.owned = task
                self.operation = None
                self.message = '机载导览运行中'
            elif same and command in ('pause', 'resume') and active['paused'] == (command == 'pause'):
                self.operation = None
                self.message = '机载导览已暂停' if active['paused'] else '机载导览运行中'
            elif time.monotonic() - self.operation[-1] > 9:
                self.message = '状态未确认，请核对机载任务'
                self.operation = None
        if self.owned and not same and (state['idle'] or active or state['map']):
            self.message = '机载导览已退出，请核对执行结果'
            self.owned = self.operation = None
        if self.owned and not state['map']:
            self.message = '机载状态中断，请现场核实'
        elif same and self.owned and not self.operation and self.message == '机载状态中断，请现场核实':
            self.message = '机载任务状态已恢复'
        can_control = bool(self.owned and same and self.window.allow_run)
        self.window.pause.setEnabled(can_control and not self.operation and not active['paused'])
        self.window.resume.setEnabled(can_control and not self.operation and active['paused'])
        self.window.stop.setEnabled(can_control and (not self.operation or self.operation[0] != 'stop'))
        for widget in (self.window.maps, self.window.routes, self.window.new, self.window.official):
            widget.setEnabled(not self.busy and (widget is not self.window.new or bool(self.window.floor.info)))

    def blocked(self):
        if not self.window.allow_run:
            return '只读模式'
        if self.busy:
            return self.message or '导览执行中'
        if not self.detail or self.detail['id'] != self.window.tour_id or self.reading:
            return '等待官方任务详情，请核对地图或刷新'
        from .tour_engine import guard
        return guard('start', self.key, self.window.tour_id, self.live.snapshot(), self.window.floor.info)

    def control(self, command):
        w = self.window
        if not w.allow_run or not w.tour_id or self.confirming:
            return
        from .tour_engine import guard
        if command == 'start':
            if w.blocked_reason():
                return
            item = self.detail
            self.confirming = True
            answer = W.QMessageBox.question(
                w, '确认执行官方导览',
                f"地图 {w.maps.currentText()}\n导览「{item['name']}」  ID {item['id']}\n"
                f"讲解点 {len(item['sites'])} 个。确认后机器人将按机载配置移动、讲解并执行预设动作。"
                "请确认现场安全、运控正常且可急停。",
                W.QMessageBox.Yes | W.QMessageBox.No, W.QMessageBox.No)
            self.confirming = False
            if answer != W.QMessageBox.Yes or item is not self.detail or w.blocked_reason():
                return
        elif self.owned != w.tour_id or (self.operation and command != 'stop'):
            return
        reason = guard(command, self.key, w.tour_id, self.live.snapshot(), w.floor.info)
        if reason:
            self.message = reason
            return
        if command == 'start':
            w.bar.setValue(0)
        self.operation = self.enqueue(command, w.tour_id)
        self.message = {'start':'检查运控并等待启动', 'pause':'等待暂停反馈',
                        'resume':'等待恢复反馈', 'stop':'等待停止反馈，请核对现场'}[command]
        w.refresh()
