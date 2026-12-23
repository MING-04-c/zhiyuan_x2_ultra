"""Invalidate selections on a stereo-stream gap, including gaps between UI polls."""
import threading
import time


class HeadHealth:
    def __init__(self, timeout=3., clock=time.monotonic):
        self.timeout, self.clock = timeout, clock
        self.lock = threading.Lock()
        self.epoch = 0
        self.last = None
        self.stamps = None

    def _expire(self):
        if self.last is not None and self.clock() - self.last >= self.timeout:
            self.epoch += 1
            self.last = None

    def update(self, stamps):
        with self.lock:
            self._expire()
            if min(stamps) <= 0 or (self.stamps and any(a <= b for a,b in zip(stamps,self.stamps))):
                return False
            self.stamps = stamps
            self.last = self.clock()
            return True

    def token(self):
        with self.lock:
            self._expire()
            return self.epoch if self.last is not None else None

    def disconnect(self):
        with self.lock:
            if self.last is not None:
                self.epoch += 1
            self.last = None
            self.stamps = None
