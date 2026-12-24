"""Tests for v0.4.0-beta.1 autonomous upgrades: unlimited turns, instant Windows OS
commands, multitasking TaskQueue, compound request chaining, and StepScratchpad."""

from __future__ import annotations

import asyncio

import pytest

from freefall import instant
from freefall.brain.loop import Brain, BrainConfig
from freefall.brain.planner import StepScratchpad, TaskQueue, split_compound_request
from freefall.config import Config
from freefall.providers.fake import FakeProvider
from freefall.types import Frame


@pytest.mark.parametrize(
    ("phrase", "platform", "expected_keys"),
    [
        ("snap left", "windows", ("cmd", "left")),
        ("snap window right", "windows", ("cmd", "right")),
        ("half screen left", "windows", ("cmd", "left")),
        ("maximize window", "windows", ("cmd", "up")),
        ("minimize", "windows", ("cmd", "down")),
        ("fullscreen", "windows", ("f11",)),
        ("switch window", "windows", ("alt", "tab")),
        ("switch window", "macos", ("cmd", "tab")),
        ("close window", "windows", ("alt", "f4")),
        ("close window", "macos", ("cmd", "w")),
        ("show desktop", "windows", ("cmd", "d")),
        ("next desktop", "windows", ("control", "cmd", "right")),
        ("previous virtual desktop", "windows", ("control", "cmd", "left")),
        ("new desktop", "windows", ("control", "cmd", "d")),
        ("volume up", "windows", ("volumeup",)),
        ("volume down", "windows", ("volumedown",)),
        ("mute", "windows", ("mute",)),
        ("play pause", "windows", ("mediaplaypause",)),
        ("next track", "windows", ("medianexttrack",)),
        ("previous track", "windows", ("mediaprevtrack",)),
    ],
)
def test_instant_windows_os_commands(phrase, platform, expected_keys):
    intent = instant.match(phrase, platform=platform)
    assert intent is not None, phrase
    assert intent.kind == "press"
    assert intent.keys == expected_keys


def test_config_unlimited_turns_returns_zero_and_default_unchanged():
    c_default = Config()
    assert c_default.turns_for("dry-run") == 6
    assert c_default.turns_for("drive") == 10
    c_unlim = Config(unlimited_turns=True)
    assert c_unlim.turns_for("dry-run") == 0
    assert c_unlim.turns_for("drive") == 0


def test_brain_unlimited_turns_runs_past_six_turns():
    # 8 turns (7 notes + done) would fail at max_turns=6, but succeeds with max_turns=0 (unlimited).
    from test_brain import make

    scripts = [f'note "step {i}"\n' for i in range(1, 8)] + ['done "finished all 8 steps"\n']
    brain, _provider, _backend, _ = make(scripts, max_turns=0, fast_settle=True)
    res = asyncio.run(brain.run("complete 8 steps"))
    assert res.status == "done"
    assert res.turns == 8


def test_task_queue_and_compound_chaining():
    q = TaskQueue()
    assert q.enqueue("open Chrome") == 1
    assert q.enqueue("snap right") == 2
    assert q.peek() == "open Chrome"
    assert q.dequeue() == "open Chrome"
    assert len(q) == 1
    assert q.clear() == 1
    assert q.dequeue() is None

    assert split_compound_request("open Chrome and then snap right") == ["open Chrome", "snap right"]
    assert split_compound_request("scroll down then zoom in") == ["scroll down", "zoom in"]
    assert split_compound_request('type "hello then world"') == ['type "hello then world"']


def test_step_scratchpad_stuck_recovery():
    sp = StepScratchpad(goal="open settings")
    sp.record_ok("click 100 200")
    assert sp.stuck_count == 0
    h1 = sp.record_no_effect("click 300 400")
    assert "no visible change" in h1
    h2 = sp.record_no_effect("click 300 400")
    assert "alternative" in h2 and sp.stuck_count == 2
    assert "open settings" in sp.summary()


@pytest.mark.parametrize(
    "phrase,expected_keys",
    [
        ("next tab", ("control", "tab")),
        ("previous tab", ("control", "shift", "tab")),
        ("close tab", ("control", "w")),
        ("reopen tab", ("control", "shift", "t")),
        ("address bar", ("control", "l")),
        ("zoom in", ("control", "=")),
        ("zoom out", ("control", "-")),
        ("reset zoom", ("control", "0")),
        ("select all", ("control", "a")),
        ("copy selection", ("control", "c")),
        ("paste", ("control", "v")),
        ("cut selection", ("control", "x")),
        ("redo", ("control", "y")),
        ("save", ("control", "s")),
        ("bold", ("control", "b")),
        ("italic", ("control", "i")),
        ("underline", ("control", "u")),
        ("open files", ("cmd", "e")),
        ("open settings", ("cmd", "i")),
        ("take a screenshot", ("cmd", "shift", "s")),
        ("open task manager", ("control", "shift", "escape")),
    ],
)
def test_instant_opensky_local_commands(phrase, expected_keys):
    intent = instant.match(phrase, platform="windows")
    assert intent is not None, f"Failed to parse {phrase!r}"
    assert intent.kind == "press"
    assert intent.keys == expected_keys
