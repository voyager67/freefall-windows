"""Deterministic action journal, oscillation detector, and live audio completion gate.

Clean-room MIT implementation for Freefall for Windows v0.5.0-beta.1:
- ActionJournal: bounded 128-entry LIFO stack for zero-LLM deterministic undo.
- OscillationDetector: detects A-A repeats and A-B-A-B alternating loops across
  turns with 3-level escalating self-healing reflection guidance.
- CompletionAudioGate: bounded buffer (2.5 s / 256 KiB) that holds speculative
  live TTS audio while desktop actions are in-flight so the assistant never
  announces completion before an action actually finishes.
"""

from __future__ import annotations

from collections import deque
from dataclasses import dataclass, field


MAX_JOURNAL_ENTRIES = 128
MAX_GATE_BYTES = 256 * 1024  # 256 KiB (~5.3 s at 24 kHz PCM16 mono)
MAX_GATE_SECONDS = 2.5
OUT_SAMPLE_RATE = 24_000


@dataclass(frozen=True)
class JournalEntry:
    """One executed command line and its deterministic inverse (if reversible)."""

    command: str
    inverse: tuple[str, ...]
    platform: str = "windows"


def compute_inverse(command: str, platform: str = "windows") -> tuple[str, ...]:
    """Return zero-LLM reverse command line(s) for a reversible Freefall command.

    Returns an empty tuple when the command cannot be safely reversed
    deterministically (e.g., arbitrary button clicks or destructive shortcuts).
    """
    raw = (command or "").strip()
    if not raw:
        return ()
    parts = raw.split()
    verb = parts[0].lower()
    mod = "cmd" if platform == "macos" else "control"

    if verb == "scroll" and len(parts) == 5:
        try:
            x, y, dx, dy = int(parts[1]), int(parts[2]), int(parts[3]), int(parts[4])
        except ValueError:
            return ()
        if dx == 0 and dy == 0:
            return ()
        return (f"scroll {x} {y} {-dx} {-dy}",)

    if verb == "type":
        return (f"press {mod}+z",)

    if verb == "press" and len(parts) == 2:
        combo = parts[1].lower()
        reversible = {
            f"{mod}+=": f"press {mod}+-",
            f"{mod}+-": f"press {mod}+=",
            f"{mod}+b": f"press {mod}+b",
            f"{mod}+i": f"press {mod}+i",
            f"{mod}+u": f"press {mod}+u",
            f"{mod}+v": f"press {mod}+z",
            f"{mod}+x": f"press {mod}+z",
            f"{mod}+z": f"press {mod}+y",
            f"{mod}+y": f"press {mod}+z",
            "control+tab": "press control+shift+tab",
            "control+shift+tab": "press control+tab",
            "cmd+left": "press cmd+right",
            "cmd+right": "press cmd+left",
            "cmd+up": "press cmd+down",
            "cmd+down": "press cmd+up",
            "control+cmd+right": "press control+cmd+left",
            "control+cmd+left": "press control+cmd+right",
            "alt+left": "press alt+right",
            "alt+right": "press alt+left",
            "control+win+right": "press control+win+left",
            "control+win+left": "press control+win+right",
            "ctrl+win+right": "press ctrl+win+left",
            "ctrl+win+left": "press ctrl+win+right",
            "volumeup": "press volumedown",
            "volumedown": "press volumeup",
            "mute": "press mute",
            "mediaplaypause": "press mediaplaypause",
            "f11": "press f11",
        }
        if inv := reversible.get(combo):
            return (inv,)
    return ()


class ActionJournal:
    """Bounded 128-entry LIFO journal of executed actions for deterministic undo."""

    def __init__(self, maxlen: int = MAX_JOURNAL_ENTRIES) -> None:
        self._entries: deque[JournalEntry] = deque(maxlen=max(1, maxlen))

    def record(self, command: str, platform: str = "windows") -> JournalEntry | None:
        inverse = compute_inverse(command, platform=platform)
        if not inverse:
            return None
        entry = JournalEntry(command=command.strip(), inverse=inverse, platform=platform)
        self._entries.append(entry)
        return entry

    def pop_undo(self) -> JournalEntry | None:
        if not self._entries:
            return None
        return self._entries.pop()

    def peek_undo(self) -> JournalEntry | None:
        return self._entries[-1] if self._entries else None

    def clear(self) -> None:
        self._entries.clear()

    def __len__(self) -> int:
        return len(self._entries)


@dataclass
class OscillationVerdict:
    level: int = 0  # 0 = progressing, 1 = warn/reflect, 2 = hard pivot, 3 = stuck
    pattern: str = ""  # "repeat" | "oscillation" | ""
    hint: str = ""


class OscillationDetector:
    """Detects A-B-A-B alternating oscillations across planner turns.

    Complements Brain's exact A-A repeat guard by catching two-step ping-pong
    loops (e.g. open modal -> close modal -> open modal -> close modal) where
    consecutive turns differ so an A-A streak resets to 0 every turn.
    """

    def __init__(self, window: int = 8) -> None:
        self._history: deque[tuple[str, ...]] = deque(maxlen=max(4, window))
        self._oscillation_hits: int = 0

    def reset(self) -> None:
        self._history.clear()
        self._oscillation_hits = 0

    def observe(self, actions: list[str], *, screen_changed: bool = False) -> OscillationVerdict:
        sig = tuple(a.strip() for a in actions if a and a.strip())
        if not sig:
            return OscillationVerdict()
        self._history.append(sig)
        if len(self._history) < 4:
            return OscillationVerdict()

        h = list(self._history)
        a1, b1, a2, b2 = h[-4], h[-3], h[-2], h[-1]
        is_abab = a1 == a2 and b1 == b2 and a1 != b1
        if not is_abab:
            # Progressing on a new pattern decays oscillation pressure.
            if screen_changed and self._oscillation_hits > 0:
                self._oscillation_hits -= 1
            return OscillationVerdict()

        self._oscillation_hits += 1
        a_txt = "; ".join(a1)
        b_txt = "; ".join(b1)
        if self._oscillation_hits == 1:
            return OscillationVerdict(
                level=1,
                pattern="oscillation",
                hint=(
                    f"You are oscillating between ({a_txt}) and ({b_txt}) without making progress. "
                    "Stop alternating between those two actions and try a different control, keyboard shortcut, or approach."
                ),
            )
        if self._oscillation_hits == 2:
            return OscillationVerdict(
                level=2,
                pattern="oscillation",
                hint=(
                    f"Second oscillation warning between ({a_txt}) and ({b_txt}). "
                    "Change your strategy completely now or tell the user what is blocking you, "
                    "otherwise the task will stop as stuck."
                ),
            )
        return OscillationVerdict(
            level=3,
            pattern="oscillation",
            hint=f"stuck in an A-B-A-B oscillation between ({a_txt}) and ({b_txt})",
        )


@dataclass
class CompletionAudioGate:
    """Holds speculative live TTS audio & transcript while actions are in-flight.

    Prevents the assistant from speaking 'Done!' before an `act()` call has
    actually completed on Windows, while enforcing strict latency/memory caps
    (2.5 s / 256 KiB) and instant purge on barge-in or stop.
    """

    max_bytes: int = MAX_GATE_BYTES
    max_seconds: float = MAX_GATE_SECONDS
    sample_rate: int = OUT_SAMPLE_RATE
    _in_flight: int = 0
    _audio_chunks: list[bytes] = field(default_factory=list)
    _transcripts: list[str] = field(default_factory=list)
    _buffered_bytes: int = 0

    @property
    def holding(self) -> bool:
        return self._in_flight > 0

    @property
    def buffered_bytes(self) -> int:
        return self._buffered_bytes

    def begin_action(self) -> None:
        self._in_flight += 1

    def end_action(self) -> tuple[list[bytes], list[str]]:
        if self._in_flight > 0:
            self._in_flight -= 1
        if self._in_flight == 0:
            return self.flush()
        return [], []

    def push_audio(self, pcm: bytes) -> tuple[bool, list[bytes]]:
        """Buffer audio while an action is in-flight; returns (held, to_emit_now)."""
        if not self.holding:
            return False, [pcm]
        max_by_time = int(self.max_seconds * self.sample_rate * 2)
        cap = min(self.max_bytes, max_by_time)
        if self._buffered_bytes + len(pcm) > cap:
            flushed_audio, _ = self.flush()
            flushed_audio.append(pcm)
            return False, flushed_audio
        self._audio_chunks.append(pcm)
        self._buffered_bytes += len(pcm)
        return True, []

    def push_transcript(self, text: str) -> tuple[bool, list[str]]:
        if not self.holding:
            return False, [text]
        self._transcripts.append(text)
        return True, []

    def flush(self) -> tuple[list[bytes], list[str]]:
        audio = self._audio_chunks
        texts = self._transcripts
        self._audio_chunks = []
        self._transcripts = []
        self._buffered_bytes = 0
        return audio, texts

    def drop(self) -> None:
        """Immediately discard buffered audio/transcript on barge-in or spoken stop."""
        self._audio_chunks.clear()
        self._transcripts.clear()
        self._buffered_bytes = 0
