import importlib.util
import io
import os
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest import mock


DIRECTORY = Path(__file__).parent


def _load_module(name, path):
    specification = importlib.util.spec_from_file_location(name, path)
    if specification is None or specification.loader is None:
        raise RuntimeError(f"unable to load {name}")
    module = importlib.util.module_from_spec(specification)
    sys.modules[name] = module
    specification.loader.exec_module(module)
    return module


egui_probe = _load_module("egui_definition_probe", DIRECTORY / "egui_definition_probe.py")
probe = _load_module("cursor_definition_probe", DIRECTORY / "cursor_definition_probe.py")


class FakeClient:
    def __init__(self, results):
        self.results = iter(results)
        self.sent = []

    def send(self, message):
        self.sent.append(message)

    def request(self, method, params):
        self.sent.append((method, params))
        return next(self.results)


def _texts():
    builder = "fn show() {}\n😀cursor_range.on_event(os, event, galley, id)\n"
    cursor = """impl CCursorRange {
pub fn on_key_press() {
    match key {
        Key::ArrowLeft
        | Key::End => {
                move_single_cursor(
                    os,
                );
        }
        Key::P
            if os == OperatingSystem::Mac && modifiers.ctrl && !modifiers.shift =>
            {
                move_single_cursor(
                    os,
                );
        }
    }
}

pub fn on_event() {
    match event {
        Event::Key {} => self.on_key_press(os, galley, modifiers, *key),
    }
}

fn move_single_cursor() {}
}
"""
    return builder, cursor


def _method_symbol(text, name, end):
    start = text.index(f"pub fn {name}(")
    return {"name": name, "range": probe._range(text, start, end),
            "selectionRange": probe._symbol_range(text, name)}


def _symbols(text):
    on_key_start = text.index("pub fn on_key_press(")
    on_event_start = text.index("pub fn on_event(")
    move_start = text.index("fn move_single_cursor(")
    owner = {"name": "impl CCursorRange", "range": probe._range(text, 0, len(text)),
             "selectionRange": probe._impl_range(text), "children": [
                 _method_symbol(text, "on_key_press", on_event_start),
                 _method_symbol(text, "on_event", move_start),
             ]}
    return [owner]
