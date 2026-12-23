"""Draw a goal on an exported X2 map and dispatch it to onboard PNC."""
import argparse
import math
from pathlib import Path
from queue import Empty, Queue
import time

import rclpy
from PyQt5 import QtCore as C, QtGui as G, QtWidgets as W

from .client import Navigator, pose_request


class MapView(W.QGraphicsView):
    changed = C.pyqtSignal()

    def __init__(self, image, info):
        super().__init__()
        self.setScene(W.QGraphicsScene(self))
        self.pix = G.QPixmap(str(image))
        lines = info.read_text().replace(',', ' ').strip().splitlines()
        self.scale_px = float(lines[0])
        self.u, self.v = map(float, lines[1].split())
        size = tuple(map(int, lines[2].split()))
        if (self.pix.isNull() or size != (self.pix.width(), self.pix.height())
                or self.scale_px <= 0 or not all(map(math.isfinite, (self.u, self.v, self.scale_px)))):
            raise ValueError('Map image or grid_map_info.txt mismatch')
        self.scene().addPixmap(self.pix)
        self.setSceneRect(0, 0, *size)
        self.setBackgroundBrush(G.QColor('#172333'))
        self.setRenderHint(G.QPainter.Antialiasing)
        self.setTransformationAnchor(self.AnchorUnderMouse)
        self.setDragMode(self.ScrollHandDrag)
        self.goal = self.start = self.robot = None
        self.locked = False

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self.fitInView(self.sceneRect(), C.Qt.KeepAspectRatio)

    def wheelEvent(self, event):
        factor = 1.2 if event.angleDelta().y() > 0 else 1/1.2
        self.scale(factor, factor)

    def mousePressEvent(self, event):
        pos = self.mapToScene(event.pos())
        if (event.button() == C.Qt.LeftButton and not self.locked
                and not event.modifiers() and self.sceneRect().contains(pos)):
            self.start = pos
            self.goal = None
            self.changed.emit()
            self.viewport().update()
        else:
            super().mousePressEvent(event)

    def mouseMoveEvent(self, event):
        if self.start is None:
            return super().mouseMoveEvent(event)
        delta = self.mapToScene(event.pos()) - self.start
        self.goal = None
        if math.hypot(delta.x(), delta.y()) * self.transform().m11() >= 6:
            self.goal = dict(x=(self.start.x()-self.u)/self.scale_px,
                             y=(self.v-self.start.y())/self.scale_px,
                             yaw_deg=math.degrees(math.atan2(-delta.y(), delta.x())))
        self.changed.emit()
        self.viewport().update()

    def mouseReleaseEvent(self, event):
        if self.start is None:
            return super().mouseReleaseEvent(event)
        self.mouseMoveEvent(event)
        self.start = None
        self.changed.emit()

    def drawForeground(self, painter, rect):
        for point, color in [(self.robot, '#0079ed'), (self.goal, '#ee4814')]:
            if point is None:
                continue
            painter.save()
            painter.translate(self.u + point['x']*self.scale_px, self.v - point['y']*self.scale_px)
            painter.rotate(-point['yaw_deg'])
            painter.setPen(G.QPen(G.QColor(color), 2))
            if point is self.goal:
                radius = 0.25*self.scale_px
                painter.drawEllipse(C.QPointF(), radius, radius)
            zoom = self.transform().m11()
            painter.scale(1/zoom, 1/zoom)
            painter.setBrush(G.QColor(color))
            painter.setPen(G.QPen(G.QColor('white'), 2))
            painter.drawPolygon(G.QPolygonF([C.QPointF(x,y) for x,y in
                                              [(30,0),(-9,-10),(-4,0),(-9,10)]]))
            painter.restore()


class LiveNavigator(Navigator):
    def __init__(self, worker):
        super().__init__()
        self.worker = worker

    def on_odom(self, msg):
        super().on_odom(msg)
        if (not self.state or self.state.loc_map_id != self.worker.map_id
                or self.state.slam_state != 3 or msg.header.frame_id != 'map'
                or msg.child_frame_id != 'torso_link' or not self.odom_time
                or time.monotonic()-self.state_time > 2.5):
            return
        pose = msg.pose.pose
        q = pose.orientation
        yaw = math.atan2(2*(q.w*q.z+q.x*q.y), 1-2*(q.y*q.y+q.z*q.z))
        self.worker.position.emit(dict(x=pose.position.x, y=pose.position.y,
                                       yaw_deg=math.degrees(yaw)))

    def send(self, request, command):
        super().send(request, command)
        if command != 'query':
            self.worker.message.emit(f'#{request.task_id}   {command} sent')
        if command == 'go':
            self.worker.started_task.emit()

    def on_progress(self, request, status):
        if status is not None:
            label = {1:'Running', 2:'Failed', 3:'Paused', 4:'Finished'}.get(status, str(status))
            self.worker.message.emit(f'#{request.task_id}   {label}')
            return
        try:
            cmd = self.worker.controls.get_nowait()
        except Empty:
            return
        if cmd == 'resume':
            try:
                self.ready(request.map_id, resume=True)
            except RuntimeError as exc:
                self.worker.message.emit(str(exc))
                return
        self.send(request, cmd)


class Worker(C.QThread):
    position = C.pyqtSignal(dict)
    message = C.pyqtSignal(str)
    started_task = C.pyqtSignal()
    done = C.pyqtSignal(str)

    def __init__(self, map_id):
        super().__init__()
        self.map_id = map_id
        self.jobs = Queue()
        self.controls = Queue()

    def run(self):
        node = LiveNavigator(self)
        try:
            while not self.isInterruptionRequested():
                rclpy.spin_once(node, timeout_sec=0.05)
                try:
                    point = self.jobs.get_nowait()
                except Empty:
                    continue
                try:
                    data = dict(map_id=self.map_id, stations={'goal': point},
                                speed_mps=0.2, radius_m=0.25)
                    result = node.navigate(pose_request(data, 'goal'))
                except Exception as exc:
                    result = str(exc)
                self.done.emit(result)
        finally:
            node.destroy_node()


class Window(W.QWidget):
    def __init__(self, args):
        super().__init__()
        self.setWindowTitle('X2   /   Onboard navigation')
        self.resize(1040, 740)
        self.view = MapView(args.image, args.info)
        self.view.changed.connect(self.update_goal)
        layout = W.QVBoxLayout(self)
        mode = f'LIVE    Map {args.live}' if args.live else 'PREVIEW    Offline'
        layout.addWidget(W.QLabel(mode + '     |     Drag to aim    ·    Wheel to zoom    ·    Shift + drag to pan'))
        layout.addWidget(self.view, 1)
        self.goal = W.QLabel()
        layout.addWidget(self.goal)
        buttons = W.QHBoxLayout()
        layout.addLayout(buttons)
        self.go = W.QPushButton('Send goal')
        self.go.clicked.connect(self.dispatch)
        buttons.addWidget(self.go)
        self.controls = []
        for cmd in ['pause', 'resume', 'stop']:
            button = W.QPushButton(cmd.title())
            button.clicked.connect(lambda _, c=cmd: self.control(c))
            buttons.addWidget(button)
            self.controls.append(button)
        self.controls[-1].setStyleSheet('background:#ae302b;color:white')
        self.status = W.QLabel()
        self.status.setWordWrap(True)
        layout.addWidget(self.status)
        self.worker = None
        if args.live:
            self.worker = Worker(args.live)
            self.worker.message.connect(self.status.setText)
            self.worker.position.connect(self.show_robot)
            self.worker.started_task.connect(self.enable_controls)
            self.worker.done.connect(self.finish)
            self.expiry = C.QTimer(self, singleShot=True)
            self.expiry.timeout.connect(lambda: self.show_robot(None))
            self.worker.start()
        self.finish('Blue: robot     Orange: goal     0.20 m/s    ·    0.25 m')

    def show_robot(self, point):
        self.view.robot = point
        if point:
            self.expiry.start(1000)
        self.view.viewport().update()
        self.update_goal()

    def update_goal(self):
        goal = self.view.goal
        self.goal.setText('X {x:.2f} m     Y {y:.2f} m     Yaw {yaw_deg:.1f}°'.format(**goal)
                          if goal else 'Drag from the destination toward the desired heading')
        self.go.setEnabled(bool(goal and self.view.robot and not self.view.locked
                                and self.view.start is None))

    def dispatch(self):
        prompt = f'Move X2 on map {self.worker.map_id}?\n{self.goal.text()}'
        if W.QMessageBox.question(self, 'Confirm motion', prompt,
                                   W.QMessageBox.Yes | W.QMessageBox.No,
                                   W.QMessageBox.No) != W.QMessageBox.Yes:
            return
        if self.go.isEnabled():
            self.view.locked = True
            self.update_goal()
            self.status.setText('Checking robot…')
            self.worker.controls = Queue()
            self.worker.jobs.put(self.view.goal)

    def control(self, command):
        if command == 'stop':
            self.worker.controls = Queue()
            for button in self.controls[:2]:
                button.setEnabled(False)
        self.worker.controls.put(command)

    def enable_controls(self):
        for button in self.controls:
            button.setEnabled(True)

    def finish(self, result):
        self.status.setText(result)
        self.view.locked = False
        for button in self.controls:
            button.setEnabled(False)
        self.update_goal()

    def closeEvent(self, event):
        if self.view.locked:
            self.status.setText('Task active. Stop and verify before closing.')
            event.ignore()
            return
        if self.worker:
            self.worker.requestInterruption()
            self.worker.wait()
        event.accept()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('image', type=Path)
    parser.add_argument('info', type=Path)
    parser.add_argument('--live', type=int, metavar='MAP_ID')
    args = parser.parse_args()
    if args.live is not None and not 0 < args.live < 2**64:
        parser.error('Invalid map ID')
    app = W.QApplication([])
    if args.live:
        rclpy.init(args=[])
    try:
        window = Window(args)
        window.show()
        return app.exec_()
    finally:
        if args.live:
            rclpy.shutdown()


if __name__ == '__main__':
    main()
