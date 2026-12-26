"""Regression tests for the 9 audited v0.5.0-beta.2 Windows & Live bug fixes."""

from __future__ import annotations

import asyncio
from io import BytesIO
from pathlib import Path
from types import SimpleNamespace

from PIL import Image

from freefall.brain.action_journal import compute_inverse
from freefall.brain.loop import ADOPT_NEVER
from freefall.elements import ACTIONABLE
from freefall.live.agent import LIVE_PROMPT, LiveAgent
from freefall.live.gemini import GeminiLiveBackend
from freefall.live.resolve import BUTTON_ROLES, INTERACTIVE, ROLE_WORDS, TEXT_ROLES
from freefall.types import Frame


def _jpeg(color: tuple[int, int, int]) -> bytes:
    buf = BytesIO()
    Image.new("RGB", (64, 64), color).save(buf, "JPEG")
    return buf.getvalue()


class _FakeRing:
    def __init__(self, frame: Frame):
        self._frame = frame

    def newest(self) -> Frame:
        return self._frame


class _FakeClock:
    def now(self) -> float:
        return 1.0


class _DummyCtx:
    def __enter__(self):
        return True

    def __exit__(self, *exc):
        return False


def test_bug1_live_prompt_and_gemini_resolution():
    assert 'open "App"' in LIVE_PROMPT
    assert "screen_changed" in LIVE_PROMPT
    backend = GeminiLiveBackend(api_key="test-key")
    assert backend.config.media_resolution == "MEDIA_RESOLUTION_MEDIUM"


def test_bug1_tool_act_reports_screen_changed_and_front_app():
    ring = _FakeRing(Frame(_jpeg((0, 0, 0)), 64, 64, 1.0, seq=1, meta={"front_app": "Chrome"}))

    async def fake_live_act(lines):
        # Simulate screen changing and focus moving to Notepad after action.
        ring._frame = Frame(_jpeg((255, 255, 255)), 64, 64, 2.0, seq=2, meta={"front_app": "Notepad"})
        return [f"{lines[0]} (ok)"]

    async def fake_emit(*args, **kwargs):
        return None

    session = SimpleNamespace(
        ring=ring,
        clock=_FakeClock(),
        live_turn=lambda: _DummyCtx(),
        live_act=fake_live_act,
        emit=fake_emit,
        emit_media=fake_emit,
    )
    backend = SimpleNamespace(max_fps=1.0, prefers_crops=False, full_duplex=False)
    resolver = SimpleNamespace(find=None, stats={})
    agent = LiveAgent(session, backend, resolver, decider=None)

    out = asyncio.run(agent.tool_act(['type "hello"']))
    assert out["ok"] is True
    assert out["screen_changed"] is True
    assert out["front_app"] == "Notepad"

    # When screen does NOT change (same seq), screen_changed is False.
    async def noop_live_act(lines):
        return [f"{lines[0]} (ok)"]

    session.live_act = noop_live_act
    out_unchanged = asyncio.run(agent.tool_act(['type "hello"']))
    assert out_unchanged["ok"] is True
    assert out_unchanged["screen_changed"] is False


def test_bug3_windows_uia_roles_in_resolver_and_elements():
    for role in ("field", "textarea", "combobox", "edit", "document"):
        assert role in TEXT_ROLES
        assert role in ACTIONABLE
    for role in ("button", "link", "checkbox", "radio", "tab", "menuitem"):
        assert role in BUTTON_ROLES
        assert role in ACTIONABLE
    assert "link" in ROLE_WORDS["link"]
    assert "checkbox" in ROLE_WORDS["checkbox"]
    assert "tab" in ROLE_WORDS["tab"]
    assert "menuitem" in ROLE_WORDS["menu"]
    assert "field" in INTERACTIVE and "button" in INTERACTIVE


def test_bug5_adopt_never_blocks_windows_uac_and_credential_prompts():
    for proc in ("consent.exe", "credentialuibroker.exe", "lockapp.exe", "logonui.exe"):
        assert proc in ADOPT_NEVER


def test_bug7_action_journal_windows_undo_chords():
    assert compute_inverse("press alt+left", platform="windows") == ("press alt+right",)
    assert compute_inverse("press alt+right", platform="windows") == ("press alt+left",)
    assert compute_inverse("press control+win+right", platform="windows") == ("press control+win+left",)
    assert compute_inverse("press ctrl+win+left", platform="windows") == ("press ctrl+win+right",)


def test_bug2_4_6_8_9_source_invariants():
    repo = Path(__file__).resolve().parent.parent
    apps_rs = (repo / "clients/windows/src/win/apps.rs").read_text(encoding="utf-8")
    assert "resolve_app_alias" in apps_rs
    assert "focus_existing_window" in apps_rs
    assert "SetForegroundWindow" in apps_rs

    worker_rs = (repo / "clients/windows-app/src-tauri/src/session_worker.rs").read_text(encoding="utf-8")
    assert "send_live_stop()" in worker_rs
    assert "active_flag" in worker_rs
    assert "c.send_live_start(live_provider.as_deref(), *speak_replies)" in worker_rs

    app_js = (repo / "clients/windows-app/ui/app.js").read_text(encoding="utf-8")
    assert "echoCancellation: true" in app_js
    assert "silentSink.gain.value = 0" in app_js
    assert "appState.settings.speak_replies === false" in app_js
