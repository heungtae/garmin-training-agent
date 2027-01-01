"""Local synthetic probe helpers; these do not control or call remote tools.

Only artificial data belongs in these helpers.  A local budget decision is not
evidence that a connected tool enforced the same deadline or response limit.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum
import json
from typing import Any


MAX_BYTES = 65_536
MAX_DEPTH = 8
MAX_CALLS = 12
MAX_SECONDS = 300
REQUEST_SECONDS = 30


class LimitExceeded(ValueError):
    """An input exceeds a local probe limit."""


class Result(str, Enum):
    MATCH = "match"
    MISMATCH = "mismatch"
    INDETERMINATE = "indeterminate"


class OperationState(str, Enum):
    NOT_STARTED = "not_started"
    IN_FLIGHT = "in_flight"
    CONFIRMED = "confirmed"
    FAILED = "failed"
    UNKNOWN = "unknown"
    CLEANED = "cleaned"
    CLEANUP_FAILED = "cleanup_failed"
    CLEANUP_UNKNOWN = "cleanup_unknown"


def validate_input(value: Any) -> bytes:
    """Validate JSON-serializable synthetic input before a local test call.

    Depth counts the root container as one and primitive values as zero.
    """
    pending = [(value, 1, frozenset())] if isinstance(value, (list, dict)) else []
    while pending:
        node, depth, ancestors = pending.pop()
        if depth > MAX_DEPTH:
            raise LimitExceeded("synthetic input exceeds depth budget")
        if id(node) in ancestors:
            raise LimitExceeded("synthetic input contains a cycle")
        next_ancestors = ancestors | {id(node)}
        children = node.values() if isinstance(node, dict) else node
        pending.extend((child, depth + 1, next_ancestors) for child in children
                       if isinstance(child, (list, dict)))
    encoded = json.dumps(value, ensure_ascii=False, separators=(",", ":"),
                         allow_nan=False).encode("utf-8")
    if len(encoded) > MAX_BYTES:
        raise LimitExceeded("synthetic input exceeds byte budget")
    return encoded


@dataclass
class CallBudget:
    """Count calls locally and reserve slots for cleanup before a write."""

    calls: int = 0
    _reservations: set[object] = field(default_factory=set, init=False, repr=False)

    def __post_init__(self) -> None:
        if isinstance(self.calls, bool) or not isinstance(self.calls, int) or not 0 <= self.calls <= MAX_CALLS:
            raise ValueError("invalid initial call count")

    def take(self) -> None:
        if self.calls + len(self._reservations) >= MAX_CALLS:
            raise LimitExceeded("external call budget exhausted")
        self.calls += 1

    def reserve(self) -> object:
        if self.calls + len(self._reservations) >= MAX_CALLS:
            raise LimitExceeded("external call budget exhausted")
        token = object()
        self._reservations.add(token)
        return token

    def release(self, token: object) -> None:
        if token not in self._reservations:
            raise ValueError("unknown call reservation")
        self._reservations.remove(token)

    def take_reserved(self, token: object) -> None:
        self.release(token)
        self.calls += 1


def remaining_request_timeout(elapsed_seconds: float, *, controllable: bool) -> float | None:
    """Return local timeout, or None when the tool cannot enforce one.

    Raises at the total deadline even if the pending operation is uncontrollable.
    It cannot terminate an already running remote call.
    """
    if elapsed_seconds < 0:
        raise ValueError("elapsed time cannot be negative")
    remaining = MAX_SECONDS - elapsed_seconds
    if remaining <= 0:
        raise LimitExceeded("total time budget exhausted")
    return min(REQUEST_SECONDS, remaining) if controllable else None


def compare_bytes(original: bytes | None, returned: bytes | None, *,
                  complete: bool, observed_size: int | None) -> Result:
    """Compare only known complete bytes; never infer size from displayed text."""
    if original is None or returned is None or not complete or observed_size is None:
        return Result.INDETERMINATE
    if observed_size != len(returned) or observed_size > MAX_BYTES:
        return Result.INDETERMINATE
    return Result.MATCH if original == returned else Result.MISMATCH


def may_write(state: OperationState) -> bool:
    """An uncertain/in-flight write must not be submitted again."""
    return state is OperationState.NOT_STARTED


def may_cleanup(state: OperationState, *, identity_confirmed: bool,
                remote_state_confirmed: bool) -> bool:
    """Cleanup requires a known synthetic target and confirmed remote state."""
    return (state is OperationState.CONFIRMED and identity_confirmed
            and remote_state_confirmed)


class SyntheticWriteSession:
    """Guard an injected synthetic connector; accepts UTF-8 JSON bytes only.

    The synthetic connector contract defines True as success, False as an
    explicit no-side-effect failure, and all other outcomes as uncertain.
    The shared local budget assumes serial access and is not a Drive adapter.
    """

    def __init__(self, connector: Any, budget: CallBudget | None = None) -> None:
        self.connector = connector
        self.budget = budget if budget is not None else CallBudget()
        self.state = OperationState.NOT_STARTED
        self._cleanup_reservation: object | None = None

    def write(self, payload: bytes) -> None:
        if not may_write(self.state):
            raise RuntimeError("write is not allowed in the current state")
        if not isinstance(payload, bytes):
            raise TypeError("synthetic payload must be bytes")
        if len(payload) > MAX_BYTES:
            raise LimitExceeded("synthetic input exceeds byte budget")
        try:
            decoded = json.loads(payload.decode("utf-8"), parse_constant=_reject_constant)
            validate_input(decoded)
        except RecursionError:
            raise LimitExceeded("synthetic input exceeds depth budget") from None
        except (UnicodeDecodeError, json.JSONDecodeError):
            raise ValueError("synthetic input must be valid UTF-8 JSON") from None
        reservation = self.budget.reserve()
        try:
            self.budget.take()
        except LimitExceeded:
            self.budget.release(reservation)
            raise
        self._cleanup_reservation = reservation
        self.state = OperationState.IN_FLIGHT
        try:
            outcome = self.connector.write(payload)
        except Exception:
            # A raised call may have succeeded remotely despite a lost response.
            self.state = OperationState.UNKNOWN
            raise
        if outcome is True:
            self.state = OperationState.CONFIRMED
        elif outcome is False:
            self.state = OperationState.FAILED
            self.budget.release(reservation)
            self._cleanup_reservation = None
        else:
            self.state = OperationState.UNKNOWN

    def cleanup(self, *, identity_confirmed: bool, remote_state_confirmed: bool) -> None:
        if not may_cleanup(self.state, identity_confirmed=identity_confirmed,
                           remote_state_confirmed=remote_state_confirmed):
            raise RuntimeError("cleanup is not allowed in the current state")
        if self._cleanup_reservation is None:
            raise RuntimeError("cleanup reservation is unavailable")
        self.budget.take_reserved(self._cleanup_reservation)
        self._cleanup_reservation = None
        try:
            outcome = self.connector.cleanup()
        except Exception:
            self.state = OperationState.CLEANUP_UNKNOWN
            raise
        if outcome is True:
            self.state = OperationState.CLEANED
        elif outcome is False:
            self.state = OperationState.CLEANUP_FAILED
        else:
            self.state = OperationState.CLEANUP_UNKNOWN


def _reject_constant(_value: str) -> None:
    raise ValueError("synthetic input must be valid JSON")
