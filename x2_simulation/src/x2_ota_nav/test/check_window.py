"""Run inside Docker with QT_QPA_PLATFORM=offscreen. Never initialize ROS."""
from collections import deque
import os
from tempfile import TemporaryDirectory
from types import SimpleNamespace as NS
import time
from unittest.mock import patch

from builtin_interfaces.msg import Time
from x2_ota_nav import client
from x2_ota_nav.mission_gui import Window, W
from x2_ota_nav.mission_store import Library, grid_png


def check():
    app = W.QApplication([])
    key = '12345'
    live = dict(map=key, pose=(1., 1., 0.), idle=True, status='IDLE', trail=[], idle_record=None)
    lib = Library(os.path.join(os.environ['HOME'], 'test.sqlite'))
    lib.map(key, '测试')
    lib.grid(key, dict(width=100, height=100, x=0., y=0., yaw=0., resolution=.05,
                       source='stored', version='1'), grid_png(100, 100, [0]*10000))
    lib.save(dict(map_id=key, name='路线', points=[dict(x=1.,y=1.,yaw_deg=0.,speech='介绍')]))
    window = Window(lib, NS(snapshot=lambda: live.copy()), True)
    window.show()
    window.open_task(window.routes.item(0))
    events = []
    incoming = deque()

    class Fake:
        navigate = client.Navigator.navigate
        matches = client.Navigator.matches
        track = client.Navigator.track
        wait = client.Navigator.wait

        def __init__(self):
            self.responses = deque()
            self.state = NS(slam_state=3, loc_map_id=int(key))

        def ready(self, map_id, resume=False):
            assert map_id == int(key)

        def send(self, req, cmd):
            events.append((cmd, req.map_id, req.task_id))
            if cmd == 'go':
                incoming.append(1)
            elif cmd == 'stop':
                incoming.append(2)

        def get_clock(self):
            return NS(now=lambda: NS(to_msg=Time))

        def create_client(self, *args):
            def speak(req):
                events.append((req.tts_req.text,))
                return NS(done=lambda: True, result=lambda: NS(tts_resp=NS(is_success=True)))
            return NS(wait_for_service=lambda **kwargs: True, call_async=speak)

        def destroy_node(self):
            pass

    def spin(node, timeout_sec):
        time.sleep(.01)
        node.state_time = node.odom_time = time.monotonic()
        if incoming:
            status = incoming.popleft()
            node.responses.append(NS(task_id=events[-1][2], map_id=0 if status==3 else int(key),
                                     task_type=2, task_status=status))

    def until(condition):
        deadline = time.monotonic()+2
        while not condition():
            app.processEvents()
            time.sleep(.01)
            assert time.monotonic() < deadline, (events, window.run_text.text(), window.hint.text())

    with patch.object(client, 'Navigator', Fake), patch.object(client.rclpy, 'spin_once', spin), \
            patch.object(client.rclpy, 'ok', return_value=True), \
            patch.object(W.QMessageBox, 'question', return_value=W.QMessageBox.No) as confirm:
        for attr, bad in [('idle', False), ('map','other'), ('pose',None)]:
            old = live[attr]
            live[attr] = bad
            window.refresh()
            assert not window.run.isEnabled()
            live[attr] = old
        window.refresh()
        window.run.click()
        assert not events and window.runner is None
        confirm.return_value = W.QMessageBox.Yes
        window.run.click()
        until(window.pause.isEnabled)
        window.pause.click()
        until(lambda: events[-1][0]=='pause')
        assert not window.resume.isEnabled()
        incoming.append(3)
        until(window.resume.isEnabled)
        window.resume.click()
        until(lambda: events[-1][0]=='resume')
        incoming.append(1)
        until(window.pause.isEnabled)
        window.stop.click()
        until(lambda: window.runner is None)
        assert [e[0] for e in events] == ['go','pause','resume','stop']
        assert [e[1] for e in events] == [12345,0,12345,12345]
        assert len({e[2] for e in events}) == 1
        window.run.click()
        until(window.pause.isEnabled)
        incoming.append(4)
        until(window.next_point.isEnabled)
        assert events[-1] == ('介绍',)
        window.next_point.click()
        until(lambda: window.runner is None)
        assert window.run_text.text() == '本地路线完成'
        window.close()
        print('PASS', events)


if __name__ == '__main__':
    with TemporaryDirectory() as directory, patch.dict(os.environ, HOME=directory):
        check()
