"""Native Qt route editor. Operator-controlled point navigation."""
import argparse
from copy import deepcopy
import math
from pathlib import Path
import sqlite3
import threading

from PyQt5 import QtCore as C, QtGui as G, QtWidgets as W

from .mission_live import Live
from .mission_run import Runner
from .tour_panel import TourPanel
from .mission_store import Library, inside

Qt = C.Qt


class Floor(W.QGraphicsView):
    added = C.pyqtSignal(dict)

    def __init__(self):
        super().__init__()
        self.setScene(W.QGraphicsScene(self))
        self.setBackgroundBrush(G.QColor('#263538'))
        self.setRenderHint(G.QPainter.Antialiasing)
        self.setTransformationAnchor(self.AnchorUnderMouse)
        self.setDragMode(self.ScrollHandDrag)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        self.setVerticalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        self.info = self.robot = self.anchor = self.preview = None
        self.points, self.trail = [], []
        self.selected = -1
        self.editing = False
        self.setMinimumSize(320, 280)

    def load(self, image, info):
        self.scene().clear()
        self.info = self.anchor = self.preview = None
        self.robot, self.trail = None, []
        pix = G.QPixmap()
        if info and image and pix.loadFromData(image):
            self.info = info
            self.scene().addPixmap(pix)
            self.setSceneRect(0, 0, pix.width(), pix.height())
            self.focus_rect = self.sceneRect()
            if info.get('source') == 'stored':
                gray = pix.toImage().convertToFormat(G.QImage.Format_Grayscale8)
                data = gray.constBits().asstring(gray.sizeInBytes())
                stride = gray.bytesPerLine()
                bounds = C.QRectF()
                for y in range(gray.height()):
                    row = data[y*stride:y*stride+gray.width()]
                    if row.strip(b'v'):  # unknown occupancy is gray level 118
                        left = len(row) - len(row.lstrip(b'v'))
                        bounds |= C.QRectF(left, y, len(row.rstrip(b'v')) - left, 1)
                if not bounds.isEmpty():
                    self.focus_rect = bounds.adjusted(-14,-14,14,14) & self.sceneRect()
            self.fit()

    def fit(self):
        if self.info:
            self.fitInView(self.focus_rect, Qt.KeepAspectRatio)
            self.centerOn(self.focus_rect.center())

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self.fit()

    def wheelEvent(self, event):
        factor = 1.2 if event.angleDelta().y() > 0 else 1/1.2
        if .05 < self.transform().m11()*factor < 40:
            self.scale(factor, factor)

    def pixel(self, x, y):
        i = self.info
        x, y = x-i['x'], y-i['y']
        c, s = math.cos(i['yaw']), math.sin(i['yaw'])
        return C.QPointF((x*c+y*s)/i['resolution'], i['height']-(y*c-x*s)/i['resolution'])

    def mousePressEvent(self, event):
        pos = self.mapToScene(event.pos())
        if (self.info and self.editing and event.button() == Qt.LeftButton
                and not event.modifiers() and self.sceneRect().contains(pos)):
            self.anchor = pos
        else:
            super().mousePressEvent(event)

    def mouseMoveEvent(self, event):
        if self.anchor is None:
            return super().mouseMoveEvent(event)
        i = self.info
        delta = self.mapToScene(event.pos()) - self.anchor
        u, v = self.anchor.x()*i['resolution'], (i['height']-self.anchor.y())*i['resolution']
        c, s = math.cos(i['yaw']), math.sin(i['yaw'])
        angle = math.atan2(-delta.y(), delta.x()) if delta.manhattanLength() > 1 else 0.
        self.preview = dict(x=i['x']+u*c-v*s, y=i['y']+u*s+v*c,
                            yaw_deg=round(math.degrees(angle+i['yaw']), 1))
        self.viewport().update()

    def mouseReleaseEvent(self, event):
        if self.anchor is None:
            return super().mouseReleaseEvent(event)
        self.mouseMoveEvent(event)
        self.added.emit(self.preview)
        self.preview = self.anchor = None
        self.viewport().update()

    def drawForeground(self, painter, rect):
        if not self.info:
            return
        if len(self.trail) > 1:
            painter.setPen(G.QPen(G.QColor('#1976db'), 2))
            painter.drawPolyline(G.QPolygonF([self.pixel(*pos) for pos in self.trail]))
        route = self.points + ([self.preview] if self.preview else [])
        if len(route) > 1:
            painter.setPen(G.QPen(G.QColor('#008873'), 2, Qt.DashLine))
            painter.drawPolyline(G.QPolygonF([self.pixel(p['x'],p['y']) for p in route]))
        for index, point in enumerate(route + ([self.robot] if self.robot else [])):
            robot = point is self.robot
            color = '#d95118' if robot else ('#225de3' if index == self.selected else '#007864')
            painter.save()
            painter.translate(self.pixel(point['x'], point['y']))
            painter.scale(1/self.transform().m11(), 1/self.transform().m11())
            painter.setPen(G.QPen(Qt.white, 1.5))
            painter.setBrush(G.QColor(color))
            painter.save()
            painter.rotate(math.degrees(self.info['yaw']) - point['yaw_deg'])
            painter.drawPolygon(G.QPolygonF([C.QPointF(x,y) for x,y in [(23,0),(7,-7),(7,7)]]))
            painter.restore()
            painter.drawEllipse(C.QPointF(), 12, 12)
            painter.setPen(Qt.white)
            painter.drawText(C.QRectF(-13,-12,26,24), Qt.AlignCenter, 'R' if robot else point.get('label', str(index+1)))
            painter.restore()


class Window(W.QMainWindow):
    def __init__(self, library, live, allow_run=False):
        super().__init__()
        self.library, self.live = library, live
        self.runner, self.allow_run = None, allow_run
        self.key, self.revision, self.task = '', None, {}
        self.dirty = False
        self.setWindowTitle('X2  |  导航任务中心')
        self.resize(1250, 760)
        root = W.QWidget()
        self.setCentralWidget(root)
        page = W.QVBoxLayout(root)
        page.setContentsMargins(14,12,14,0)
        page.setSpacing(12)
        header = W.QHBoxLayout()
        brand = W.QLabel(' X2    /    导航任务中心')
        brand.setObjectName('brand')
        header.addWidget(brand, 1)
        mode = W.QLabel('●   真机控制   ·   启动前需确认' if allow_run else '仅查看与编辑')
        mode.setObjectName('mode')
        header.addWidget(mode)
        page.addLayout(header)
        layout = W.QHBoxLayout()
        page.addLayout(layout, 1)
        layout.setSpacing(12)

        def panel(parent, stretch=0):
            frame = W.QFrame()
            frame.setObjectName('panel')
            parent.addWidget(frame, stretch)
            box = W.QVBoxLayout(frame)
            box.setContentsMargins(14,12,14,12)
            box.setSpacing(9)
            return box

        left, center, right = panel(layout), panel(layout, 1), panel(layout)
        self.maps = W.QComboBox()
        self.maps.setFixedWidth(212)
        self.maps.activated.connect(self.switch)
        self.tour_id = None
        self.tours = {}
        self.official = W.QListWidget()
        self.official.itemClicked.connect(self.select_tour)
        self.official.itemActivated.connect(self.select_tour)
        self.official.setFixedWidth(212)
        self.routes = W.QListWidget()
        self.routes.setFixedWidth(212)
        self.routes.itemClicked.connect(self.open_task)
        self.routes.itemActivated.connect(self.open_task)
        self.count = W.QLabel()
        left.addWidget(W.QLabel('<h3>地图与路线</h3>'))
        left.addWidget(self.maps)

        left.addWidget(self.count)
        left.addWidget(self.routes)
        self.new = W.QPushButton('＋  新建本地路线')
        self.new.clicked.connect(self.create)
        left.addWidget(self.new)
        left.addSpacing(8)
        self.tour = TourPanel(self)
        left.addWidget(W.QLabel('<b>官方导览</b>'))
        left.addWidget(self.tour.reload)
        left.addWidget(self.official)
        self.tour_info = W.QLabel()
        self.tour_info.setTextFormat(Qt.PlainText)
        self.tour_info.setTextInteractionFlags(Qt.TextSelectableByMouse)
        self.tour_info.setWordWrap(True)
        self.tour_info.setFixedWidth(212)
        self.tour_info.setObjectName('muted')
        left.addWidget(self.tour_info)
        self.floor = Floor()
        self.floor.added.connect(self.add_point)
        self.source = W.QLabel()
        self.source.setTextFormat(Qt.PlainText)
        top = W.QHBoxLayout()
        top.addWidget(self.source, 1)
        fit = W.QPushButton('适应窗口')
        fit.clicked.connect(self.floor.fit)
        self.pick = W.QPushButton('添加点位')
        self.pick.setCheckable(True)
        self.pick.toggled.connect(self.controls)
        top.addWidget(self.pick)
        top.addWidget(fit)
        center.addLayout(top)
        center.addWidget(self.floor, 1)
        center.addWidget(W.QLabel('<font color="#007864">● 访问顺序</font>　　 <font color="#225de3">● 实际轨迹</font>　　 <font color="#d95118">● 机器人</font>'))
        self.state = W.QLabel()
        self.state.setTextFormat(Qt.PlainText)
        self.state.setWordWrap(True)
        center.addWidget(self.state)
        self.warning = W.QLabel()
        self.warning.setStyleSheet('color:#b3440d;font-weight:bold')
        center.addWidget(self.warning)
        dock = panel(page)
        actions = W.QHBoxLayout()
        dock.addLayout(actions)
        detail = W.QVBoxLayout()
        actions.addLayout(detail, 1)
        self.run_text = W.QLabel('请选择或保存一条路线')
        self.run_text.setObjectName('progressLabel')
        self.run_text.setTextFormat(Qt.PlainText)
        self.run_text.setWordWrap(True)
        self.run_text.setMaximumHeight(48)
        detail.addWidget(self.run_text)
        self.hint = W.QLabel()
        self.hint.setObjectName('muted')
        detail.addWidget(self.hint)
        self.run = W.QPushButton('开始')
        self.pause = W.QPushButton('暂停')
        self.resume = W.QPushButton('恢复')
        self.stop = W.QPushButton('停止')
        self.next_point = W.QPushButton('讲解结束，继续')
        self.run.clicked.connect(self.start_run)
        self.pause.clicked.connect(lambda: self.control('pause'))
        self.resume.clicked.connect(lambda: self.control('resume'))
        self.stop.clicked.connect(self.stop_run)
        self.next_point.clicked.connect(self.confirm_speech)
        for button, name in zip((self.next_point, self.run, self.pause, self.resume, self.stop),
                                ('continue', 'start', 'pause', 'resume', 'stop')):
            button.setObjectName(name)
            button.setEnabled(False)
            button.setMinimumSize(96, 44)
            actions.addWidget(button)
        self.next_point.hide()
        self.bar = W.QProgressBar()
        self.bar.setTextVisible(False)
        self.bar.setFixedHeight(6)
        self.bar.setValue(0)
        dock.addWidget(self.bar)
        self.pages = W.QStackedWidget()
        right.addWidget(self.pages)
        editor = W.QWidget()
        self.pages.addWidget(editor)
        self.pages.addWidget(self.tour.summary)
        right = W.QVBoxLayout(editor)
        right.setContentsMargins(0, 0, 0, 0)
        right.addWidget(W.QLabel('<h3>路线编辑</h3>'))
        self.name = W.QLineEdit()
        self.name.setMaxLength(100)
        self.name.setPlaceholderText('路线名称')
        self.name.textEdited.connect(self.changed)
        right.addWidget(self.name)
        right.addWidget(W.QLabel('开启添加后点击地图，拖出箭头设置朝向。\n滚轮缩放，按住 Shift 拖动平移。'))
        self.table = W.QTableWidget(0, 4)
        self.table.setFixedWidth(328)
        self.table.setHorizontalHeaderLabels(['X (m)', 'Y (m)', '朝向 (°)', '动作'])
        self.table.horizontalHeader().setSectionResizeMode(W.QHeaderView.Stretch)
        self.table.setSelectionBehavior(W.QAbstractItemView.SelectRows)
        self.table.currentCellChanged.connect(self.highlight)
        self.table.itemChanged.connect(self.edit_cell)
        right.addWidget(self.table)
        self.order_buttons = []
        buttons = W.QHBoxLayout()
        for text, step in [('上移', -1), ('下移', 1), ('移除', 0)]:
            button = W.QPushButton(text)
            button.clicked.connect(lambda _, n=step: self.move(n))
            self.order_buttons.append(button)
            buttons.addWidget(button)
        right.addLayout(buttons)
        self.action_title = W.QLabel('选择点位设置动作')
        right.addWidget(self.action_title)
        self.speech = W.QPlainTextEdit()
        self.speech.setPlaceholderText('填写讲解词，到点后播报。留空则跳过。')
        self.speech.setMaximumHeight(84)
        self.speech.textChanged.connect(self.point_changed)
        self.delay = W.QSpinBox()
        self.delay.setRange(0, 600)
        self.delay.setPrefix('到点或讲解后停留   ')
        self.delay.setSuffix(' 秒')
        self.delay.valueChanged.connect(self.point_changed)
        right.addWidget(self.speech)
        right.addWidget(self.delay)
        self.highlight(-1)
        self.copy = W.QPushButton('复制为新路线')
        self.copy.clicked.connect(self.duplicate)
        saves = W.QHBoxLayout()
        saves.addWidget(self.copy)
        self.save = W.QPushButton('保存到本地')
        self.save.setObjectName('save')
        self.save.clicked.connect(self.store)
        saves.addWidget(self.save)
        right.addLayout(saves)
        self.setStyleSheet("""
        QMainWindow, QStatusBar {background:#edf1f6}
        QWidget {color:#20334c;font-size:14px}
        QFrame#panel {background:white;border:1px solid #dce4ed;border-radius:12px}
        QLabel#brand {font-size:20px;font-weight:bold;color:#142c4b}
        QLabel#mode {background:#fff2dc;color:#915013;padding:6px 14px;border-radius:12px}
        QLabel#muted,QStatusBar {color:#596f87;font-size:13px}
        QLabel#progressLabel {font-weight:bold;font-size:16px}
        QComboBox,QLineEdit,QListWidget,QPlainTextEdit,QSpinBox,QTableWidget {
          background:#f8fafc;border:1px solid #dde5ed;border-radius:6px;padding:5px;
          selection-background-color:#cfe3ff;selection-color:#123f85;gridline-color:#e7edf4}
        QGraphicsView {border:0}
        QHeaderView::section {background:#eaf0f7;color:#38516c;padding:5px;border:0}
        QListWidget::item {padding:10px;border-radius:5px}
        QListWidget::item:selected {background:#dceaff;color:#164da5}
        QPushButton {padding:7px 11px;background:white;border:1px solid #c9d5e3;border-radius:7px;font-weight:bold}
        QPushButton:hover {background:#e9f2ff}
        QPushButton#save:enabled,QPushButton:checked,QPushButton#start:enabled {background:#225cce;color:white;border-color:#225cce}
        QPushButton#pause:enabled {background:#ffedc6;color:#764600;border-color:#f5cd82}
        QPushButton#resume:enabled,QPushButton#continue:enabled {background:#007766;color:white}
        QPushButton#stop:enabled {background:#bf3240;color:white;border-color:#bf3240}
        QPushButton:disabled {background:#f1f4f8;color:#8291a4;border-color:#e3e9f0}
        QProgressBar {border:0;background:#ebf0f6;border-radius:3px}
        QProgressBar::chunk {background:#008971;border-radius:3px}
        """)
        self.statusBar().showMessage('操作员确认后执行整条路线' if allow_run else '仅编辑')
        self.timer = C.QTimer(self)
        self.timer.timeout.connect(self.refresh)
        self.refresh()
        self.timer.start(800)

    def point_changed(self):
        row = self.floor.selected
        if 0 <= row < len(self.floor.points):
            point = self.floor.points[row]
            point['speech'] = self.speech.toPlainText().strip()
            point['wait_s'] = self.delay.value()
            self.changed()
            self.describe(row)

    def describe(self, row):
        point = self.floor.points[row]
        action = '讲解' if point.get('speech') else '经过'
        if point.get('wait_s'):
            action += f" +{point['wait_s']}s"
        item = W.QTableWidgetItem(action)
        item.setFlags(item.flags() & ~Qt.ItemIsEditable)
        self.table.setItem(row, 3, item)

    def blocked_reason(self):
        if self.tour_id:
            if (Path.home() / '.ros/x2_ota_nav.pending').exists():
                return '上次导航结果未知，请现场核实任务状态'
            return self.tour.blocked()
        if not self.allow_run:
            return '仅编辑模式'
        if self.dirty or not self.task.get('id'):
            return '请选择或保存一条路线'
        state = self.live.snapshot()
        if not state['map'] or state['map'] != self.task['map_id']:
            return '等待机器人定位到所选地图'
        if not self.floor.info or not state['pose'] or not inside(self.floor.info, *state['pose'][:2]):
            return '等待有效定位'
        if not state['idle']:
            return '官方任务引擎忙'
        if (Path.home() / '.ros/x2_ota_nav.pending').exists():
            return '上次导航结果未知，请现场核实任务状态'
        if not any(t == self.task for t in self.tasks):
            return '路线已更新，请重新选择'
        return ''

    def start_run(self):
        if self.tour_id:
            self.tour.control('start')
            return
        if self.runner or self.blocked_reason():
            return
        answer = W.QMessageBox.question(
            self, '确认启动真机路线',
            f"「{self.task['name']}」共 {len(self.floor.points)} 点，限速 0.2 m/s。"
            "确认后机器人将依次移动并执行到点动作。讲解结束需手动确认。"
            "请确认运控异常已排除、现场可急停。",
            W.QMessageBox.Yes | W.QMessageBox.No, W.QMessageBox.No)
        if answer != W.QMessageBox.Yes:
            return
        self.refresh()
        if self.blocked_reason():
            return
        self.runner = Runner(deepcopy(self.task), self.floor.info, self.live)
        self.runner.progress.connect(self.progress)
        self.runner.result.connect(self.run_result)
        self.runner.finished.connect(self.finish_run)
        self.bar.setRange(0, len(self.floor.points))
        self.bar.setValue(0)
        self.lock_editor(True)
        self.run_text.setText('准备中')
        self.statusBar().showMessage('正在执行  ·  ' + self.task['name'])
        self.runner.start()

    def lock_editor(self, locked):
        for widget in (self.maps, self.routes, self.official, self.table, self.name, self.new,
                       self.save, self.copy, self.speech, self.delay, *self.order_buttons):
            widget.setEnabled(not locked)
        self.pick.setEnabled(not locked)
        self.pause.setEnabled(False)
        self.resume.setEnabled(False)
        self.next_point.hide()
        self.stop.setEnabled(locked)
        self.next_point.setEnabled(False)
        self.controls()

    def progress(self, index, text):
        if self.runner and not self.runner.cancel.is_set():
            self.table.selectRow(index)
            self.highlight(index)
            self.active_index = index
            self.pause.setEnabled(text == '导航中')
            self.resume.setEnabled(text == '导航已暂停')
            speaking = text.startswith('等待讲解结束确认')
            self.next_point.setVisible(speaking)
            self.bar.setValue(index)
            if speaking:
                text = '请在播报结束后确认'
            self.run_text.setText(f'第 {index+1}/{len(self.floor.points)} 点   {text}')
            self.next_point.setEnabled(speaking)

    def control(self, command):
        if self.tour_id:
            self.tour.control(command)
            return
        if self.runner and not self.runner.cancel.is_set():
            self.pause.setEnabled(False)
            self.resume.setEnabled(False)
            self.runner.commands.put((self.active_index, command))
            self.run_text.setText('正在请求暂停' if command == 'pause' else '正在检查恢复条件')

    def confirm_speech(self):
        if self.runner:
            self.next_point.setEnabled(False)
            self.runner.advance.set()

    def stop_run(self):
        if self.tour_id:
            self.tour.control('stop')
            return
        if self.runner:
            self.runner.cancel.set()
            self.pause.setEnabled(False)
            self.resume.setEnabled(False)
            self.stop.setEnabled(False)
            self.next_point.setEnabled(False)
            self.run_text.setText('正在请求停止，请核对现场状态')

    def run_result(self, message):
        self.run_text.setText(message)
        self.run_text.setToolTip(message)
        self.statusBar().showMessage(message)
        if message == '本地路线完成':
            self.bar.setValue(len(self.floor.points))

    def finish_run(self):
        self.runner.deleteLater()
        self.runner = None
        self.lock_editor(False)
        self.highlight(self.table.currentRow())
        self.refresh()

    def discard(self):
        return not self.dirty or W.QMessageBox.question(
            self, '未保存的路线', '放弃尚未保存的修改？', W.QMessageBox.Yes | W.QMessageBox.No,
            W.QMessageBox.No) == W.QMessageBox.Yes

    def closeEvent(self, event):
        if self.runner or self.tour.busy:
            self.statusBar().showMessage('请先点击停止或等待路线结束，再关闭窗口', 5000)
            event.ignore()
        elif not self.discard():
            event.ignore()

    def switch(self, index):
        if self.discard():
            self.key = self.maps.itemData(index)
            self.reset()
            self.pick.setChecked(False)
            self.refresh()
        else:
            self.maps.setCurrentIndex(self.maps.findData(self.key))

    def select_tour(self, item):
        key = item.data(Qt.UserRole)
        if self.runner or self.tour.busy or not key or key == self.tour_id:
            return
        if not self.discard():
            self.official.clearSelection()
            return
        self.reset()
        self.pick.setChecked(False)
        self.routes.clearSelection()
        self.tour_id = key
        self.pages.setCurrentIndex(1)
        self.tour.select()
        self.statusBar().showMessage('官方导览由机载任务引擎执行，点位与动作由机器人管理')
        self.refresh()

    def refresh_tours(self, observed, live):
        if not self.runner:
            self.tour.update(live)
        tours = {key: (item['name'], '官方保存') for key,item in self.tour.items.items()}
        for record in observed:
            if record['map_id'] == self.key:
                tours.setdefault(record['id'], (record['name'], '本图曾运行'))
        idle = live.get('idle_record')
        if idle and idle['map'] == self.key:
            tours.setdefault(idle['id'], (idle['name'], '空闲记录 · 待核实'))
        preset = live.get('preset')
        if preset and preset['id'] in self.tour.items:
            tours[preset['id']] = (self.tour.items[preset['id']]['name'], '当前预设')
        elif preset and live['map'] == self.key and not self.tour.items:
            tours[preset['id']] = (preset['name'], '机器人预设 · 地图待核实')
        active = live.get('active_tour')
        if active and active['map'] == self.key:
            phase = '已暂停' if active['paused'] else '执行中'
            if preset and active['id'] == preset['id']:
                phase = '预设 · ' + phase
            tours[active['id']] = (active['name'], phase)
        if self.tours != tours:
            self.tours = tours
            self.official.clear()
            for key, (name, source) in tours.items():
                row = W.QListWidgetItem(f"{name or key}\n{source}")
                row.setData(Qt.UserRole, key)
                row.setToolTip(f'{name}\nID {key}')
                self.official.addItem(row)
        if self.tour_id is None:
            self.tour_info.setText(self.tour.status)
            return
        if self.tour_id not in tours:
            self.run_text.setText('所选导览的状态已失效')
            self.tour_info.setText('请重新选择任务')
            return
        self.official.setCurrentRow(list(tours).index(self.tour_id))
        name, source = tours[self.tour_id]
        self.run_text.setText(f'官方导览 · {name or self.tour_id}  /  {source}')
        detail = self.tour.status
        if active and active['map'] == self.key and active['id'] == self.tour_id:
            detail += f"\n地图 {active['map']}\n剩余讲解点 {active['remaining']}"
        self.tour_info.setText(detail)

    def refresh(self):
        data, live = self.library.catalog(), self.live.snapshot()
        zones = {m['id']: m for m in data['maps']}
        if not self.key and zones:
            self.key = live['map'] if live['map'] in zones else next(iter(zones))
        entries = [(k, m['name']+'  ·  '+k)
                   for k,m in zones.items()]
        if entries != getattr(self, 'entries', None):
            self.entries = entries
            self.maps.clear()
            for key, title in entries:
                self.maps.addItem(title, key)
        self.maps.setCurrentIndex(self.maps.findData(self.key))
        m = zones.get(self.key)
        if not m and self.revision:
            self.floor.load(None, None)
            self.revision = None
        if m and self.revision != (self.key, m['generation']):
            with self.library.connect() as db:
                image = db.execute('SELECT image FROM maps WHERE id=?',(self.key,)).fetchone()[0]
            self.floor.load(image, m['info'])
            self.revision = self.key, m['generation']
        i = self.floor.info
        source = {'stored':'官方保存地图', 'topic':'导航栅格 /map', 'png':'导入图片'}
        self.source.setWordWrap(True)
        self.source.setText((source.get(i.get('source'),'缓存') + f"   {i['width']} × {i['height']}   ID {self.key}")
                            if i else '等待机器人地图')
        self.new.setEnabled(bool(i) and not self.runner)
        self.refresh_tours(data['observed'], live)
        tasks = [t for t in data['tasks'] if t['map_id']==self.key]
        if tasks != getattr(self, 'tasks', None):
            self.tasks = tasks
            self.routes.clear()
            for t in tasks:
                self.routes.addItem(f"{t['name']}  ·  {len(t['points'])} 点")
        self.count.setText(f'本地路线   {len(tasks)}')
        pose = live['pose'] if live['map'] == self.key else None
        self.floor.robot, self.floor.trail = None, []
        text = live['status']
        warning = ''
        if pose and i:
            text += f'\nX {pose[0]:.2f} m    Y {pose[1]:.2f} m    朝向 {pose[2]:.1f}°'
            if inside(i, *pose[:2]):
                self.floor.robot = dict(zip(('x','y','yaw_deg'),pose))
                self.floor.trail = live['trail']
            else:
                warning = '定位超出地图范围，请核对真机定位'
        self.warning.setText(warning)
        self.state.setText(text)
        self.floor.viewport().update()
        self.controls()

    def controls(self):
        reason = self.blocked_reason() if not self.runner else '任务运行中'
        self.run.setEnabled(not reason)
        self.run.setToolTip(reason or '启动所选路线')
        self.tour.reload.setEnabled(self.tour.reload.isEnabled() and not self.runner)
        if self.tour_id:
            self.hint.setText(self.tour.message or reason or '确认后由机载任务引擎执行')
            self.pick.setEnabled(False)
            self.floor.editing = False
            return
        self.hint.setText('仅控制本窗口启动的路线  ·  停止不能替代急停' if self.runner else
                          (reason or '已选路线  ·  开始前将检查运控状态'))
        editable = bool(self.floor.info and not self.runner and not self.tour_id)
        self.name.setEnabled(editable)
        self.floor.editing = editable and self.pick.isChecked()
        self.floor.viewport().setCursor(Qt.CrossCursor if self.floor.editing else Qt.OpenHandCursor)
        if self.runner:
            return
        self.copy.setEnabled(bool(self.task.get('id')))
        self.save.setEnabled(bool(self.dirty and self.name.text().strip() and self.floor.points))
        self.pick.setEnabled(editable)

    def changed(self):
        self.dirty = True
        self.controls()

    def reset(self, task=None):
        self.tour_id = None
        self.statusBar().clearMessage()
        self.pages.setCurrentIndex(0)
        self.tour.select()
        self.official.clearSelection()
        self.tour_info.clear()
        self.run_text.setToolTip('')
        self.run_text.setText('已选择 · '+task['name'] if task else '请选择或保存一条路线')
        self.bar.setValue(0)
        self.task = deepcopy(task or {})
        self.name.setText(self.task.get('name',''))
        self.floor.points = self.task.get('points',[])
        self.dirty = False
        self.pick.setChecked(task is None)
        self.table.clearSelection()
        self.table.setCurrentCell(-1, -1)
        self.populate()

    def open_task(self, item):
        if self.discard():
            self.reset(self.tasks[self.routes.row(item)])
        else:
            self.routes.clearSelection()

    def create(self):
        if self.discard():
            self.reset()
            self.routes.clearSelection()
            self.name.setFocus()

    def duplicate(self):
        self.task.pop('id', None)
        self.name.setText(self.name.text()+' 副本')
        self.routes.clearSelection()
        self.changed()

    def highlight(self, row, *_):
        self.floor.selected = row
        valid = 0 <= row < len(self.floor.points)
        point = self.floor.points[row] if valid else {}
        self.action_title.setText(f'P{row+1}  ·  到点动作' if valid else '选择点位设置动作')
        for widget in (self.speech, self.delay):
            widget.blockSignals(True)
            widget.setEnabled(valid and not self.runner)
        self.speech.setPlainText(point.get('speech', ''))
        self.delay.setValue(point.get('wait_s', 0))
        self.speech.blockSignals(False)
        self.delay.blockSignals(False)
        self.floor.viewport().update()

    def populate(self, selected=-1):
        self.table.blockSignals(True)
        self.table.setRowCount(len(self.floor.points))
        for row, point in enumerate(self.floor.points):
            for col, field in enumerate(('x','y','yaw_deg')):
                self.table.setItem(row, col, W.QTableWidgetItem(f'{point[field]:.3f}'))
            self.describe(row)
        if selected >= 0:
            self.table.selectRow(selected)
        self.table.blockSignals(False)
        self.highlight(selected)
        self.controls()

    def add_point(self, point):
        if self.runner or self.tour_id:
            return
        row = self.floor.selected + 1 if self.floor.selected >= 0 else len(self.floor.points)
        self.floor.points.insert(row, point)
        self.changed()
        self.populate(row)

    def edit_cell(self, item):
        if item.column() == 3:
            return
        point = self.floor.points[item.row()]
        field = ('x','y','yaw_deg')[item.column()]
        try:
            value = float(item.text())
            if not math.isfinite(value):
                raise ValueError
        except ValueError:
            self.populate(item.row())
            self.statusBar().showMessage('坐标与朝向需要填写有效数字', 4000)
            return
        point[field] = value
        self.changed()
        self.floor.viewport().update()

    def move(self, step):
        row = self.table.currentRow()
        points = self.floor.points
        if row < 0 or not 0 <= row+step < len(points):
            return
        if step:
            points[row], points[row+step] = points[row+step], points[row]
        else:
            points.pop(row)
        self.changed()
        self.populate(min(row+step, len(points)-1))

    def store(self):
        try:
            key = self.library.save(dict(self.task, name=self.name.text(), map_id=self.key,
                                         points=self.floor.points))
        except (ValueError, sqlite3.Error) as exc:
            self.statusBar().showMessage('同一地图内路线名称重复' if isinstance(exc, sqlite3.IntegrityError)
                                         else str(exc), 6000)
            return
        self.refresh()
        row = next(i for i,t in enumerate(self.tasks) if t['id']==key)
        self.routes.setCurrentRow(row)
        self.reset(self.tasks[row])
        self.statusBar().showMessage('已保存到本地任务库', 4000)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--db', default='/x2_data/missions/library.sqlite')
    parser.add_argument('--offline', action='store_true')
    parser.add_argument('--read-only', action='store_true', help='仅查看真机并编辑本地路线')
    args = parser.parse_args()
    app = W.QApplication([])
    for font in Path('/x2_data/mission-qt/usr/share/fonts').rglob('*.ttc'):
        G.QFontDatabase.addApplicationFont(str(font))
    app.setFont(G.QFont('Noto Sans CJK SC', 10))
    lib = Library(args.db)
    live = Live(lib, allow_tours=not args.read_only and not args.offline)
    if not args.offline:
        import rclpy
        from rclpy.signals import SignalHandlerOptions
        rclpy.init(signal_handler_options=SignalHandlerOptions.NO)
        thread = threading.Thread(target=live.serve)
        thread.start()
    try:
        window = Window(lib, live, not args.read_only and not args.offline)
        window.show()
        app.exec_()
    finally:
        live.closed.set()
        if not args.offline:
            thread.join()
            rclpy.try_shutdown()


if __name__ == '__main__':
    main()
