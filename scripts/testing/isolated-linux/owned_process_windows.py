"""Native Windows Job ownership. Actual Windows validation remains pending.

Contract: CreateProcessW(CREATE_SUSPENDED), AssignProcessToJobObject, ResumeThread;
no breakaway limits. QueryInformationJobObject must report zero active processes.
https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
"""

import ctypes as c
from ctypes import wintypes as w
import msvcrt
import os
import shutil
import subprocess


SIZE = c.c_size_t


class Startup(c.Structure):
    _fields_ = [("cb", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR),
                ("title", w.LPWSTR), ("x", w.DWORD), ("y", w.DWORD),
                ("width", w.DWORD), ("height", w.DWORD), ("xc", w.DWORD),
                ("yc", w.DWORD), ("fill", w.DWORD), ("flags", w.DWORD),
                ("show", w.WORD), ("reserved_size", w.WORD),
                ("reserved_data", c.POINTER(c.c_byte)), ("stdin", w.HANDLE),
                ("stdout", w.HANDLE), ("stderr", w.HANDLE)]


class Process(c.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE),
                ("pid", w.DWORD), ("tid", w.DWORD)]


class Limits(c.Structure):
    _fields_ = [("process_time", c.c_longlong), ("job_time", c.c_longlong),
                ("flags", w.DWORD), ("minimum", SIZE), ("maximum", SIZE),
                ("active", w.DWORD), ("affinity", SIZE), ("priority", w.DWORD),
                ("scheduling", w.DWORD)]


class ExtendedLimits(c.Structure):
    _fields_ = [("basic", Limits), ("io", c.c_ulonglong * 6),
                ("process_memory", SIZE), ("job_memory", SIZE),
                ("peak_process", SIZE), ("peak_job", SIZE)]


class Accounting(c.Structure):
    _fields_ = [("times", c.c_longlong * 4), ("faults", w.DWORD),
                ("total", w.DWORD), ("active", w.DWORD), ("terminated", w.DWORD)]


def api():
    kernel = c.WinDLL("kernel32", use_last_error=True)
    declarations = {
        "CreateJobObjectW": ([c.c_void_p, w.LPCWSTR], w.HANDLE),
        "SetInformationJobObject": ([w.HANDLE, c.c_int, c.c_void_p, w.DWORD], w.BOOL),
        "AssignProcessToJobObject": ([w.HANDLE, w.HANDLE], w.BOOL),
        "QueryInformationJobObject":
            ([w.HANDLE, c.c_int, c.c_void_p, w.DWORD, c.c_void_p], w.BOOL),
        "CreateProcessW": ([w.LPCWSTR, w.LPWSTR, c.c_void_p, c.c_void_p,
                            w.BOOL, w.DWORD, c.c_void_p, w.LPCWSTR,
                            c.POINTER(Startup), c.POINTER(Process)], w.BOOL),
        "ResumeThread": ([w.HANDLE], w.DWORD),
        "WaitForSingleObject": ([w.HANDLE, w.DWORD], w.DWORD),
        "GetExitCodeProcess": ([w.HANDLE, c.POINTER(w.DWORD)], w.BOOL),
        "TerminateJobObject": ([w.HANDLE, w.UINT], w.BOOL),
        "TerminateProcess": ([w.HANDLE, w.UINT], w.BOOL),
        "GenerateConsoleCtrlEvent": ([w.DWORD, w.DWORD], w.BOOL),
        "CloseHandle": ([w.HANDLE], w.BOOL),
    }
    for name, (arguments, result) in declarations.items():
        function = getattr(kernel, name)
        function.argtypes, function.restype = arguments, result
    return kernel


def checked(value):
    if not value:
        raise c.WinError(c.get_last_error())
    return value


class OwnedGroup:
    def __init__(self, command):
        self.kernel = api()
        self.job = checked(self.kernel.CreateJobObjectW(None, None))
        self.process = Process()
        self.assigned = False
        self.reaped = False
        self.wait_result = None
        self.killed = False
        self.command_pid = None
        descriptors = []
        try:
            limits = ExtendedLimits()
            limits.basic.flags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            checked(self.kernel.SetInformationJobObject(
                self.job, 9, c.byref(limits), c.sizeof(limits)))
            startup = Startup()
            startup.cb, startup.flags = c.sizeof(startup), 0x100
            for descriptor, field in enumerate(("stdin", "stdout", "stderr")):
                duplicate = os.dup(descriptor)
                descriptors.append(duplicate)
                os.set_inheritable(duplicate, True)
                setattr(startup, field, msvcrt.get_osfhandle(duplicate))
            executable = shutil.which(command[0])
            if executable is None:
                raise FileNotFoundError(command[0])
            line = c.create_unicode_buffer(subprocess.list2cmdline([executable, *command[1:]]))
            checked(self.kernel.CreateProcessW(
                executable, line, None, None, True, 0x4 | 0x200, None, None,
                c.byref(startup), c.byref(self.process)))
            checked(self.kernel.AssignProcessToJobObject(self.job, self.process.process))
            self.assigned = True
            self.command_pid = self.process.pid
            self.identity = {"kind": "windows-job", "handle": int(self.job),
                             "leader": self.process.pid, "validation": "pending"}
        except BaseException:
            # まだ suspended の直接子は handle で回収し、未所有の実行を許さない。
            if self.process.process:
                checked(self.kernel.TerminateProcess(self.process.process, 125))
                if self.kernel.WaitForSingleObject(self.process.process, 10000) != 0:
                    raise RuntimeError("suspended child recovery uncertain")
            self.close()
            raise
        finally:
            for descriptor in descriptors:
                os.close(descriptor)

    def register(self, _deadline):
        if not self.assigned:
            raise RuntimeError("process has no Job ownership")

    def start(self):
        if self.kernel.ResumeThread(self.process.thread) == 0xFFFFFFFF:
            raise c.WinError(c.get_last_error())

    def poll(self):
        state = self.kernel.WaitForSingleObject(self.process.process, 0)
        if state == 0x102:
            return None
        if state != 0:
            raise c.WinError(c.get_last_error())
        self.reaped = True
        code = w.DWORD()
        checked(self.kernel.GetExitCodeProcess(self.process.process, c.byref(code)))
        self.wait_result = code.value
        return code.value

    def terminate(self):
        if self.absent():
            return
        # Win32 に TERM はないため、専用 console group の BREAK を停止要求とする。
        checked(self.kernel.GenerateConsoleCtrlEvent(1, self.process.pid))

    def kill(self):
        checked(self.kernel.TerminateJobObject(self.job, 137))
        self.killed = True

    def absent(self):
        self.poll()
        accounting = Accounting()
        checked(self.kernel.QueryInformationJobObject(
            self.job, 1, c.byref(accounting), c.sizeof(accounting), None))
        return self.reaped and accounting.active == 0

    def close(self):
        for handle in (self.process.thread, self.process.process, self.job):
            if handle:
                checked(self.kernel.CloseHandle(handle))
