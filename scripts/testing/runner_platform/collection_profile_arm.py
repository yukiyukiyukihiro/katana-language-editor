"""Arm the existing ownership profile at the real prepared launch call."""

import sys
import threading

from workspace_content_oracle_process import run_leaf

from .native import _launch_prepared


class CollectionProfileArm:
    def __init__(self, profile):
        self.profile = profile
        self.monitoring = getattr(sys, "monitoring", None)
        self.thread = threading.get_ident()
        self.tool_id = None
        self.tool_name = f"kle-collection-profile-arm-{id(self)}"
        self.code = _launch_prepared.__code__
        self.installed = False

    def start(self):
        monitoring = self.monitoring
        if monitoring is None:
            return False
        # 0, 1, 2, 5 は debugger / coverage / profiler / optimizer 用。
        for tool_id in (3, 4):
            if monitoring.get_tool(tool_id) is not None:
                continue
            try:
                monitoring.use_tool_id(tool_id, self.tool_name)
                self.tool_id = tool_id
            except BaseException as error:
                # 取得と所有記録の間の中断でも、自分の登録だけを回収する。
                if monitoring.get_tool(tool_id) == self.tool_name:
                    self.tool_id = tool_id
                elif isinstance(error, ValueError):
                    # 確認後に別スレッドが取得・解放した ID には触れない。
                    continue
                raise
            monitoring.register_callback(tool_id, monitoring.events.CALL, self.call)
            monitoring.set_local_events(tool_id, self.code, monitoring.events.CALL)
            return True
        return False

    def call(self, code, offset, callee, arg0):
        if (code is self.code and callee is run_leaf and threading.get_ident() == self.thread
                and not self.installed and sys.getprofile() is None):
            self.installed = True
            sys.setprofile(self.profile)

    def close(self, errors):
        if self.tool_id is None:
            return
        monitoring, tool_id = self.monitoring, self.tool_id
        for operation, args in (
            (monitoring.set_local_events, (tool_id, self.code, 0)),
            (monitoring.register_callback, (tool_id, monitoring.events.CALL, None)),
            (monitoring.free_tool_id, (tool_id,)),
        ):
            try:
                operation(*args)
            except BaseException as error:
                errors.append(error)
