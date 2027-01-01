"""subTest を生成したフレームと親テストの対応を記録する。"""
import contextlib
import threading
from types import GeneratorType

from .native_reporter_anchors import (
    _CHAIN, _CONSTRUCTOR_CODE, _GENERATOR, _GENERATOR_CODE, _SUB, _WRAPPER_CODE,
)


class SubtestTrace:
    def prune(self):
        pending = 0
        for frame_id, helper in list(self.pending.items()):
            generator = helper.get("generator")
            if generator is not None and generator.gi_frame is None:
                helper.pop("generator")
                helper.pop("context", None)
                helper.pop("frame", None)
                del self.pending[frame_id]
            elif generator is not None:
                pending += 1
        return pending

    def trace(self, frame, event, arg):
        if not self.complete or threading.get_ident() != self.thread:
            if threading.get_ident() != self.thread:
                self.error("profile_thread")
            return
        try:
            if event == "return" and frame.f_code is _WRAPPER_CODE and frame.f_locals.get("func") is _GENERATOR:
                self.helper(frame, arg)
            elif event == "call" and frame.f_code is _GENERATOR_CODE:
                helper = self.pending.get(id(frame))
                if helper is not None and helper.get("frame") is frame:
                    helper["entered"] = True
            elif event == "return" and frame.f_code is _CONSTRUCTOR_CODE:
                self.constructor(frame)
        except BaseException:
            # profile callbackから例外やI/Oをtestへ漏らさない。
            self.error("profile_graph_or_snapshot")

    def helper(self, frame, context):
        args = frame.f_locals.get("args")
        if (type(args) is not tuple or not args or type(context) is not contextlib._GeneratorContextManager
                or context.func is not _GENERATOR or context.args is not args
                or type(context.gen) is not GeneratorType or context.gen.gi_code is not _GENERATOR_CODE):
            raise ValueError("helper_identity")
        binding = self.bound(args[0])
        caller = frame.f_back
        if caller is None or caller.f_code is not binding.code or caller.f_code.co_filename != binding.loader.filename:
            raise ValueError("helper_caller")
        position = self.positions[id(binding.case)].get(caller.f_lasti)
        if position is None or any(part is None for part in position):
            raise ValueError("missing_exact_position")
        matches = [obligation for span, obligation in self.callsites[id(binding.case)] if span == position]
        if len(matches) != 1:
            raise ValueError("ambiguous_or_missing_callsite")
        pending = self.prune()
        if len(self.helpers) >= self.limits["helpers"] or pending >= self.limits["pending_contexts"]:
            raise ValueError("helper_budget")
        self.pending_peak = max(self.pending_peak, pending + 1)
        helper = dict(context=context, generator=context.gen, frame=context.gen.gi_frame,
                      parent=binding.case, binding=binding, obligation=matches[0],
                      entered=False, constructed=False, notified=False)
        self.pending[id(context.gen.gi_frame)] = helper
        self.helpers.append(helper)

    def constructor(self, frame):
        self.constructor_total += 1
        if self.constructor_total > self.limits["constructors"]:
            raise ValueError("constructor_budget")
        values = frame.f_locals
        subtest, parent, params = values.get("self"), values.get("test_case"), values.get("params")
        generator_frame = frame.f_back
        observed = self.pending.get(id(generator_frame))
        matches = [observed] if observed is not None and observed.get("frame") is generator_frame else []
        if (len(matches) != 1 or generator_frame.f_code is not _GENERATOR_CODE
                or generator_frame.f_locals.get("self") is not parent
                or generator_frame.f_locals.get("params_map") is not params
                or type(subtest) is not _SUB or subtest.test_case is not parent or subtest.params is not params):
            raise ValueError("constructor_identity")
        helper = matches[0]
        if helper["parent"] is not parent or not helper["entered"] or helper["constructed"]:
            raise ValueError("constructor_parent")
        snapshot = self.snapshot.params(params, _CHAIN)
        helper["constructed"] = True
        if id(subtest) in self.constructors:
            raise ValueError("constructor_duplicate")
        self.constructors[id(subtest)] = dict(object=subtest, parent=parent, params=snapshot,
                                             helper=helper, notified=False)

    def subtest(self, parent, subtest, outcome, detail):
        binding = self.bound(parent)
        record = self.constructors.get(id(subtest))
        if (record is None or record["object"] is not subtest or record["parent"] is not parent
                or subtest.test_case is not parent or record["notified"]):
            raise ValueError("subtest_callback_identity")
        current = self.snapshot.params(subtest.params, _CHAIN)
        # dictの等価性だけでなく、挿入順もconstructor snapshotと照合する。
        if list(current.items()) != list(record["params"].items()):
            raise ValueError("params_changed")
        record["notified"] = True
        helper = record["helper"]
        helper["notified"] = True
        self.append("subtest", source_id=binding.source_id,
                    callsite=helper["obligation"]["callsite"], context_hash=helper["obligation"]["context_hash"],
                    params=record["params"], outcome=outcome, detail=detail)
