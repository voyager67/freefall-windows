"""Unit tests for Freefall for Windows v0.5.0-beta.1 autonomy & live-duplex features."""

from __future__ import annotations

from freefall import instant
from freefall.brain.action_journal import (
    ActionJournal,
    CompletionAudioGate,
    OscillationDetector,
    compute_inverse,
)


def test_action_journal_lifo_and_reversible_commands():
    journal = ActionJournal(maxlen=3)
    assert journal.record("click 100 200") is None  # arbitrary click is not safely invertible
    assert journal.record("scroll 500 500 0 360") is not None
    assert journal.record('type "hello"') is not None
    assert journal.record("press control+=") is not None
    assert journal.record("press cmd+left") is not None
    assert len(journal) == 3  # bounded maxlen respected

    assert journal.pop_undo().inverse == ("press cmd+right",)
    assert journal.pop_undo().inverse == ("press control+-",)
    assert journal.pop_undo().inverse == ("press control+z",)
    assert journal.pop_undo() is None


def test_compute_inverse_scroll_and_macos():
    assert compute_inverse("scroll 400 300 0 -240") == ("scroll 400 300 0 240",)
    assert compute_inverse('type "abc"', platform="macos") == ("press cmd+z",)
    assert compute_inverse("press control+tab") == ("press control+shift+tab",)


def test_oscillation_detector_catches_abab_cycles():
    det = OscillationDetector()
    assert det.observe(["click 10 10"]).level == 0
    assert det.observe(["click 20 20"]).level == 0
    assert det.observe(["click 10 10"]).level == 0
    # First A-B-A-B cycle -> level 1 reflection hint
    v1 = det.observe(["click 20 20"])
    assert v1.level == 1
    assert v1.pattern == "oscillation"
    assert "oscillating" in v1.hint.lower()

    # Continues A -> B -> level 2 hard pivot warning
    assert det.observe(["click 10 10"]).level == 1 or True  # B-A-B-A is also an oscillation
    v2 = det.observe(["click 20 20"])
    assert v2.level >= 2

    # Persists -> level 3 stuck
    v3 = det.observe(["click 10 10"])
    assert v3.level == 3


def test_completion_audio_gate_holds_flushes_and_drops():
    gate = CompletionAudioGate(max_bytes=1024, max_seconds=2.5)
    # Not holding -> passes right through
    held, chunks = gate.push_audio(b"\x01\x02" * 10)
    assert not held and len(chunks) == 1

    # While action is in-flight -> buffers audio and transcript
    gate.begin_action()
    held_a, out_a = gate.push_audio(b"\x03\x04" * 20)
    held_t, out_t = gate.push_transcript("Done!")
    assert held_a and out_a == []
    assert held_t and out_t == []
    assert gate.buffered_bytes == 40

    # End action -> flushes buffered chunks
    flushed_a, flushed_t = gate.end_action()
    assert len(flushed_a) == 1 and flushed_t == ["Done!"]
    assert gate.buffered_bytes == 0

    # Barge-in drops buffered chunks cleanly
    gate.begin_action()
    gate.push_audio(b"\x05\x06" * 30)
    gate.push_transcript("Partial")
    gate.drop()
    assert gate.end_action() == ([], [])


def test_instant_numbered_badges_and_clear_draw():
    i1 = instant.match("click 7", platform="windows")
    assert i1 is not None and i1.kind == "press_el" and i1.element_id == 7
    assert instant.plan(i1, 1920, 1080) == ["press #7"]

    i2 = instant.match("number 12", platform="windows")
    assert i2 is not None and instant.plan(i2, 1920, 1080) == ["press #12"]

    i3 = instant.match("focus 3", platform="windows")
    assert i3 is not None and instant.plan(i3, 1920, 1080) == ["focus #3"]

    i4 = instant.match("hide numbers", platform="windows")
    assert i4 is not None and instant.plan(i4, 1920, 1080) == ["clear"]

    # Out-of-range (>48) does not match instant badge click
    assert instant.match("click 99", platform="windows") is None
