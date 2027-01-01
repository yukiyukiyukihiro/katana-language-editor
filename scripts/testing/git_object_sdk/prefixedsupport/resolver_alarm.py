"""単発アラームを再設定できない期限検査用の時計。"""


class HardExit(BaseException):
    pass


class OneShotAlarm:
    SIGALRM = 14
    ITIMER_REAL = 0

    def __init__(self):
        self.now = 0.0
        self.deadline = None
        self.started = False
        self.consumed = False
        self.fired = 0
        self.handler = None
        self.events = []

    def signal(self, number, handler):
        if self.started or number != self.SIGALRM:
            raise AssertionError('handler reset or unexpected signal')
        self.handler = handler
        self.events.append(('handler', number))

    def setitimer(self, number, seconds):
        if self.started or number != self.ITIMER_REAL or seconds != 1:
            raise AssertionError('reset/cancel/extension or changed ceiling')
        self.started = True
        self.deadline = self.now + seconds
        self.events.append(('timer', number, seconds))

    def advance(self, phase, seconds):
        if not self.started:
            raise AssertionError('unbudgeted phase')
        self.events.append((phase, self.now))
        self.now += seconds
        if self.deadline is not None and self.now >= self.deadline:
            # 単発alarmは例外送出より前に消費し、次のadvanceで再発火させない。
            self.deadline = None
            self.consumed = True
            self.fired += 1
            self.handler(self.SIGALRM, None)
