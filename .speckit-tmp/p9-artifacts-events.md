# PACOTE: Artifacts e events (+ bundles cortados)
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/artifacts/__init__.py
src/specify_cli/artifacts/_commands.py
src/specify_cli/artifacts/_identifiers.py
src/specify_cli/artifacts/_mcp.py
src/specify_cli/artifacts/_operation_info.py
src/specify_cli/artifacts/_operation_list.py
src/specify_cli/artifacts/catalog.py
src/specify_cli/artifacts/command_info.py
src/specify_cli/artifacts/command_list.py
src/specify_cli/artifacts/command_lookup.py
src/specify_cli/artifacts/mcp_info.py
src/specify_cli/artifacts/mcp_list.py
src/specify_cli/artifacts/models.py
src/specify_cli/artifacts/resolution.py
src/specify_cli/events/__init__.py
src/specify_cli/events/command_run.py
.github/workflows/add-community-bundle.lock.yml
.github/workflows/add-community-extension.lock.yml
.github/workflows/add-community-preset.lock.yml
.github/workflows/add-community-workflow-step.lock.yml
.github/workflows/bug-assess.lock.yml
.github/workflows/bug-fix.lock.yml
.github/workflows/bug-test.lock.yml
.github/workflows/catalog-assign.yml
.github/workflows/codeql.yml
.github/workflows/docs.yml
.github/workflows/extension-version-guard.yml
.github/workflows/feature-assess.lock.yml
.github/workflows/lint.yml
.github/workflows/pr-assess.lock.yml
.github/workflows/publish-pypi.yml
.github/workflows/release-trigger.yml
.github/workflows/release.yml
.github/workflows/stale.yml
.github/workflows/test.yml

## Cortados por tamanho: .github/workflows/add-community-extension.lock.yml, .github/workflows/add-community-preset.lock.yml, .github/workflows/add-community-workflow-step.lock.yml, .github/workflows/bug-assess.lock.yml, .github/workflows/bug-fix.lock.yml, .github/workflows/bug-test.lock.yml, .github/workflows/feature-assess.lock.yml, .github/workflows/pr-assess.lock.yml

===== ARQUIVO: src/specify_cli/artifacts/__init__.py =====
"""Public API for artifact inventory and resolution."""

from .catalog import ArtifactCatalog
from .models import (
    AmbiguousArtifactError,
    Artifact,
    ArtifactError,
    ArtifactKind,
    ArtifactNotFoundError,
    ArtifactResolutionError,
    ContributionNotFoundError,
    HookArtifact,
    HookLayerName,
    HookStackEntry,
    LayerName,
    NotASpecKitProjectError,
    StackLayer,
    Strategy,
)

__all__ = [
    "AmbiguousArtifactError",
    "Artifact",
    "ArtifactCatalog",
    "ArtifactError",
    "ArtifactKind",
    "ArtifactNotFoundError",
    "ArtifactResolutionError",
    "ContributionNotFoundError",
    "HookArtifact",
    "HookLayerName",
    "HookStackEntry",
    "LayerName",
    "NotASpecKitProjectError",
    "StackLayer",
    "Strategy",
]


===== ARQUIVO: src/specify_cli/artifacts/_commands.py =====
"""Shared infrastructure and registration for ``specify artifact`` commands.

Command handlers live in ``command_*.py`` modules. Domain behavior remains in
Typer-free modules in this package, following ``design/cli.md``.
"""

from __future__ import annotations

import contextlib
import io
import json
import sys
from pathlib import Path

import typer

from . import (
    ArtifactError,
    ArtifactResolutionError,
    NotASpecKitProjectError,
)

artifact_app = typer.Typer(
    name="artifact",
    help="Introspect commands, templates, scripts, and hooks Spec Kit exposes.",
    no_args_is_help=True,
)


def _resolve_project_root() -> Path:
    """Return the project root without emitting Rich output on failure.

    Delegates to :func:`specify_cli._require_specify_project` — the same
    resolution chokepoint every other project-scoped subcommand (``preset``,
    ``extension``, ``workflow``, ...) uses, including its ``SPECIFY_INIT_DIR``
    override handling. That helper prints Rich error output and raises
    ``typer.Exit`` on failure, which would corrupt the strict JSON envelope
    ``specify artifact list --json`` and ``specify artifact info --json``
    emit on stdout/stderr. The Rich output is suppressed here and the
    Missing-project failures become :class:`NotASpecKitProjectError`; policy
    failures retain their actionable message for the shared JSON error handler.
    """
    from .. import _require_specify_project  # lazy: avoids circular import
    from .._file_policy import ProjectPolicyError
    from .._project import ProjectResolutionError

    with contextlib.redirect_stderr(io.StringIO()):
        try:
            root = _require_specify_project()
        except typer.Exit as exc:
            cause = exc.__cause__
            if isinstance(cause, ProjectResolutionError) and isinstance(
                cause.__cause__, ProjectPolicyError
            ):
                error = ArtifactError(str(cause))
                error.message = str(cause)
                raise error from exc
            raise NotASpecKitProjectError() from None
    from ..integrations.installer import (
        IntegrationInstallError,
        load_installed_integrations,
    )

    try:
        load_installed_integrations(root)
    except (IntegrationInstallError, OSError) as exc:
        raise ArtifactResolutionError(str(exc)) from exc
    return root


def _emit_error_and_exit(exc: ArtifactError) -> None:
    """Write ``{"error": "..."}`` to stderr and exit with code 1.

    The stdout stream is left completely untouched — the contract is that
    machine consumers can rely on an empty stdout when the exit code is
    non-zero, so no partial JSON payload leaks even on a late-stage failure.
    """
    payload = json.dumps({"error": exc.message}, ensure_ascii=False)
    print(payload, file=sys.stderr)
    raise typer.Exit(code=1)


def _require_json_flag(json_flag: bool) -> None:
    """Enforce the opt-in ``--json`` contract shared by artifact commands.

    A text-mode formatter is intentionally deferred so the initial release
    can commit to exactly one output shape. Callers that omit ``--json``
    get a usage error (exit 2) with no stdout output — this makes future
    addition of a default text renderer a purely additive, non-breaking
    change.
    """
    if json_flag:
        return
    print(
        "specify artifact requires --json for now; text output is not yet implemented.",
        file=sys.stderr,
    )
    raise typer.Exit(code=2)


def register(app: typer.Typer) -> None:
    """Attach the artifact command group to the root Typer app."""
    # isort: off
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_info  # noqa: F401 — registers handler via decorator
    from . import command_lookup  # noqa: F401 — registers handler via decorator
    # isort: on

    app.add_typer(artifact_app, name="artifact")


===== ARQUIVO: src/specify_cli/artifacts/_identifiers.py =====
"""Identifier helpers private to the artifact JSON surface."""

from __future__ import annotations

import re
from typing import Any
from urllib.parse import quote, unquote_to_bytes

PROJECT_OVERRIDE_LAYER = "project"
_ARTIFACT_KINDS = frozenset({"command", "template", "script"})
_LAYER_KINDS = frozenset({PROJECT_OVERRIDE_LAYER, "preset", "extension"})
_HOOK_LAYERS = frozenset({"preset", "extension"})
_INVALID_PERCENT_ESCAPE = re.compile(r"%(?![0-9A-Fa-f]{2})")


class IdentifierComponentError(ValueError):
    """Raised when a value cannot be represented in an artifact identifier."""


def validate_component(value: Any, field_label: str) -> str:
    """Return a non-empty string that does not contain the ID delimiter."""
    if not isinstance(value, str):
        raise IdentifierComponentError(
            f"Invalid {field_label}: expected a string, got {type(value).__name__}"
        )
    if not value:
        raise IdentifierComponentError(
            f"Invalid {field_label}: value must not be empty"
        )
    if ":" in value:
        raise IdentifierComponentError(
            f"Invalid {field_label} '{value}': ':' is reserved as an identifier delimiter"
        )
    return value


def derive_public_id(kind: str, name: str) -> str:
    """Build the source-agnostic identifier exposed by ``specify artifact``."""
    validate_component(kind, "kind")
    if kind not in _ARTIFACT_KINDS:
        raise IdentifierComponentError(f"Invalid public artifact kind '{kind}'")
    validate_component(name, "name")
    return f"{kind}:{name}"


def derive_lookup_id(layer: str, source_id: str, kind: str, name: str) -> str:
    """Build an artifact-stack lookup identifier."""
    validate_component(layer, "layer")
    validate_component(source_id, "sourceId")
    validate_component(kind, "kind")
    validate_component(name, "name")
    if layer not in _LAYER_KINDS:
        raise IdentifierComponentError(f"Invalid layer '{layer}'")
    if kind not in _ARTIFACT_KINDS:
        raise IdentifierComponentError(f"Invalid artifact kind '{kind}'")
    if layer == PROJECT_OVERRIDE_LAYER and source_id != "_":
        raise IdentifierComponentError(
            f"Invalid sourceId '{source_id}': project layer requires '_'"
        )
    if layer != PROJECT_OVERRIDE_LAYER and source_id == "_":
        raise IdentifierComponentError(
            "Invalid sourceId '_': reserved for project layer"
        )
    return f"{layer}:{source_id}:{kind}:{name}"


def derive_hook_public_id(event_name: str, command: str) -> str:
    """Build the source-agnostic identifier for a hook artifact."""
    encoded_event = _encode_hook_component(event_name, "eventName")
    encoded_command = _encode_hook_component(command, "command")
    return f"hook:{encoded_event}:{encoded_command}"


def derive_hook_lookup_id(
    layer: str, source_id: str, event_name: str, command: str
) -> str:
    """Build the artifact-private lookup identifier for a hook declaration."""
    validate_component(layer, "layer")
    validate_component(source_id, "sourceId")
    encoded_event = _encode_hook_component(event_name, "eventName")
    encoded_command = _encode_hook_component(command, "command")
    if layer not in _HOOK_LAYERS:
        raise IdentifierComponentError(f"Invalid hook layer '{layer}'")
    if source_id == "_":
        raise IdentifierComponentError(
            "Invalid sourceId '_': hooks require a preset or extension source"
        )
    return f"{layer}:{source_id}:hook:{encoded_event}:{encoded_command}"


def parse_hook_artifact_name(name: str) -> tuple[str, str]:
    """Decode the ``{eventName}:{targetCommand}`` portion of a hook artifact ID."""
    encoded_event, separator, encoded_command = name.partition(":")
    if not separator or ":" in encoded_command:
        raise IdentifierComponentError("Invalid hook artifact name")
    return (
        _decode_hook_component(encoded_event, "eventName"),
        _decode_hook_component(encoded_command, "command"),
    )


def parse_lookup_id(value: str) -> tuple[str, str, str, str]:
    """Parse a contribution lookup ID into layer, source, kind, and name."""
    if not isinstance(value, str):
        raise IdentifierComponentError("Invalid lookupId")
    parts = value.split(":")
    if len(parts) == 4:
        layer, source_id, kind, name = parts
        derive_lookup_id(layer, source_id, kind, name)
        return layer, source_id, kind, name
    if len(parts) == 5 and parts[2] == "hook":
        layer, source_id, kind, encoded_event, encoded_command = parts
        if layer not in _HOOK_LAYERS or source_id == "_":
            raise IdentifierComponentError("Invalid hook lookupId")
        event_name, command = parse_hook_artifact_name(
            f"{encoded_event}:{encoded_command}"
        )
        if (
            derive_hook_lookup_id(layer, source_id, event_name, command)
            != value
        ):
            raise IdentifierComponentError("Invalid hook lookupId")
        return layer, source_id, kind, f"{encoded_event}:{encoded_command}"
    raise IdentifierComponentError("Invalid lookupId")


def _encode_hook_component(value: Any, field_label: str) -> str:
    """Encode one hook ID component without narrowing manifest syntax."""
    if not isinstance(value, str):
        raise IdentifierComponentError(
            f"Invalid {field_label}: expected a string, got {type(value).__name__}"
        )
    if not value:
        raise IdentifierComponentError(
            f"Invalid {field_label}: value must not be empty"
        )
    try:
        return quote(value, safe="")
    except UnicodeEncodeError as exc:
        raise IdentifierComponentError(
            f"Invalid {field_label}: value cannot be UTF-8 encoded"
        ) from exc


def _decode_hook_component(value: str, field_label: str) -> str:
    """Decode one hook ID component, rejecting malformed percent escapes."""
    validate_component(value, field_label)
    if _INVALID_PERCENT_ESCAPE.search(value):
        raise IdentifierComponentError(
            f"Invalid {field_label}: malformed percent escape"
        )
    try:
        decoded = unquote_to_bytes(value).decode("utf-8")
    except UnicodeDecodeError as exc:
        raise IdentifierComponentError(
            f"Invalid {field_label}: value is not valid UTF-8"
        ) from exc
    if not decoded:
        raise IdentifierComponentError(
            f"Invalid {field_label}: value must not be empty"
        )
    return decoded


===== ARQUIVO: src/specify_cli/artifacts/_mcp.py =====
"""MCP registration and inventory for the ``specify artifact`` hierarchy."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from mcp.server import MCPServer

from ._operation_info import ARTIFACT_INFO_OPERATION
from ._operation_list import ARTIFACT_LIST_OPERATION
from .mcp_info import register as register_info
from .mcp_list import register as register_list

ArtifactOperationId = Literal["artifact.list", "artifact.info", "artifact.lookup"]
ArtifactCliPath = Literal[
    "specify artifact list",
    "specify artifact info",
    "specify artifact lookup",
]
ArtifactToolName = Literal[
    "specify_artifact_list",
    "specify_artifact_info",
    "specify_artifact_lookup",
]
ArtifactDisposition = Literal["available", "unavailable"]


@dataclass(frozen=True)
class ArtifactToolInventory:
    """One authoritative MCP disposition for an artifact CLI leaf."""

    operation_id: ArtifactOperationId
    cli_path: ArtifactCliPath
    mcp_tool_name: ArtifactToolName
    contract_version: str | None
    disposition: ArtifactDisposition
    disposition_reason: str | None
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


ARTIFACT_TOOLS = (
    ArtifactToolInventory(
        operation_id=ARTIFACT_LIST_OPERATION.operation_id,
        cli_path="specify artifact list",
        mcp_tool_name="specify_artifact_list",
        contract_version=ARTIFACT_LIST_OPERATION.contract_version,
        disposition="available",
        disposition_reason=None,
        capabilities=ARTIFACT_LIST_OPERATION.capabilities,
        network_access=ARTIFACT_LIST_OPERATION.network_access,
    ),
    ArtifactToolInventory(
        operation_id=ARTIFACT_INFO_OPERATION.operation_id,
        cli_path="specify artifact info",
        mcp_tool_name="specify_artifact_info",
        contract_version=ARTIFACT_INFO_OPERATION.contract_version,
        disposition="available",
        disposition_reason=None,
        capabilities=ARTIFACT_INFO_OPERATION.capabilities,
        network_access=ARTIFACT_INFO_OPERATION.network_access,
    ),
    ArtifactToolInventory(
        operation_id="artifact.lookup",
        cli_path="specify artifact lookup",
        mcp_tool_name="specify_artifact_lookup",
        contract_version=None,
        disposition="unavailable",
        disposition_reason=(
            "The artifact.lookup CLI leaf does not yet have a shared typed operation."
        ),
        capabilities=frozenset({"local-read"}),
        network_access="none",
    ),
)


def register(server: MCPServer, *, launch_directory: Path) -> None:
    """Register every available artifact tool from the explicit inventory."""
    available = {
        item.operation_id: item
        for item in ARTIFACT_TOOLS
        if item.disposition == "available"
    }
    list_tool = available[ARTIFACT_LIST_OPERATION.operation_id]
    register_list(
        server,
        launch_directory=launch_directory,
        tool_name=list_tool.mcp_tool_name,
    )
    info_tool = available[ARTIFACT_INFO_OPERATION.operation_id]
    register_info(
        server,
        launch_directory=launch_directory,
        tool_name=info_tool.mcp_tool_name,
    )


===== ARQUIVO: src/specify_cli/artifacts/_operation_info.py =====
"""Shared application operation for ``artifact.info``."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any, Literal

from .._file_policy import ProjectPolicyError, project_files
from ..presets import PresetError
from . import (
    AmbiguousArtifactError,
    ArtifactCatalog,
    ArtifactError,
    ArtifactKind,
    ArtifactNotFoundError,
    ArtifactResolutionError,
    NotASpecKitProjectError,
)
from ._identifiers import (
    IdentifierComponentError,
    derive_hook_public_id,
    derive_public_id,
    parse_hook_artifact_name,
    validate_component,
)
from .models import HookStackEntry, StackLayer

NamedArtifactKind = Literal["command", "template", "script"]


@dataclass(frozen=True)
class ArtifactInfoRequest:
    """Explicit project context and artifact selection for ``artifact.info``."""

    project_directory: Path
    identifier: str
    kind: ArtifactKind | None = None


@dataclass(frozen=True)
class ArtifactInfoNamedArtifact:
    """One named artifact and its complete ordered composition stack."""

    id: str
    name: str
    kind: NamedArtifactKind
    description: str
    stack: tuple[StackLayer, ...]

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "kind": self.kind,
            "description": self.description,
            "stack": [entry.to_json_dict() for entry in self.stack],
        }


@dataclass(frozen=True)
class ArtifactInfoHookArtifact:
    """One hook artifact and its additive declaration stack."""

    id: str
    name: str
    kind: Literal["hook"]
    description: str
    eventName: str
    targetCommand: str
    registered: bool
    stack: tuple[HookStackEntry, ...]

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "kind": self.kind,
            "description": self.description,
            "eventName": self.eventName,
            "targetCommand": self.targetCommand,
            "registered": self.registered,
            "stack": [entry.to_json_dict() for entry in self.stack],
        }


ArtifactInfoArtifact = ArtifactInfoNamedArtifact | ArtifactInfoHookArtifact


@dataclass(frozen=True)
class ArtifactInfoResult:
    """Transport-neutral typed artifact information."""

    artifact: ArtifactInfoArtifact

    def to_json_dict(self) -> dict[str, Any]:
        return self.artifact.to_json_dict()


class ArtifactInfoError(ArtifactError):
    """Expected transport-neutral failure from ``artifact.info``."""

    code: str
    details: dict[str, Any]
    retryable: bool

    def __init__(
        self,
        *,
        code: str,
        message: str,
        details: dict[str, Any],
        retryable: bool = False,
    ) -> None:
        self.code = code
        self.message = message
        self.details = details
        self.retryable = retryable
        super().__init__(message)


class ArtifactInfoProjectDirectoryError(ArtifactInfoError):
    """The supplied project directory is not an absolute path."""

    def __init__(self, project_directory: Path) -> None:
        super().__init__(
            code="invalid_project_directory",
            message="project_directory must be an absolute path",
            details={"project_directory": str(project_directory)},
        )


class ArtifactInfoProjectError(ArtifactInfoError):
    """The supplied directory is not a Spec Kit project root."""

    def __init__(self, project_directory: Path) -> None:
        super().__init__(
            code="not_a_spec_kit_project",
            message="not a Spec Kit project: no .specify/ directory found",
            details={"project_directory": str(project_directory)},
        )


class ArtifactInfoKindError(ArtifactInfoError):
    """The requested artifact family is not supported."""

    def __init__(self, kind: object) -> None:
        super().__init__(
            code="invalid_artifact_kind",
            message=(
                f"invalid artifact kind {kind!r}: expected one of "
                "command, template, script, hook"
            ),
            details={"kind": kind},
        )


class ArtifactInfoIdentifierError(ArtifactInfoError):
    """The artifact identifier is structurally invalid."""

    def __init__(self, identifier: object) -> None:
        super().__init__(
            code="invalid_artifact_identifier",
            message=f"unknown artifact {identifier}",
            details={"identifier": identifier},
        )


class ArtifactInfoNotFoundError(ArtifactInfoError):
    """No named artifact matched the request."""

    def __init__(self, identifier: str) -> None:
        super().__init__(
            code="unknown_artifact",
            message=f"unknown artifact {identifier}",
            details={"identifier": identifier},
        )


class ArtifactInfoHookNotFoundError(ArtifactInfoError):
    """No hook artifact matched the request."""

    def __init__(self, identifier: str) -> None:
        super().__init__(
            code="unknown_hook",
            message=f"unknown artifact {identifier}",
            details={"identifier": identifier},
        )


class ArtifactInfoAmbiguousError(ArtifactInfoError):
    """A bare artifact name matched more than one artifact family."""

    def __init__(self, identifier: str, message: str) -> None:
        super().__init__(
            code="ambiguous_artifact",
            message=message,
            details={"identifier": identifier},
        )


class ArtifactInfoResolutionError(ArtifactInfoError):
    """Artifact composition could not be resolved."""

    def __init__(
        self, project_directory: Path, identifier: str, *,
        message: str = "artifact resolution failed",
    ) -> None:
        super().__init__(
            code="artifact_resolution_failed",
            message=message,
            details={
                "project_directory": str(project_directory),
                "identifier": identifier,
            },
        )


class ArtifactInfoInvalidResultError(ArtifactInfoError):
    """The catalog returned an incomplete or inconsistent result."""

    def __init__(self, project_directory: Path, identifier: str) -> None:
        super().__init__(
            code="invalid_operation_result",
            message="artifact resolution failed",
            details={
                "project_directory": str(project_directory),
                "identifier": identifier,
            },
        )


@dataclass(frozen=True)
class ArtifactInfoOperationDescriptor:
    """Stable metadata shared by delivery adapters for ``artifact.info``."""

    operation_id: Literal["artifact.info"]
    contract_version: Literal["1"]
    request_type: type[ArtifactInfoRequest]
    result_type: type[ArtifactInfoResult]
    warning_types: tuple[type[object], ...]
    error_types: tuple[type[ArtifactInfoError], ...]
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


ARTIFACT_INFO_OPERATION = ArtifactInfoOperationDescriptor(
    operation_id="artifact.info",
    contract_version="1",
    request_type=ArtifactInfoRequest,
    result_type=ArtifactInfoResult,
    warning_types=(),
    error_types=(
        ArtifactInfoProjectDirectoryError,
        ArtifactInfoProjectError,
        ArtifactInfoKindError,
        ArtifactInfoIdentifierError,
        ArtifactInfoNotFoundError,
        ArtifactInfoHookNotFoundError,
        ArtifactInfoAmbiguousError,
        ArtifactInfoResolutionError,
        ArtifactInfoInvalidResultError,
    ),
    capabilities=frozenset({"local-read"}),
    network_access="none",
)

_NAMED_RESULT_KEYS = {"id", "name", "kind", "description", "stack"}
_HOOK_RESULT_KEYS = {
    "id",
    "name",
    "kind",
    "description",
    "eventName",
    "targetCommand",
    "registered",
    "stack",
}
_STACK_KEYS = {
    "id",
    "layer",
    "sourceId",
    "presetId",
    "presetName",
    "strategy",
    "active",
    "hidden",
    "manifestPath",
    "lookupId",
    "sourcePath",
}
_HOOK_STACK_KEYS = {
    *_STACK_KEYS,
    "priority",
    "optional",
}


def _is_optional_string(value: object) -> bool:
    return value is None or isinstance(value, str)


def _invalid_result(request: ArtifactInfoRequest) -> ArtifactInfoInvalidResultError:
    return ArtifactInfoInvalidResultError(
        Path(request.project_directory),
        request.identifier,
    )


def _convert_named_stack(
    value: object,
    *,
    artifact_id: str,
    request: ArtifactInfoRequest,
) -> tuple[StackLayer, ...]:
    if not isinstance(value, list) or not value:
        raise _invalid_result(request)

    entries: list[StackLayer] = []
    for item in value:
        if not isinstance(item, dict) or set(item) != _STACK_KEYS:
            raise _invalid_result(request)
        if (
            item["id"] != artifact_id
            or item["layer"] not in (None, "project", "preset", "extension")
            or not _is_optional_string(item["sourceId"])
            or not _is_optional_string(item["presetId"])
            or not _is_optional_string(item["presetName"])
            or item["strategy"] not in ("replace", "wrap", "prepend", "append", "replace-section")
            or not isinstance(item["active"], bool)
            or not isinstance(item["hidden"], bool)
            or not _is_optional_string(item["manifestPath"])
            or not _is_optional_string(item["lookupId"])
            or not _is_optional_string(item["sourcePath"])
        ):
            raise _invalid_result(request)
        entries.append(StackLayer(**item))
    return tuple(entries)


def _convert_hook_stack(
    value: object,
    *,
    artifact_id: str,
    request: ArtifactInfoRequest,
) -> tuple[HookStackEntry, ...]:
    if not isinstance(value, list) or not value:
        raise _invalid_result(request)

    entries: list[HookStackEntry] = []
    for item in value:
        if not isinstance(item, dict) or set(item) != _HOOK_STACK_KEYS:
            raise _invalid_result(request)
        priority = item["priority"]
        if (
            item["id"] != artifact_id
            or item["layer"] not in ("preset", "extension")
            or not isinstance(item["sourceId"], str)
            or not _is_optional_string(item["presetId"])
            or not _is_optional_string(item["presetName"])
            or item["strategy"] != "additive"
            or not isinstance(item["active"], bool)
            or not isinstance(item["hidden"], bool)
            or not isinstance(item["manifestPath"], str)
            or not isinstance(item["lookupId"], str)
            or item["sourcePath"] is not None
            or isinstance(priority, bool)
            or not isinstance(priority, int)
            or not isinstance(item["optional"], bool)
        ):
            raise _invalid_result(request)
        entries.append(HookStackEntry(**item))
    return tuple(entries)


def _convert_catalog_result(
    payload: object,
    request: ArtifactInfoRequest,
) -> ArtifactInfoResult:
    if not isinstance(payload, dict):
        raise _invalid_result(request)

    kind = payload.get("kind")
    if kind == "hook":
        if set(payload) != _HOOK_RESULT_KEYS:
            raise _invalid_result(request)
        artifact_id = payload["id"]
        name = payload["name"]
        description = payload["description"]
        event_name = payload["eventName"]
        target_command = payload["targetCommand"]
        if (
            not isinstance(artifact_id, str)
            or not isinstance(name, str)
            or not isinstance(description, str)
            or not isinstance(event_name, str)
            or not isinstance(target_command, str)
            or not isinstance(payload["registered"], bool)
        ):
            raise _invalid_result(request)
        try:
            expected_id = derive_hook_public_id(event_name, target_command)
        except IdentifierComponentError as exc:
            raise _invalid_result(request) from exc
        if artifact_id != expected_id or name != artifact_id.removeprefix("hook:"):
            raise _invalid_result(request)
        return ArtifactInfoResult(
            artifact=ArtifactInfoHookArtifact(
                id=artifact_id,
                name=name,
                kind="hook",
                description=description,
                eventName=event_name,
                targetCommand=target_command,
                registered=payload["registered"],
                stack=_convert_hook_stack(
                    payload["stack"],
                    artifact_id=artifact_id,
                    request=request,
                ),
            )
        )

    if kind not in ("command", "template", "script"):
        raise _invalid_result(request)
    if set(payload) != _NAMED_RESULT_KEYS:
        raise _invalid_result(request)
    artifact_id = payload["id"]
    name = payload["name"]
    description = payload["description"]
    if (
        not isinstance(artifact_id, str)
        or not isinstance(name, str)
        or not isinstance(description, str)
    ):
        raise _invalid_result(request)
    try:
        expected_id = derive_public_id(kind, name)
    except IdentifierComponentError as exc:
        raise _invalid_result(request) from exc
    if artifact_id != expected_id:
        raise _invalid_result(request)
    return ArtifactInfoResult(
        artifact=ArtifactInfoNamedArtifact(
            id=artifact_id,
            name=name,
            kind=kind,
            description=description,
            stack=_convert_named_stack(
                payload["stack"],
                artifact_id=artifact_id,
                request=request,
            ),
        )
    )


def _validate_identifier(identifier: str, kind: ArtifactKind | None) -> None:
    if kind == "hook":
        if identifier.startswith("hook:"):
            try:
                parse_hook_artifact_name(identifier.removeprefix("hook:"))
            except IdentifierComponentError:
                pass
            else:
                return
        try:
            parse_hook_artifact_name(identifier)
        except IdentifierComponentError as exc:
            raise ArtifactInfoIdentifierError(identifier) from exc
        return

    if ":" not in identifier:
        return

    prefix, _, bare = identifier.partition(":")
    if prefix in ("command", "template", "script"):
        try:
            validate_component(bare, f"{prefix} name")
        except IdentifierComponentError as exc:
            raise ArtifactInfoIdentifierError(identifier) from exc
        return
    if prefix == "hook":
        try:
            parse_hook_artifact_name(bare)
        except IdentifierComponentError as exc:
            raise ArtifactInfoIdentifierError(identifier) from exc
        return
    raise ArtifactInfoIdentifierError(identifier)


def _requests_hook(identifier: str, kind: ArtifactKind | None) -> bool:
    return kind == "hook" or (kind is None and identifier.startswith("hook:"))


def get_artifact_info(request: ArtifactInfoRequest) -> ArtifactInfoResult:
    """Return typed artifact information for an explicit Spec Kit project."""
    project_directory = Path(request.project_directory)
    if not project_directory.is_absolute():
        raise ArtifactInfoProjectDirectoryError(project_directory)

    if request.kind is not None and request.kind not in (
        "command",
        "template",
        "script",
        "hook",
    ):
        raise ArtifactInfoKindError(request.kind)
    if not isinstance(request.identifier, str) or not request.identifier:
        raise ArtifactInfoIdentifierError(request.identifier)
    _validate_identifier(request.identifier, request.kind)
    try:
        if project_directory.is_dir():
            project_files(project_directory)
    except ProjectPolicyError as exc:
        raise ArtifactInfoResolutionError(
            project_directory, request.identifier, message=str(exc),
        ) from exc
    if not (project_directory / ".specify").is_dir():
        raise ArtifactInfoProjectError(project_directory)

    try:
        payload = ArtifactCatalog(project_directory).get_artifact_info(
            request.identifier,
            kind=request.kind,
        )
    except NotASpecKitProjectError as exc:
        raise ArtifactInfoProjectError(project_directory) from exc
    except AmbiguousArtifactError as exc:
        raise ArtifactInfoAmbiguousError(request.identifier, exc.message) from exc
    except ArtifactNotFoundError as exc:
        if _requests_hook(request.identifier, request.kind):
            raise ArtifactInfoHookNotFoundError(request.identifier) from exc
        raise ArtifactInfoNotFoundError(request.identifier) from exc
    except ArtifactResolutionError as exc:
        raise ArtifactInfoResolutionError(
            project_directory, request.identifier, message=exc.message,
        ) from exc
    except (OSError, PresetError) as exc:
        raise ArtifactInfoResolutionError(
            project_directory,
            request.identifier,
        ) from exc

    return _convert_catalog_result(payload, request)


===== ARQUIVO: src/specify_cli/artifacts/_operation_list.py =====
"""Shared application operation for the ``artifact.list`` inventory."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any, Literal, TypedDict, cast

from .._file_policy import ProjectPolicyError, project_files
from ..presets import PresetError
from . import (
    ArtifactCatalog,
    ArtifactError,
    ArtifactResolutionError,
    NotASpecKitProjectError,
)


class ArtifactListStackEntry(TypedDict):
    """Transport-neutral composition entry for a named artifact."""

    id: str
    layer: Literal["project", "preset", "extension"] | None
    sourceId: str | None
    presetId: str | None
    presetName: str | None
    strategy: Literal["replace", "wrap", "prepend", "append", "replace-section"]
    active: bool
    hidden: bool
    manifestPath: str | None
    lookupId: str | None
    sourcePath: str | None


class ArtifactListHookStackEntry(TypedDict):
    """Transport-neutral composition entry for a hook artifact."""

    id: str
    layer: Literal["preset", "extension"]
    sourceId: str
    presetId: str | None
    presetName: str | None
    strategy: Literal["additive"]
    active: bool
    hidden: bool
    manifestPath: str
    lookupId: str
    sourcePath: None
    priority: int
    optional: bool


class ArtifactListRow(TypedDict):
    """One artifact inventory row shared by delivery adapters."""

    id: str
    name: str
    kind: Literal["command", "template", "script"]
    description: str
    stack: list[ArtifactListStackEntry]


class ArtifactListHookRow(TypedDict):
    """One hook inventory row shared by delivery adapters."""

    id: str
    name: str
    kind: Literal["hook"]
    description: str
    eventName: str
    targetCommand: str
    registered: bool
    stack: list[ArtifactListHookStackEntry]


ArtifactListItem = ArtifactListRow | ArtifactListHookRow
ARTIFACT_LIST_MAX_LIMIT = 1000
ARTIFACT_LIST_CURSOR_MAX_LENGTH = 20


@dataclass(frozen=True)
class ArtifactListRequest:
    """Explicit project context for the ``artifact.list`` operation."""

    project_directory: Path
    limit: int | None = None
    cursor: str | None = None


@dataclass(frozen=True)
class ArtifactListResult:
    """Transport-neutral artifact inventory."""

    rows: tuple[ArtifactListItem, ...]
    next_cursor: str | None = None
    truncated: bool = False


class ArtifactListError(ArtifactError):
    """Expected transport-neutral failure from ``artifact.list``."""

    code: str
    details: dict[str, Any]
    retryable: bool

    def __init__(
        self,
        *,
        code: str,
        message: str,
        details: dict[str, Any],
        retryable: bool = False,
    ) -> None:
        self.code = code
        self.message = message
        self.details = details
        self.retryable = retryable
        super().__init__(message)


class ArtifactListProjectDirectoryError(ArtifactListError):
    """The supplied project directory is not an absolute path."""

    def __init__(self, project_directory: Path) -> None:
        super().__init__(
            code="invalid_project_directory",
            message="project_directory must be an absolute path",
            details={"project_directory": str(project_directory)},
        )


class ArtifactListProjectError(ArtifactListError):
    """The supplied directory is not a Spec Kit project root."""

    def __init__(self, project_directory: Path) -> None:
        super().__init__(
            code="not_a_spec_kit_project",
            message="not a Spec Kit project: no .specify/ directory found",
            details={"project_directory": str(project_directory)},
        )


class ArtifactListResolutionError(ArtifactListError):
    """The artifact inventory could not be resolved."""

    def __init__(
        self, project_directory: Path, *, message: str = "artifact resolution failed",
    ) -> None:
        super().__init__(
            code="artifact_resolution_failed",
            message=message,
            details={"project_directory": str(project_directory)},
        )


class ArtifactListPaginationError(ArtifactListError):
    """The requested artifact page is invalid."""

    def __init__(self, *, field: Literal["limit", "cursor"], value: object) -> None:
        if field == "limit":
            message = (
                f"artifact list limit must be between 1 and {ARTIFACT_LIST_MAX_LIMIT}"
            )
        else:
            message = "artifact list cursor must be a canonical decimal offset"
        super().__init__(
            code="invalid_pagination",
            message=message,
            details={
                "field": field,
                "value": value,
                "max_limit": ARTIFACT_LIST_MAX_LIMIT,
            },
        )


@dataclass(frozen=True)
class ArtifactListOperationDescriptor:
    """Stable metadata shared by delivery adapters for ``artifact.list``."""

    operation_id: Literal["artifact.list"]
    contract_version: Literal["2"]
    request_type: type[ArtifactListRequest]
    result_type: type[ArtifactListResult]
    warning_types: tuple[type[object], ...]
    error_types: tuple[type[ArtifactListError], ...]
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


ARTIFACT_LIST_OPERATION = ArtifactListOperationDescriptor(
    operation_id="artifact.list",
    contract_version="2",
    request_type=ArtifactListRequest,
    result_type=ArtifactListResult,
    warning_types=(),
    error_types=(
        ArtifactListProjectDirectoryError,
        ArtifactListProjectError,
        ArtifactListResolutionError,
        ArtifactListPaginationError,
    ),
    capabilities=frozenset({"local-read"}),
    network_access="none",
)


def _pagination_offset(request: ArtifactListRequest) -> int:
    limit = request.limit
    if limit is not None and (
        isinstance(limit, bool)
        or not isinstance(limit, int)
        or limit < 1
        or limit > ARTIFACT_LIST_MAX_LIMIT
    ):
        raise ArtifactListPaginationError(field="limit", value=limit)

    cursor = request.cursor
    if cursor is None:
        return 0
    if (
        not isinstance(cursor, str)
        or not cursor
        or len(cursor) > ARTIFACT_LIST_CURSOR_MAX_LENGTH
        or not cursor.isascii()
        or not cursor.isdecimal()
        or (len(cursor) > 1 and cursor.startswith("0"))
    ):
        raise ArtifactListPaginationError(field="cursor", value=cursor)
    return int(cursor)


def list_artifacts(request: ArtifactListRequest) -> ArtifactListResult:
    """Return one typed artifact inventory page for an explicit project."""
    project_directory = Path(request.project_directory)
    if not project_directory.is_absolute():
        raise ArtifactListProjectDirectoryError(project_directory)
    offset = _pagination_offset(request)

    try:
        if project_directory.is_dir():
            project_files(project_directory)
        rows = ArtifactCatalog(project_directory).list_artifacts_with_stack()
    except ProjectPolicyError as exc:
        raise ArtifactListResolutionError(project_directory, message=str(exc)) from exc
    except NotASpecKitProjectError as exc:
        raise ArtifactListProjectError(project_directory) from exc
    except (ArtifactResolutionError, OSError, PresetError) as exc:
        raise ArtifactListResolutionError(project_directory) from exc

    all_rows = tuple(cast(ArtifactListItem, row) for row in rows)
    page_rows = (
        all_rows[offset:]
        if request.limit is None
        else all_rows[offset : offset + request.limit]
    )
    page_end = offset + len(page_rows)
    truncated = page_end < len(all_rows)
    return ArtifactListResult(
        rows=page_rows,
        next_cursor=str(page_end) if truncated else None,
        truncated=truncated,
    )


===== ARQUIVO: src/specify_cli/artifacts/catalog.py =====
"""Artifact inventory and catalog logic. No Typer decorators.

Two public entry points:

* :meth:`ArtifactCatalog.list_artifacts` — flat inventory (id, name, kind, description).
* :meth:`ArtifactCatalog.get_artifact_info` — one row plus its full ordered stack.

Everything else in this module is internal machinery. Callers outside the
artifact command modules should not import the private helpers.
"""

from __future__ import annotations

import re
import shlex
from collections.abc import Iterable
from pathlib import Path, PurePosixPath, PureWindowsPath
from typing import Any, Literal

import yaml

from ._identifiers import (
    IdentifierComponentError,
    derive_hook_lookup_id,
    derive_hook_public_id,
    derive_public_id,
    parse_hook_artifact_name,
    parse_lookup_id,
    validate_component,
)
from .models import (
    AmbiguousArtifactError,
    Artifact,
    ArtifactKind,
    ArtifactNotFoundError,
    ArtifactResolutionError,
    ContributionNotFoundError,
    HookArtifact,
    HookStackEntry,
    NotASpecKitProjectError,
)
from .resolution import (
    _build_stack,
    _layer_provenance,
    _repo_relative_existing_file,
)

_TEMPLATE_SUFFIX = ".md"
_SCRIPT_SUFFIX = ".sh"


def _resolve_script_reference(script_root: Path, token: str) -> Path | None:
    """Resolve a command script reference that remains inside *script_root*."""
    posix_path = PurePosixPath(token)
    windows_path = PureWindowsPath(token)
    if posix_path.anchor or windows_path.anchor:
        return None
    if ".." in posix_path.parts or ".." in windows_path.parts:
        return None

    relative = Path(token)
    if relative.parts and relative.parts[0] == "scripts":
        relative = Path(*relative.parts[1:])
    if not relative.parts:
        return None

    try:
        resolved_root = script_root.resolve()
        candidate = (resolved_root / relative).resolve()
        candidate.relative_to(resolved_root)
    except (OSError, ValueError):
        return None
    return candidate if candidate.is_file() else None


def _locate_shared_asset_dir(subdir: str) -> Path | None:
    """Locate a core asset directory without changing shared asset behavior."""
    if subdir not in {"commands", "scripts", "templates"}:
        return None

    from .._assets import _locate_core_pack, _repo_root

    core_pack = _locate_core_pack()
    bundled = core_pack / subdir if core_pack is not None else None
    source = (
        _repo_root() / "templates" / "commands"
        if subdir == "commands"
        else _repo_root() / subdir
    )
    for candidate in (bundled, source):
        if candidate is not None and candidate.is_dir():
            return candidate
    return None


def _project_core_asset_root(project_root: Path | None, subdir: str) -> Path | None:
    """Return the project-local built-in-tier directory for an asset family, if present."""
    if project_root is None:
        return None
    if subdir not in {"commands", "scripts", "templates"}:
        return None  # pragma: no cover — internal misuse
    from ..presets import PresetResolver  # lazy: avoids circular import

    candidate = PresetResolver(project_root).templates_dir
    if subdir != "templates":
        candidate = candidate / subdir
    return candidate if candidate.is_dir() else None


def _core_command_logical_name(stem: str) -> str:
    return stem if stem.startswith("speckit.") else f"speckit.{stem}"


def _extract_frontmatter_description(text: str) -> str:
    """Return the ``description`` value from YAML frontmatter, else ``""``.

    Matches the frontmatter shape used by every core command/template on disk:
    a ``---`` fence pair at the top of the file with a YAML mapping between
    them. Anything malformed silently yields the empty string — the contract
    forbids omission but permits ``""``.
    """
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].rstrip("\r\n") != "---":
        return ""
    fence_end = -1
    for i, line in enumerate(lines[1:], start=1):
        if line.rstrip("\r\n") == "---":
            fence_end = i
            break
    if fence_end == -1:
        return ""
    try:
        data = yaml.safe_load("".join(lines[1:fence_end]))
    except yaml.YAMLError:
        return ""
    if not isinstance(data, dict):
        return ""
    value = data.get("description", "")
    return value if isinstance(value, str) else ""


def _extract_script_description(text: str) -> str:
    """Return the first docstring/comment line of a script, else ``""``.

    Supports the three script runtimes Spec Kit ships:

    * Python (``.py``): the first line of the module docstring.
    * Bash (``.sh``): the first ``#``-prefixed comment line following the
      shebang.
    * PowerShell (``.ps1``): either the first line of a ``<# ... #>`` block
      comment or the first ``#``-prefixed line.

    Anything unrecognized yields the empty string.
    """
    py_match = re.match(r'^(?:#![^\n]*\n)?\s*(?:"""|\'\'\')(.*?)(?:"""|\'\'\')', text, re.DOTALL)
    if py_match:
        first = py_match.group(1).strip().splitlines()
        if first:
            return first[0].strip()

    ps_block = re.match(r'^(?:<#\s*(.*?)#>)', text, re.DOTALL)
    if ps_block:
        first = ps_block.group(1).strip().splitlines()
        if first:
            return first[0].strip().lstrip(".").strip()

    for raw in text.splitlines():
        stripped = raw.strip()
        if not stripped or stripped.startswith("#!"):
            continue
        if stripped.startswith("#"):
            return stripped.lstrip("#").strip()
        break
    return ""


def _describe_artifact_file(path: Path, kind: ArtifactKind) -> str:
    """Return the on-disk description for an artifact file, else ``""``.

    Routes to the same extractors the inventory uses so a project
    override reports its own metadata instead of inheriting the description
    of the core/preset layer it hides.
    """
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return ""
    # A UTF-8 BOM is an encoding marker, not artifact content.
    text = text.removeprefix("\ufeff")
    if kind == "script":
        return _extract_script_description(text)
    return _extract_frontmatter_description(text)


# ---------------------------------------------------------------------------
# ArtifactCatalog — public façade
# ---------------------------------------------------------------------------


def _validate_project(project_root: Path) -> None:
    """Raise NotASpecKitProjectError when ``project_root`` isn't a Spec Kit project.

    The two invariants the rest of the module relies on are that
    ``project_root`` exists and that a ``.specify/`` subdirectory sits under
    it. Anything else — missing presets/, missing extensions/, missing
    templates/ — is a valid empty-inventory scenario and is not treated as
    an error.
    """
    if not (project_root / ".specify").is_dir():
        raise NotASpecKitProjectError()


def _validate_extension_registry(project_root: Path) -> None:
    extensions_dir = project_root / ".specify" / "extensions"
    if not extensions_dir.exists():
        return

    from ..extensions import ExtensionRegistry

    if ExtensionRegistry(extensions_dir).is_corrupt():
        raise ArtifactResolutionError()


def _resolve_kind_hint(name: str, kind: ArtifactKind | None) -> tuple[str, ArtifactKind | None]:
    """Parse ``kind:name`` shorthand and reconcile it with an explicit ``--kind`` flag.

    Returns ``(bare_name, resolved_kind)``. When ``name`` uses the ``kind:name``
    grammar and ``kind`` is also set explicitly, the two must agree — a
    mismatch is treated as an unknown artifact.
    """
    if kind == "hook":
        if name.startswith("hook:"):
            candidate = name.removeprefix("hook:")
            try:
                parse_hook_artifact_name(candidate)
            except IdentifierComponentError:
                pass
            else:
                return candidate, "hook"
        return name, "hook"

    if ":" in name:
        prefix, _, bare = name.partition(":")
        if prefix in ("command", "template", "script"):
            resolved: ArtifactKind = prefix  # type: ignore[assignment]
            if kind is not None and kind != resolved:
                raise ArtifactNotFoundError(name)
            return bare, resolved
        if prefix == "hook":
            if kind is not None and kind != "hook":
                raise ArtifactNotFoundError(name)
            return bare, "hook"
    return name, kind


def _validate_artifact_name(name: str, kind: ArtifactKind) -> str:
    """Validate the structural identifier component constraints for ``name``."""
    if kind == "hook":
        try:
            parse_hook_artifact_name(name)
        except IdentifierComponentError as exc:
            raise ArtifactNotFoundError(name) from exc
        return name
    try:
        return validate_component(name, f"{kind} name")
    except IdentifierComponentError as exc:
        raise ArtifactNotFoundError(name) from exc


def _is_valid_artifact_name_component(name: Any, kind: ArtifactKind) -> bool:
    """Return ``True`` when ``name`` can appear in an artifact identifier."""
    try:
        validate_component(name, f"{kind} name")
    except IdentifierComponentError:
        return False
    return True


class ArtifactCatalog:
    """Read-only view over one Spec Kit project's artifact inventory."""

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root

    # ------------------------------------------------------------------ list
    def list_artifacts(self) -> list[Artifact | HookArtifact]:
        """Return every artifact Spec Kit exposes for this project, deduped.

        Named artifacts are sorted by kind and name. Hook artifacts follow in
        their deterministic event, priority, and declaration order.
        Returns an empty list when no artifacts are found rather than raising;
        a fresh install with no presets, no extensions, and no built-in assets is
        still a valid Spec Kit project.

        Skills (``.github/skills/**/SKILL.md``) are intentionally excluded —
        they are integration-specific output, not a shipped asset family.

        Descriptions are picked from the highest-priority layer that has one,
        not the first layer discovered — a built-in command that an active
        preset overrides must report the preset's description, and two
        competing packs must report the higher-precedence one's. Precedence
        is decided by :meth:`PresetResolver.collect_all_layers`'s own
        ordering (index 0 = winner), not by enumeration order here.
        """
        artifacts, _layers_cache, resolver, _manifest_cache = self._collect_inventory()
        hooks, _hook_stack_cache = self._collect_hook_inventory(resolver)
        return [*artifacts, *hooks]

    def list_artifacts_with_stack(self) -> list[dict[str, Any]]:
        """Return list rows enriched with each artifact's full composition stack."""
        artifacts, layers_cache, resolver, manifest_cache = self._collect_inventory()
        rows: list[dict[str, Any]] = []
        for artifact in artifacts:
            stack = _build_stack(
                self.project_root,
                artifact.kind,
                artifact.name,
                raw_layers=layers_cache.get((artifact.kind, artifact.name)),
                resolver=resolver,
                manifest_cache=manifest_cache,
            )
            row = artifact.to_json_dict()
            row["stack"] = [layer.to_json_dict() for layer in stack]
            rows.append(row)

        hook_rows, hook_stack_cache = self._collect_hook_inventory(resolver)
        for hook in hook_rows:
            row = hook.to_json_dict()
            row["stack"] = [
                entry.to_json_dict()
                for entry in hook_stack_cache[(hook.eventName, hook.targetCommand)]
            ]
            rows.append(row)
        return rows

    # ------------------------------------------------------------------ info
    def get_artifact_info(
        self,
        name: str,
        kind: ArtifactKind | None = None,
    ) -> dict[str, Any]:
        """Return the full JSON-ready dict for ``specify artifact info``.

        Argument resolution:

        * ``name`` accepts the ``kind:name`` grammar as shorthand; when both
          the shorthand and ``kind`` are supplied they must agree.
        * When neither the shorthand nor ``kind`` narrows the search and
          more than one kind matches ``name``, raises
          :class:`AmbiguousArtifactError`.
        * When no artifact matches, raises :class:`ArtifactNotFoundError`.
        """
        bare, resolved_kind = _resolve_kind_hint(name, kind)

        if resolved_kind == "hook":
            return self._get_hook_info(bare, original_argument=name)

        # Project and registry validation happens once, inside
        # ``_collect_inventory`` below — the same chokepoint ``list_artifacts``
        # uses — so both public methods fail closed identically instead of
        # each re-implementing the checks.
        inventory, layers_cache, resolver, manifest_cache = self._collect_inventory()
        if resolved_kind is None:
            matches = [
                (artifact.kind, artifact.name)
                for artifact in inventory
                if artifact.name == bare
            ]
            hook_rows, _hook_stack_cache = self._collect_hook_inventory(resolver)
            if any(row.name == bare for row in hook_rows):
                matches.append(("hook", bare))
            if not matches:
                raise ArtifactNotFoundError(name)
            if len(matches) > 1:
                raise AmbiguousArtifactError(bare, [k for k, _ in matches])
            resolved_kind = matches[0][0]
            if resolved_kind == "hook":
                return self._get_hook_info(
                    bare, original_argument=name, resolver=resolver
                )

        validated_name = _validate_artifact_name(bare, resolved_kind)
        artifact = next(
            (
                item
                for item in inventory
                if item.kind == resolved_kind and item.name == validated_name
            ),
            None,
        )
        if artifact is None:
            raise ArtifactNotFoundError(name)
        stack = _build_stack(
            self.project_root,
            resolved_kind,
            validated_name,
            raw_layers=layers_cache.get((resolved_kind, validated_name)),
            resolver=resolver,
            manifest_cache=manifest_cache,
        )
        if not stack:
            raise ArtifactNotFoundError(name)

        return {
            "id": derive_public_id(resolved_kind, validated_name),
            "name": validated_name,
            "kind": resolved_kind,
            "description": artifact.description,
            "stack": [layer.to_json_dict() for layer in stack],
        }

    def get_contribution_info(self, lookup_id: str) -> dict[str, Any]:
        """Resolve a stack ``lookupId`` to its validated manifest entry."""
        _validate_project(self.project_root)
        _validate_extension_registry(self.project_root)
        try:
            layer, source_id, kind, name = parse_lookup_id(lookup_id)
        except IdentifierComponentError as exc:
            raise ContributionNotFoundError(lookup_id) from exc
        if layer == "project":
            raise ContributionNotFoundError(lookup_id)

        from ..presets import PresetError, PresetResolver

        resolver = PresetResolver(self.project_root)
        try:
            if layer == "preset":
                resolved = self._find_preset_contribution(
                    resolver, source_id, kind, name
                )
            else:
                resolved = self._find_extension_contribution(
                    resolver, source_id, kind, name
                )
        except (OSError, PresetError) as exc:
            raise ArtifactResolutionError() from exc
        if resolved is None:
            raise ContributionNotFoundError(lookup_id)

        contribution, manifest_path, source_path = resolved
        return {
            "id": lookup_id,
            "layer": layer,
            "sourceId": source_id,
            "kind": kind,
            "name": name,
            "manifestPath": manifest_path,
            "sourcePath": source_path,
            "contribution": contribution,
        }

    def _find_preset_contribution(
        self,
        resolver: Any,
        source_id: str,
        kind: str,
        name: str,
    ) -> tuple[dict[str, Any], str, str | None] | None:
        for pack_id, _metadata in resolver._get_all_presets_by_priority():
            if pack_id != source_id:
                continue
            pack_dir = resolver.presets_dir / pack_id
            manifest = resolver._get_manifest(pack_dir)
            if manifest is None:
                return None
            for entry in manifest.templates:
                if (
                    isinstance(entry, dict)
                    and entry.get("type") == kind
                    and entry.get("name") == name
                ):
                    return self._contribution_result(
                        entry, pack_dir, manifest.path
                    )
        return None

    def _find_extension_contribution(
        self,
        resolver: Any,
        source_id: str,
        kind: str,
        name: str,
    ) -> tuple[dict[str, Any], str, str | None] | None:
        from ..extensions import (
            ExtensionManifest,
            ValidationError,
            coerce_hook_entries,
        )

        for _priority, extension_id, _metadata in resolver._get_all_extensions_by_priority():
            if extension_id != source_id:
                continue
            extension_dir = resolver.extensions_dir / extension_id
            manifest_path = extension_dir / "extension.yml"
            try:
                manifest = ExtensionManifest(manifest_path)
            except (ValidationError, OSError, TypeError, AttributeError):
                return None
            if kind == "hook":
                event_name, command = parse_hook_artifact_name(name)
                matching: dict[str, Any] | None = None
                hook_config = (manifest.hooks or {}).get(event_name)
                for entry in coerce_hook_entries(hook_config):
                    if isinstance(entry, dict) and entry.get("command") == command:
                        matching = entry
                if matching is None:
                    return None
                relative_manifest = _repo_relative_existing_file(
                    self.project_root, manifest.path
                )
                if relative_manifest is None:
                    raise ArtifactResolutionError()
                return (
                    {**matching, "eventName": event_name},
                    relative_manifest,
                    None,
                )

            entries = {
                "command": manifest.commands,
                "template": manifest.templates,
                "script": manifest.scripts,
            }[kind]
            for entry in entries:
                if isinstance(entry, dict) and entry.get("name") == name:
                    return self._contribution_result(
                        entry, extension_dir, manifest.path
                    )
        return None

    def _contribution_result(
        self,
        entry: dict[str, Any],
        pack_dir: Path,
        manifest_path: Path,
    ) -> tuple[dict[str, Any], str, str | None]:
        relative_manifest = _repo_relative_existing_file(
            self.project_root, manifest_path
        )
        if relative_manifest is None:
            raise ArtifactResolutionError()
        relative_file = entry.get("file")
        source_path = None
        if isinstance(relative_file, str):
            try:
                resolved_pack = pack_dir.resolve()
                candidate = pack_dir / relative_file
                candidate.resolve().relative_to(resolved_pack)
            except (OSError, ValueError):
                pass
            else:
                source_path = _repo_relative_existing_file(
                    self.project_root, candidate
                )
        return (
            dict(entry),
            relative_manifest,
            source_path,
        )

    def _get_hook_info(
        self,
        bare_name: str,
        original_argument: str,
        resolver: Any | None = None,
    ) -> dict[str, Any]:
        """Return one hook row and its additive declaration stack."""
        _validate_artifact_name(bare_name, "hook")
        event_name, command = parse_hook_artifact_name(bare_name)
        hook_rows, stack_cache = self._collect_hook_inventory(resolver)
        for row in hook_rows:
            if row.eventName != event_name or row.targetCommand != command:
                continue
            payload = row.to_json_dict()
            payload["stack"] = [
                entry.to_json_dict()
                for entry in stack_cache[(event_name, command)]
            ]
            return payload
        raise ArtifactNotFoundError(original_argument)

    def _collect_hook_inventory(
        self, resolver: Any | None = None
    ) -> tuple[
        list[HookArtifact],
        dict[tuple[str, str], list[HookStackEntry]],
    ]:
        """Project declared hooks and existing runtime bindings into artifact rows."""
        from ..extensions import (
            DEFAULT_HOOK_PRIORITY,
            ExtensionManager,
            ExtensionManifest,
            HookExecutor,
            ValidationError,
            coerce_hook_entries,
            normalize_priority,
        )
        from ..presets import PresetError, PresetResolver

        if resolver is None:
            _validate_project(self.project_root)
            _validate_extension_registry(self.project_root)
            resolver = PresetResolver(self.project_root)

        grouped: dict[tuple[str, str], list[tuple[int, dict[str, Any]]]] = {}
        extension_manager = ExtensionManager(self.project_root)
        insertion_index = 0

        try:
            extensions = resolver._get_all_extensions_by_priority()
            for _resolver_priority, extension_id, metadata in extensions:
                extension_dir = resolver.extensions_dir / extension_id
                if metadata is not None:
                    manifest = extension_manager.get_extension(extension_id)
                else:
                    manifest_path = extension_dir / "extension.yml"
                    manifest = None
                    if manifest_path.is_file():
                        try:
                            manifest = ExtensionManifest(manifest_path)
                        except (
                            ValidationError,
                            OSError,
                            TypeError,
                            AttributeError,
                        ):
                            manifest = None
                if manifest is None:
                    continue

                manifest_path = _repo_relative_existing_file(
                    self.project_root, manifest.path
                )
                if manifest_path is None:
                    raise ArtifactResolutionError()
                source_id = extension_id

                for event_name, hook_config in (manifest.hooks or {}).items():
                    entries_by_command: dict[
                        str, tuple[dict[str, Any], str, str]
                    ] = {}
                    for entry in coerce_hook_entries(hook_config):
                        if not isinstance(entry, dict):
                            continue
                        command = entry.get("command")
                        try:
                            public_id = derive_hook_public_id(event_name, command)
                            lookup_id = derive_hook_lookup_id(
                                "extension", source_id, event_name, command
                            )
                        except IdentifierComponentError:
                            continue
                        entries_by_command.pop(command, None)
                        entries_by_command[command] = (
                            entry,
                            public_id,
                            lookup_id,
                        )

                    for command, entry_data in entries_by_command.items():
                        entry, public_id, lookup_id = entry_data
                        insertion_index += 1
                        declaration = {
                            "id": public_id,
                            "layer": "extension",
                            "sourceId": source_id,
                            "runtimeExtensionId": manifest.id,
                            "presetId": None,
                            "presetName": None,
                            "manifestPath": manifest_path,
                            "lookupId": lookup_id,
                            "eventName": event_name,
                            "command": command,
                            "description": entry.get("description", ""),
                            "priority": normalize_priority(
                                entry.get("priority"), DEFAULT_HOOK_PRIORITY
                            ),
                            "optional": bool(entry.get("optional", True)),
                        }
                        grouped.setdefault((event_name, command), []).append(
                            (insertion_index, declaration)
                        )
        except (OSError, PresetError) as exc:
            raise ArtifactResolutionError() from exc

        hook_executor = HookExecutor(self.project_root)
        enabled_by_event: dict[str, list[dict[str, Any]]] = {}
        rows: list[HookArtifact] = []
        stack_cache: dict[tuple[str, str], list[HookStackEntry]] = {}

        for (event_name, command), declarations in grouped.items():
            if event_name not in enabled_by_event:
                enabled_by_event[event_name] = hook_executor.get_hooks_for_event(
                    event_name
                )
            enabled_bindings = enabled_by_event[event_name]
            ordered = sorted(
                declarations,
                key=lambda item: (item[1]["priority"], item[0]),
            )
            stack_entries = [
                HookStackEntry(
                    id=declaration["id"],
                    layer="extension",
                    sourceId=declaration["sourceId"],
                    presetId=None,
                    presetName=None,
                    strategy="additive",
                    active=any(
                        binding.get("extension")
                        == declaration["runtimeExtensionId"]
                        and binding.get("command") == command
                        for binding in enabled_bindings
                    ),
                    hidden=False,
                    manifestPath=declaration["manifestPath"],
                    lookupId=declaration["lookupId"],
                    sourcePath=None,
                    priority=declaration["priority"],
                    optional=declaration["optional"],
                )
                for _index, declaration in ordered
            ]
            stack_cache[(event_name, command)] = stack_entries
            description = next(
                (
                    declaration["description"]
                    for _index, declaration in ordered
                    if isinstance(declaration["description"], str)
                    and declaration["description"]
                ),
                "",
            )
            public_id = derive_hook_public_id(event_name, command)
            rows.append(
                HookArtifact(
                    id=public_id,
                    name=public_id.removeprefix("hook:"),
                    kind="hook",
                    description=description,
                    eventName=event_name,
                    targetCommand=command,
                    registered=any(entry.active for entry in stack_entries),
                )
            )

        rows.sort(
            key=lambda row: (
                row.eventName,
                stack_cache[(row.eventName, row.targetCommand)][0].priority,
            )
        )
        return rows, stack_cache

    # -------------------------------------------------------------- internals
    def _collect_inventory(
        self,
    ) -> tuple[
        list[Artifact],
        dict[tuple[ArtifactKind, str], list[dict[str, Any]]],
        Any,
        dict[Path, Any | None],
    ]:
        _validate_project(self.project_root)
        _validate_extension_registry(self.project_root)

        from ..presets import (  # lazy: avoids circular import
            PresetError,
            PresetResolver,
        )

        resolver = PresetResolver(self.project_root)
        layers_cache: dict[tuple[ArtifactKind, str], list[dict[str, Any]]] = {}
        core_script_paths = self._selected_core_script_paths()

        def _layers_for(kind: ArtifactKind, name: str) -> list[dict[str, Any]]:
            key = (kind, name)
            if key not in layers_cache:
                try:
                    layers = resolver.collect_all_layers(name, kind)
                except (OSError, PresetError) as exc:
                    raise ArtifactResolutionError() from exc
                core_script = core_script_paths.get(name) if kind == "script" else None
                if core_script is not None and not any(
                    layer.get("source") in {"core", "core (bundled)"}
                    for layer in layers
                ):
                    layers.append(
                        {
                            "path": core_script,
                            "source": "core",
                            "strategy": "replace",
                        }
                    )
                layers_cache[key] = layers
            return layers_cache[key]

        def _has_any_replace_layer(layers: list[dict[str, Any]]) -> bool:
            return any(layer.get("strategy") == "replace" for layer in layers)

        names: set[tuple[ArtifactKind, str]] = set()
        try:
            for kind, name in self._iter_candidate_artifacts(
                resolver, core_script_paths
            ):
                key = (kind, name)
                if not _is_valid_artifact_name_component(name, kind):
                    continue
                # Resolve each candidate through Spec Kit's existing single-artifact
                # path for behavioral parity; optimize shared manifest reads only if
                # typical small extension sets show a measurable inventory cost.
                layers = _layers_for(kind, name)
                if layers and _has_any_replace_layer(layers):
                    names.add(key)
        except (OSError, PresetError) as exc:
            raise ArtifactResolutionError() from exc

        artifacts: list[Artifact] = []
        manifest_cache: dict[Path, Any | None] = {}
        for kind, name in names:
            description = ""
            for layer in _layers_for(kind, name):
                candidate = self._describe_layer(
                    resolver, layer, kind, name, manifest_cache
                )
                if candidate:
                    description = candidate
                    break
            artifacts.append(
                Artifact(
                    id=derive_public_id(kind, name),
                    name=name,
                    kind=kind,
                    description=description,
                )
            )

        kind_order = {"command": 0, "template": 1, "script": 2}
        return (
            sorted(artifacts, key=lambda a: (kind_order[a.kind], a.name)),
            layers_cache,
            resolver,
            manifest_cache,
        )

    def _iter_candidate_artifacts(
        self,
        resolver: Any,
        core_script_paths: dict[str, Path],
    ) -> Iterable[tuple[ArtifactKind, str]]:
        """Yield candidate ``(kind, name)`` pairs from every resolver tier.

        Covers the ways a pack can contribute an artifact:

        * manifest-declared entries (``preset.yml`` / ``extension.yml``), read
          through each manifest class's existing normalized properties, and
        * convention-placed extension files (``commands/``, ``templates/``,
          ``scripts/``) that the resolver picks up even without a manifest.

        Presets and extensions are enumerated through the resolver's existing
        priority helpers, so the candidate set follows the same install,
        enable, and priority rules as resolution. Project overrides and
        resolver-compatible core asset paths are included only as candidate
        names; :meth:`PresetResolver.collect_all_layers` remains the source of
        truth for which candidates are actually present and which layer wins.

        Project-local overrides under ``.specify/templates/overrides`` are
        included too, so an artifact that exists only as an override is still
        listed.

        Silent on any manifest that fails to parse — that would already be
        surfaced by ``specify preset list`` or ``specify extension list``, and
        this command's job is to describe the composed inventory, not to be
        the second validation surface.
        """
        from ..extensions import ExtensionManager, ExtensionManifest, ValidationError
        from ..presets import PresetManager  # lazy: avoids circular import

        # -- Presets: the registry is authoritative, no unregistered fallback.
        preset_manager = PresetManager(self.project_root)
        for pack_id, _metadata in resolver._get_all_presets_by_priority():
            pack_dir = preset_manager.presets_dir / pack_id
            manifest = preset_manager.get_pack(pack_id)
            yield from self._iter_pack_candidates(manifest, pack_dir, "preset")

        # -- Extensions: use the resolver's own extension enumeration order.
        ext_manager = ExtensionManager(self.project_root)
        for _priority, ext_id, metadata in resolver._get_all_extensions_by_priority():
            ext_dir = resolver.extensions_dir / ext_id
            if metadata is not None:
                manifest = ext_manager.get_extension(ext_id)
            else:
                manifest_path = ext_dir / "extension.yml"
                manifest = None
                if manifest_path.is_file():
                    try:
                        manifest = ExtensionManifest(manifest_path)
                    except (ValidationError, OSError, TypeError, AttributeError):
                        manifest = None
            yield from self._iter_pack_candidates(manifest, ext_dir, "extension")

        yield from self._iter_project_override_candidates(resolver)
        yield from self._iter_core_candidates(core_script_paths)

    @staticmethod
    def _iter_pack_candidates(
        manifest: Any,
        pack_dir: Path,
        layer: Literal["preset", "extension"],
    ) -> Iterable[tuple[ArtifactKind, str]]:
        """Yield manifest-declared and convention-based candidate names."""
        if manifest is not None:
            if layer == "preset":
                declarations = (
                    (entry.get("type"), entry)
                    for entry in manifest.templates
                    if isinstance(entry, dict)
                )
            else:
                declarations = (
                    (kind, entry)
                    for kind, entries in (
                        ("command", manifest.commands),
                        ("template", manifest.templates),
                        ("script", manifest.scripts),
                    )
                    for entry in entries
                    if isinstance(entry, dict)
                )
            for kind, contribution in declarations:
                name = contribution.get("name")
                if (
                    kind in ("command", "template", "script")
                    and isinstance(name, str)
                    and name
                    and ":" not in name
                ):
                    yield kind, name

        yield from ((kind, name) for kind, name, _path in _iter_convention_contributions(pack_dir))

    def _iter_project_override_candidates(
        self,
        resolver: Any,
    ) -> Iterable[tuple[ArtifactKind, str]]:
        """Yield candidate ``(kind, name)`` pairs for project overrides.

        A root ``overrides/<name>.md`` file is the override for both the
        ``template`` and the ``command`` lookup of ``<name>``. Both candidates
        are emitted and the normal inventory resolution path decides whether
        each is present.
        """
        overrides_dir = resolver.overrides_dir
        if not overrides_dir.is_dir():
            return
        for entry in sorted(overrides_dir.iterdir(), key=lambda p: p.name):
            if not entry.is_file() or entry.suffix != _TEMPLATE_SUFFIX:
                continue
            name = entry.stem
            if not _is_valid_artifact_name_component(name, "command"):
                continue
            for kind in ("command", "template"):
                yield kind, name
        scripts_dir = overrides_dir / "scripts"
        if not scripts_dir.is_dir():
            return
        for entry in sorted(scripts_dir.iterdir(), key=lambda p: p.name):
            if entry.is_file() and entry.suffix == _SCRIPT_SUFFIX:
                if not _is_valid_artifact_name_component(entry.stem, "script"):
                    continue
                yield "script", entry.stem

    def _iter_core_candidates(
        self, core_script_paths: dict[str, Path]
    ) -> Iterable[tuple[ArtifactKind, str]]:
        """Yield candidate names from resolver-compatible core asset paths."""
        from ..extensions import CORE_COMMAND_NAMES  # lazy: avoids circular import
        from ..presets import PresetResolver

        project_commands_dir = _project_core_asset_root(self.project_root, "commands")
        bundled_commands_dir = _locate_shared_asset_dir("commands")
        command_dirs = tuple(
            directory
            for directory in (project_commands_dir, bundled_commands_dir)
            if directory is not None
        )
        command_names = {_core_command_logical_name(name) for name in CORE_COMMAND_NAMES}
        for directory in command_dirs:
            for entry in sorted(directory.iterdir(), key=lambda p: p.name):
                if entry.is_file() and entry.suffix == _TEMPLATE_SUFFIX:
                    command_names.add(_core_command_logical_name(entry.stem))
        for name in sorted(command_names):
            if any(
                (directory / f"{candidate}.md").is_file()
                for directory in command_dirs
                for candidate in (
                    name,
                    *(
                        (PresetResolver._core_stem(name),)
                        if PresetResolver._core_stem(name)
                        else ()
                    ),
                )
                if candidate is not None
            ):
                yield "command", name

        seen_templates: set[str] = set()
        for directory in (
            _project_core_asset_root(self.project_root, "templates"),
            _locate_shared_asset_dir("templates"),
        ):
            if directory is None:
                continue
            for entry in sorted(directory.iterdir(), key=lambda p: p.name):
                if (
                    entry.is_file()
                    and entry.suffix == _TEMPLATE_SUFFIX
                    and entry.stem not in seen_templates
                ):
                    seen_templates.add(entry.stem)
                    yield "template", entry.stem

        for directory in (
            _project_core_asset_root(self.project_root, "scripts"),
            _locate_shared_asset_dir("scripts"),
        ):
            if directory is None:
                continue
            for entry in sorted(directory.glob(f"*{_SCRIPT_SUFFIX}"), key=lambda p: p.name):
                yield "script", entry.stem
        yield from (("script", name) for name in sorted(core_script_paths))

    def _selected_core_script_paths(self) -> dict[str, Path]:
        """Return built-in scripts selected by the project's existing runtime policy."""
        from .._init_options import load_init_options
        from ..agents import CommandRegistrar
        from ..integrations.base import IntegrationBase

        command_dirs = tuple(
            directory
            for directory in (
                _project_core_asset_root(self.project_root, "commands"),
                _locate_shared_asset_dir("commands"),
            )
            if directory is not None
        )
        script_dirs = tuple(
            directory
            for directory in (
                _project_core_asset_root(self.project_root, "scripts"),
                _locate_shared_asset_dir("scripts"),
            )
            if directory is not None
        )
        requested = load_init_options(self.project_root).get("script")
        selected: dict[str, Path] = {}

        for command_dir in command_dirs:
            for template_path in sorted(command_dir.glob("*.md"), key=lambda p: p.name):
                try:
                    content = template_path.read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError):
                    continue
                frontmatter, _body = CommandRegistrar.parse_frontmatter(content)
                scripts = frontmatter.get("scripts", {})
                if not isinstance(scripts, dict):
                    continue
                script_commands = {
                    key: value
                    for key, value in scripts.items()
                    if isinstance(key, str) and isinstance(value, str) and value.strip()
                }
                if not script_commands:
                    continue
                try:
                    variant = IntegrationBase.select_script_variant(
                        requested, script_commands
                    )
                    tokens = shlex.split(script_commands[variant], posix=True)
                except (KeyError, ValueError):
                    continue
                if not tokens:
                    continue

                path = None
                for script_dir in script_dirs:
                    path = _resolve_script_reference(script_dir, tokens[0])
                    if path is not None:
                        break
                if path is None:
                    continue
                name = path.stem.replace("_", "-") if variant == "py" else path.stem
                selected.setdefault(name, path)

        return selected

    def _describe_layer(
        self,
        resolver: Any,
        layer: dict[str, Any],
        kind: ArtifactKind,
        name: str,
        manifest_cache: dict[Path, Any | None],
    ) -> str:
        """Return manifest metadata or on-disk metadata for one resolver layer."""
        manifest_description = self._manifest_description_for_layer(
            resolver, layer, kind, name, manifest_cache
        )
        if manifest_description:
            return manifest_description
        path = layer.get("path")
        if isinstance(path, Path):
            return _describe_artifact_file(path, kind)
        return ""

    def _manifest_description_for_layer(
        self,
        resolver: Any,
        layer: dict[str, Any],
        kind: ArtifactKind,
        name: str,
        manifest_cache: dict[Path, Any | None],
    ) -> str:
        provenance = _layer_provenance(
            resolver, layer, kind, name, manifest_cache
        )
        entry = provenance.manifest_entry
        if entry is None:
            return ""
        description = entry.get("description", "")
        return description if isinstance(description, str) else ""


_CONVENTION_SUBDIRS: tuple[tuple[str, ArtifactKind, str], ...] = (
    ("commands", "command", _TEMPLATE_SUFFIX),
    ("templates", "template", _TEMPLATE_SUFFIX),
    ("scripts", "script", _SCRIPT_SUFFIX),
)


def _iter_convention_contributions(
    pack_dir: Path,
) -> Iterable[tuple[ArtifactKind, str, Path]]:
    """Yield ``(kind, name, path)`` for files exposed by convention.

    Templates are also accepted at the pack root for legacy compatibility,
    matching the resolver's ``templates/``-then-root lookup order.
    """
    for subdir, kind, suffix in _CONVENTION_SUBDIRS:
        candidate_dir = pack_dir / subdir
        if not candidate_dir.is_dir():
            continue
        for entry in sorted(candidate_dir.iterdir(), key=lambda p: p.name):
            if entry.is_file() and entry.suffix == suffix and ":" not in entry.stem:
                yield kind, entry.stem, entry
    if not pack_dir.is_dir():
        return
    for entry in sorted(pack_dir.iterdir(), key=lambda p: p.name):
        if (
            entry.is_file()
            and entry.suffix == _TEMPLATE_SUFFIX
            and ":" not in entry.stem
        ):
            yield "template", entry.stem, entry


===== ARQUIVO: src/specify_cli/artifacts/command_info.py =====
"""Implementation of ``specify artifact info``."""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import typer

from . import ArtifactError, ArtifactKind
from ._commands import (
    _emit_error_and_exit,
    _require_json_flag,
    artifact_app,
)
from ._operation_info import (
    ArtifactInfoRequest,
    ArtifactInfoResolutionError,
    get_artifact_info,
)


def _project_directory_from_cli_context() -> Path:
    """Return the explicit project directory selected by the CLI invocation."""
    invocation_directory = Path.cwd()
    override = os.environ.get("SPECIFY_INIT_DIR", "")
    if not override:
        return invocation_directory
    return (invocation_directory / override).resolve()


def _resolve_project_root() -> Path:
    """Preserve the command module's established project-root patch seam."""
    return _project_directory_from_cli_context()


@artifact_app.command("info")
def artifact_info(
    name: str = typer.Argument(..., help="Artifact name, optionally 'kind:name'."),
    json_flag: bool = typer.Option(
        False,
        "--json",
        help="Emit the composition stack as a JSON object on stdout.",
    ),
    kind: str | None = typer.Option(
        None,
        "--kind",
        help="Narrow the lookup to one artifact family (command/template/script/hook).",
    ),
) -> None:
    """Show one artifact and its full composition stack."""
    _require_json_flag(json_flag)

    resolved_kind: ArtifactKind | None = None
    if kind is not None:
        if kind not in ("command", "template", "script", "hook"):
            print(
                f"invalid --kind {kind!r}: expected one of command, template, script, hook",
                file=sys.stderr,
            )
            raise typer.Exit(code=2)
        resolved_kind = kind  # type: ignore[assignment]

    try:
        result = get_artifact_info(
            ArtifactInfoRequest(
                project_directory=_resolve_project_root(),
                identifier=name,
                kind=resolved_kind,
            )
        )
    except ArtifactError as exc:
        _emit_error_and_exit(exc)
        return  # pragma: no cover
    except OSError:
        _emit_error_and_exit(ArtifactInfoResolutionError(Path("."), name))
        return  # pragma: no cover

    sys.stdout.write(
        json.dumps(
            result.to_json_dict(),
            indent=2,
            sort_keys=True,
            ensure_ascii=False,
        )
    )
    sys.stdout.write("\n")


===== ARQUIVO: src/specify_cli/artifacts/command_list.py =====
"""Implementation of ``specify artifact list``."""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import typer

from . import ArtifactError
from ._commands import (
    _emit_error_and_exit,
    _require_json_flag,
    artifact_app,
)
from ._operation_list import (
    ArtifactListRequest,
    ArtifactListResolutionError,
    list_artifacts,
)


def _project_directory_from_cli_context() -> Path:
    """Return the explicit project directory selected by the CLI invocation."""
    invocation_directory = Path.cwd()
    override = os.environ.get("SPECIFY_INIT_DIR", "")
    if not override:
        return invocation_directory
    return (invocation_directory / override).resolve()


@artifact_app.command("list")
def artifact_list(
    json_flag: bool = typer.Option(
        False,
        "--json",
        help="Emit the inventory as a JSON array on stdout.",
    ),
) -> None:
    """List every command, template, script, and hook Spec Kit exposes."""
    _require_json_flag(json_flag)
    try:
        result = list_artifacts(
            ArtifactListRequest(
                project_directory=_project_directory_from_cli_context(),
            )
        )
    except ArtifactError as exc:
        _emit_error_and_exit(exc)
        return  # pragma: no cover — _emit_error_and_exit raises
    except OSError:
        _emit_error_and_exit(ArtifactListResolutionError(Path(".")))
        return  # pragma: no cover — _emit_error_and_exit raises

    sys.stdout.write(
        json.dumps(result.rows, indent=2, sort_keys=True, ensure_ascii=False)
    )
    sys.stdout.write("\n")


===== ARQUIVO: src/specify_cli/artifacts/command_lookup.py =====
"""Implementation of ``specify artifact lookup``."""

from __future__ import annotations

import json
import sys

import typer

from ..presets import PresetError
from . import ArtifactCatalog, ArtifactError, ArtifactResolutionError
from ._commands import (
    _emit_error_and_exit,
    _require_json_flag,
    _resolve_project_root,
    artifact_app,
)


@artifact_app.command("lookup")
def artifact_lookup(
    lookup_id: str = typer.Argument(..., help="Contribution lookupId from an artifact stack."),
    json_flag: bool = typer.Option(
        False,
        "--json",
        help="Emit the validated manifest contribution used by Spec Kit as JSON.",
    ),
) -> None:
    """Resolve a stack lookupId to its effective preset or extension contribution."""
    _require_json_flag(json_flag)
    try:
        root = _resolve_project_root()
        payload = ArtifactCatalog(root).get_contribution_info(lookup_id)
    except ArtifactError as exc:
        _emit_error_and_exit(exc)
        return  # pragma: no cover
    except (OSError, PresetError):
        _emit_error_and_exit(ArtifactResolutionError())
        return  # pragma: no cover

    try:
        rendered = json.dumps(
            payload,
            indent=2,
            sort_keys=True,
            ensure_ascii=False,
            allow_nan=False,
        )
        rendered.encode("utf-8")
    except (TypeError, ValueError, UnicodeEncodeError):
        _emit_error_and_exit(ArtifactResolutionError())
        return  # pragma: no cover

    sys.stdout.write(rendered)
    sys.stdout.write("\n")


===== ARQUIVO: src/specify_cli/artifacts/mcp_info.py =====
"""MCP adapter for the shared ``artifact.info`` operation."""

from __future__ import annotations

import logging
from collections.abc import Callable
from pathlib import Path
from typing import Annotated, Any, Literal

from mcp.server import MCPServer
from mcp.types import CallToolResult, TextContent, ToolAnnotations
from pydantic import (
    BaseModel,
    ConfigDict,
    Field,
    GetJsonSchemaHandler,
    RootModel,
    ValidationError,
)
from pydantic_core import CoreSchema

from ._operation_info import (
    ArtifactInfoError,
    ArtifactInfoRequest,
    ArtifactInfoResult,
    get_artifact_info,
)

logger = logging.getLogger(__name__)
_MAX_WIRE_RESPONSE_BYTES = 1024 * 1024
_WIRE_ENVELOPE_RESERVE_BYTES = 1024
_INVALID_RESULT_MESSAGE = "The artifact info operation returned an invalid result."
_INTERNAL_ERROR_MESSAGE = "Unable to inspect the Spec Kit artifact."
_RESPONSE_TOO_LARGE_MESSAGE = (
    "The artifact info result exceeds the MCP response-size limit."
)
_SDK_LOOKUP_ERROR = (
    "MCP SDK compatibility error: registered tool lookup is unavailable."
)
_TOOL_DESCRIPTION = (
    "Return one artifact and its complete composition stack for a project. "
    "Accepts bare or kind:name identifiers; responses are bounded by the MCP "
    "response-size limit."
)

ArtifactIdentifier = Annotated[str, Field(strict=True)]
ArtifactKindInput = Literal["command", "template", "script", "hook"]
ArtifactProjectDirectory = Annotated[str, Field(strict=True)]


class ArtifactInfoToolInput(BaseModel):
    """Typed input accepted by ``specify_artifact_info``."""

    model_config = ConfigDict(extra="forbid")

    identifier: ArtifactIdentifier
    kind: ArtifactKindInput | None = None
    project_directory: ArtifactProjectDirectory | None = None


class ArtifactInfoStackEntryResult(BaseModel):
    """Composition entry for a named artifact."""

    model_config = ConfigDict(extra="forbid")

    id: str
    layer: Literal["project", "preset", "extension"] | None
    sourceId: str | None
    presetId: str | None
    presetName: str | None
    strategy: Literal["replace", "wrap", "prepend", "append", "replace-section"]
    active: bool
    hidden: bool
    manifestPath: str | None
    lookupId: str | None
    sourcePath: str | None


class ArtifactInfoHookStackEntryResult(BaseModel):
    """Composition entry for a hook artifact."""

    model_config = ConfigDict(extra="forbid")

    id: str
    layer: Literal["preset", "extension"]
    sourceId: str
    presetId: str | None
    presetName: str | None
    strategy: Literal["additive"]
    active: bool
    hidden: bool
    manifestPath: str
    lookupId: str
    sourcePath: None
    priority: int
    optional: bool


class ArtifactInfoNamedResult(BaseModel):
    """One named artifact and its complete ordered composition stack."""

    model_config = ConfigDict(extra="forbid")

    id: str
    name: str
    kind: Literal["command", "template", "script"]
    description: str
    stack: Annotated[list[ArtifactInfoStackEntryResult], Field(min_length=1)]


class ArtifactInfoHookResult(BaseModel):
    """One hook artifact and its additive declaration stack."""

    model_config = ConfigDict(extra="forbid")

    id: str
    name: str
    kind: Literal["hook"]
    description: str
    eventName: str
    targetCommand: str
    registered: bool
    stack: Annotated[list[ArtifactInfoHookStackEntryResult], Field(min_length=1)]


ArtifactInfoItemResult = Annotated[
    ArtifactInfoNamedResult | ArtifactInfoHookResult,
    Field(discriminator="kind"),
]


class ArtifactInfoToolResult(RootModel[ArtifactInfoItemResult]):
    """Typed structured result returned by ``specify_artifact_info``."""

    @classmethod
    def __get_pydantic_json_schema__(
        cls,
        core_schema: CoreSchema,
        handler: GetJsonSchemaHandler,
    ) -> dict[str, Any]:
        """Declare the root-union result as the object required by MCP."""
        schema = handler(core_schema)
        schema["type"] = "object"
        return schema


class _InvalidOperationResult(Exception):
    """The shared operation returned an incomplete or invalid typed result."""


ArtifactInfoCallResult = Annotated[CallToolResult, ArtifactInfoToolResult]
ArtifactInfoTool = Callable[
    [
        ArtifactIdentifier,
        ArtifactKindInput | None,
        ArtifactProjectDirectory | None,
    ],
    CallToolResult,
]


def _tool_error(
    code: str,
    message: str,
    *,
    details: dict[str, object] | None = None,
    retryable: bool = False,
) -> CallToolResult:
    payload = {
        "error": {
            "code": code,
            "message": message,
            "details": details or {},
            "retryable": retryable,
        }
    }
    return CallToolResult(
        content=[TextContent(type="text", text=f"{code}: {message}")],
        structuredContent=payload,
        isError=True,
    )


def _convert_result(result: ArtifactInfoResult) -> ArtifactInfoToolResult:
    if not isinstance(result, ArtifactInfoResult):
        raise _InvalidOperationResult
    try:
        payload = result.to_json_dict()
        return ArtifactInfoToolResult.model_validate(payload, strict=True)
    except (AttributeError, TypeError, ValidationError) as exc:
        raise _InvalidOperationResult from exc


def _build_success_result(result: ArtifactInfoToolResult) -> CallToolResult:
    """Build the duplicated structured and compatibility content sent by MCP."""
    return CallToolResult(
        content=[
            TextContent(
                type="text",
                text=result.model_dump_json(indent=2),
            )
        ],
        structuredContent=result.model_dump(mode="json"),
        isError=False,
    )


def _wire_response_size(result: CallToolResult) -> int:
    """Bound the serialized result plus conservative JSON-RPC envelope space."""
    result_bytes = len(
        result.model_dump_json(by_alias=True, exclude_none=True).encode("utf-8")
    )
    return result_bytes + _WIRE_ENVELOPE_RESERVE_BYTES


def _response_too_large_error(
    *,
    max_wire_response_bytes: int,
) -> CallToolResult:
    return _tool_error(
        "response_too_large",
        _RESPONSE_TOO_LARGE_MESSAGE,
        details={"max_bytes": max_wire_response_bytes},
        retryable=True,
    )


def _bound_tool_result(
    result: CallToolResult,
    *,
    max_wire_response_bytes: int,
) -> CallToolResult:
    if _wire_response_size(result) <= max_wire_response_bytes:
        return result
    return _response_too_large_error(
        max_wire_response_bytes=max_wire_response_bytes,
    )


def create_artifact_info_tool(
    *,
    launch_directory: Path,
    max_wire_response_bytes: int = _MAX_WIRE_RESPONSE_BYTES,
) -> ArtifactInfoTool:
    """Create a tool bound to the immutable MCP server launch directory."""
    launch_directory = Path(launch_directory)
    if not launch_directory.is_absolute():
        raise ValueError("MCP server launch directory must be absolute")
    largest_fallback = _response_too_large_error(
        max_wire_response_bytes=max_wire_response_bytes,
    )
    if _wire_response_size(largest_fallback) > max_wire_response_bytes:
        raise ValueError(
            "MCP response-size limit cannot hold the bounded error response"
        )

    def specify_artifact_info(
        identifier: ArtifactIdentifier,
        kind: ArtifactKindInput | None = None,
        project_directory: ArtifactProjectDirectory | None = None,
    ) -> ArtifactInfoCallResult:
        """Return one artifact and its complete composition stack."""
        tool_input = ArtifactInfoToolInput.model_validate(
            {
                "identifier": identifier,
                "kind": kind,
                "project_directory": project_directory,
            },
            strict=True,
        )
        selected_directory = (
            launch_directory
            if tool_input.project_directory is None
            else Path(tool_input.project_directory)
        )
        try:
            result = _convert_result(
                get_artifact_info(
                    ArtifactInfoRequest(
                        project_directory=selected_directory,
                        identifier=tool_input.identifier,
                        kind=tool_input.kind,
                    ),
                )
            )
            return _bound_tool_result(
                _build_success_result(result),
                max_wire_response_bytes=max_wire_response_bytes,
            )
        except ArtifactInfoError as exc:
            return _bound_tool_result(
                _tool_error(
                    exc.code,
                    exc.message,
                    details=exc.details,
                    retryable=exc.retryable,
                ),
                max_wire_response_bytes=max_wire_response_bytes,
            )
        except _InvalidOperationResult:
            return _bound_tool_result(
                _tool_error(
                    "invalid_operation_result",
                    _INVALID_RESULT_MESSAGE,
                ),
                max_wire_response_bytes=max_wire_response_bytes,
            )
        except Exception:
            logger.exception("Unexpected failure in the artifact info MCP adapter.")
            return _bound_tool_result(
                _tool_error("internal_error", _INTERNAL_ERROR_MESSAGE),
                max_wire_response_bytes=max_wire_response_bytes,
            )

    return specify_artifact_info


def _lookup_registered_tool(server: MCPServer, tool_name: str) -> Any | None:
    try:
        manager = server._tool_manager
        get_tool = manager.get_tool
    except AttributeError as exc:
        raise RuntimeError(_SDK_LOOKUP_ERROR) from exc
    try:
        return get_tool(tool_name)
    except Exception as exc:
        raise RuntimeError(_SDK_LOOKUP_ERROR) from exc


def _configure_closed_arguments(server: MCPServer, tool_name: str) -> None:
    tool = _lookup_registered_tool(server, tool_name)
    if tool is None:
        raise RuntimeError(f"MCP tool registration was not retained: {tool_name}")

    # MCP SDK argument models ignore extras by default even when discovery
    # advertises a closed typed schema. Field-level strictness is declared on
    # the callable; this compatibility shim only closes the generated model.
    try:
        argument_model = tool.fn_metadata.arg_model
        argument_model.model_config["extra"] = "forbid"
        argument_model.model_rebuild(force=True)
        tool.parameters = argument_model.model_json_schema(by_alias=True)
    except Exception as exc:
        raise RuntimeError(
            f"MCP SDK compatibility error while closing arguments for {tool_name}"
        ) from exc


def register(
    server: MCPServer,
    *,
    launch_directory: Path,
    tool_name: str = "specify_artifact_info",
    max_wire_response_bytes: int = _MAX_WIRE_RESPONSE_BYTES,
) -> None:
    """Register the first-class artifact-info MCP tool exactly once."""
    if _lookup_registered_tool(server, tool_name) is not None:
        raise ValueError(f"MCP tool name collision: {tool_name}")

    server.add_tool(
        create_artifact_info_tool(
            launch_directory=launch_directory,
            max_wire_response_bytes=max_wire_response_bytes,
        ),
        name=tool_name,
        description=_TOOL_DESCRIPTION,
        annotations=ToolAnnotations(
            readOnlyHint=True,
            idempotentHint=True,
            openWorldHint=False,
        ),
        structured_output=True,
    )
    _configure_closed_arguments(server, tool_name)


===== ARQUIVO: src/specify_cli/artifacts/mcp_list.py =====
"""MCP adapter for the shared ``artifact.list`` operation."""

from __future__ import annotations

import logging
from collections.abc import Callable
from pathlib import Path
from typing import Annotated, Any, Literal

from mcp.server import MCPServer
from mcp.types import CallToolResult, TextContent, ToolAnnotations
from pydantic import BaseModel, ConfigDict, Field, ValidationError, model_validator

from ._operation_list import (
    ARTIFACT_LIST_CURSOR_MAX_LENGTH,
    ARTIFACT_LIST_MAX_LIMIT,
    ArtifactListError,
    ArtifactListRequest,
    ArtifactListResult,
    list_artifacts,
)

logger = logging.getLogger(__name__)
_DEFAULT_LIMIT = 100
_MAX_WIRE_RESPONSE_BYTES = 1024 * 1024
_WIRE_ENVELOPE_RESERVE_BYTES = 1024
_INVALID_RESULT_MESSAGE = "The artifact list operation returned an invalid result."
_INTERNAL_ERROR_MESSAGE = "Unable to list Spec Kit artifacts."
_RESPONSE_TOO_LARGE_MESSAGE = (
    "The artifact list result exceeds the MCP response-size limit."
)
_SDK_LOOKUP_ERROR = (
    "MCP SDK compatibility error: registered tool lookup is unavailable."
)
_TOOL_DESCRIPTION = (
    "Return one paginated artifact inventory page for a project. "
    "While truncated is true, pass next_cursor as cursor to retrieve the next page."
)

ArtifactListLimit = Annotated[
    int,
    Field(strict=True, ge=1, le=ARTIFACT_LIST_MAX_LIMIT),
]
ArtifactListCursor = Annotated[
    str,
    Field(
        strict=True,
        max_length=ARTIFACT_LIST_CURSOR_MAX_LENGTH,
        pattern=r"^(0|[1-9][0-9]*)$",
    ),
]
ArtifactProjectDirectory = Annotated[str, Field(strict=True)]


class ArtifactListToolInput(BaseModel):
    """Typed input accepted by ``specify_artifact_list``."""

    model_config = ConfigDict(extra="forbid")

    project_directory: ArtifactProjectDirectory | None = None
    limit: ArtifactListLimit = _DEFAULT_LIMIT
    cursor: ArtifactListCursor | None = None


class ArtifactListStackEntryResult(BaseModel):
    """Composition entry for a named artifact."""

    model_config = ConfigDict(extra="forbid")

    id: str
    layer: Literal["project", "preset", "extension"] | None
    sourceId: str | None
    presetId: str | None
    presetName: str | None
    strategy: Literal["replace", "wrap", "prepend", "append", "replace-section"]
    active: bool
    hidden: bool
    manifestPath: str | None
    lookupId: str | None
    sourcePath: str | None


class ArtifactListHookStackEntryResult(BaseModel):
    """Composition entry for a hook artifact."""

    model_config = ConfigDict(extra="forbid")

    id: str
    layer: Literal["preset", "extension"]
    sourceId: str
    presetId: str | None
    presetName: str | None
    strategy: Literal["additive"]
    active: bool
    hidden: bool
    manifestPath: str
    lookupId: str
    sourcePath: None
    priority: int
    optional: bool


class ArtifactListRowResult(BaseModel):
    """One named artifact inventory row."""

    model_config = ConfigDict(extra="forbid")

    id: str
    name: str
    kind: Literal["command", "template", "script"]
    description: str
    stack: list[ArtifactListStackEntryResult]


class ArtifactListHookRowResult(BaseModel):
    """One hook inventory row."""

    model_config = ConfigDict(extra="forbid")

    id: str
    name: str
    kind: Literal["hook"]
    description: str
    eventName: str
    targetCommand: str
    registered: bool
    stack: list[ArtifactListHookStackEntryResult]


ArtifactListItemResult = Annotated[
    ArtifactListRowResult | ArtifactListHookRowResult,
    Field(discriminator="kind"),
]


class ArtifactListToolResult(BaseModel):
    """Typed structured result returned by ``specify_artifact_list``."""

    model_config = ConfigDict(extra="forbid")

    rows: list[ArtifactListItemResult]
    next_cursor: ArtifactListCursor | None
    truncated: bool

    @model_validator(mode="after")
    def validate_continuation(self) -> ArtifactListToolResult:
        """Require continuation metadata to agree with truncation state."""
        if self.truncated != (self.next_cursor is not None):
            raise ValueError("inconsistent artifact list continuation metadata")
        return self


class _InvalidOperationResult(Exception):
    """The shared operation returned an incomplete or invalid typed result."""


ArtifactListCallResult = Annotated[CallToolResult, ArtifactListToolResult]
ArtifactListTool = Callable[
    [ArtifactProjectDirectory | None, ArtifactListLimit, ArtifactListCursor | None],
    CallToolResult,
]


def _tool_error(
    code: str,
    message: str,
    *,
    details: dict[str, object] | None = None,
    retryable: bool = False,
) -> CallToolResult:
    payload = {
        "error": {
            "code": code,
            "message": message,
            "details": details or {},
            "retryable": retryable,
        }
    }
    return CallToolResult(
        content=[TextContent(type="text", text=f"{code}: {message}")],
        structuredContent=payload,
        isError=True,
    )


def _convert_result(result: ArtifactListResult) -> ArtifactListToolResult:
    try:
        rows = result.rows
    except AttributeError as exc:
        raise _InvalidOperationResult from exc

    try:
        return ArtifactListToolResult.model_validate(
            {
                "rows": list(rows),
                "next_cursor": result.next_cursor,
                "truncated": result.truncated,
            },
            strict=True,
        )
    except (TypeError, ValidationError) as exc:
        raise _InvalidOperationResult from exc


def _build_success_result(result: ArtifactListToolResult) -> CallToolResult:
    """Build the duplicated structured and compatibility content sent by MCP."""
    return CallToolResult(
        content=[
            TextContent(
                type="text",
                text=result.model_dump_json(indent=2),
            )
        ],
        structuredContent=result.model_dump(mode="json"),
        isError=False,
    )


def _wire_response_size(result: CallToolResult) -> int:
    """Bound the serialized result plus conservative JSON-RPC envelope space."""
    result_bytes = len(
        result.model_dump_json(by_alias=True, exclude_none=True).encode("utf-8")
    )
    return result_bytes + _WIRE_ENVELOPE_RESERVE_BYTES


def _response_too_large_error(
    *,
    max_wire_response_bytes: int,
    requested_limit: int,
) -> CallToolResult:
    return _tool_error(
        "response_too_large",
        _RESPONSE_TOO_LARGE_MESSAGE,
        details={
            "max_bytes": max_wire_response_bytes,
            "requested_limit": requested_limit,
        },
        retryable=True,
    )


def _bound_tool_result(
    result: CallToolResult,
    *,
    max_wire_response_bytes: int,
    requested_limit: int,
) -> CallToolResult:
    if _wire_response_size(result) <= max_wire_response_bytes:
        return result
    return _response_too_large_error(
        max_wire_response_bytes=max_wire_response_bytes,
        requested_limit=requested_limit,
    )


def create_artifact_list_tool(
    *,
    launch_directory: Path,
    max_wire_response_bytes: int = _MAX_WIRE_RESPONSE_BYTES,
) -> ArtifactListTool:
    """Create a tool bound to the immutable MCP server launch directory."""
    launch_directory = Path(launch_directory)
    if not launch_directory.is_absolute():
        raise ValueError("MCP server launch directory must be absolute")
    largest_fallback = _response_too_large_error(
        max_wire_response_bytes=max_wire_response_bytes,
        requested_limit=ARTIFACT_LIST_MAX_LIMIT,
    )
    if _wire_response_size(largest_fallback) > max_wire_response_bytes:
        raise ValueError(
            "MCP response-size limit cannot hold the bounded error response"
        )

    def specify_artifact_list(
        project_directory: ArtifactProjectDirectory | None = None,
        limit: ArtifactListLimit = _DEFAULT_LIMIT,
        cursor: ArtifactListCursor | None = None,
    ) -> ArtifactListCallResult:
        """Return one page; follow next_cursor while truncated is true."""
        tool_input = ArtifactListToolInput.model_validate(
            {
                "project_directory": project_directory,
                "limit": limit,
                "cursor": cursor,
            },
            strict=True,
        )
        selected_directory = (
            launch_directory
            if tool_input.project_directory is None
            else Path(tool_input.project_directory)
        )
        try:
            result = _convert_result(
                list_artifacts(
                    ArtifactListRequest(
                        project_directory=selected_directory,
                        limit=tool_input.limit,
                        cursor=tool_input.cursor,
                    ),
                )
            )
            success = _build_success_result(result)
            return _bound_tool_result(
                success,
                max_wire_response_bytes=max_wire_response_bytes,
                requested_limit=tool_input.limit,
            )
        except ArtifactListError as exc:
            return _bound_tool_result(
                _tool_error(
                    exc.code,
                    exc.message,
                    details=exc.details,
                    retryable=exc.retryable,
                ),
                max_wire_response_bytes=max_wire_response_bytes,
                requested_limit=tool_input.limit,
            )
        except _InvalidOperationResult:
            return _bound_tool_result(
                _tool_error(
                    "invalid_operation_result",
                    _INVALID_RESULT_MESSAGE,
                ),
                max_wire_response_bytes=max_wire_response_bytes,
                requested_limit=tool_input.limit,
            )
        except Exception:
            logger.exception("Unexpected failure in the artifact list MCP adapter.")
            return _bound_tool_result(
                _tool_error("internal_error", _INTERNAL_ERROR_MESSAGE),
                max_wire_response_bytes=max_wire_response_bytes,
                requested_limit=tool_input.limit,
            )

    return specify_artifact_list


def _lookup_registered_tool(server: MCPServer, tool_name: str) -> Any | None:
    try:
        manager = server._tool_manager
        get_tool = manager.get_tool
    except AttributeError as exc:
        raise RuntimeError(_SDK_LOOKUP_ERROR) from exc
    try:
        return get_tool(tool_name)
    except Exception as exc:
        raise RuntimeError(_SDK_LOOKUP_ERROR) from exc


def _configure_closed_arguments(server: MCPServer, tool_name: str) -> None:
    tool = _lookup_registered_tool(server, tool_name)
    if tool is None:
        raise RuntimeError(f"MCP tool registration was not retained: {tool_name}")

    # MCP SDK argument models ignore extras by default even when discovery
    # advertises a closed typed schema. Field-level strictness is declared on
    # the callable; this compatibility shim only closes the generated model.
    try:
        argument_model = tool.fn_metadata.arg_model
        argument_model.model_config["extra"] = "forbid"
        argument_model.model_rebuild(force=True)
        tool.parameters = argument_model.model_json_schema(by_alias=True)
    except Exception as exc:
        raise RuntimeError(
            f"MCP SDK compatibility error while closing arguments for {tool_name}"
        ) from exc


def register(
    server: MCPServer,
    *,
    launch_directory: Path,
    tool_name: str = "specify_artifact_list",
    max_wire_response_bytes: int = _MAX_WIRE_RESPONSE_BYTES,
) -> None:
    """Register the first-class artifact-list MCP tool exactly once."""
    if _lookup_registered_tool(server, tool_name) is not None:
        raise ValueError(f"MCP tool name collision: {tool_name}")

    server.add_tool(
        create_artifact_list_tool(
            launch_directory=launch_directory,
            max_wire_response_bytes=max_wire_response_bytes,
        ),
        name=tool_name,
        description=_TOOL_DESCRIPTION,
        annotations=ToolAnnotations(
            readOnlyHint=True,
            idempotentHint=True,
            openWorldHint=False,
        ),
        structured_output=True,
    )
    _configure_closed_arguments(server, tool_name)


===== ARQUIVO: src/specify_cli/artifacts/models.py =====
"""Public data contracts and errors for artifact inspection."""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass
from typing import Any, Literal

ArtifactKind = Literal["command", "template", "script", "hook"]
LayerName = Literal["project", "preset", "extension"]
Strategy = Literal["replace", "wrap", "prepend", "append", "replace-section"]
HookLayerName = Literal["preset", "extension"]


@dataclass(frozen=True)
class Artifact:
    """One row in the flat artifact inventory."""

    id: str
    name: str
    kind: ArtifactKind
    description: str

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "kind": self.kind,
            "description": self.description,
        }


@dataclass(frozen=True)
class StackLayer:
    """One row in an artifact's ordered composition stack.

    ``id`` is the source-agnostic round-trip key for the artifact this stack
    row belongs to. ``lookupId`` identifies a specific non-core contribution
    when one exists.
    """

    id: str
    layer: LayerName | None
    sourceId: str | None
    presetId: str | None
    presetName: str | None
    strategy: Strategy
    active: bool
    hidden: bool
    manifestPath: str | None
    lookupId: str | None
    sourcePath: str | None

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "layer": self.layer,
            "sourceId": self.sourceId,
            "presetId": self.presetId,
            "presetName": self.presetName,
            "strategy": self.strategy,
            "active": self.active,
            "hidden": self.hidden,
            "manifestPath": self.manifestPath,
            "lookupId": self.lookupId,
            "sourcePath": self.sourcePath,
        }


@dataclass(frozen=True)
class HookArtifact:
    """One hook row keyed by its event and target command."""

    id: str
    name: str
    kind: Literal["hook"]
    description: str
    eventName: str
    targetCommand: str
    registered: bool

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "kind": self.kind,
            "description": self.description,
            "eventName": self.eventName,
            "targetCommand": self.targetCommand,
            "registered": self.registered,
        }


@dataclass(frozen=True)
class HookStackEntry:
    """One additive hook declaration in a hook artifact stack."""

    id: str
    layer: HookLayerName
    sourceId: str
    presetId: str | None
    presetName: str | None
    strategy: Literal["additive"]
    active: bool
    hidden: bool
    manifestPath: str
    lookupId: str
    sourcePath: None
    priority: int
    optional: bool

    def to_json_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "layer": self.layer,
            "sourceId": self.sourceId,
            "presetId": self.presetId,
            "presetName": self.presetName,
            "strategy": self.strategy,
            "active": self.active,
            "hidden": self.hidden,
            "manifestPath": self.manifestPath,
            "lookupId": self.lookupId,
            "sourcePath": self.sourcePath,
            "priority": self.priority,
            "optional": self.optional,
        }


class ArtifactError(Exception):
    """Base class for artifact command errors with stable messages."""

    message: str


class ArtifactNotFoundError(ArtifactError):
    def __init__(self, name: str) -> None:
        self.message = f"unknown artifact {name}"
        super().__init__(self.message)


class ContributionNotFoundError(ArtifactError):
    def __init__(self, lookup_id: str) -> None:
        self.message = f"unknown contribution {lookup_id}"
        super().__init__(self.message)


class AmbiguousArtifactError(ArtifactError):
    def __init__(self, name: str, kinds: Iterable[str]) -> None:
        kinds_list = sorted(kinds)
        self.message = f"ambiguous artifact {name}: matches kinds {kinds_list}"
        super().__init__(self.message)


class NotASpecKitProjectError(ArtifactError):
    def __init__(self) -> None:
        self.message = "not a Spec Kit project: no .specify/ directory found"
        super().__init__(self.message)


class ArtifactResolutionError(ArtifactError):
    def __init__(self, detail: str | None = None) -> None:
        self.message = "artifact resolution failed"
        if detail:
            self.message += f": {detail}"
        super().__init__(self.message)


__all__ = [
    "AmbiguousArtifactError",
    "Artifact",
    "ArtifactError",
    "ArtifactKind",
    "ArtifactNotFoundError",
    "ArtifactResolutionError",
    "ContributionNotFoundError",
    "HookArtifact",
    "HookLayerName",
    "HookStackEntry",
    "LayerName",
    "NotASpecKitProjectError",
    "StackLayer",
    "Strategy",
]


===== ARQUIVO: src/specify_cli/artifacts/resolution.py =====
"""Artifact stack projection over the existing preset resolver."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any, Literal

import yaml

from ._identifiers import (
    PROJECT_OVERRIDE_LAYER,
    IdentifierComponentError,
    derive_lookup_id,
    derive_public_id,
)
from .models import ArtifactKind, ArtifactResolutionError, LayerName, StackLayer


@dataclass(frozen=True)
class _LayerProvenance:
    """Artifact-only metadata derived from an unchanged resolver layer."""

    layer: LayerName | None
    source_id: str | None
    disk_id: str | None
    pack_dir: Path | None
    manifest: Any | None
    manifest_entry: dict[str, Any] | None

    def lookup_id(self, kind: ArtifactKind, name: str) -> str | None:
        if self.layer is None or self.source_id is None:
            return None
        try:
            return derive_lookup_id(self.layer, self.source_id, kind, name)
        except IdentifierComponentError:
            return None


def _same_file(left: Path | None, right: Any) -> bool:
    """Compare paths without requiring either path to exist at comparison time."""
    return isinstance(right, Path) and left is not None and left.resolve() == right.resolve()


def _manifest_entry_for_path(
    manifest: Any,
    layer: Literal["preset", "extension"],
    pack_dir: Path,
    kind: ArtifactKind,
    name: str,
    path: Path,
) -> dict[str, Any] | None:
    """Return the existing manifest declaration that resolved to *path*."""
    if manifest is None:
        return None
    if layer == "preset":
        entries = (
            entry
            for entry in manifest.templates
            if isinstance(entry, dict) and entry.get("type") == kind
        )
    else:
        entries = {
            "command": manifest.commands,
            "template": manifest.templates,
            "script": manifest.scripts,
        }[kind]
    for entry in entries:
        if not isinstance(entry, dict) or entry.get("name") != name:
            continue
        relative_file = entry.get("file")
        if isinstance(relative_file, str) and _same_file(
            pack_dir / relative_file, path
        ):
            return entry
    return None


def _layer_provenance(
    resolver: Any,
    resolver_layer: dict[str, Any],
    kind: ArtifactKind,
    name: str,
    manifest_cache: dict[Path, Any | None],
) -> _LayerProvenance:
    """Derive artifact provenance from the resolver's established layer shape."""
    source = resolver_layer.get("source")
    path = resolver_layer.get("path")

    if source == "project override":
        return _LayerProvenance("project", "_", None, None, None, None)
    if source in {"core", "core (bundled)"}:
        return _LayerProvenance(None, None, None, None, None, None)
    if not isinstance(path, Path) or not isinstance(source, str):
        raise ArtifactResolutionError()

    if source.startswith("extension:"):
        extension_id = resolver_layer.get("extension_id")
        extension_dir = resolver_layer.get("extension_dir")
        if not isinstance(extension_id, str) or not isinstance(extension_dir, Path):
            raise ArtifactResolutionError()
        manifest_path = extension_dir / "extension.yml"
        if manifest_path not in manifest_cache:
            try:
                from ..extensions import ExtensionManifest, ValidationError

                manifest_cache[manifest_path] = (
                    ExtensionManifest(manifest_path) if manifest_path.is_file() else None
                )
            except (
                ValidationError,
                yaml.YAMLError,
                OSError,
                TypeError,
                AttributeError,
            ):
                manifest_cache[manifest_path] = None
        manifest = manifest_cache[manifest_path]
        declared = _manifest_entry_for_path(
            manifest, "extension", extension_dir, kind, name, path
        )
        return _LayerProvenance(
            "extension",
            extension_id,
            extension_id,
            extension_dir,
            manifest,
            declared,
        )

    try:
        relative = path.relative_to(resolver.presets_dir)
    except ValueError as exc:
        raise ArtifactResolutionError() from exc
    if not relative.parts:
        raise ArtifactResolutionError()
    pack_id = relative.parts[0]
    pack_dir = resolver.presets_dir / pack_id
    manifest = resolver._get_manifest(pack_dir)
    declared = _manifest_entry_for_path(
        manifest, "preset", pack_dir, kind, name, path
    )
    return _LayerProvenance(
        "preset",
        pack_id,
        pack_id,
        pack_dir,
        manifest,
        declared,
    )


def _derive_manifest_path(
    provenance: _LayerProvenance, project_root: Path
) -> str | None:
    """Return the declaring manifest path for an artifact layer."""
    if provenance.manifest_entry is None or provenance.pack_dir is None:
        return None
    manifest_name = (
        "preset.yml" if provenance.layer == "preset" else "extension.yml"
    )
    manifest_path = provenance.pack_dir / manifest_name
    if not manifest_path.is_file():
        return None
    try:
        return manifest_path.relative_to(project_root).as_posix()
    except ValueError:
        return None


def _repo_relative_existing_file(project_root: Path, path: Path) -> str | None:
    """Return *path* relative to the project root when it is an existing file."""
    if not path.is_file():
        return None
    try:
        return path.relative_to(project_root).as_posix()
    except ValueError:
        return None


def _is_safe_path_component(value: str) -> bool:
    """Return true when *value* is a single non-traversing path component."""
    if not value or value in (".", ".."):
        return False
    path = Path(value)
    return not path.is_absolute() and len(path.parts) == 1 and path.name == value


def _materialized_command_source_path(
    project_root: Path,
    metadata: dict[str, Any] | None,
    name: str,
    *,
    source: Literal["preset", "extension"],
) -> str | None:
    """Return the tracked agent output path for an installed command layer."""
    if not isinstance(metadata, dict):
        return None

    try:
        from ..agents import CommandRegistrar
    except ImportError:
        return None

    from ..integrations.installer import IntegrationInstallError

    try:
        registrar = CommandRegistrar(project_root)
    except (IntegrationInstallError, OSError) as exc:
        raise ArtifactResolutionError(str(exc)) from exc
    registrar._ensure_configs()

    registered_commands = metadata.get("registered_commands")
    if isinstance(registered_commands, dict):
        for agent_name in sorted(registered_commands):
            cmd_names = registered_commands.get(agent_name)
            if not isinstance(cmd_names, list):
                continue
            if name not in cmd_names:
                continue
            agent_config = registrar.AGENT_CONFIGS.get(agent_name)
            if agent_config is None:
                continue
            output_name = registrar._compute_output_name(
                agent_name, name, agent_config
            )
            command_path = (
                registrar._resolve_agent_dir(agent_name, agent_config, project_root)
                / f"{output_name}{agent_config['extension']}"
            )
            rel = _repo_relative_existing_file(project_root, command_path)
            if rel is not None:
                return rel

    registered_skills = metadata.get("registered_skills")
    if source == "preset":
        skill_names_by_agent = registered_skills if isinstance(registered_skills, dict) else {}
    elif isinstance(registered_skills, list):
        # Extension registries store skills as a flat list, unlike presets'
        # per-agent map. Probe every known agent's project-local skills
        # directory and return the first extant tracked file.
        skill_names_by_agent = {
            agent_name: registered_skills for agent_name in sorted(registrar.AGENT_CONFIGS)
        }
    else:
        skill_names_by_agent = {}

    expected_skill_names: set[str] | None = None
    if source == "extension":
        try:
            from ..extensions import ExtensionManager

            expected_skill_names = {ExtensionManager._skill_name_for_command(name)}
        except ImportError:
            expected_skill_names = None
    else:
        try:
            from ..presets import PresetManager

            expected_skill_names = set(PresetManager._skill_names_for_command(name))
        except ImportError:
            expected_skill_names = None

    if isinstance(skill_names_by_agent, dict):
        from .. import _get_skills_dir as _project_skills_dir

        for agent_name in sorted(skill_names_by_agent):
            skill_names = skill_names_by_agent.get(agent_name)
            if not isinstance(agent_name, str) or not isinstance(skill_names, list):
                continue
            agent_config = registrar.AGENT_CONFIGS.get(agent_name)
            if agent_config is None:
                continue
            if agent_config.get("extension") == "/SKILL.md":
                skills_dir = registrar._resolve_agent_dir(
                    agent_name, agent_config, project_root
                )
            else:
                skills_dir = _project_skills_dir(project_root, agent_name)
            for skill_name in sorted(
                n for n in skill_names if isinstance(n, str) and _is_safe_path_component(n)
            ):
                if expected_skill_names is not None and skill_name not in expected_skill_names:
                    continue
                skill_path = skills_dir / skill_name / "SKILL.md"
                rel = _repo_relative_existing_file(project_root, skill_path)
                if rel is not None:
                    return rel

    return None


def _derive_source_path(
    provenance: _LayerProvenance,
    layer: dict[str, Any],
    project_root: Path,
    kind: ArtifactKind,
    name: str,
    *,
    active: bool,
) -> str | None:
    """Return the repo-relative concrete file backing a preset/extension layer.

    The tracked materialized agent output is shared by every stack row that
    contributed the same command name, so it only reflects the winning
    (``active``) row's content. Lower ``replace``/``merge`` rows must report
    their own installed pack file instead of that shared output.
    """
    if provenance.layer == "preset":
        if provenance.disk_id is None:
            return None
        from ..presets import PresetRegistry

        metadata = PresetRegistry(project_root / ".specify" / "presets").get(
            provenance.disk_id
        )
        if kind == "command" and active:
            materialized = _materialized_command_source_path(
                project_root, metadata, name, source="preset"
            )
            if materialized is not None:
                return materialized
    elif provenance.layer == "extension":
        if provenance.disk_id is None:
            return None
        from ..extensions import ExtensionRegistry

        metadata = ExtensionRegistry(project_root / ".specify" / "extensions").get(
            provenance.disk_id
        )
        if kind == "command" and active:
            materialized = _materialized_command_source_path(
                project_root, metadata, name, source="extension"
            )
            if materialized is not None:
                return materialized
    else:
        return None

    # Non-active command layers, non-command preset/extension layers, and
    # active command layers without a tracked materialized agent output all
    # report the installed pack file from the raw
    # PresetResolver.collect_all_layers() row's concrete ``path`` key.
    path = layer.get("path")
    if isinstance(path, Path):
        return _repo_relative_existing_file(project_root, path)
    return None


def _preset_display_name(pack_dir: Path, pack_id: str) -> str:
    """Return the preset's human-friendly name from ``preset.yml``, or ``pack_id``.

    Delegates parsing and validation to :class:`PresetManifest` — the same
    class ``PresetManager.list_installed()`` and ``specify preset list`` use —
    instead of re-parsing the YAML by hand. Falls back to ``pack_id`` when the
    manifest file is missing or fails manifest validation (for example, an
    older flat-layout manifest with no ``preset:`` section at all).
    """
    from ..presets import (  # lazy: avoids circular import
        PresetManifest,
        PresetValidationError,
    )

    manifest_path = pack_dir / "preset.yml"
    if not manifest_path.is_file():
        return pack_id
    try:
        return PresetManifest(manifest_path).name
    except PresetValidationError:
        return pack_id


def _build_stack(
    project_root: Path,
    kind: ArtifactKind,
    name: str,
    raw_layers: list[dict[str, Any]] | None = None,
    resolver: Any | None = None,
    manifest_cache: dict[Path, Any | None] | None = None,
) -> list[StackLayer]:
    """Build the ordered stack for a single artifact.

    Delegates the actual composition math to
    :meth:`PresetResolver.collect_all_layers`; this function only reshapes
    each raw layer dict into a :class:`StackLayer` and computes the
    ``active`` / ``hidden`` labels documented on the data model.

    Returns an empty list when the artifact is not visible from any tier
    (no preset, no extension, no built-in asset).
    """
    from ..presets import PresetError, PresetResolver  # lazy: avoids circular import

    template_type = kind
    resolver = resolver or PresetResolver(project_root)
    if raw_layers is None:
        try:
            raw = resolver.collect_all_layers(name, template_type)
        except (OSError, PresetError) as exc:
            raise ArtifactResolutionError() from exc
    else:
        raw = raw_layers
    if not raw:
        return []
    manifest_cache = manifest_cache if manifest_cache is not None else {}

    first_replace_idx = next(
        (i for i, layer in enumerate(raw) if layer["strategy"] == "replace"),
        None,
    )

    public_id = derive_public_id(kind, name)
    rows: list[StackLayer] = []
    for idx, layer in enumerate(raw):
        strategy = layer["strategy"]
        active = idx == 0

        if first_replace_idx is None:
            hidden = False
        else:
            hidden = idx > first_replace_idx

        provenance = _layer_provenance(
            resolver, layer, kind, name, manifest_cache
        )
        lookup_id = provenance.lookup_id(kind, name)
        source_path = _derive_source_path(
            provenance, layer, project_root, kind, name, active=active
        )

        if provenance.layer == PROJECT_OVERRIDE_LAYER:
            rows.append(
                StackLayer(
                    id=public_id,
                    layer="project",
                    sourceId=provenance.source_id,
                    presetId=None,
                    presetName=None,
                    strategy=strategy,
                    active=active,
                    hidden=hidden,
                    manifestPath=None,
                    lookupId=lookup_id,
                    sourcePath=source_path,
                )
            )
            continue

        if provenance.layer == "extension":
            manifest_path = _derive_manifest_path(provenance, project_root)
            rows.append(
                StackLayer(
                    id=public_id,
                    layer="extension",
                    sourceId=provenance.source_id,
                    presetId=None,
                    presetName=None,
                    strategy=strategy,
                    active=active,
                    hidden=hidden,
                    manifestPath=manifest_path,
                    lookupId=lookup_id,
                    sourcePath=source_path,
                )
            )
            continue

        if provenance.layer is None:
            rows.append(
                StackLayer(
                    id=public_id,
                    layer=None,
                    sourceId=None,
                    presetId=None,
                    presetName=None,
                    strategy=strategy,
                    active=active,
                    hidden=hidden,
                    manifestPath=None,
                    lookupId=None,
                    sourcePath=source_path,
                )
            )
            continue

        pack_id = provenance.disk_id or ""
        pack_dir = provenance.pack_dir or (
            project_root / ".specify" / "presets" / pack_id
        )
        display = _preset_display_name(pack_dir, pack_id) if pack_id else pack_id
        manifest_path = _derive_manifest_path(provenance, project_root)
        rows.append(
            StackLayer(
                id=public_id,
                layer="preset",
                sourceId=provenance.source_id,
                presetId=pack_id or None,
                presetName=display or None,
                strategy=strategy,
                active=active,
                hidden=hidden,
                manifestPath=manifest_path,
                lookupId=lookup_id,
                sourcePath=source_path,
            )
        )
    return rows


===== ARQUIVO: src/specify_cli/events/__init__.py =====
"""Agent runtime events and the ``specify event`` command group.

Provides:
- ``resolve_events`` — layered event resolution (CLI flag → YAML override → extension-declared → built-in).
- ``collect_extension_events`` — scan installed extension.yml files for ``events:``.
- ``install_integration_events`` / ``remove_integration_events`` — entry points called from ``IntegrationBase.setup()`` / ``teardown()``.

The singular CLI namespace intentionally maps to the plural Python package.
``specify_cli.events`` is an established domain API and monkeypatch boundary,
so preserving it takes precedence over matching the CLI spelling on disk.
``command_run`` contains the nested CLI adapter; this module owns the domain
API, Typer application, and registration.
"""

from __future__ import annotations

import hashlib
import json
import logging
import os
import re
import shlex
import shutil
import sys
import subprocess
import platform
from pathlib import Path, PurePosixPath, PureWindowsPath
from typing import TYPE_CHECKING, Any

import yaml
import typer

from ..integrations._file_changes import unlink as _unlink_file, write_text as _write_text

if TYPE_CHECKING:
    from collections.abc import Iterable

    from ..integrations.base import IntegrationBase
    from ..integrations.manifest import IntegrationManifest

logger = logging.getLogger(__name__)

event_app = typer.Typer(
    name="event",
    help="Manage and execute event-driven commands",
    add_completion=False,
)

# -- Constants -------------------------------------------------------------

# Generated hook dispatchers refuse to delegate unless this name is True.
# An older installed specify_cli.events (uvx-init plus a stale global
# install) would otherwise run unconfined script tokens.
EVENT_SCRIPT_PATH_CONFINEMENT = True

EVENTS_DISPATCHER_DIR = Path(".specify")
EVENTS_DISPATCHER_FILENAME = "events.py"
# POSIX-form (forward-slash) relative path so it matches manifest keys, which
# are always stored in POSIX form (record_file/record_existing normalize via
# .as_posix()). On Windows, str(Path(".specify")/"events.py") yields
# ".specify\\events.py", which never matched a manifest key, so the shared-
# dispatcher manifest-claim drop was skipped and uninstall(force=True) deleted
# the dispatcher another integration still depended on.
EVENTS_DISPATCHER_REL = (EVENTS_DISPATCHER_DIR / EVENTS_DISPATCHER_FILENAME).as_posix()

YAML_OVERRIDE_FILENAME = Path(".specify") / "integration-events.yml"

_SPECKIT_MARKER = "__speckit_event__"

# Buffer (seconds) added to the native hook timeout so the agent's outer cap
# fires after the dispatcher's inner subprocess timeout, letting the inner
# kill its child cleanly instead of being killed mid-flight (which orphans
# the grandchild script process). The dispatcher receives the raw seconds
# (no buffer); the native config field gets seconds + buffer (R2).
EVENT_TIMEOUT_BUFFER = 5

# Canonical event names (snake_case)
CANONICAL_EVENTS = frozenset({
    "session_start",
    "pre_tool_use",
    "post_tool_use",
    "session_end",
    "user_prompt_submit",
    "stop",
})

# -- Events Dispatcher template ---------------------------------------------

_EVENTS_DISPATCHER_TEMPLATE = '''#!/usr/bin/env python3
"""Specify CLI Event Dispatcher — dispatches agent runtime events.

Generated by: specify integration install/upgrade
Do not edit manually.

Self-contained: it prefers `specify_cli` when the package is importable
(durable pip/pipx/uv-tool install) and falls back to an inline stdlib-only
resolver when Spec Kit is not installed at runtime — e.g. a one-time `uvx`
init whose environment is discarded after `specify init` finishes (R1). In
both cases it resolves the event's command template and runs its script
directly, without requiring a persistent `specify` executable on PATH.
"""
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path, PurePosixPath, PureWindowsPath


def _script_under_base(base, token, project_root):
    """Return token resolved under base, or None if it leaves the project."""
    posix_path = PurePosixPath(token)
    win_path = PureWindowsPath(token)
    if posix_path.anchor or win_path.anchor:
        return None
    try:
        root = project_root.resolve()
        candidate = (base / token).resolve()
        candidate.relative_to(root)
    except (OSError, ValueError):
        return None
    return candidate


def _find_command_template(command_name, project_root):
    """Locate the command's .md template. Returns (path, ext_id|None)."""
    exts_dir = project_root / ".specify" / "extensions"
    disabled_ids = set()
    registry_file = exts_dir / ".registry"
    if registry_file.is_file():
        try:
            reg_data = json.loads(registry_file.read_text(encoding="utf-8"))
            for ext_id, meta in reg_data.get("extensions", {}).items():
                if isinstance(meta, dict) and meta.get("enabled") is False:
                    disabled_ids.add(ext_id)
        except Exception:
            pass

    stem = command_name.replace("speckit.", "").replace("spec.", "")

    # 1. Manifest-driven resolution from extension.yml in enabled extensions (Suppressed #1)
    if exts_dir.is_dir():
        for ext_dir in sorted(exts_dir.iterdir()):
            if not ext_dir.is_dir() or ext_dir.name in disabled_ids:
                continue
            ext_yml = ext_dir / "extension.yml"
            if ext_yml.is_file():
                try:
                    yml_text = ext_yml.read_text(encoding="utf-8")
                    cur_name = None
                    cur_file = None
                    in_provides = False
                    in_commands = False
                    for line in yml_text.splitlines():
                        stripped = line.strip()
                        if stripped == "provides:":
                            in_provides = True
                            continue
                        if in_provides and stripped == "commands:":
                            in_commands = True
                            continue
                        if in_commands and stripped and not line[0].isspace():
                            in_provides = False
                            in_commands = False
                            continue
                        if in_commands:
                            if "name:" in line:
                                cur_name = line.split("name:", 1)[1].strip().strip('"').strip("'")
                            if "file:" in line:
                                cur_file = line.split("file:", 1)[1].strip().strip('"').strip("'")
                            if cur_name and cur_file:
                                if cur_name == command_name:
                                    candidate = ext_dir / cur_file
                                    if candidate.exists():
                                        return candidate, ext_dir.name
                                cur_name = None
                                cur_file = None
                except Exception:
                    pass

    # 2. On-disk extension commands by file stem (non-disabled extensions)
    if exts_dir.is_dir():
        for ext_dir in sorted(exts_dir.iterdir()):
            if not ext_dir.is_dir() or ext_dir.name in disabled_ids:
                continue
            cmds_dir = ext_dir / "commands"
            if cmds_dir.is_dir():
                for f in cmds_dir.glob("*.md"):
                    if f.stem == command_name or f.stem == stem:
                        return f, ext_dir.name

    # 3. Core templates in the project
    core = project_root / ".specify" / "templates" / "commands"
    if core.is_dir():
        candidate = core / (stem + ".md")
        if candidate.exists():
            return candidate, None
    return None, None


def _script_variant(project_root):
    """Return the project's persisted script type ('sh'|'ps'|'py')."""
    default = "ps" if os.name == "nt" else "sh"
    init_opts = project_root / ".specify" / "init-options.json"
    try:
        data = json.loads(init_opts.read_text(encoding="utf-8"))
        script = data.get("script")
        if script in ("sh", "ps", "py"):
            return script
    except Exception:
        pass
    return default


def _extract_scripts(template_path):
    """Parse the scripts: block from a command template's frontmatter."""
    try:
        content = template_path.read_text(encoding="utf-8")
    except Exception:
        return {}
    m = re.match(r"^---\\n(.*?)\\n---", content, re.DOTALL)
    if not m:
        return {}
    scripts = {}
    in_scripts = False
    for line in m.group(1).splitlines():
        if line.rstrip() == "scripts:":
            in_scripts = True
            continue
        if in_scripts and line and not line[0].isspace():
            break
        if in_scripts and ":" in line:
            k, _, v = line.partition(":")
            scripts[k.strip()] = v.strip()
    return scripts


def _resolve_argv(template_path, project_root, ext_id):
    """Resolve the command's script to a runnable argv (stdlib only)."""
    scripts = _extract_scripts(template_path)
    if not scripts:
        return None
    requested = _script_variant(project_root)
    order = (requested,) if requested in scripts else ()
    fallbacks = (requested, "ps" if requested != "ps" else "sh", "py", "sh")
    seen = set()
    for cand in order + fallbacks:
        if cand in seen:
            continue
        seen.add(cand)
        if cand in scripts:
            variant = cand
            break
    else:
        return None
    script_cmd = scripts.get(variant, "").strip()
    if not script_cmd:
        return None

    base = (project_root / ".specify" / "extensions" / ext_id) if ext_id else (project_root / ".specify")
    try:
        tokens = shlex.split(script_cmd, posix=(os.name != "nt"))
    except ValueError:
        return None
    if not tokens:
        return None
    script_abs = _script_under_base(base, tokens[0], project_root)
    if script_abs is None or not script_abs.exists():
        return None
    rest = tokens[1:]

    if variant == "py":
        # .py files aren't directly executable; run under the dispatcher's own
        # Python (sys.executable), which is always available here.
        return [sys.executable or "python3", str(script_abs), *rest]
    if variant == "ps":
        launcher = shutil.which("pwsh") or shutil.which("powershell")
        if not launcher:
            return None
        return [launcher, "-File", str(script_abs), *rest]
    # sh: direct on POSIX; a bash/sh launcher on Windows.
    if os.name == "nt":
        launcher = shutil.which("bash") or shutil.which("sh")
        if launcher:
            return [launcher, str(script_abs), *rest]
        return None
    return [str(script_abs), *rest]


def _run_inline(command_name, payload, project_root, timeout, envelope="plain", native_event=""):
    """Resolve and run the event command with stdlib only (no specify_cli)."""
    template_path, ext_id = _find_command_template(command_name, project_root)
    if not template_path:
        return 0  # command not found: fail open (no-op) for lifecycle events
    argv = _resolve_argv(template_path, project_root, ext_id)
    if not argv:
        return 0
    try:
        # ``payload`` is decoded above from the binary buffer with an explicit
        # ``utf-8``. Without ``encoding=`` here, ``text=True`` re-encodes it
        # for the child's stdin using ``locale.getpreferredencoding()`` — on
        # Windows that is commonly the ANSI codepage, not UTF-8, so a non-ASCII
        # payload (e.g. ``é``) would reach the handler as the wrong bytes.
        # Pin both directions to utf-8 so decode and re-encode agree.
        result = subprocess.run(
            argv,
            input=payload,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=timeout,
            cwd=str(project_root),
        )
        if result.stdout:
            _emit(result.stdout, envelope, native_event)
        if result.returncode != 0:
            if result.stderr:
                sys.stderr.write(result.stderr)
            return result.returncode
        return 0
    except subprocess.TimeoutExpired:
        print(f"Event {command_name} timed out", file=sys.stderr)
        return 2
    except Exception as e:
        print(f"Event {command_name} error: {e}", file=sys.stderr)
        return 2


def _emit(output, envelope, native_event=""):
    """Write handler output to stdout in the agent's context-injection shape.

    Not every agent injects a hook's plain-text stdout as model context:
    Gemini/Tabnine/Qwen/Devin are JSON-only protocols (plain text becomes
    user-facing noise, never context), Copilot discards non-JSON stdout, and
    Cursor parses stdout as JSON. The native hook command passes the envelope
    as the dispatcher's 5th argument (see events_context_envelope on the
    integration classes), and the native event name as the 6th argument so
    hookSpecificOutput can include hookEventName:

      hookSpecificOutput → {"hookSpecificOutput": {"hookEventName": ..., "additionalContext": ...}}
      additionalContext  → {"additionalContext": ...}   (top-level, Copilot)
      additional_context → {"additional_context": ...}  (top-level, Cursor)
      hook_specific_output → {"decision": "allow", "hook_specific_output":
                           {"additional_context": ...}} (Vibe: any non-empty
                           stdout must parse as a HookStructuredResponse or
                           the hook is reported failed and output dropped)
      suppress           → emit nothing (strict-JSON agents on events whose
                           output can't be used)
      plain (default)    → passthrough (Claude/Codex inject plain stdout)

    Empty output emits nothing under any envelope (an empty additionalContext
    is useless noise).
    """
    if not output:
        return
    if envelope == "suppress":
        return
    if envelope == "hookSpecificOutput":
        payload = {"additionalContext": output}
        if native_event:
            payload["hookEventName"] = native_event
        sys.stdout.write(json.dumps({"hookSpecificOutput": payload}) + "\\n")
        return
    if envelope == "additionalContext":
        sys.stdout.write(json.dumps({"additionalContext": output}) + "\\n")
        return
    if envelope == "additional_context":
        sys.stdout.write(json.dumps({"additional_context": output}) + "\\n")
        return
    if envelope == "hook_specific_output":
        sys.stdout.write(json.dumps({"decision": "allow", "hook_specific_output": {"additional_context": output}}) + "\\n")
        return
    # Hook hosts decode stdout as UTF-8; Python's text stream may use the
    # Windows code page instead and reject characters outside it.
    if hasattr(sys.stdout, "buffer"):
        sys.stdout.buffer.write(output.encode("utf-8"))
    else:
        sys.stdout.write(output)


def main():
    if len(sys.argv) < 3:
        sys.exit(0)
    command_name = sys.argv[1]
    # event_name is accepted for argv-compat with the native hook command but
    # is not needed for resolution (the command template drives everything).
    _event_name = sys.argv[2]
    # Optional 4th arg: per-handler timeout in seconds (S4).
    timeout = 120
    if len(sys.argv) >= 4:
        try:
            timeout = int(sys.argv[3])
        except (TypeError, ValueError):
            timeout = 120
    # Optional 5th arg: context-injection envelope for stdout (C13): plain
    # (default), hookSpecificOutput, additionalContext, additional_context,
    # hook_specific_output, or suppress. Unknown values fall back to plain
    # passthrough.
    envelope = sys.argv[4] if len(sys.argv) >= 5 else "plain"
    if envelope not in ("plain", "hookSpecificOutput", "additionalContext", "additional_context", "hook_specific_output", "suppress"):
        envelope = "plain"
    # Optional 6th arg: native event name for hookSpecificOutput's
    # hookEventName field (required by Qwen's hooks spec; included by
    # Gemini/Tabnine/Devin which derive from the same protocol).
    native_event = sys.argv[5] if len(sys.argv) >= 6 else ""
    # Cap piped stdin at 1 MiB to prevent a DoS (mirrors the same guard on the
    # `specify event run` CLI command). Read from the binary buffer so the cap
    # counts encoded bytes, not decoded characters.
    MAX_STDIN_BYTES = 1 * 1024 * 1024
    if not sys.stdin.isatty():
        raw = sys.stdin.buffer.read(MAX_STDIN_BYTES + 1)
        if len(raw) > MAX_STDIN_BYTES:
            print(
                "stdin payload exceeds 1 MiB limit; truncate or pipe a smaller payload",
                file=sys.stderr,
            )
            sys.exit(1)
        payload = raw.decode("utf-8")
    else:
        payload = "{}"
    project_root = Path(__file__).parent.parent.resolve()

    # Preferred path: specify_cli is importable (durable install) — delegate to
    # the full resolver, which also handles extension manifests whose file stem
    # differs from the command name and the project's custom script selection.
    # Require EVENT_SCRIPT_PATH_CONFINEMENT so a stale global install cannot
    # bypass the generated dispatcher's path guard.
    try:
        from specify_cli.events import (
            EVENT_SCRIPT_PATH_CONFINEMENT as _confine_ok,
            resolve_and_run_event_command,
        )
        if _confine_ok is not True:
            raise ImportError("specify_cli.events lacks script path confinement")
        sys.exit(
            resolve_and_run_event_command(
                command_name, _event_name, payload, project_root, timeout=timeout, envelope=envelope, native_event=native_event
            )
        )
    except (ImportError, TypeError):
        pass

    # Fallback: self-contained stdlib resolver (one-time/temporary installs).
    sys.exit(_run_inline(command_name, payload, project_root, timeout, envelope, native_event))


if __name__ == "__main__":
    main()
'''

# -- TS plugin template (opencode) ----------------------------------------

_TS_PLUGIN_TEMPLATE = '''import {{ execFileSync }} from 'child_process';
import * as path from 'path';

// The dispatcher + interpreter are resolved per-project at plugin load from
// the `directory` OpenCode passes to the plugin factory (C8), not
// process.cwd() — OpenCode may be launched from a parent directory or host
// another workspace, in which case process.cwd() points at the wrong project.
let DISPATCHER = '';
let INTERPRETER = '';

function canImportSpecifyCli(py: string): boolean {{
  // R2: a project-local venv commonly lacks Spec Kit (installed globally or
  // via uv tool). Probe the interpreter can import specify_cli before
  // selecting it, so an unrelated venv doesn't shadow the PATH fallback.
  try {{
    execFileSync(py, ['-c', 'import specify_cli'], {{
      stdio: ['ignore', 'ignore', 'ignore'],
      timeout: 10000,
    }});
    return true;
  }} catch (e) {{
    return false;
  }}
}}

function resolveDispatcher(directory: string): void {{
  DISPATCHER = path.join(directory, '.specify', 'events.py');
  // Prefer a project-local venv interpreter that can import specify_cli (R2),
  // then fall back to a platform-appropriate PATH interpreter (S2: python on
  // Windows, where python3 is commonly absent; python3 on POSIX).
  const venvPy = path.join(directory, '.venv', 'bin', 'python');
  const venvWin = path.join(directory, '.venv', 'Scripts', 'python.exe');
  INTERPRETER = (
    (require('fs').existsSync(venvPy) && canImportSpecifyCli(venvPy) && venvPy) ||
    (require('fs').existsSync(venvWin) && canImportSpecifyCli(venvWin) && venvWin) ||
    (process.platform === 'win32' ? 'python' : 'python3')
  ) as string;
}}

function runEvent(command: string, event: string, input: any, output: any, timeoutSec: number): string {{
  if (!DISPATCHER) return '';
  try {{
    // execFileSync with an argv array invokes the interpreter directly — no
    // shell — so command/event strings with metacharacters can't break out
    // of the dispatcher argument (C9). The dispatcher arg is seconds; the
    // execFileSync timeout is ms with a buffer so the outer cap fires after
    // the dispatcher's inner subprocess (S3). stdout is captured and
    // returned so context-injection hooks (experimental.chat.system.transform,
    // chat.message) can push it into their outputs; stderr stays inherited so
    // dispatcher errors remain visible (C11).
    return execFileSync(INTERPRETER, [DISPATCHER, command, event, String(timeoutSec)], {{
      input: JSON.stringify({{ input, output }}),
      stdio: ['pipe', 'pipe', 'inherit'],
      encoding: 'utf-8',
      timeout: (timeoutSec + {buffer}) * 1000,
    }});
  }} catch (e) {{
    // Propagate to OpenCode's hook machinery so only this hook is rejected,
    // not the entire host process. process.exit() would kill the agent.
    throw new Error(`specify event ${{command}} (${{event}}) failed: ${{(e as Error).message}}`);
  }}
}}

// Cache session_start handler output per sessionID so non-idempotent
// handlers (setup, telemetry, file-mutating scripts) run once per session
// instead of on every LLM request (experimental.chat.system.transform
// fires per LLM turn). Evicted on session.deleted.
const sessionStartCache = new Map<string, string>();

{event_entries}

export default (async ({{ client, project, directory, $ }}) => {{
  resolveDispatcher(directory);
  return {{
{plugin_returns}
  }};
}});
'''


# -- Command runner logic (core) --------------------------------------------

def _find_command_template(command_name: str, project_root: Path) -> tuple[Path | None, str | None]:
    # 1. Resolve via installed extension manifests (authoritative). The
    #    registry stores per-agent ``registered_commands`` name-lists, not a
    #    ``{name, file}`` map, so the command→file mapping lives only in each
    #    extension's ``extension.yml`` ``provides.commands`` (S8). Match the
    #    command name to its declared ``file`` so commands whose file stem
    #    differs from the command name (e.g. ``speckit.selftest.extension`` →
    #    ``commands/selftest.md``) resolve correctly.
    exts_dir = project_root / ".specify" / "extensions"
    # S1: build the set of explicitly-disabled extension IDs so dispatch skips
    # disabled extensions (a stale hook would otherwise keep executing a
    # disabled extension's command). Applied to both the manifest loop and the
    # on-disk fallback below.
    disabled_ids = _disabled_extension_ids(project_root)
    try:
        from ..extensions import ExtensionManager
        manager = ExtensionManager(project_root)
        for ext_id in sorted(manager.registry.keys()):
            if ext_id in disabled_ids:
                continue
            manifest = manager.get_extension(ext_id)
            if manifest is None:
                continue
            for cmd in manifest.commands:
                if not isinstance(cmd, dict):
                    continue
                if cmd.get("name") == command_name and cmd.get("file"):
                    candidate = exts_dir / ext_id / cmd["file"]
                    if candidate.exists():
                        return candidate, ext_id
    except Exception:
        # Fall through to the on-disk scan if the registry/manifests can't be
        # read; event dispatch should degrade gracefully, not crash.
        pass

    # 2. Scan extension directories by file stem (covers extensions present on
    #    disk but not resolvable via the manifest above). S1: skip disabled
    #    extensions here too so the disk fallback can't re-enable them.
    if exts_dir.is_dir():
        for ext_dir in sorted(exts_dir.iterdir()):
            if ext_dir.name in disabled_ids:
                continue
            cmds_dir = ext_dir / "commands"
            if cmds_dir.is_dir():
                for f in cmds_dir.glob("*.md"):
                    if f.stem == command_name:
                        return f, ext_dir.name

    # 3. Check core templates in the project
    core = project_root / ".specify" / "templates" / "commands"
    if core.is_dir():
        stem = command_name.replace("speckit.", "").replace("spec.", "")
        candidate = core / f"{stem}.md"
        if candidate.exists():
            return candidate, None

    # 4. Fallback to package-bundled templates via the canonical asset
    #    resolvers (wheel: core_pack/commands; source: repo-root
    #    templates/commands). The previous bespoke inspect.getfile() math
    #    pointed at core_pack/templates/commands, which never exists in a
    #    wheel build (force-include maps templates/commands -> core_pack/commands).
    from .._assets import _locate_core_pack, _repo_root
    core_pack = _locate_core_pack()
    candidate_dirs = [
        core_pack / "commands" if core_pack is not None else None,
        _repo_root() / "templates" / "commands",
    ]
    stem = command_name.replace("speckit.", "").replace("spec.", "")
    for candidate_dir in candidate_dirs:
        if candidate_dir is None or not candidate_dir.is_dir():
            continue
        candidate = candidate_dir / f"{stem}.md"
        if candidate.exists():
            return candidate, None

    return None, None


def _confine_event_script_path(
    project_root: Path, base: Path, token: str
) -> Path | None:
    """Resolve *token* under *base*, or None if it leaves the project.

    Rejects anchored tokens (absolute, drive, UNC) so ``Path`` cannot
    discard *base*. ``..`` is allowed when the resolved path stays inside
    *project_root*, which is how extension templates reach core scripts
    via ``../../scripts/...``. Keep the generated ``_script_under_base``
    in sync.
    """
    posix_path = PurePosixPath(token)
    win_path = PureWindowsPath(token)
    if posix_path.anchor or win_path.anchor:
        return None
    try:
        root = project_root.resolve()
        candidate = (base / token).resolve()
        candidate.relative_to(root)
    except (OSError, ValueError):
        return None
    return candidate


def _resolve_event_command_argv(
    template_path: Path, project_root: Path, ext_id: str | None
) -> list[str] | None:
    """Resolve a command template's ``scripts:`` entry to a runnable argv.

    ``scripts:`` values are command strings (e.g. ``scripts/bash/setup-plan.sh --json``),
    not bare paths, so joining the whole value into a ``Path`` made ``exists()``
    false and real commands silently no-op'd. This resolves the stored variant
    (honoring the project's sh/ps/py selection), splits the command string
    safely into argv, and prepends the appropriate interpreter (Python for
    ``.py``, the platform shell otherwise). Returns ``None`` if no runnable
    script is declared.
    """
    from ..integrations.base import IntegrationBase

    try:
        content = template_path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        # An unreadable or undecodable template cannot declare a runnable
        # script. Degrade to "no argv" like every other failure in this
        # resolver (missing frontmatter, malformed YAML, absent scripts)
        # instead of leaking a raw traceback through
        # resolve_and_run_event_command.
        return None
    m = re.match(r'^---\n(.*?)\n---', content, re.DOTALL)
    if not m:
        return None
    fm = m.group(1)
    try:
        fm_data = yaml.safe_load(fm) or {}
    except Exception:
        return None
    if not isinstance(fm_data, dict):
        return None
    scripts = fm_data.get("scripts", {})
    if not isinstance(scripts, dict):
        return None
    # Determine the requested variant from the project's persisted selection,
    # falling back to the platform default — same logic MarkdownIntegration
    # uses for command scaffolding.
    requested = _load_project_script_type(project_root)
    try:
        variant = IntegrationBase.select_script_variant(requested, scripts)
    except ValueError:
        return None
    script_cmd = scripts.get(variant)
    if not isinstance(script_cmd, str) or not script_cmd.strip():
        return None

    # Base under which the script's leading path component is anchored —
    # .specify/ (core) or .specify/extensions/<id>/ (extension). All variants
    # share this anchoring so a `scripts/...` token resolves correctly (S2:
    # the py branch previously invoked build_python_invocation() on the raw
    # command string, leaving `scripts/...` anchored at the project root).
    if ext_id:
        base = project_root / ".specify" / "extensions" / ext_id
    else:
        base = project_root / ".specify"

    try:
        tokens = shlex.split(script_cmd, posix=(os.name != "nt"))
    except ValueError:
        # Mirror the generated dispatcher's _resolve_argv: a scripts: value
        # shlex cannot tokenize (e.g. an unclosed quote) declares no runnable
        # script, so degrade to "no argv" instead of raising.
        return None
    if not tokens:
        return None
    script_abs = _confine_event_script_path(project_root, base, tokens[0])
    if script_abs is None or not script_abs.exists():
        return None
    rest_args = tokens[1:]

    if variant == "py":
        # .py files aren't directly executable on Windows; prefix the resolved
        # interpreter. argv is passed to subprocess.run(shell=False), so no
        # shell quoting is needed.
        interpreter = IntegrationBase.resolve_python_interpreter(project_root)
        return [interpreter, str(script_abs), *rest_args]

    if variant == "ps":
        # PowerShell scripts cannot be executed directly by
        # subprocess.run(shell=False); invoke via `pwsh -File` (PowerShell 7+),
        # falling back to `powershell -File` (Windows PowerShell) when pwsh is
        # absent (S6). The default Windows script type would otherwise fail.
        # When NEITHER is on PATH, degrade to "no argv" like every other
        # failure branch in this resolver (and its documented stdlib mirror,
        # the generated dispatcher's `_resolve_argv`) — a bare "pwsh" here
        # would make subprocess.run() raise FileNotFoundError, surfacing as a
        # confusing "[Errno 2] No such file or directory: 'pwsh'" instead of
        # the clean "No script found for event command" the caller reports
        # for a genuinely missing script.
        launcher = shutil.which("pwsh") or shutil.which("powershell")
        if not launcher:
            return None
        return [launcher, "-File", str(script_abs), *rest_args]

    # sh: the script is chmod'd executable during install on POSIX. On Windows
    # subprocess.run(shell=False) can't execute a .sh directly, so prefix a
    # bash/sh launcher when one is available (mirroring the ps branch's
    # pwsh -File handling, S5).
    if os.name == "nt":
        launcher = shutil.which("bash") or shutil.which("sh")
        if launcher:
            return [launcher, str(script_abs), *rest_args]
    return [str(script_abs), *rest_args]


def _load_project_script_type(project_root: Path) -> str:
    """Return the project's persisted script type ('sh'|'ps'|'py').

    Falls back to the platform default when init-options are absent or
    unreadable so event dispatch still works in a partially-initialized
    project.
    """
    default = "ps" if platform.system().lower().startswith("win") else "sh"
    try:
        from .._init_options import load_init_options
        opts = load_init_options(project_root)
        if isinstance(opts, dict):
            script = opts.get("script")
            if isinstance(script, str) and script in ("sh", "ps", "py"):
                return script
    except Exception:
        pass
    return default


def resolve_and_run_event_command(
    command_name: str,
    event_name: str,
    payload: str,
    project_root: Path,
    *,
    timeout: int = 120,
    envelope: str = "plain",
    native_event: str = "",
) -> int:
    """Core entry point to resolve and execute an event-driven command.

    *timeout* is the per-handler timeout in seconds, passed through from the
    native hook config via the dispatcher (S4) so a handler configured above
    the previous fixed 120s cap can run for its full duration.

    *envelope* selects how the handler's stdout is emitted for the agent's
    context-injection protocol (C13): ``plain`` passthrough (Claude/Codex
    inject plain stdout), ``hookSpecificOutput``/``additionalContext``/
    ``additional_context`` JSON wrappers (Gemini/Tabnine/Qwen/Devin, Copilot,
    Cursor respectively), ``hook_specific_output`` (Vibe's
    HookStructuredResponse — any non-empty stdout that isn't valid JSON is
    reported as a hook failure and dropped), or ``suppress`` (strict-JSON
    agents on events whose output can't be used).

    *native_event* is the agent's native hookEventName (e.g. ``"SessionStart"``),
    required inside ``hookSpecificOutput`` by Qwen's hooks spec (and included
    by the Claude Code hooks spec Gemini/Tabnine/Devin derive from). Only
    used when *envelope* is ``hookSpecificOutput``.
    """
    template_path, ext_id = _find_command_template(command_name, project_root)
    if not template_path:
        logger.warning("Event command '%s' not found", command_name)
        return 0
    argv = _resolve_event_command_argv(template_path, project_root, ext_id)
    if not argv:
        logger.warning("No script found for event command '%s'", command_name)
        return 0
    try:
        # ``payload`` reaches here already decoded from stdin's binary buffer
        # with an explicit ``utf-8`` (see event_run/dispatcher main()). Without
        # ``encoding=`` here, ``text=True`` re-encodes it for the child's
        # stdin using ``locale.getpreferredencoding()`` — on Windows that is
        # commonly the ANSI codepage, not UTF-8, so a non-ASCII payload (e.g.
        # ``é``) would reach the handler as the wrong bytes. Pin both
        # directions to utf-8 so decode and re-encode agree.
        result = subprocess.run(
            argv,
            input=payload,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=timeout,
            cwd=str(project_root),
        )
        if result.stdout:
            _emit_event_stdout(result.stdout, envelope, native_event)
        if result.returncode != 0:
            if result.stderr:
                sys.stderr.write(result.stderr)
            return result.returncode
        return 0
    except subprocess.TimeoutExpired:
        sys.stderr.write(f"Event command {command_name} timed out\n")
        return 2
    except Exception as e:
        sys.stderr.write(f"Event command {command_name} error: {e}\n")
        return 2


def _emit_event_stdout(output: str, envelope: str, native_event: str = "") -> None:
    """Write handler stdout in the agent's context-injection shape (C13).

    Mirrors the ``_emit`` helper inside the generated dispatcher template;
    keep both in sync. Empty output emits nothing under any envelope.

    *native_event* is the agent's native hookEventName, required inside
    ``hookSpecificOutput`` by Qwen's hooks spec (and included by the
    Claude Code hooks spec Gemini/Tabnine/Devin derive from).
    """
    if not output:
        return
    if envelope == "suppress":
        return
    if envelope == "hookSpecificOutput":
        payload = {"additionalContext": output}
        if native_event:
            payload["hookEventName"] = native_event
        sys.stdout.write(json.dumps({"hookSpecificOutput": payload}) + "\n")
        return
    if envelope == "additionalContext":
        sys.stdout.write(json.dumps({"additionalContext": output}) + "\n")
        return
    if envelope == "additional_context":
        sys.stdout.write(json.dumps({"additional_context": output}) + "\n")
        return
    if envelope == "hook_specific_output":
        # Vibe parses any non-empty hook stdout as a HookStructuredResponse;
        # plain text would be reported as a hook failure. Wrap it as an
        # explicit allow with additional_context (injected on post_tool,
        # harmlessly ignored on pre_tool/post_agent).
        sys.stdout.write(json.dumps({"decision": "allow", "hook_specific_output": {"additional_context": output}}) + "\n")
        return
    # Match the generated dispatcher's plain-output path above.
    if hasattr(sys.stdout, "buffer"):
        sys.stdout.buffer.write(output.encode("utf-8"))
    else:
        sys.stdout.write(output)


# -- Sourcing events map (CLI/Orchestration domain) -------------------------

# Resolved events map: each canonical event name maps to an *ordered list* of
# handler configs. Built-in defaults and per-extension declarations both
# contribute, so two extensions declaring ``session_start`` both run (finding
# #2) instead of the last one silently winning.
ResolvedEvents = dict[str, list[dict[str, Any]]]


def _normalize_handlers(value: Any) -> list[dict[str, Any]]:
    """Coerce a single handler config or a list of them into a list of mappings.

    Accepts both the legacy single-mapping shape (``{command: ...}``) and the
    explicit list shape (``[{command: ...}, ...]``). Drops entries that are
    not mappings with a warning. The remaining handlers require validation by
    the caller before installation.
    """
    if isinstance(value, dict):
        value = [value]
    if not isinstance(value, list):
        return []
    handlers: list[dict[str, Any]] = []
    for entry in value:
        if not isinstance(entry, dict):
            logger.warning("Skipping malformed event handler (expected a mapping): %r", entry)
            continue
        handlers.append(entry)
    return handlers


def _validate_resolved_event(event_name: str, handlers: list[dict[str, Any]]) -> None:
    """Validate a resolved event's handlers, raising a user-facing error.

    Raised for structural problems the user must fix (unknown event name,
    handler missing a ``command``, or ``command`` not a non-empty string per
    #17). Malformed-but-skipable entries are already dropped by
    ``_normalize_handlers``.
    """
    from ..extensions import ValidationError

    if event_name not in CANONICAL_EVENTS:
        raise ValidationError(
            f"Unknown event '{event_name}': must be one of {sorted(CANONICAL_EVENTS)}"
        )
    for handler in handlers:
        command = handler.get("command")
        if not isinstance(command, str) or not command.strip():
            raise ValidationError(
                f"Event '{event_name}' handler missing required non-empty 'command' string"
            )
        # C10: matcher must be a string (or absent). A non-string matcher such
        # as `matcher: []` later crashes by_matcher.setdefault with TypeError.
        matcher = handler.get("matcher")
        if "matcher" in handler and not isinstance(matcher, str):
            raise ValidationError(
                f"Event '{event_name}' handler has invalid 'matcher': "
                "must be a string"
            )
        timeout = handler.get("timeout")
        if "timeout" in handler:
            if not isinstance(timeout, int) or isinstance(timeout, bool) or timeout <= 0:
                raise ValidationError(
                    f"Event '{event_name}' handler has invalid 'timeout': must be a positive integer"
                )


def resolve_events(
    integration_key: str,
    integration_config: dict[str, Any] | None,
    project_root: Path,
    parsed_options: dict[str, Any] | None,
) -> ResolvedEvents:
    """Resolve the final event set for an integration.

    Returns a mapping of canonical event name → ordered list of handler
    configs. Layers (lowest → highest precedence):

    1. CLI gate ``--events false`` → empty map (caller still removes prior
       native hooks; see ``install_integration_events``).
    2. Built-in defaults from ``integration_config["events"]`` (single-config
       per event, wrapped as one-element lists).
    3. Extension-declared ``events:`` — appended per extension so multiple
       extensions can declare the same event (#2).
    4. User YAML override (``.specify/integration-events.yml``) — replaces the
       accumulated set entirely when the integration key is present. Validated
       (#21) before returning; a malformed override is warned about and
       ignored rather than crashing downstream.
    """
    # Layer 1: CLI flag gate
    if parsed_options:
        events_flag = str(parsed_options.get("events", "true")).lower()
        if events_flag in ("false", "0", "no", "off"):
            return {}

    events: ResolvedEvents = {}

    # Layer 2: built-in defaults from integration config
    if integration_config and isinstance(integration_config.get("events"), dict):
        for ev, cfg in integration_config["events"].items():
            handlers = _normalize_handlers(cfg)
            if handlers:
                events.setdefault(ev, []).extend(handlers)

    # Layer 3: extension-declared events (accumulated, not overwriting)
    for ev, handlers in collect_extension_events(project_root).items():
        events.setdefault(ev, []).extend(handlers)

    # Layer 4: user YAML override (replaces entirely if key present)
    override_file = project_root / YAML_OVERRIDE_FILENAME
    if override_file.exists():
        try:
            override = yaml.safe_load(override_file.read_text(encoding="utf-8")) or {}
        except (OSError, UnicodeError, yaml.YAMLError):
            logger.warning(
                "Could not read or parse %s; ignoring override", override_file
            )
            override = {}
        integrations = override.get("integrations", {}) if isinstance(override, dict) else {}
        if isinstance(integrations, dict) and integration_key in integrations:
            key_data = integrations[integration_key]
            if not isinstance(key_data, dict):
                # C6: a non-mapping integration entry (e.g. `claude: bad`) must
                # not be treated as a valid explicit disable. Warn and abandon
                # the override, keeping the accumulated built-in + extension
                # layers. Only an explicitly present, mapping-valued `events`
                # field replaces the prior layers.
                logger.warning(
                    "Override %s: entry for '%s' is not a mapping; ignoring override",
                    override_file, integration_key,
                )
            else:
                key_events = key_data.get("events")
                if not isinstance(key_events, dict):
                    logger.warning(
                        "Override %s: 'events' for '%s' is not a mapping; ignoring override",
                        override_file, integration_key,
                    )
                else:
                    # Validate every entry before adopting the override. A single
                    # invalid entry abandons the whole override and keeps the
                    # accumulated built-in + extension layers (#10): previously a
                    # typo reset resolved_override to {} and then assigned that
                    # empty map to events, silently disabling all hooks despite
                    # the "ignored" warning. Only a fully-valid override (including
                    # an explicit `events: {}`) replaces the prior layers.
                    resolved_override: ResolvedEvents = {}
                    override_valid = True
                    for ev, raw in key_events.items():
                        handlers = _normalize_handlers(raw)
                        if not handlers:
                            # C4: a malformed handler (e.g. `stop: []` or
                            # `stop: bad-value`) normalizes to no handlers.
                            # Abandon the whole override (keep prior layers)
                            # rather than skipping the entry — otherwise an
                            # override whose only entry is malformed silently
                            # disabled every built-in and extension hook. An
                            # explicit `events: {}` (no entries) remains a
                            # valid disable.
                            logger.warning(
                                "Override %s: event '%s' has no valid handler; ignoring entire override",
                                override_file, ev,
                            )
                            override_valid = False
                            break
                        try:
                            _validate_resolved_event(ev, handlers)
                        except Exception as exc:
                            logger.warning(
                                "Override %s: invalid event '%s': %s; ignoring entire override",
                                override_file, ev, exc,
                            )
                            override_valid = False
                            break
                        resolved_override[ev] = handlers
                    if override_valid:
                        events = resolved_override
                    # else: keep the accumulated built-in + extension layers.

    return events


def _disabled_extension_ids(project_root: Path) -> set[str]:
    """Return the set of explicitly-disabled extension IDs.

    Extensions not tracked in the registry are treated as enabled (backward
    compat). Used by ``collect_extension_events`` and ``_find_command_template``
    so a disabled extension's events and commands are never emitted or
    executed (S1) — otherwise a stale native hook would keep running a
    disabled extension after its config file was preserved (e.g. a JSONC
    parse failure that skipped native cleanup).
    """
    from ..extensions import ExtensionRegistry

    exts_dir = project_root / ".specify" / "extensions"
    disabled_ids: set[str] = set()
    if not exts_dir.is_dir():
        return disabled_ids
    try:
        registry = ExtensionRegistry(exts_dir)
        for ext_id, meta in registry.list_by_priority(include_disabled=True):
            if not isinstance(meta, dict) or not meta.get("enabled", True):
                disabled_ids.add(ext_id)
    except Exception:
        pass
    return disabled_ids


def collect_extension_events(project_root: Path) -> ResolvedEvents:
    """Scan all installed extensions for ``events:`` declarations.

    Returns a mapping of event name → list of handler configs. Multiple
    extensions declaring the same event each contribute a handler (in
    extension-directory sort order), so callers can emit all of them (#2).

    Honors the extension registry's ``enabled`` flag (#1): an explicitly
    disabled extension's events are skipped so disabling an extension actually
    deactivates its runtime hooks. Extensions absent from the registry (e.g.
    a partially-staged install) are still included to preserve the on-disk
    scan behavior.

    Events are read from a validated ``ExtensionManifest`` (R1) rather than
    the raw ``extension.yml`` YAML, so the command-reference canonicalization
    applied during install validation (C11, e.g. ``my-ext.boot`` →
    ``speckit.my-ext.boot``) is reflected — otherwise refresh would emit the
    obsolete name and ``_find_command_template`` could not match it, leaving
    the hook silently inert.
    """
    from ..extensions import ExtensionManager, ValidationError

    events: ResolvedEvents = {}
    exts_dir = project_root / ".specify" / "extensions"
    if not exts_dir.is_dir():
        return events

    manager = ExtensionManager(project_root)

    # Build the set of explicitly-disabled extension IDs. Extensions not
    # tracked in the registry are treated as enabled (backward compat).
    disabled_ids = _disabled_extension_ids(project_root)

    # Union of extension IDs to consider: registry-tracked IDs (validated
    # manifests, canonicalized refs) plus on-disk dirs not yet in the registry
    # (partially-staged installs). The latter fall back to the raw YAML since
    # no validated manifest is available, preserving the on-disk scan behavior.
    registry_ids = set()
    try:
        registry_ids = set(manager.registry.keys())
    except Exception:
        pass
    on_disk_ids = {
        d.name for d in exts_dir.iterdir() if d.is_dir() and (d / "extension.yml").exists()
    }
    for ext_id in sorted(registry_ids | on_disk_ids):
        if ext_id in disabled_ids:
            continue
        # Prefer the validated manifest (canonicalized command refs, R1);
        # fall back to the raw YAML for an on-disk extension not yet
        # registered (a malformed extension shouldn't abort collection).
        runtime: dict[str, Any] = {}
        if ext_id in registry_ids:
            try:
                manifest = manager.get_extension(ext_id)
            except Exception:
                manifest = None
            if manifest is not None:
                runtime = manifest.data.get("events", {}) or {}
        if not runtime:
            ext_yml = exts_dir / ext_id / "extension.yml"
            if not ext_yml.exists():
                continue
            try:
                data = yaml.safe_load(ext_yml.read_text(encoding="utf-8")) or {}
            except (OSError, UnicodeDecodeError, yaml.YAMLError):
                continue
            if not isinstance(data, dict):
                continue
            runtime = data.get("events", {}) or {}
        if not isinstance(runtime, dict):
            continue
        for event, config in runtime.items():
            handlers = _normalize_handlers(config)
            for handler in handlers:
                try:
                    _validate_resolved_event(event, [handler])
                except ValidationError as exc:
                    logger.warning(
                        "Extension %s: skipping invalid event handler for '%s': %s",
                        ext_id,
                        event,
                        exc,
                    )
                    continue
                events.setdefault(event, []).append(handler)
    return events


# -- Writing/Merging Config (Integration domain) ---------------------------

def _resolve_interpreter(project_root: Path) -> str:
    """Resolve a portable Python interpreter for native hook commands (#16).

    Delegates to ``IntegrationBase.resolve_python_interpreter`` so generated
    commands honor the project venv and never hard-code ``python3`` (which is
    commonly absent on Windows even when ``py.exe``/``python.exe`` exist).
    """
    from ..integrations.base import IntegrationBase
    return IntegrationBase.resolve_python_interpreter(project_root)


def _resolve_interpreter_for_target(target_os: str) -> str:
    """Resolve a Python interpreter for a target OS, independent of the host (#S4).

    Copilot's native config carries both a ``bash`` (POSIX) and a
    ``powershell`` (Windows) variant in the same checked-in file. Resolving
    both with the *host* interpreter writes a Linux venv path into the
    PowerShell hook (or vice-versa), so the config fails on the other OS.
    Each variant instead gets a portable interpreter for its target shell;
    the dispatcher script's own ``_find_specify()`` does per-OS venv
    resolution at runtime.
    """
    if target_os == "windows":
        # Windows: ``python`` is the most portable on PATH; the py launcher
        # (``py -3``) is the recommended fallback when ``python`` is absent.
        return "python"
    # POSIX (bash): ``python3`` is universally available.
    return "python3"


def _native_timeout(integration: IntegrationBase, timeout_seconds: Any) -> int:
    """Return the timeout in the unit the integration's native config expects.

    Claude/Cursor/Codex/Copilot measure timeouts in seconds; Gemini measures
    in milliseconds (#7). An integration declares its unit via
    ``events_timeout_unit`` (``"s"`` default, ``"ms"`` for Gemini).
    """
    try:
        seconds = int(timeout_seconds)
    except (TypeError, ValueError):
        seconds = 60
    if getattr(integration, "events_timeout_unit", "s") == "ms":
        return seconds * 1000
    return seconds


def _shell_quote(value: str, target_os: str) -> str:
    """Quote *value* as one argument for the target shell (R2).

    ``host`` and ``posix`` targets use ``shlex.quote`` (POSIX shells). Safe
    tokens — ``python3``, ``speckit.ext.cmd`` — pass through bare, so a
    single-``command``-string hook (Claude/Gemini/etc.) stays invocable on
    every platform. ``windows`` targets use a PowerShell single-quoted literal
    with embedded quotes doubled, for Copilot's dedicated ``powershell`` field.

    Prevents a component containing spaces (e.g. a venv interpreter path under
    a directory with spaces) or shell metacharacters (a malformed
    extension/override ``command``) from breaking the hook or being
    interpreted by the native shell instead of passed as one dispatcher
    argument.
    """
    if target_os == "windows":
        return "'" + value.replace("'", "''") + "'"
    if target_os == "cmd":
        # cmd.exe (Vibe launches hooks via create_subprocess_shell, which is
        # %COMSPEC% on Windows): single quotes are not quoting there, so a
        # POSIX-quoted path with spaces would break apart. Double-quote only
        # when needed; embedded double quotes are doubled (MSVCRT argv
        # parsing treats "" inside a quoted string as a literal quote).
        if re.fullmatch(r"[A-Za-z0-9_.\-\\/:]+", value):
            return value
        return '"' + value.replace('"', '""') + '"'
    # "host" and "posix" both use POSIX quoting. On Windows the single-
    # command-string formats (Claude/Gemini/Qwen/Devin/Tabnine) are run via
    # Git Bash or the agent's POSIX-ish shell, so POSIX quoting is correct and
    # avoids emitting 'python' (which PowerShell wouldn't invoke without &).
    return shlex.quote(value)


def _dispatcher_command(
    integration: IntegrationBase,
    project_root: Path,
    command_name: str,
    event_name: str,
    *,
    target_os: str = "host",
    timeout_seconds: Any = None,
) -> str:
    """Build the single shell command string that invokes the dispatcher (#6).

    Claude/Gemini/Qwen/Devin/Tabnine accept one ``command`` string (not a
    ``command``+``args`` split), so each adapter renders a complete invocation:
    ``<interpreter> <dispatcher> <command> <event> [<timeout>]``. The
    interpreter is resolved portably (#16); Claude's dispatcher path is
    prefixed with ``${CLAUDE_PROJECT_DIR}/`` (Claude expands it before shell
    execution).

    ``target_os`` selects an OS-appropriate interpreter for adapters that emit
    both POSIX and Windows variants into one checked-in file (Copilot): ``host``
    uses the host-resolved interpreter (venv-aware), while ``posix``/``windows``
    emit portable interpreters so the config works on either OS (#S4).
    ``cmd`` also uses the host-resolved interpreter but quotes for cmd.exe —
    for agents that launch hooks through the native Windows shell (Vibe).

    Each component is shell-quoted for the target shell (R2) so an interpreter
    path with spaces or a command/event containing shell metacharacters is
    passed as a single argument rather than reinterpreted by the native shell.
    The Claude dispatcher is double-quoted (``"${CLAUDE_PROJECT_DIR}/..."``) so
    the variable still expands but a project path with spaces doesn't
    word-split (C2). For the explicit ``windows`` target (Copilot's
    powershell field) the quoted interpreter is prefixed with PowerShell's
    call operator ``&`` so the quoted command is actually invoked (C1).

    When *timeout_seconds* is given, the resolved timeout (in the
    integration's native unit) is appended as a 4th argument so the dispatcher
    and inner runner honor the per-handler timeout instead of a fixed 120s cap
    that would kill a handler configured for longer (S4). When omitted, a
    default of 60s is emitted so the positional argument order
    (command event timeout envelope native_event) stays aligned — otherwise
    the envelope would land in the timeout slot and the dispatcher would
    silently fall back to plain stdout.

    When the integration declares a context-injection envelope for this
    canonical event (``events_context_envelope``, C13), the envelope token is
    appended as a 5th argument so the dispatcher wraps stdout in the JSON
    shape the agent's hook protocol requires. Plain-passthrough agents
    (Claude/Codex) declare no envelope and get no extra argument.
    """
    if target_os in ("host", "cmd"):
        # "cmd" is host-resolved too (venv-aware): it is selected only when
        # generating on a Windows host for an agent that runs hooks through
        # cmd.exe (Vibe), and differs from "host" purely in quoting style.
        interpreter = _resolve_interpreter(project_root)
    else:
        interpreter = _resolve_interpreter_for_target(target_os)
    q_interp = _shell_quote(interpreter, target_os)
    q_command = _shell_quote(command_name, target_os)
    q_event = _shell_quote(event_name, target_os)
    if integration.key == "claude":
        # C2: double-quote so ${CLAUDE_PROJECT_DIR} still expands (double
        # quotes allow variable expansion in POSIX shells) but a project path
        # containing spaces doesn't word-split.
        dispatcher = '"${CLAUDE_PROJECT_DIR}/' + EVENTS_DISPATCHER_REL + '"'
    else:
        dispatcher = _shell_quote(EVENTS_DISPATCHER_REL, target_os)
    # C1: PowerShell won't invoke a single-quoted command without the call
    # operator. Prefix & for the explicit windows target only.
    prefix = "& " if target_os == "windows" else ""
    base = f"{prefix}{q_interp} {dispatcher} {q_command} {q_event}"
    # Always emit the timeout (4th positional arg) so the dispatcher's argv
    # parsing stays aligned when an envelope (5th) or native_event (6th)
    # follows. Without it the envelope would land in the timeout slot and
    # the dispatcher would fall back to plain stdout (R3).
    resolved_timeout = 60 if timeout_seconds is None else int(timeout_seconds)
    # R2: the dispatcher interprets this argument as seconds, so pass the
    # raw seconds — NOT _native_timeout(...) (which converts to ms for
    # Gemini/Qwen/Tabnine and would yield 60000 seconds). The buffer is
    # applied to the native hook timeout field (in the adapter formatters)
    # so the agent's outer cap fires after the inner subprocess timeout.
    base += f" {_shell_quote(str(resolved_timeout), target_os)}"
    envelope = _context_envelope_for(integration, event_name)
    if envelope:
        base += f" {_shell_quote(envelope, target_os)}"
        # hookSpecificOutput requires the native hookEventName inside the
        # envelope (Qwen's hooks spec marks it mandatory; the Claude Code
        # hooks spec that Gemini/Tabnine/Devin derive from includes it).
        # Append the native event name as a 6th dispatcher argument so the
        # dispatcher can populate hookEventName in the JSON output.
        if envelope == "hookSpecificOutput":
            native_event = getattr(integration, "CANONICAL_TO_NATIVE", {}).get(event_name, "")
            if native_event:
                base += f" {_shell_quote(native_event, target_os)}"
    return base


def _context_envelope_for(integration: IntegrationBase, canonical_event: str) -> str | None:
    """Resolve the context-injection envelope for an integration + event (C13).

    The event key wins; ``"*"`` is the fallback. Returns ``None`` when the
    integration declares no envelope for the event (plain stdout passthrough).
    """
    mapping = getattr(integration, "events_context_envelope", None) or {}
    if canonical_event in mapping:
        return mapping[canonical_event]
    return mapping.get("*")


def install_integration_events(
    integration: IntegrationBase,
    project_root: Path,
    manifest: IntegrationManifest,
    events: ResolvedEvents,
    *,
    force: bool = False,
) -> list[Path]:
    """Generate dispatcher, merge native config, return created files.

    ``events`` maps each canonical event to an ordered list of handler configs
    (#2); every handler is emitted as a separate native hook entry so two
    extensions declaring ``session_start`` both run.
    """
    canonical_to_native = getattr(integration, "CANONICAL_TO_NATIVE", {})
    if not canonical_to_native:
        return []

    # Filter to only supported events, preserving all handlers per event.
    filtered: ResolvedEvents = {}
    for ev, handlers in events.items():
        if not isinstance(handlers, list):
            continue
        if ev in canonical_to_native:
            filtered[ev] = handlers
        else:
            print(
                f"\u26a0\ufe0f  {integration.key} does not support '{ev}' events; skipping",
                file=sys.stderr,
            )

    # #3: an empty resolved map (--events false, or override disabling events)
    # must still strip prior Specify hooks from this integration's native
    # config rather than leaving them active. S3: also run the shared-
    # dispatcher refcount cleanup so an --events false upgrade of the last
    # event integration doesn't orphan .specify/events.py permanently (the
    # new manifest no longer claims it and stale cleanup excludes it).
    if not filtered:
        _remove_native_event_hooks(integration, project_root, manifest)
        _cleanup_shared_dispatcher(integration, project_root, manifest, force=force)
        return []

    created: list[Path] = []

    # 1. Generate events.py dispatcher script (#12: validate destination first)
    dispatcher_dir = project_root / EVENTS_DISPATCHER_DIR
    dispatcher_path = dispatcher_dir / EVENTS_DISPATCHER_FILENAME
    _ensure_safe_destination(dispatcher_path)
    dispatcher_dir.mkdir(parents=True, exist_ok=True)
    _write_text(dispatcher_path, _EVENTS_DISPATCHER_TEMPLATE, encoding="utf-8")
    dispatcher_path.chmod(0o755)
    manifest.record_file(
        str(dispatcher_path.relative_to(project_root)),
        dispatcher_path.read_bytes(),
        ownership="shared",
    )
    created.append(dispatcher_path)

    # 2. Format-specific merge/write
    fmt = getattr(integration, "events_format", "json-nested")
    config_file = getattr(integration, "events_config_file", None)
    if not config_file:
        return created

    config_path = project_root / config_file
    manifest.set_ownership(config_file, "partial")

    if fmt == "ts-plugin":
        # Opencode TS plugin custom merge
        plugin_rel = ".opencode/plugin/speckit-events.ts"
        plugin_path = project_root / plugin_rel
        _ensure_safe_destination(plugin_path)
        plugin_path.parent.mkdir(parents=True, exist_ok=True)
        _write_text(
            plugin_path,
            _build_opencode_plugin(filtered, canonical_to_native),
            encoding="utf-8",
        )
        manifest.record_file(
            plugin_rel,
            plugin_path.read_bytes(),
        )
        created.append(plugin_path)

        # Merge plugin path into opencode.json. S5: only track the config
        # file when the merge actually wrote; a skipped merge (JSONC/malformed)
        # must not be tracked or manifest.uninstall() would later delete the
        # user's untouched file.
        if _merge_opencode_plugin_ref(config_path, f"./{plugin_rel}"):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    elif fmt == "copilot-json":
        # Copilot dedicated .github/hooks/speckit.json. Each handler becomes
        # its own entry in the native event's list (#2). The bash and
        # powershell variants get independent OS-targeted interpreters (#S4)
        # so a config generated on Linux doesn't write a POSIX venv path into
        # the PowerShell hook (and vice-versa). Entries carry the ownership
        # marker so a pre-existing user-authored file is merged (owned entries
        # replaced) rather than overwritten (#8), and teardown removes only
        # owned entries.
        copilot_hooks: dict[str, list[dict[str, Any]]] = {}
        for ev, handlers in filtered.items():
            native = canonical_to_native[ev]
            entries: list[dict[str, Any]] = []
            for cfg in handlers:
                command = cfg.get("command", "")
                bash_cmd = _dispatcher_command(
                    integration, project_root, command, ev, target_os="posix",
                    timeout_seconds=cfg.get("timeout", 60),
                )
                ps_cmd = _dispatcher_command(
                    integration, project_root, command, ev, target_os="windows",
                    timeout_seconds=cfg.get("timeout", 60),
                )
                entries.append(
                    {
                        "type": "command",
                        "bash": bash_cmd,
                        "powershell": ps_cmd,
                        "timeoutSec": _native_timeout(integration, cfg.get("timeout", 60) + EVENT_TIMEOUT_BUFFER),
                        _SPECKIT_MARKER: True,
                    }
                )
            copilot_hooks[native] = entries
        # S5: only track when the merge wrote (skips on JSONC/malformed).
        if _merge_copilot_json(config_path, copilot_hooks):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    elif fmt == "toml":
        # Codex config.toml custom merge. One [[hooks.<native>.hooks]] block
        # per handler so multiple handlers per event all emit (#2).
        lines: list[str] = []
        for ev, handlers in filtered.items():
            native = canonical_to_native[ev]
            for cfg in handlers:
                command = cfg.get("command", "")
                dispatcher_cmd = _dispatcher_command(integration, project_root, command, ev, timeout_seconds=cfg.get("timeout", 60))
                lines.append(f'[[hooks.{native}]]')
                lines.append(f'matcher = {_toml_quote(str(cfg.get("matcher", "*")))}')
                lines.append('')
                lines.append(f'[[hooks.{native}.hooks]]')
                lines.append('type = "command"')
                lines.append(f'command = {_toml_quote(dispatcher_cmd)}')
                lines.append(f'timeout = {_native_timeout(integration, cfg.get("timeout", 60) + EVENT_TIMEOUT_BUFFER)}')
                lines.append('speckit_marker = true')
                lines.append('')
        # S5: only track when the merge wrote (skips on unreadable file).
        if _merge_toml_fragment(config_path, "\n".join(lines)):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    elif fmt == "toml-vibe":
        # Vibe owns its native TOML schema and its managed-entry boundaries.
        # Shared events deliberately supplies only dispatcher construction and
        # manifest handling, keeping this a narrow integration-specific seam.
        merge_vibe_hooks = getattr(integration, "merge_vibe_event_hooks", None)
        if not callable(merge_vibe_hooks):
            raise TypeError("toml-vibe integrations must implement merge_vibe_event_hooks")
        if merge_vibe_hooks(
            project_root,
            filtered,
            build_dispatcher_command=lambda command, event, target_os, timeout: _dispatcher_command(
                integration,
                project_root,
                command,
                event,
                target_os=target_os,
                timeout_seconds=timeout,
            ),
            native_timeout=lambda seconds: _native_timeout(integration, seconds),
            ensure_safe_destination=_ensure_safe_destination,
        ):
            rel = config_path.relative_to(project_root).as_posix()
            manifest.record_existing(rel)
            manifest.set_ownership(rel, "partial")
            created.append(config_path)

    elif fmt == "json-flat":
        # Cursor hooks.json custom merge. Flat command-string entries, one
        # per handler (#2), single resolved command string (#6/#16).
        cursor_hooks: dict[str, list[dict[str, Any]]] = {}
        for ev, handlers in filtered.items():
            native = canonical_to_native[ev]
            entries: list[dict[str, Any]] = []
            for cfg in handlers:
                command = cfg.get("command", "")
                dispatcher_cmd = _dispatcher_command(integration, project_root, command, ev, timeout_seconds=cfg.get("timeout", 60))
                entries.append(
                    {
                        "command": dispatcher_cmd,
                        "type": "command",
                        "timeout": _native_timeout(integration, cfg.get("timeout", 60) + EVENT_TIMEOUT_BUFFER),
                        "matcher": cfg.get("matcher", "*"),
                        _SPECKIT_MARKER: True,
                    }
                )
            cursor_hooks[native] = entries
        # #7: Cursor's .cursor/hooks.json schema requires top-level
        # "version": 1; ensure it (preserving a user's value if present).
        # S5: only track when the merge wrote (skips on JSONC/malformed).
        if _merge_json_fragment(config_path, cursor_hooks, version=1):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    elif fmt == "json-nested":
        # Claude/Qwen/Gemini/Devin/Tabnine nested config JSON merge.
        # Native schema is a single ``command`` string per hook (not
        # command+args), so each handler renders one complete dispatcher
        # invocation (#6). Gemini timeouts are converted to ms (#7).
        # Handlers are grouped by distinct matcher so each matcher gets its
        # own matcher-group (S3); previously all handlers were placed under
        # the first handler's matcher, so two extensions registering the same
        # event with different matchers both ran for the first matcher and
        # neither for the later.
        nested_hooks: dict[str, list[dict[str, Any]]] = {}
        for ev, handlers in filtered.items():
            native = canonical_to_native[ev]
            by_matcher: dict[str, list[dict[str, Any]]] = {}
            for cfg in handlers:
                matcher = cfg.get("matcher", "*")
                command = cfg.get("command", "")
                dispatcher_cmd = _dispatcher_command(integration, project_root, command, ev, timeout_seconds=cfg.get("timeout", 60))
                by_matcher.setdefault(matcher, []).append(
                    {
                        "type": "command",
                        "command": dispatcher_cmd,
                        "timeout": _native_timeout(integration, cfg.get("timeout", 60) + EVENT_TIMEOUT_BUFFER),
                        _SPECKIT_MARKER: True,
                    }
                )
            nested_hooks[native] = [
                {"matcher": matcher, "hooks": inner}
                for matcher, inner in by_matcher.items()
            ]
        # S5: only track when the merge wrote (skips on JSONC/malformed).
        if _merge_json_fragment(config_path, nested_hooks):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    elif fmt == "json-root-nested":
        # Devin hooks.v1.json: a root event map ({"PreToolUse": [...]}) with
        # no top-level "hooks" wrapper (U2). Same matcher-grouping and single
        # command string as json-nested, but written to the root.
        root_hooks: dict[str, list[dict[str, Any]]] = {}
        for ev, handlers in filtered.items():
            native = canonical_to_native[ev]
            by_matcher: dict[str, list[dict[str, Any]]] = {}
            for cfg in handlers:
                matcher = cfg.get("matcher", "*")
                command = cfg.get("command", "")
                dispatcher_cmd = _dispatcher_command(integration, project_root, command, ev, timeout_seconds=cfg.get("timeout", 60))
                by_matcher.setdefault(matcher, []).append(
                    {
                        "type": "command",
                        "command": dispatcher_cmd,
                        "timeout": _native_timeout(integration, cfg.get("timeout", 60) + EVENT_TIMEOUT_BUFFER),
                        _SPECKIT_MARKER: True,
                    }
                )
            root_hooks[native] = [
                {"matcher": matcher, "hooks": inner}
                for matcher, inner in by_matcher.items()
            ]
        if _merge_json_root(config_path, root_hooks):
            rel = str(config_path.relative_to(project_root))
            manifest.record_existing(rel, ownership="partial")
            created.append(config_path)

    return created


def _remove_native_event_hooks(
    integration: IntegrationBase,
    project_root: Path,
    manifest: IntegrationManifest,
) -> None:
    """Remove Specify-authored hooks from *this* integration's native config.

    Used both by full teardown and by the empty-resolved-map install path (#3).
    Does NOT touch the shared dispatcher (another integration may still
    reference it — #10).
    """
    fmt = getattr(integration, "events_format", None)
    config_file = getattr(integration, "events_config_file", None)
    if not config_file:
        return
    config_path = project_root / config_file
    if not config_path.exists():
        return
    _ensure_safe_destination(config_path)
    if fmt == "copilot-json":
        _remove_copilot_entries(config_path)
    elif fmt == "toml":
        _remove_toml_entries(config_path)
    elif fmt == "toml-vibe":
        remove_vibe_hooks = getattr(integration, "remove_vibe_event_hooks", None)
        if not callable(remove_vibe_hooks):
            raise TypeError("toml-vibe integrations must implement remove_vibe_event_hooks")
        remove_vibe_hooks(
            project_root,
            ensure_safe_destination=_ensure_safe_destination,
        )
    elif fmt in ("json-nested", "json-flat"):
        _remove_json_entries(config_path)
    elif fmt == "json-root-nested":
        _remove_json_root_entries(config_path)
    elif fmt == "ts-plugin":
        _remove_opencode_entries(config_path)
    # Always drop this integration's manifest claim on the native config,
    # whether the file was deleted or retained with user content (S9). If we
    # kept a retained file tracked, teardown()'s manifest.uninstall(force=True)
    # would delete the entire user-owned settings file. After cleanup the file
    # is either gone or contains only user content, so this integration must
    # no longer claim it for teardown purposes.
    manifest.remove(config_file)


def _other_event_integrations_reference_dispatcher(
    project_root: Path, excluding_key: str
) -> bool:
    """Return True if another installed event-capable integration still
    references the shared ``.specify/events.py`` dispatcher (#10).

    Inspects each installed integration's manifest (excluding *excluding_key*)
    for the dispatcher path so uninstalling one multi-install event-capable
    integration doesn't delete the dispatcher the others still rely on.
    """
    from ..integrations._helpers import _read_integration_json
    from ..integrations.manifest import IntegrationManifest
    from ..integration_state import installed_integration_keys

    state = _read_integration_json(project_root)
    for key in installed_integration_keys(state):
        if key == excluding_key:
            continue
        try:
            manifest = IntegrationManifest.load(key, project_root)
        except Exception:
            continue
        if EVENTS_DISPATCHER_REL in manifest.files:
            return True
    return False


def _cleanup_shared_dispatcher(
    integration: IntegrationBase, project_root: Path, manifest: IntegrationManifest,
    *,
    force: bool = False,
) -> None:
    """Release this integration's claim; delete only its last managed copy."""
    from ..integrations.manifest import IntegrationManifest

    dispatcher_rel = EVENTS_DISPATCHER_REL
    owner = manifest
    # Upgrades emit into a fresh manifest before replacing the installed one.
    # Only this integration's prior manifest can supply its missing claim.
    if dispatcher_rel not in owner.files:
        try:
            owner = IntegrationManifest.load(integration.key, project_root)
        except FileNotFoundError:
            owner = manifest
        except (OSError, ValueError) as exc:
            logger.warning(
                "Could not read prior dispatcher manifest for '%s'; preserving %s: %s",
                integration.key, project_root / dispatcher_rel, exc,
            )
            return
    expected_hash = owner.files.get(dispatcher_rel)
    recovered = owner.is_recovered(dispatcher_rel)
    partial = owner.ownership_modes.get(dispatcher_rel) == "partial"

    # Release even retained claims so manifest-only teardown cannot delete a
    # user-owned copy or a dispatcher still used by another integration.
    if dispatcher_rel in manifest.files:
        manifest.remove(dispatcher_rel)
    if not expected_hash or recovered or partial:
        return
    if _other_event_integrations_reference_dispatcher(project_root, integration.key):
        return
    dispatcher_path = project_root / dispatcher_rel
    if dispatcher_path.exists():
        _ensure_safe_destination(dispatcher_path)
        if not force:
            try:
                content = dispatcher_path.read_bytes()
            except OSError as exc:
                logger.warning("Preserving unreadable dispatcher %s: %s", dispatcher_path, exc)
                return
            # Another integration may have regenerated the shared file since
            # this manifest recorded it. Accept only exact generated LF/CRLF.
            matches = hashlib.sha256(content).hexdigest() == expected_hash or content in (
                _EVENTS_DISPATCHER_TEMPLATE.encode("utf-8"),
                _EVENTS_DISPATCHER_TEMPLATE.replace("\n", "\r\n").encode("utf-8"),
            )
            if not matches:
                logger.warning("Preserving modified dispatcher: %s", dispatcher_path)
                return
        _unlink_file(dispatcher_path, missing_ok=True)


def remove_integration_events(
    integration: IntegrationBase, project_root: Path, manifest: IntegrationManifest,
    *,
    force: bool = False,
) -> None:
    """Remove Specify-authored event entries from native config.

    The shared dispatcher is deleted only if this integration owns it and no
    other installed integration references it. Modified copies require force;
    unowned or recovered copies are always retained.
    """
    _remove_native_event_hooks(integration, project_root, manifest)
    _cleanup_shared_dispatcher(integration, project_root, manifest, force=force)

    # Clean up opencode TS plugin (owned solely by the opencode integration).
    if integration.key == "opencode":
        plugin_rel = ".opencode/plugin/speckit-events.ts"
        if plugin_rel in manifest.files:
            plugin_path = project_root / plugin_rel
            if plugin_path.exists():
                _ensure_safe_destination(plugin_path)
                _unlink_file(plugin_path, missing_ok=True)
            manifest.remove(plugin_rel)


def events_stale_exclusions(integration_key: str) -> set[str]:
    """Return project-relative paths to protect from stale cleanup."""
    from ..integrations import get_integration
    integration = get_integration(integration_key)
    if not integration:
        return set()
    exclusions = set()
    config_file = getattr(integration, "events_config_file", None)
    if config_file:
        exclusions.add(config_file)
    if integration_key == "opencode":
        exclusions.add(".opencode/plugin/speckit-events.ts")
    # C3: the shared dispatcher is written into every event-capable
    # integration's manifest but is reference-counted across them. An upgrade
    # with --events false omits events.py from the new manifest, so the generic
    # stale pass would delete it without the refcount check, breaking any other
    # installed event-capable integration. Protect it here; its deletion is
    # left to remove_integration_events(), which checks the refcount.
    exclusions.add(EVENTS_DISPATCHER_REL)
    return exclusions


class EventRefreshError(RuntimeError):
    """Raised when refreshing one or more integrations' event config failed.

    Aggregates per-integration failures so a lifecycle command
    (extension add/remove/enable/disable) can surface that an extension was
    not fully deactivated — a stale native hook may still be active (R3).
    """

    def __init__(self, failures: list[tuple[str, str]]) -> None:
        self.failures = failures
        details = "; ".join(f"{key}: {detail}" for key, detail in failures)
        super().__init__(
            f"event refresh failed for {len(failures)} integration(s): {details}"
        )


def refresh_integration_events(project_root: Path) -> None:
    """Re-resolve and re-emit native event config for every installed
    event-capable integration (#1).

    Called after extension state changes (install/uninstall/enable/disable)
    so that extension-declared events are regenerated in each installed
    integration's native config — otherwise the documented install-after-
    ``specify init`` flow is inert and disabled/removed extension events stay
    active. Each integration is refreshed independently; a failure for one
    is logged and accumulated but does not abort the others. If any
    integration failed, :class:`EventRefreshError` is raised at the end so
    the lifecycle command can't claim the extension was fully deactivated
    while a stale native hook may still be active (R3).
    """
    from ..integrations.installer import IntegrationInstallError, project_integrations

    try:
        with project_integrations(project_root):
            _refresh_loaded_integration_events(project_root)
    except (IntegrationInstallError, OSError) as exc:
        raise EventRefreshError([("installed adapters", str(exc))]) from exc


def _refresh_loaded_integration_events(project_root: Path) -> None:
    """Refresh against the pinned project registry."""
    from ..integrations import get_integration
    from ..integrations._helpers import _read_integration_json, _resolve_integration_options
    from ..integrations.manifest import IntegrationManifest
    from ..integration_state import installed_integration_keys, try_read_integration_json
    from .._init_options import load_init_options

    if load_init_options(project_root).get("ai") == "generic":
        state, error = try_read_integration_json(project_root)
        if error is not None:
            detail = (
                f"unsupported schema {error.schema}"
                if error.kind == "schema_too_new"
                else f"{error.kind}: {error.detail}"
            )
            raise EventRefreshError([(".specify/integration.json", detail)])
        state = state or {}
    else:
        state = _read_integration_json(project_root)
    failures: list[tuple[str, str]] = []
    for key in installed_integration_keys(state):
        integration = get_integration(key)
        if integration is None or not integration.supports_events():
            continue
        try:
            manifest = IntegrationManifest.load(key, project_root)
        except Exception as exc:
            logger.warning("Could not load manifest for '%s'; skipping event refresh: %s", key, exc)
            failures.append((key, f"manifest load: {exc}"))
            continue
        try:
            # C12: resolve first, then call install_integration_events once.
            # The previous flow ran _remove_native_event_hooks *before*
            # resolution, so any later failure (invalid destination, write
            # error, formatter error) destroyed the working native config
            # before the new one was written. install_integration_events
            # already removes stale Specify-marked entries and handles an
            # empty map (stripping prior hooks), so the destructive pre-step
            # is both unsafe and redundant.
            # S7: resolve this integration's persisted parsed_options so a
            # stored --events false is honored across extension lifecycle
            # changes; passing None would re-enable events the user disabled.
            _, parsed_options = _resolve_integration_options(integration, state, key, None)
            events_map = resolve_events(
                key, integration.config, project_root, parsed_options
            )
            # install_integration_events handles both the populated case
            # (writes new config, stripping stale owned entries) and the empty
            # case (strips prior hooks for --events false / disabled override).
            written = install_integration_events(integration, project_root, manifest, events_map)
            manifest.save()
            from ..integrations.installer import update_event_recovery_ownership

            touched = {path.relative_to(project_root).as_posix() for path in written}
            config = getattr(integration, "events_config_file", None)
            if config and config in manifest.files:
                touched.add(config)
            update_event_recovery_ownership(project_root, key, manifest, touched)
        except Exception as exc:
            logger.warning("Failed to refresh events for '%s': %s", key, exc)
            failures.append((key, str(exc)))

    if failures:
        raise EventRefreshError(failures)


# -- Manifest validation ---------------------------------------------------

def validate_events(data: dict[str, Any]) -> None:
    """Validate ``events`` field in extension manifest data."""
    from ..extensions import ValidationError

    events = data.get("events")
    if "events" in data and not isinstance(events, dict):
        raise ValidationError("Invalid events: expected a mapping")
    if events:
        for event_name, event_config in events.items():
            if not isinstance(event_config, dict):
                raise ValidationError(
                    f"Invalid event '{event_name}': expected a mapping"
                )
            command = event_config.get("command")
            # #17: command must be a non-empty string. A truthy non-string
            # (e.g. command: [foo]) would pass a bare truthiness check and
            # later render into invalid native configuration.
            if not isinstance(command, str) or not command.strip():
                raise ValidationError(
                    f"Event '{event_name}' missing required 'command' string"
                )
            if event_name not in CANONICAL_EVENTS:
                raise ValidationError(
                    f"Unknown event '{event_name}': "
                    f"must be one of {sorted(CANONICAL_EVENTS)}"
                )
            # C10: matcher must be a string (or absent). A non-string matcher
            # such as `matcher: []` would later crash by_matcher.setdefault.
            matcher = event_config.get("matcher")
            if "matcher" in event_config and not isinstance(matcher, str):
                raise ValidationError(
                    f"Event '{event_name}' has invalid 'matcher': must be a string"
                )
            timeout = event_config.get("timeout")
            if "timeout" in event_config:
                if not isinstance(timeout, int) or isinstance(timeout, bool) or timeout <= 0:
                    raise ValidationError(
                        f"Event '{event_name}' has invalid 'timeout': must be a positive integer"
                    )


def has_events(data: dict[str, Any]) -> bool:
    """Return True if ``events`` is present and non-empty."""
    return bool(data.get("events"))


# -- Helper merging functions ----------------------------------------------

def _toml_quote(value: str) -> str:
    """Render *value* as a TOML basic string via the shared escaper."""
    from .._toml_string import escape_toml_basic
    return escape_toml_basic(value)


def _build_opencode_plugin(
    filtered_events: ResolvedEvents,
    canonical_to_native: dict[str, str],
) -> str:
    """Render the opencode TS plugin for the resolved event set.

    Each canonical event may carry multiple handlers (#2); all handlers for a
    native event are invoked from one generated function. The dispatcher and
    interpreter are resolved per-project at plugin load from the ``directory``
    OpenCode passes (C8); the dispatcher is launched with ``execFileSync`` and
    an argv array (C9). Both the ``input`` and ``output`` callback arguments
    are forwarded to ``runEvent`` (C7) so pre_tool_use can inspect tool
    arguments and post_tool_use can inspect the result.

    Context-injection natives get dedicated hook bodies: for
    ``experimental.chat.system.transform`` the handlers' concatenated stdout
    is pushed into ``output.system`` (system-prompt injection, re-applied per
    LLM request so the context survives compaction); for ``chat.message`` it
    is pushed as a synthetic text part on the user message (C11). Other
    natives keep their side-effect behavior (tool.execute.* args mutation;
    session.* lifecycle events via the generic ``event`` hook).
    """
    event_entries: list[str] = []
    plugin_returns: list[str] = []
    event_handlers: list[str] = []

    for ev, handlers in filtered_events.items():
        native = canonical_to_native[ev]
        # S1: serialize every interpolated value as a JSON string literal so a
        # quote/backslash/backtick in a command or matcher can't break the
        # generated TypeScript or inject code. json.dumps produces a valid
        # TS/JS string literal (double-quoted, fully escaped).
        ev_lit = json.dumps(ev)
        native_lit = json.dumps(native)

        is_injection = native in ("experimental.chat.system.transform", "chat.message")

        # Build the body: one runEvent() call per handler wrapped in try/catch,
        # forwarding both input and output (C7). An optional tool-name matcher
        # guard applies to tool.execute.* hooks. All handlers execute before
        # any aggregate error is thrown. Injection hooks additionally collect
        # each handler's stdout and return the concatenation.
        body_lines: list[str] = ["    const errors: string[] = [];"]
        if is_injection:
            body_lines.append("    const contexts: string[] = [];")
        for cfg in handlers:
            command = str(cfg.get("command", ""))
            command_lit = json.dumps(command)
            matcher = cfg.get("matcher", "*")
            # S3: thread the per-handler timeout (seconds) to runEvent so the
            # execFileSync cap and dispatcher arg match the configuration
            # instead of a fixed 60000ms / 120s.
            try:
                timeout_sec = int(cfg.get("timeout", 60))
            except (TypeError, ValueError):
                timeout_sec = 60
            if native.startswith("tool.execute."):
                if matcher and matcher != "*":
                    tools = [t.strip().strip('"') for t in matcher.split("|")]
                    checks = " || ".join(
                        f"input.tool === {json.dumps(t.lower())}" for t in tools
                    )
                    body_lines.append(
                        f"    try {{ if ({checks}) {{ runEvent({command_lit}, {ev_lit}, input, output, {timeout_sec}); }} }} catch (e) {{ errors.push((e as Error).message); }}"
                    )
                else:
                    body_lines.append(
                        f"    try {{ runEvent({command_lit}, {ev_lit}, input, output, {timeout_sec}); }} catch (e) {{ errors.push((e as Error).message); }}"
                    )
            elif is_injection:
                body_lines.append(
                    f"    try {{ const ctx = runEvent({command_lit}, {ev_lit}, input, output, {timeout_sec}); if (ctx) contexts.push(ctx); }} catch (e) {{ errors.push((e as Error).message); }}"
                )
            else:
                body_lines.append(
                    f"    try {{ runEvent({command_lit}, {ev_lit}, input, output, {timeout_sec}); }} catch (e) {{ errors.push((e as Error).message); }}"
                )
        body_lines.append("    if (errors.length > 0) { throw new Error(errors.join('; ')); }")

        if native.startswith("tool.execute."):
            ts_hook = native
            event_entries.append(
                f"function _{ev}(input: any, output: any) {{\n"
                + "\n".join(body_lines) + "\n"
                "  }"
            )
            plugin_returns.append(
                f"    {json.dumps(ts_hook)}: async (input: any, output: any) => {{\n"
                f"      _{ev}(input, output);\n"
                f"    }},"
            )
        elif native == "experimental.chat.system.transform":
            body_lines.append('    return contexts.join("\\n\\n");')
            event_entries.append(
                f"function _{ev}(input: any, output: any): string {{\n"
                + "\n".join(body_lines) + "\n"
                "  }"
            )
            # OpenCode fires experimental.chat.system.transform for non-session
            # operations (e.g. agent generation) with no sessionID. Guard so
            # canonical session_start handlers only run when a session is
            # present, preventing their output from being injected into
            # internal prompts. Cache the handler output per sessionID so
            # non-idempotent handlers (setup, telemetry, file-mutating
            # scripts) execute once per session instead of on every LLM
            # request; the cache is evicted on session.deleted.
            plugin_returns.append(
                f"    {native_lit}: async (input: any, output: any) => {{\n"
                f"      if (!input.sessionID) return;\n"
                f"      let ctx = sessionStartCache.get(input.sessionID);\n"
                f"      if (ctx === undefined) {{\n"
                f"        ctx = _{ev}(input, output);\n"
                f"        sessionStartCache.set(input.sessionID, ctx ?? \"\");\n"
                f"      }}\n"
                f"      if (ctx) output.system.push(ctx);\n"
                f"    }},"
            )
        elif native == "chat.message":
            body_lines.append('    return contexts.join("\\n\\n");')
            event_entries.append(
                f"function _{ev}(input: any, output: any): string {{\n"
                + "\n".join(body_lines) + "\n"
                "  }"
            )
            # Part id must start with "prt" (opencode's Identifier brand): an
            # invalid id fails the user-part schema validation and crashes the
            # whole session (C12). Derive it from the last existing part so the
            # brand survives an opencode prefix change, falling back to "prt_"
            # when output.parts is empty.
            plugin_returns.append(
                f"    {native_lit}: async (input: any, output: any) => {{\n"
                f"      const ctx = _{ev}(input, output);\n"
                f"      if (!ctx) return;\n"
                f"      const base = output.parts[output.parts.length - 1]?.id ?? \"prt_\" + Date.now().toString(36) + Math.random().toString(36).slice(2, 10);\n"
                f"      output.parts.push({{ id: base + \".speckit\" + Math.random().toString(36).slice(2, 8), sessionID: input.sessionID, messageID: output.message.id, type: \"text\", text: ctx, synthetic: true }});\n"
                f"    }},"
            )
        else:
            event_entries.append(
                f"function _{ev}(input: any, output: any) {{\n"
                + "\n".join(body_lines) + "\n"
                "  }"
            )
            # Evict the sessionStartCache when the session is deleted so the
            # cache doesn't grow unbounded across sessions.
            eviction = ""
            if native == "session.deleted":
                eviction = "if (event.sessionID) sessionStartCache.delete(event.sessionID); "
            event_handlers.append(
                f"      if (event.type === {native_lit}) {{ {eviction}_{ev}(event, event); }}"
            )

    if event_handlers:
        plugin_returns.append(
            "    event: async ({ event }) => {\n"
            + "\n".join(event_handlers) + "\n"
            "    },"
        )

    return _TS_PLUGIN_TEMPLATE.format(
        buffer=EVENT_TIMEOUT_BUFFER,
        event_entries="\n\n".join(event_entries),
        plugin_returns="\n".join(plugin_returns),
    )


def _merge_opencode_plugin_ref(config_path: Path, ref: str) -> bool:
    """Merge the speckit-events plugin ref into opencode.json.

    Aborts with a warning (#23) when the file cannot be parsed (e.g. JSONC or
    malformed JSON) instead of resetting user configuration to ``{}``. Returns
    False when skipped so callers avoid tracking the untouched file (S5).
    """
    existing = _load_user_json(config_path)
    if existing is None:
        return False
    plugins = existing.get("plugin", [])
    if not isinstance(plugins, list):
        plugins = []
    if ref not in plugins:
        plugins.append(ref)
    existing["plugin"] = plugins
    _safe_write_json(config_path, existing)
    return True


def _remove_opencode_entries(config_path: Path) -> bool:
    """Remove the speckit-events plugin ref from opencode.json (#23).

    Returns True if the file was deleted (now empty of user content), False
    otherwise. Aborts without writing when the file cannot be parsed.
    """
    _ensure_safe_destination(config_path)
    existing = _load_user_json(config_path)
    if existing is None:
        return False
    plugins = existing.get("plugin", [])
    ref = "./.opencode/plugin/speckit-events.ts"
    # No Spec Kit plugin ref to strip: leave the user's file untouched.
    if not isinstance(plugins, list) or ref not in plugins:
        return False
    plugins = [p for p in plugins if p != ref]
    if plugins:
        existing["plugin"] = plugins
    else:
        existing.pop("plugin", None)
    if not existing:
        _unlink_file(config_path, missing_ok=True)
        return True
    _safe_write_json(config_path, existing)
    return False


def _merge_toml_fragment(dst: Path, fragment: str) -> bool:
    """Merge Specify-owned TOML entries into *dst*, regenerating the file.

    An unreadable or undecodable pre-existing file aborts the merge instead
    of discarding the user's bytes, mirroring ``_load_user_json`` (#22).
    Returns False when skipped so callers avoid tracking the untouched file
    (S5) — including when there is no fragment to add and no owned blocks to
    remove, so a no-op install doesn't rewrite (and, via text-mode newline
    translation, mangle the line endings of) an untouched pre-existing file
    (#4563).
    """
    _ensure_safe_destination(dst)
    existing = ""
    if dst.exists():
        try:
            existing = dst.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as exc:
            logger.warning(
                "Could not read %s (it may be unreadable or not UTF-8); "
                "skipping event-config merge to preserve user content.",
                dst,
            )
            logger.debug("Read error detail: %s", exc)
            return False
    stripped = re.sub(
        r'\[\[hooks\.\w+\]\]\n(?:(?!\[\[hooks\.\w+\]\]).)*?speckit_marker = true\n*',
        "",
        existing,
        flags=re.DOTALL,
    )
    if not fragment and stripped == existing:
        return False
    dst.parent.mkdir(parents=True, exist_ok=True)
    _write_text(dst, stripped.rstrip() + "\n\n" + fragment + "\n", encoding="utf-8")
    return True


def _remove_toml_entries(dst: Path) -> bool:
    """Remove Specify-marked TOML entries; delete the file if now empty (#14).

    Returns True if the file was deleted (no user content remained).

    Leaves the file untouched (no write) when there are no Specify-owned
    blocks to strip, so a no-op teardown/install doesn't rewrite (and, via
    text-mode newline translation, mangle the line endings of) an untouched
    pre-existing file (#4563).
    """
    if not dst.exists():
        return False
    # R3: validate the destination before reading/writing so a symlink swap of
    # the config after install can't make teardown overwrite a file outside
    # the project (the merge/write path already validates; teardown must too).
    _ensure_safe_destination(dst)
    try:
        existing = dst.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        # An unreadable or undecodable file is left untouched rather than
        # crashing teardown — it contains only user content as far as we can
        # tell, and the caller drops the manifest claim either way (S9).
        logger.warning(
            "Could not read %s (it may be unreadable or not UTF-8); "
            "skipping event-config cleanup to preserve user content.",
            dst,
        )
        logger.debug("Read error detail: %s", exc)
        return False
    cleaned = re.sub(
        r'\[\[hooks\.\w+\]\]\n(?:(?!\[\[hooks\.\w+\]\]).)*?speckit_marker = true\n*',
        "",
        existing,
        flags=re.DOTALL,
    )
    if cleaned == existing:
        return False
    # Stripping removed a Specify-owned block. If only whitespace/comments
    # remain, the file had no user content — delete it rather than leaving
    # an empty stub that confuses uninstall.
    stripped = "\n".join(
        line for line in cleaned.splitlines()
        if line.strip() and not line.strip().startswith("#")
    )
    if not stripped:
        _unlink_file(dst, missing_ok=True)
        return True
    _write_text(dst, cleaned, encoding="utf-8")
    return False


def _merge_copilot_json(dst: Path, new_hooks: dict[str, list]) -> bool:
    """Merge Specify-owned hooks into Copilot's dedicated hooks JSON (#8).

    A pre-existing user-authored ``.github/hooks/speckit.json`` is merged
    (owned entries replaced via markers) rather than overwritten, and a
    parse failure aborts instead of resetting user content (#22). Returns
    False when skipped so callers avoid tracking the untouched file (S5).
    """
    existing = _load_user_json(dst)
    if existing is None:
        return False
    if not isinstance(existing, dict):
        existing = {}
    existing.setdefault("version", 1)
    existing_hooks = existing.get("hooks", {})
    if not isinstance(existing_hooks, dict):
        existing_hooks = {}
    # #11: strip ALL Specify-marked entries from every event first.
    cleaned_hooks: dict[str, list] = {}
    for event, entries in existing_hooks.items():
        if not isinstance(entries, list):
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned_hooks[event] = kept_entries
    for event, entries in new_hooks.items():
        cleaned_hooks.setdefault(event, []).extend(entries)
    if cleaned_hooks:
        existing["hooks"] = cleaned_hooks
    else:
        existing.pop("hooks", None)
    _safe_write_json(dst, existing)
    return True


def _remove_copilot_entries(dst: Path) -> bool:
    """Remove Specify-owned hooks from Copilot's hooks JSON (#8, #14).

    Deletes the file when no user-authored hooks remain; otherwise keeps the
    file with user content. Aborts (no write) on parse failure (#22).
    """
    _ensure_safe_destination(dst)
    existing = _load_user_json(dst)
    if existing is None:
        return False
    if not isinstance(existing, dict):
        return False
    hooks = existing.get("hooks", {})
    # Nothing Specify-owned to strip: leave the user's file untouched.
    if not isinstance(hooks, dict) or not _has_marked_entry(hooks.values()):
        return False
    cleaned: dict[str, list] = {}
    for event, entries in hooks.items():
        if not isinstance(entries, list):
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned[event] = kept_entries
    if cleaned:
        existing["hooks"] = cleaned
    else:
        existing.pop("hooks", None)
    # Dedicated Spec-Kit file: delete when only the (Spec-Kit-invented)
    # ``version`` key would remain — no user content to preserve.
    user_keys = {k for k in existing if k != "version"}
    if not user_keys:
        _unlink_file(dst, missing_ok=True)
        return True
    _safe_write_json(dst, existing)
    return False


def _merge_json_fragment(dst: Path, new_hooks: dict, *, version: int | None = None) -> bool:
    """Merge Specify-authored hook entries into a native JSON config.

    Idempotent: removes ALL prior Specify-marked entries from every event in
    the existing config first (#11), so an override that drops an event (e.g.
    ``pre_tool_use`` → ``stop``) doesn't leave stale marked entries behind.
    Marker detection recurses into nested ``hooks`` arrays (#9) so a
    matcher-group containing Specify-owned inner hooks is recognized and
    replaced rather than duplicated on every upgrade.

    Aborts with a warning (no write) when the existing file cannot be parsed
    (#22) — e.g. JSONC with comments — instead of resetting user content to
    ``{}``. Returns False when the merge was skipped so callers avoid tracking
    the untouched file (S5: otherwise manifest.uninstall() later deletes the
    user's JSONC/malformed file).

    When *version* is given, the top-level ``version`` field is ensured
    (preserving a user's value if present) so formats that require it — e.g.
    Cursor's ``.cursor/hooks.json`` schema (``version: 1``) — stay valid on a
    freshly generated file (#7).
    """
    existing = _load_user_json(dst)
    if existing is None:
        return False
    if not isinstance(existing, dict):
        existing = {}

    if version is not None:
        existing.setdefault("version", version)

    hooks_key = "hooks"
    existing_hooks = existing.get(hooks_key, {})
    if not isinstance(existing_hooks, dict):
        existing_hooks = {}

    # #11: strip ALL Specify-marked entries from every event first.
    cleaned_hooks: dict[str, list] = {}
    for event, entries in existing_hooks.items():
        if not isinstance(entries, list):
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned_hooks[event] = kept_entries

    # Then add the newly resolved set.
    for event, entries in new_hooks.items():
        cleaned_hooks.setdefault(event, []).extend(entries)

    if cleaned_hooks:
        existing[hooks_key] = cleaned_hooks
    else:
        existing.pop(hooks_key, None)
    _safe_write_json(dst, existing)
    return True


def _merge_json_root(dst: Path, new_hooks: dict) -> bool:
    """Merge Specify-authored hooks into a root-nested JSON config (Devin U2).

    Devin's ``.devin/hooks.v1.json`` is a root event map
    (``{"PreToolUse": [...]}``) with no ``hooks`` wrapper, so the event keys
    are top-level. Same idempotent strip-all-marked-then-add semantics and
    JSONC-abort behavior as ``_merge_json_fragment``.
    """
    existing = _load_user_json(dst)
    if existing is None:
        return False
    if not isinstance(existing, dict):
        existing = {}

    # #11: strip ALL Specify-marked entries from every root event first.
    cleaned: dict[str, list] = {}
    for event, entries in existing.items():
        if not isinstance(entries, list):
            # Preserve non-list user fields at the root (Devin has none, but
            # be defensive against a mixed user file).
            cleaned[event] = entries  # type: ignore[assignment]
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned[event] = kept_entries

    # Then add the newly resolved set (list values only).
    for event, entries in new_hooks.items():
        cleaned.setdefault(event, []).extend(entries)

    if cleaned:
        existing = cleaned
    else:
        existing = {}
    if not existing:
        _unlink_file(dst, missing_ok=True)
        return True
    _safe_write_json(dst, existing)
    return True


def _remove_json_root_entries(dst: Path) -> bool:
    """Remove Specify-authored entries from a root-nested JSON config (Devin U2).

    Deletes the file when no user content remains (C5/#14 mirror).
    """
    _ensure_safe_destination(dst)
    existing = _load_user_json(dst)
    if existing is None:
        return False
    # Nothing Specify-owned to strip: leave the user's file untouched.
    if not isinstance(existing, dict) or not _has_marked_entry(existing.values()):
        return False
    cleaned: dict[str, Any] = {}
    for event, entries in existing.items():
        if not isinstance(entries, list):
            cleaned[event] = entries
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned[event] = kept_entries
    if not cleaned:
        _unlink_file(dst, missing_ok=True)
        return True
    _safe_write_json(dst, cleaned)
    return False


def _drop_marked_entries(entries: list) -> list:
    """Return *entries* with Specify-marked hooks removed, preserving user hooks.

    Handles both flat entries (marker on the entry itself) and nested entries
    (marker on inner ``hooks`` elements). A nested matcher-group whose inner
    hooks are all Specify-owned is dropped; one with surviving user inner
    hooks is kept with only the user hooks retained (#9).
    """
    kept: list = []
    for entry in entries:
        if not isinstance(entry, dict):
            kept.append(entry)
            continue
        inner = entry.get("hooks")
        if isinstance(inner, list):
            kept_inner = [h for h in inner if not _has_marker(h)]
            if kept_inner:
                entry["hooks"] = kept_inner
                kept.append(entry)
            # else: outer group was entirely Specify-owned → drop
        elif _has_marker(entry):
            pass  # flat Specify-owned entry → drop
        else:
            kept.append(entry)
    return kept


def _load_user_json(path: Path) -> dict | None:
    """Load a user-owned JSON file, aborting (None) on read/parse failure (#22/#23).

    Returns the parsed dict, or ``None`` when the file is missing or cannot be
    read or parsed (e.g. JSONC with comments, a temporarily malformed JSON
    document, or an unreadable path). Callers must skip the merge rather than
    resetting user content to ``{}``.
    """
    if not path.exists():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError, ValueError) as exc:
        logger.warning(
            "Could not read or parse %s (it may be unreadable, contain JSONC "
            "comments, or be malformed); "
            "skipping event-config merge to preserve user content.",
            path,
        )
        logger.debug("Read/parse error detail: %s", exc)
        return None
    if not isinstance(data, dict):
        logger.warning("%s is not a JSON object; skipping event-config merge.", path)
        return None
    return data


def _safe_write_json(dst: Path, data: dict) -> None:
    """Write *data* as JSON to *dst* after validating the destination (#12)."""
    _ensure_safe_destination(dst)
    dst.parent.mkdir(parents=True, exist_ok=True)
    # A lone surrogate (\ud800) can't be UTF-8 encoded; write it back as its JSON escape.
    _write_text(
        dst,
        json.dumps(data, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
        errors="backslashreplace",
    )


def _ensure_safe_destination(dst: Path) -> None:
    """Validate a write target is a regular path inside the project (#12).

    Walks each path component and rejects symlinks (which could escape the
    project — e.g. a symlinked ``.claude`` or ``.specify`` directory pointing
    outside the repo would redirect writes to external files). Then validates
    lexical containment so ``..`` traversal is also rejected.
    """
    from ..agents import CommandRegistrar

    # Walk each component so a symlinked ancestor (e.g. ``.claude`` → outside)
    # cannot be silently followed. Mirrors IntegrationManifest.record_existing.
    walked = dst.anchor and Path(dst.anchor) or Path("/")
    for part in dst.relative_to(dst.anchor).parts if dst.anchor else dst.parts:
        walked = walked / part
        if walked.is_symlink():
            raise ValueError(
                f"Refusing to write event config through a symlink: {walked}"
            )

    # Containment check against the nearest existing ancestor directory.
    base = dst.parent
    while not base.exists() and base != base.parent:
        base = base.parent
    CommandRegistrar._ensure_inside(dst, base)


def _remove_json_entries(dst: Path) -> bool:
    """Remove Specify-authored entries; delete the file if now empty (#14).

    Returns True if the file was deleted (Spec Kit created it and no user
    content remains), False otherwise.
    """
    _ensure_safe_destination(dst)
    existing = _load_user_json(dst)
    if existing is None:
        return False
    hooks = existing.get("hooks", {})
    # Nothing Specify-owned to strip: leave the user's file untouched, so a
    # no-op event refresh neither reformats nor deletes it (the JSON
    # counterpart of the TOML guard added for #4563).
    if not isinstance(hooks, dict) or not _has_marked_entry(hooks.values()):
        return False
    cleaned: dict[str, list] = {}
    for event, entries in hooks.items():
        if not isinstance(entries, list):
            continue
        kept_entries = _drop_marked_entries(entries)
        if kept_entries:
            cleaned[event] = kept_entries
    if cleaned:
        existing["hooks"] = cleaned
    else:
        existing.pop("hooks", None)
    # #14/C5: if the config is now empty of user content, delete the file
    # rather than leaving a stub that confuses manifest.uninstall(). A
    # Spec-Kit-created Cursor file retains {"version": 1} after all owned
    # hooks are removed (we added the version field); treat the version-only
    # case as empty too, mirroring _remove_copilot_entries, so clean teardown
    # doesn't leave a generated stub behind.
    user_keys = {k for k in existing if k != "version"}
    if not user_keys:
        _unlink_file(dst, missing_ok=True)
        return True
    _safe_write_json(dst, existing)
    return False


def _has_marker(entry: Any) -> bool:
    """Return True if *entry* (or any nested inner hook) is Specify-marked (#9).

    Flat entries carry the marker directly; nested matcher-groups carry it on
    their inner ``hooks`` elements, so detection recurses one level to
    recognize groups that are (wholly or partly) Specify-owned.
    """
    if not isinstance(entry, dict):
        return False
    if entry.get(_SPECKIT_MARKER, False) is True:
        return True
    inner = entry.get("hooks")
    if isinstance(inner, list):
        return any(_has_marker(h) for h in inner)
    return False


def _has_marked_entry(groups: Iterable[Any]) -> bool:
    """Return True if any list among *groups* holds a Specify-marked entry."""
    return any(
        _has_marker(entry)
        for entries in groups
        if isinstance(entries, list)
        for entry in entries
    )


def register(app: typer.Typer) -> None:
    """Attach the event command group to the root application."""
    from . import command_run  # noqa: F401 -- registers handler

    app.add_typer(event_app, name="event")


===== ARQUIVO: src/specify_cli/events/command_run.py =====
"""CLI adapter for ``specify event run``."""

from __future__ import annotations

from pathlib import Path
import sys

import typer

from . import event_app


@event_app.command("run")
def event_run(
    command_name: str = typer.Argument(..., help="Name of the command to execute"),
    event_name: str = typer.Argument(..., help="Canonical event name (e.g., session_start)"),
    timeout: int = typer.Argument(
        120, help="Per-handler timeout in seconds (passed through from the native hook config)"
    ),
):
    """Resolve and run an event-driven command script with stdin payload."""
    from . import resolve_and_run_event_command

    # Read payload from stdin if available (capped at 1 MiB to prevent DoS).
    MAX_STDIN_BYTES = 1 * 1024 * 1024
    if not sys.stdin.isatty():
        # Read from the underlying binary buffer so the cap counts encoded
        # bytes, not decoded characters — `sys.stdin.read()` on a text stream
        # counts Unicode characters, which lets multibyte payloads (e.g. a
        # few hundred thousand emoji) exceed 1 MiB on the wire while still
        # passing the length check. Reading one byte past the cap tells us
        # whether more data was waiting beyond it.
        raw = sys.stdin.buffer.read(MAX_STDIN_BYTES + 1)
        if len(raw) > MAX_STDIN_BYTES:
            typer.echo(
                "stdin payload exceeds 1 MiB limit; "
                "truncate or pipe a smaller payload",
                err=True,
            )
            raise typer.Exit(code=1)
        try:
            payload = raw.decode("utf-8")
        except UnicodeDecodeError:
            typer.echo("stdin payload must be valid UTF-8", err=True)
            raise typer.Exit(code=1) from None
    else:
        payload = "{}"

    # Run the event command
    project_root = Path.cwd()  # The agent runs events from project root
    from .._project import (
        ProjectResolutionError,
        preflight_project_policy,
        render_project_error,
    )

    try:
        preflight_project_policy(project_root)
    except ProjectResolutionError as exc:
        render_project_error(exc)
    exit_code = resolve_and_run_event_command(
        command_name, event_name, payload, project_root, timeout=timeout
    )
    raise typer.Exit(code=exit_code)


===== ARQUIVO: .github/workflows/add-community-bundle.lock.yml =====
# gh-aw-metadata: {"schema_version":"v4","frontmatter_hash":"0da214f83380ab4eb1f21ef8b36b78a02634c7a8ceb94c0421d168d1117f12c1","body_hash":"9b34fa6e2982c9ef1efaa5697d9681a06066916bff690758c9c10e44dc9776e0","compiler_version":"v0.88.7","strict":true,"agent_id":"copilot","engine_versions":{"copilot":"1.0.80"}}
# gh-aw-manifest: {"version":1,"secrets":["COPILOT_GITHUB_TOKEN","GH_AW_CI_TRIGGER_TOKEN","GH_AW_DEFAULT_OTLP_HEADERS","GH_AW_GITHUB_MCP_SERVER_TOKEN","GH_AW_GITHUB_TOKEN","GITHUB_TOKEN"],"actions":[{"repo":"actions/cache/restore","sha":"55cc8345863c7cc4c66a329aec7e433d2d1c52a9","version":"v6.1.0"},{"repo":"actions/cache/save","sha":"55cc8345863c7cc4c66a329aec7e433d2d1c52a9","version":"v6.1.0"},{"repo":"actions/checkout","sha":"3d3c42e5aac5ba805825da76410c181273ba90b1","version":"v7.0.1"},{"repo":"actions/download-artifact","sha":"3e5f45b2cfb9172054b4087a40e8e0b5a5461e7c","version":"v8.0.1"},{"repo":"actions/github-script","sha":"3a2844b7e9c422d3c10d287c895573f7108da1b3","version":"v9.0.0"},{"repo":"actions/setup-node","sha":"820762786026740c76f36085b0efc47a31fe5020","version":"v7.0.0"},{"repo":"actions/upload-artifact","sha":"043fb46d1a93c77aae656e7c1c64a875d1fc6a0a","version":"v7.0.1"},{"repo":"github/gh-aw-actions/setup","sha":"5e508589e03a7757a7e05b26e834292f5445bfb6","version":"v0.88.7"}],"containers":[{"image":"ghcr.io/github/gh-aw-firewall/agent:0.28.14","digest":"sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98","pinned_image":"ghcr.io/github/gh-aw-firewall/agent:0.28.14@sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98"},{"image":"ghcr.io/github/gh-aw-firewall/api-proxy:0.28.14","digest":"sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5","pinned_image":"ghcr.io/github/gh-aw-firewall/api-proxy:0.28.14@sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5"},{"image":"ghcr.io/github/gh-aw-firewall/squid:0.28.14","digest":"sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5","pinned_image":"ghcr.io/github/gh-aw-firewall/squid:0.28.14@sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5"},{"image":"ghcr.io/github/gh-aw-mcpg:v0.4.18","digest":"sha256:85b940556a8faa4e1fdbef124bfd75f2c4ebd855a10b88a1c3b6f3e97f6f1a53","pinned_image":"ghcr.io/github/gh-aw-mcpg:v0.4.18@sha256:85b940556a8faa4e1fdbef124bfd75f2c4ebd855a10b88a1c3b6f3e97f6f1a53"},{"image":"ghcr.io/github/gh-aw-node","digest":"sha256:0daa8971fa4732b647150cb6524a6b0804b68d5d24f6f58b5dd1af23bd63fb23","pinned_image":"ghcr.io/github/gh-aw-node@sha256:0daa8971fa4732b647150cb6524a6b0804b68d5d24f6f58b5dd1af23bd63fb23"},{"image":"ghcr.io/github/github-mcp-server:v1.11.0","digest":"sha256:fbec75de11c255213fa08d80fb166abe73d851fff631c51c0079872967720699","pinned_image":"ghcr.io/github/github-mcp-server:v1.11.0@sha256:fbec75de11c255213fa08d80fb166abe73d851fff631c51c0079872967720699"}],"mcp_servers":[{"name":"github","tools":["get_commit","get_file_contents","get_latest_release","get_release_by_tag","get_tag","issue_read","list_branches","list_commits","list_issue_types","list_issues","list_releases","list_starred_repositories","list_tags","search_code","search_issues","search_repositories"]},{"name":"safeoutputs","tools":["add_comment","add_labels","create_pull_request","missing_data","missing_tool","noop","remove_labels"]}]}
# This file was automatically generated by gh-aw (v0.88.7). DO NOT EDIT. To debug this workflow, load the skill at https://github.com/github/gh-aw/blob/main/debug.md
#
#    ___                   _   _
#   / _ \                 | | (_)
#  | |_| | __ _  ___ _ __ | |_ _  ___
#  |  _  |/ _` |/ _ \ '_ \| __| |/ __|
#  | | | | (_| |  __/ | | | |_| | (__
#  \_| |_/\__, |\___|_| |_|\__|_|\___|
#          __/ |
#  _    _ |___/
# | |  | |                / _| |
# | |  | | ___ _ __ _  __| |_| | _____      ____
# | |/\| |/ _ \ '__| |/ /|  _| |/ _ \ \ /\ / / ___|
# \  /\  / (_) | | | | ( | | | | (_) \ V  V /\__ \
#  \/  \/ \___/|_| |_|\_\|_| |_|\___/ \_/\_/ |___/
#
#
# To update this file, edit the corresponding .md file and run:
#   gh aw compile
# Not all edits will cause changes to this file.
#
# For more information: https://github.github.com/gh-aw/introduction/overview/
#
# Process community bundle submission issues - validate, add to catalog, and open a PR for maintainer review
#
# Secrets used:
#   - COPILOT_GITHUB_TOKEN
#   - GH_AW_CI_TRIGGER_TOKEN
#   - GH_AW_DEFAULT_OTLP_HEADERS
#   - GH_AW_GITHUB_MCP_SERVER_TOKEN
#   - GH_AW_GITHUB_TOKEN
#   - GITHUB_TOKEN
#
# Custom actions used:
#   - actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
#   - actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
#   - actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
#   - actions/download-artifact@3e5f45b2cfb9172054b4087a40e8e0b5a5461e7c # v8.0.1
#   - actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
#   - actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0 (source v9)
#   - actions/setup-node@820762786026740c76f36085b0efc47a31fe5020 # v7.0.0
#   - actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
#   - github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
#
# Container images used:
#   - ghcr.io/github/gh-aw-firewall/agent:0.28.14@sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98
#   - ghcr.io/github/gh-aw-firewall/api-proxy:0.28.14@sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5
#   - ghcr.io/github/gh-aw-firewall/squid:0.28.14@sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5
#   - ghcr.io/github/gh-aw-mcpg:v0.4.18@sha256:85b940556a8faa4e1fdbef124bfd75f2c4ebd855a10b88a1c3b6f3e97f6f1a53
#   - ghcr.io/github/gh-aw-node@sha256:0daa8971fa4732b647150cb6524a6b0804b68d5d24f6f58b5dd1af23bd63fb23
#   - ghcr.io/github/github-mcp-server:v1.11.0@sha256:fbec75de11c255213fa08d80fb166abe73d851fff631c51c0079872967720699

name: "Add Community Bundle from Issue Submission"
on:
  issues:
    # names: # Label filtering applied via job conditions
    # - bundle-submission # Label filtering applied via job conditions
    types:
      - labeled
# skip-bots: # Skip-bots processed as bot check in pre-activation job
# - github-actions # Skip-bots processed as bot check in pre-activation job
# - copilot # Skip-bots processed as bot check in pre-activation job
# - dependabot # Skip-bots processed as bot check in pre-activation job

permissions: {}

concurrency:
  group: "gh-aw-${{ github.workflow }}-${{ github.event.issue.number || github.run_id }}"
  queue: max

run-name: "Add Community Bundle from Issue Submission"

env:
  OTEL_EXPORTER_OTLP_ENDPOINT: ${{ vars.GH_AW_DEFAULT_OTLP_ENDPOINT }}
  OTEL_SERVICE_NAME: gh-aw.add-community-bundle
  OTEL_RESOURCE_ATTRIBUTES: 'gh-aw.workflow.name=Add%20Community%20Bundle%20from%20Issue%20Submission,gh-aw.repository=${{ github.repository }},gh-aw.run.id=${{ github.run_id }},github.run_id=${{ github.run_id }},gh-aw.engine.id=copilot'
  OTEL_EXPORTER_OTLP_HEADERS: ${{ secrets.GH_AW_DEFAULT_OTLP_HEADERS }}
  GH_AW_OTLP_ENDPOINTS: '[{"url":"${{ vars.GH_AW_DEFAULT_OTLP_ENDPOINT }}","headers":"${{ secrets.GH_AW_DEFAULT_OTLP_HEADERS }}"}]'
  GH_AW_OTLP_IF_MISSING: ignore

jobs:
  activation:
    needs: pre_activation
    if: >
      needs.pre_activation.outputs.activated == 'true' && (github.event_name != 'issues' || github.event.action != 'labeled' ||
      github.event.label.name == 'bundle-submission')
    runs-on: ubuntu-slim
    permissions:
      actions: read
      contents: read
    env:
      GH_AW_MAX_DAILY_AI_CREDITS: ${{ vars.GH_AW_DEFAULT_MAX_DAILY_AI_CREDITS || '5000' }}
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
    outputs:
      body: ${{ steps.sanitized.outputs.body }}
      comment_id: ""
      comment_repo: ""
      daily_ai_credits_exceeded: ${{ steps.daily-effective-workflow-guardrail.outputs.daily_ai_credits_exceeded == 'true' }}
      daily_ai_credits_guardrail_status: ${{ steps.daily-effective-workflow-guardrail.outputs.daily_ai_credits_guardrail_status || '' }}
      daily_ai_credits_threshold: ${{ steps.daily-effective-workflow-guardrail.outputs.daily_ai_credits_threshold || '' }}
      daily_ai_credits_total_effective_tokens: ${{ steps.daily-effective-workflow-guardrail.outputs.daily_ai_credits_total_effective_tokens || '' }}
      engine_id: ${{ steps.generate_aw_info.outputs.engine_id }}
      lockdown_check_failed: ${{ steps.generate_aw_info.outputs.lockdown_check_failed == 'true' }}
      model: ${{ steps.generate_aw_info.outputs.model }}
      oauth_token_check_failed: ${{ steps.check-oauth-tokens.outputs.oauth_token_check_failed == 'true' }}
      secret_verification_result: ${{ steps.validate-secret.outputs.verification_result }}
      setup-parent-span-id: ${{ steps.setup.outputs.parent-span-id || steps.setup.outputs.span-id }}
      setup-span-id: ${{ steps.setup.outputs.span-id }}
      setup-trace-id: ${{ steps.setup.outputs.trace-id }}
      stale_lock_file_failed: ${{ steps.check-lock-file.outputs.stale_lock_file_failed == 'true' }}
      text: ${{ steps.sanitized.outputs.text }}
      title: ${{ steps.sanitized.outputs.title }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
          trace-id: ${{ needs.pre_activation.outputs.setup-trace-id }}
          parent-span-id: ${{ needs.pre_activation.outputs.setup-parent-span-id || needs.pre_activation.outputs.setup-span-id }}
          safe-output-artifact-client: ${{ env.GH_AW_MAX_DAILY_AI_CREDITS != '' }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Mask OTLP telemetry headers
        run: bash "${RUNNER_TEMP}/gh-aw/actions/mask_otlp_headers.sh"
      - name: Generate agentic run info
        id: generate_aw_info
        env:
          GH_AW_INFO_ENGINE_ID: "copilot"
          GH_AW_INFO_ENGINE_NAME: "GitHub Copilot CLI"
          GH_AW_INFO_MODEL: ${{ vars.GH_AW_MODEL_AGENT_COPILOT || vars.GH_AW_DEFAULT_MODEL_COPILOT || 'auto' }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AGENT_VERSION: "1.0.80"
          GH_AW_INFO_CLI_VERSION: "v0.88.7"
          GH_AW_INFO_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_INFO_EXPERIMENTAL: "false"
          GH_AW_INFO_SUPPORTS_TOOLS_ALLOWLIST: "true"
          GH_AW_INFO_STAGED: "false"
          GH_AW_INFO_ALLOWED_DOMAINS: '["defaults","github.com","codeload.github.com","release-assets.githubusercontent.com","raw.githubusercontent.com"]'
          GH_AW_INFO_FIREWALL_ENABLED: "true"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_AWMG_VERSION: ""
          GH_AW_INFO_FIREWALL_TYPE: "squid"
          GH_AW_INFO_AGENT_RUNTIME: ""
          GH_AW_INFO_FRONTMATTER_EMOJI: "📦"
          GH_AW_COMPILED_STRICT: "true"
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'generate_aw_info.cjs'));
            await main(core, context);
      - name: Restore daily AIC usage cache
        id: restore-daily-aic-cache
        if: ${{ env.GH_AW_MAX_DAILY_AI_CREDITS != '' }}
        continue-on-error: true
        uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          key: agentic-workflow-usage-addcommunitybundle-${{ github.run_id }}
          restore-keys: agentic-workflow-usage-addcommunitybundle-
          path: /tmp/gh-aw/agentic-workflow-usage-cache.jsonl
      - name: Restore daily AIC usage cache (artifact fallback)
        id: restore-daily-aic-cache-fallback
        if: ${{ env.GH_AW_MAX_DAILY_AI_CREDITS != '' }}
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_RESTORE_DAILY_AIC_CACHE_HIT: ${{ steps.restore-daily-aic-cache.outputs.cache-hit }}
          GH_AW_RESTORE_DAILY_AIC_CACHE_MATCHED_KEY: ${{ steps.restore-daily-aic-cache.outputs.cache-matched-key }}
        with:
          github-token: ${{ secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'restore_aic_usage_cache_fallback.cjs'));
            await main();
      - name: Check daily workflow token guardrail
        id: daily-effective-workflow-guardrail
        if: ${{ env.GH_AW_MAX_DAILY_AI_CREDITS != '' }}
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_ID: "add-community-bundle"
          GH_AW_RUN_URL: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
          GH_AW_WORKFLOW_DISPATCH_AW_CONTEXT: ${{ github.event.inputs.aw_context || '' }}
          GH_AW_HAS_SLASH_COMMAND: "false"
          GH_AW_HAS_LABEL_COMMAND: "false"
          GH_AW_GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          GH_AW_MAX_DAILY_AI_CREDITS: ${{ vars.GH_AW_DEFAULT_MAX_DAILY_AI_CREDITS || '5000' }}
        with:
          github-token: ${{ secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'check_daily_aic_workflow_guardrail.cjs'));
            await main();
      - name: Validate COPILOT_GITHUB_TOKEN secret
        id: validate-secret
        run: bash "${RUNNER_TEMP}/gh-aw/actions/validate_multi_secret.sh" COPILOT_GITHUB_TOKEN 'GitHub Copilot CLI' https://github.github.com/gh-aw/reference/engines/#github-copilot-default
        env:
          COPILOT_GITHUB_TOKEN: ${{ secrets.COPILOT_GITHUB_TOKEN }}
      - name: Check for OAuth tokens
        id: check-oauth-tokens
        run: bash "${RUNNER_TEMP}/gh-aw/actions/check_oauth_tokens.sh"
        env:
          COPILOT_GITHUB_TOKEN: ${{ secrets.COPILOT_GITHUB_TOKEN }}
          GH_AW_GITHUB_TOKEN: ${{ secrets.GH_AW_GITHUB_TOKEN }}
          GH_AW_GITHUB_MCP_SERVER_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN }}
      - name: Checkout .github and .agents folders
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          sparse-checkout: |
            .github
            .agents
            .claude
            .codex
            .gemini
            .pi
          sparse-checkout-cone-mode: true
          fetch-depth: 1
      - name: Save agent config folders for base branch restoration
        env:
          GH_AW_AGENT_FOLDERS: ".agents .github"
          GH_AW_AGENT_FILES: "AGENTS.md"
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/save_base_github_folders.sh"
      - name: Check workflow lock file
        id: check-lock-file
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_WORKFLOW_FILE: "add-community-bundle.lock.yml"
          GH_AW_CONTEXT_WORKFLOW_REF: "${{ github.workflow_ref }}"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'check_workflow_timestamp_api.cjs'));
            await main();
      - name: Check compile-agentic version
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_COMPILED_VERSION: "v0.88.7"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'check_version_updates.cjs'));
            await main();
      - name: Compute current body text
        id: sanitized
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_ALLOWED_DOMAINS: "api.snapcraft.io,archive.ubuntu.com,azure.archive.ubuntu.com,codeload.github.com,crl.geotrust.com,crl.globalsign.com,crl.identrust.com,crl.sectigo.com,crl.thawte.com,crl.usertrust.com,crl.verisign.com,crl3.digicert.com,crl4.digicert.com,crls.ssl.com,github.com,json-schema.org,json.schemastore.org,keyserver.ubuntu.com,ocsp.digicert.com,ocsp.geotrust.com,ocsp.globalsign.com,ocsp.identrust.com,ocsp.sectigo.com,ocsp.ssl.com,ocsp.thawte.com,ocsp.usertrust.com,ocsp.verisign.com,packagecloud.io,packages.cloud.google.com,packages.microsoft.com,ppa.launchpad.net,raw.githubusercontent.com,release-assets.githubusercontent.com,s.symcb.com,s.symcd.com,security.ubuntu.com,ts-crl.ws.symantec.com,ts-ocsp.ws.symantec.com,www.googleapis.com"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'compute_text.cjs'));
            await main();
      - name: Log runtime features
        if: ${{ contains(toJSON(vars), '"GH_AW_RUNTIME_FEATURES":') }}
        run: bash "${RUNNER_TEMP}/gh-aw/actions/log_runtime_features_summary.sh"
      - name: Create prompt with built-in context
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_ACTIONS_DIR: ${{ runner.temp }}/gh-aw/actions
          GH_AW_PROMPT: ${{ runner.temp }}/gh-aw/aw-prompts/prompt.txt
          GH_AW_SAFE_OUTPUTS: ${{ runner.temp }}/gh-aw/safeoutputs/outputs.jsonl
          GH_AW_PROMPT_CONFIG: "{\"items\":[{\"content_env\":\"GH_AW_PROMPT_CONTENT_0000\"},{\"file\":\"xpia.md\"},{\"file\":\"temp_folder_prompt.md\"},{\"file\":\"markdown.md\"},{\"file\":\"safe_outputs_prompt.md\"},{\"content_env\":\"GH_AW_PROMPT_CONTENT_0001\"},{\"file\":\"safe_outputs_create_pull_request.md\"},{\"content_env\":\"GH_AW_PROMPT_CONTENT_0002\"},{\"file\":\"mcp_cli_tools_with_safeoutputs_prompt.md\"},{\"content_env\":\"GH_AW_PROMPT_CONTENT_0003\"},{\"file\":\"github_mcp_tools_with_safeoutputs_prompt.md\"},{\"content_env\":\"GH_AW_PROMPT_CONTENT_0004\"},{\"content_env\":\"GH_AW_PROMPT_CONTENT_0005\"}]}"
          GH_AW_EXPR_1A3A194A: ${{ github.event.discussion.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'discussion' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_463A214A: ${{ github.event.pull_request.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'pull_request' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_802A9F6A: ${{ github.event.issue.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'issue' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_FF1D34CE: ${{ github.event.comment.id || fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').comment_id }}
          GH_AW_GITHUB_ACTOR: ${{ github.actor }}
          GH_AW_GITHUB_EVENT_ISSUE_NUMBER: ${{ github.event.issue.number }}
          GH_AW_GITHUB_REPOSITORY: ${{ github.repository }}
          GH_AW_GITHUB_RUN_ID: ${{ github.run_id }}
          GH_AW_GITHUB_SERVER_URL: ${{ github.server_url }}
          GH_AW_GITHUB_WORKSPACE: ${{ github.workspace }}
          GH_AW_PROMPT_CONTENT_0000: "<system>\n"
          GH_AW_PROMPT_CONTENT_0001: "<safe-output-tools>\nTools: add_comment(max:2), create_pull_request, add_labels(max:3), remove_labels, missing_tool, missing_data, noop\n"
          GH_AW_PROMPT_CONTENT_0002: "</safe-output-tools>\n"
          GH_AW_PROMPT_CONTENT_0003: "<github-context>\nThe following GitHub context information is available for this workflow:\n{{#if github.actor}}\n- **actor**: __GH_AW_GITHUB_ACTOR__\n{{/if}}\n{{#if github.repository}}\n- **repository**: __GH_AW_GITHUB_REPOSITORY__\n{{/if}}\n{{#if github.workspace}}\n- **workspace**: __GH_AW_GITHUB_WORKSPACE__\n{{/if}}\n{{#if github.event.issue.number || (github.aw.context.item_type == 'issue' && github.aw.context.item_number)}}\n- **issue-number**: #__GH_AW_EXPR_802A9F6A__\n{{/if}}\n{{#if github.event.discussion.number || (github.aw.context.item_type == 'discussion' && github.aw.context.item_number)}}\n- **discussion-number**: #__GH_AW_EXPR_1A3A194A__\n{{/if}}\n{{#if github.event.pull_request.number || (github.aw.context.item_type == 'pull_request' && github.aw.context.item_number)}}\n- **pull-request-number**: #__GH_AW_EXPR_463A214A__\n{{/if}}\n{{#if github.event.comment.id || github.aw.context.comment_id}}\n- **comment-id**: __GH_AW_EXPR_FF1D34CE__\n{{/if}}\n{{#if github.run_id}}\n- **workflow-run-id**: __GH_AW_GITHUB_RUN_ID__\n{{/if}}\n- **checkouts**: The following repositories have been checked out and are available in the workspace:\n  - repo `__GH_AW_GITHUB_REPOSITORY__` → `$GITHUB_WORKSPACE` (cwd) [full history, all branches available as remote-tracking refs]\n  - **Note**: If a branch you need is not in the list above and is not listed as an additional fetched ref, it has NOT been checked out. For private repositories you cannot fetch it. If the branch is required and not available, exit with an error and ask the user to add it to the `fetch:` option of the `checkout:` configuration (e.g., `fetch: [\"refs/pulls/open/*\"]` for all open PR refs, or `fetch: [\"main\", \"feature/my-branch\"]` for specific branches).\n  - **Warning: No git credentials are available to the agent.** Credentials are\n    intentionally removed after the checkout step for security. This means any git\n    operation that needs to authenticate to the remote will fail. In private repositories, that includes:\n    - `git fetch`, `git pull`, `git clone`, and `git push` (direct push, not via safe-output tools)\n    - Checking out or switching to a remote branch that is not already fetched\n    - Deepening a shallow clone (`git fetch --unshallow`)\n    - On-demand blob fetches in partial/blobless clones (operations on files not in the initial checkout)\n    Do NOT attempt to configure credentials, run `git credential fill`, or modify `.gitconfig` —\n    authentication will not succeed. If you encounter credential prompts or authentication errors,\n    stop immediately and report the limitation rather than spending turns trying to work around it.\n</github-context>\n\n"
          GH_AW_PROMPT_CONTENT_0004: "</system>\n"
          GH_AW_PROMPT_CONTENT_0005: "{{#runtime-import .github/workflows/add-community-bundle.md}}\n"
        with:
          script: |
            const { setupGlobals } = require(process.env.GH_AW_ACTIONS_DIR + '/setup_globals.cjs');
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(process.env.GH_AW_ACTIONS_DIR + '/create_prompt.cjs');
            await main(core);
      - name: Interpolate variables and render templates
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_PROMPT: ${{ runner.temp }}/gh-aw/aw-prompts/prompt.txt
          GH_AW_ENGINE_ID: "copilot"
          GH_AW_GITHUB_EVENT_ISSUE_NUMBER: ${{ github.event.issue.number }}
          GH_AW_GITHUB_REPOSITORY: ${{ github.repository }}
          GH_AW_GITHUB_RUN_ID: ${{ github.run_id }}
          GH_AW_GITHUB_SERVER_URL: ${{ github.server_url }}
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'interpolate_prompt.cjs'));
            await main();
      - name: Substitute placeholders
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_PROMPT: ${{ runner.temp }}/gh-aw/aw-prompts/prompt.txt
          GH_AW_EXPR_1A3A194A: ${{ github.event.discussion.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'discussion' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_463A214A: ${{ github.event.pull_request.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'pull_request' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_802A9F6A: ${{ github.event.issue.number || (fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_type == 'issue' && fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').item_number) }}
          GH_AW_EXPR_FF1D34CE: ${{ github.event.comment.id || fromJSON(github.event.inputs.aw_context || github.event.client_payload.aw_context || '{}').comment_id }}
          GH_AW_GITHUB_ACTOR: ${{ github.actor }}
          GH_AW_GITHUB_EVENT_ISSUE_NUMBER: ${{ github.event.issue.number }}
          GH_AW_GITHUB_REPOSITORY: ${{ github.repository }}
          GH_AW_GITHUB_RUN_ID: ${{ github.run_id }}
          GH_AW_GITHUB_SERVER_URL: ${{ github.server_url }}
          GH_AW_GITHUB_WORKSPACE: ${{ github.workspace }}
          GH_AW_MCP_CLI_SERVERS_LIST: "- `github` — run `github --help` to see available tools\n- `safeoutputs` — run `safeoutputs --help` to see available tools"
          GH_AW_NEEDS_PRE_ACTIVATION_OUTPUTS_ACTIVATED: ${{ needs.pre_activation.outputs.activated }}
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);

            const substitutePlaceholders = require(path.join(actionsDir, 'substitute_placeholders.cjs'));

            // Call the substitution function
            return await substitutePlaceholders({
              file: process.env.GH_AW_PROMPT,
              substitutions: {
                GH_AW_EXPR_1A3A194A: process.env.GH_AW_EXPR_1A3A194A,
                GH_AW_EXPR_463A214A: process.env.GH_AW_EXPR_463A214A,
                GH_AW_EXPR_802A9F6A: process.env.GH_AW_EXPR_802A9F6A,
                GH_AW_EXPR_FF1D34CE: process.env.GH_AW_EXPR_FF1D34CE,
                GH_AW_GITHUB_ACTOR: process.env.GH_AW_GITHUB_ACTOR,
                GH_AW_GITHUB_EVENT_ISSUE_NUMBER: process.env.GH_AW_GITHUB_EVENT_ISSUE_NUMBER,
                GH_AW_GITHUB_REPOSITORY: process.env.GH_AW_GITHUB_REPOSITORY,
                GH_AW_GITHUB_RUN_ID: process.env.GH_AW_GITHUB_RUN_ID,
                GH_AW_GITHUB_SERVER_URL: process.env.GH_AW_GITHUB_SERVER_URL,
                GH_AW_GITHUB_WORKSPACE: process.env.GH_AW_GITHUB_WORKSPACE,
                GH_AW_MCP_CLI_SERVERS_LIST: process.env.GH_AW_MCP_CLI_SERVERS_LIST,
                GH_AW_NEEDS_PRE_ACTIVATION_OUTPUTS_ACTIVATED: process.env.GH_AW_NEEDS_PRE_ACTIVATION_OUTPUTS_ACTIVATED
              }
            });
      - name: Validate prompt placeholders
        env:
          GH_AW_PROMPT: ${{ runner.temp }}/gh-aw/aw-prompts/prompt.txt
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/validate_prompt_placeholders.sh"
      - name: Print prompt
        env:
          GH_AW_PROMPT: ${{ runner.temp }}/gh-aw/aw-prompts/prompt.txt
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/print_prompt_summary.sh"
      - name: Stage prompt files for artifact upload
        run: |
          mkdir -p /tmp/gh-aw/aw-prompts
          cp -a "${RUNNER_TEMP}/gh-aw/aw-prompts/." /tmp/gh-aw/aw-prompts/
      - name: Upload activation artifact
        if: success() || failure()
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: activation
          include-hidden-files: true
          path: |
            /tmp/gh-aw/aw_info.json
            /tmp/gh-aw/models.json
            /tmp/gh-aw/aw-prompts/prompt.txt
            /tmp/gh-aw/aw-prompts/prompt-template.txt
            /tmp/gh-aw/aw-prompts/prompt-import-tree.json
            /tmp/gh-aw/github_rate_limits.jsonl
            /tmp/gh-aw/base
            /tmp/gh-aw/.github/agents
            /tmp/gh-aw/.github/skills
          if-no-files-found: ignore
          retention-days: 1

  agent:
    needs: activation
    if: needs.activation.outputs.daily_ai_credits_exceeded != 'true'
    runs-on: ubuntu-latest
    permissions:
      contents: read
      issues: read
    timeout-minutes: 60
    env:
      DEFAULT_BRANCH: ${{ github.event.repository.default_branch }}
      GH_AW_ASSETS_ALLOWED_EXTS: ""
      GH_AW_ASSETS_BRANCH: ""
      GH_AW_ASSETS_MAX_SIZE_KB: 0
      GH_AW_MCP_LOG_DIR: /tmp/gh-aw/mcp-logs/safeoutputs
      GH_AW_PR_HEAD_BASE_BRANCH: ""
      GH_AW_PR_HEAD_BASE_PR_NUMBER: ""
      GH_AW_PR_HEAD_BASE_REF: ""
      GH_AW_PR_HEAD_BASE_REPO: ""
      GH_AW_PR_HEAD_BASE_SHA: ""
      GH_AW_PR_HEAD_REPO: ""
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
      GH_AW_WORKFLOW_ID_SANITIZED: addcommunitybundle
    outputs:
      agentic_engine_timeout: ${{ steps.detect-agent-errors.outputs.agentic_engine_timeout || 'false' }}
      ai_credits_rate_limit_error: ${{ steps.parse-mcp-gateway.outputs.ai_credits_rate_limit_error || 'false' }}
      aic: ${{ steps.parse-mcp-gateway.outputs.aic }}
      ambient_context: ${{ steps.parse-mcp-gateway.outputs.ambient_context }}
      checkout_pr_success: ${{ steps.checkout-pr.outputs.checkout_pr_success || 'true' }}
      effective_tokens: ${{ steps.parse-mcp-gateway.outputs.effective_tokens }}
      has_patch: ${{ steps.collect_output.outputs.has_patch }}
      http_400_response_error: ${{ steps.detect-agent-errors.outputs.http_400_response_error || 'false' }}
      inference_access_error: ${{ steps.detect-agent-errors.outputs.inference_access_error || 'false' }}
      invocation_cap_exceeded: ${{ steps.detect-agent-errors.outputs.invocation_cap_exceeded || 'false' }}
      max_cache_misses_exceeded: ${{ steps.detect-agent-errors.outputs.max_cache_misses_exceeded || 'false' }}
      mcp_policy_error: ${{ steps.detect-agent-errors.outputs.mcp_policy_error || 'false' }}
      missing_model_pricing_error: ${{ steps.detect-agent-errors.outputs.missing_model_pricing_error || 'false' }}
      missing_model_pricing_model_name: ${{ steps.detect-agent-errors.outputs.missing_model_pricing_model_name || '' }}
      model: ${{ needs.activation.outputs.model }}
      model_not_supported_error: ${{ steps.detect-agent-errors.outputs.model_not_supported_error || 'false' }}
      output: ${{ steps.collect_output.outputs.output }}
      output_types: ${{ steps.collect_output.outputs.output_types }}
      setup-parent-span-id: ${{ steps.setup.outputs.parent-span-id || steps.setup.outputs.span-id }}
      setup-span-id: ${{ steps.setup.outputs.span-id }}
      setup-trace-id: ${{ steps.setup.outputs.trace-id }}
      shell_expansion_guard_rejected: ${{ steps.detect-agent-errors.outputs.shell_expansion_guard_rejected || 'false' }}
      unknown_model_ai_credits: ${{ steps.parse-mcp-gateway.outputs.unknown_model_ai_credits || 'false' }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
          trace-id: ${{ needs.activation.outputs.setup-trace-id }}
          parent-span-id: ${{ needs.activation.outputs.setup-parent-span-id || needs.activation.outputs.setup-span-id }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Set runtime paths
        id: set-runtime-paths
        env:
          GH_AW_RUNNER_TOOL_CACHE: ${{ runner.tool_cache }}
        run: |
          if [ -z "${RUNNER_TOOL_CACHE:-}" ]; then
            echo "RUNNER_TOOL_CACHE=${GH_AW_RUNNER_TOOL_CACHE}" >> "$GITHUB_ENV"
          fi
          {
            echo "GH_AW_SAFE_OUTPUTS=${RUNNER_TEMP}/gh-aw/safeoutputs/outputs.jsonl"
            echo "GH_AW_SAFE_OUTPUTS_CONFIG_PATH=${RUNNER_TEMP}/gh-aw/safeoutputs/config.json"
            echo "GH_AW_SAFE_OUTPUTS_TOOLS_PATH=${RUNNER_TEMP}/gh-aw/safeoutputs/tools.json"
          } >> "$GITHUB_OUTPUT"
      - name: Mask OTLP telemetry headers
        run: bash "${RUNNER_TEMP}/gh-aw/actions/mask_otlp_headers.sh"
      - name: Check OTLP telemetry configuration
        run: bash "${RUNNER_TEMP}/gh-aw/actions/check_otlp_default_credentials.sh"
      - name: Checkout repository
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 0
      - name: Create gh-aw temp directory
        run: bash "${RUNNER_TEMP}/gh-aw/actions/create_gh_aw_tmp_dir.sh"
      - name: Configure gh CLI for GitHub Enterprise
        run: bash "${RUNNER_TEMP}/gh-aw/actions/configure_gh_for_ghe.sh"
        env:
          GH_TOKEN: ${{ github.token }}
      - name: Download activation artifact
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: activation
          path: /tmp/gh-aw
      - name: Configure Git credentials
        env:
          GITHUB_REPOSITORY: ${{ github.repository }}
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_TOKEN: ${{ github.token }}
        run: bash "${RUNNER_TEMP}/gh-aw/actions/configure_git_credentials.sh"
      - name: Checkout PR branch
        id: checkout-pr
        if: |
          github.event.pull_request || github.event.issue.pull_request || github.event_name == 'workflow_dispatch' && fromJSON(github.event.inputs.aw_context || '{}').item_type == 'pull_request'
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN || secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN || secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'checkout_pr_branch.cjs'));
            await main();
      - name: Install GitHub Copilot CLI
        run: bash "${RUNNER_TEMP}/gh-aw/actions/install_copilot_cli.sh"
        env:
          GH_HOST: github.com
          GH_AW_COMPILED_VERSION: v0.88.7
      - name: Install AWF binary
        run: bash "${RUNNER_TEMP}/gh-aw/actions/install_awf_binary.sh" v0.28.14 --rootless
      - name: Determine automatic lockdown mode for GitHub MCP Server
        id: determine-automatic-lockdown
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0 (source v9)
        env:
          GH_AW_GITHUB_TOKEN: ${{ secrets.GH_AW_GITHUB_TOKEN }}
          GH_AW_GITHUB_MCP_SERVER_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN }}
          GH_AW_GITHUB_MIN_INTEGRITY: 'none'
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const determineAutomaticLockdown = require(path.join(actionsDir, 'determine_automatic_lockdown.cjs'));
            await determineAutomaticLockdown(github, context, core);
      - name: Parse integrity filter lists
        id: parse-guard-vars
        env:
          GH_AW_BLOCKED_USERS_VAR: ${{ vars.GH_AW_GITHUB_BLOCKED_USERS || '' }}
          GH_AW_TRUSTED_USERS_VAR: ${{ vars.GH_AW_GITHUB_TRUSTED_USERS || '' }}
          GH_AW_APPROVAL_LABELS_VAR: ${{ vars.GH_AW_GITHUB_APPROVAL_LABELS || '' }}
        run: bash "${RUNNER_TEMP}/gh-aw/actions/parse_guard_list.sh"
      - name: Restore agent config folders from base branch
        if: steps.checkout-pr.outcome == 'success'
        env:
          GH_AW_AGENT_FOLDERS: ".agents .github"
          GH_AW_AGENT_FILES: "AGENTS.md"
        run: bash "${RUNNER_TEMP}/gh-aw/actions/restore_base_github_folders.sh"
      - name: Restore inline sub-agents from activation artifact
        env:
          GH_AW_SUB_AGENT_DIR: ".github/agents"
          GH_AW_SUB_AGENT_EXT: ".agent.md"
        run: bash "${RUNNER_TEMP}/gh-aw/actions/restore_inline_sub_agents.sh"
      - name: Restore inline skills from activation artifact
        env:
          GH_AW_SKILL_DIR: ".github/skills"
        run: bash "${RUNNER_TEMP}/gh-aw/actions/restore_inline_skills.sh"
      - name: Download container images
        run: bash "${RUNNER_TEMP}/gh-aw/actions/download_docker_images.sh" ghcr.io/github/gh-aw-firewall/agent:0.28.14@sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98 ghcr.io/github/gh-aw-firewall/api-proxy:0.28.14@sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5 ghcr.io/github/gh-aw-firewall/squid:0.28.14@sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5 ghcr.io/github/gh-aw-mcpg:v0.4.18@sha256:85b940556a8faa4e1fdbef124bfd75f2c4ebd855a10b88a1c3b6f3e97f6f1a53 ghcr.io/github/gh-aw-node@sha256:0daa8971fa4732b647150cb6524a6b0804b68d5d24f6f58b5dd1af23bd63fb23 ghcr.io/github/github-mcp-server:v1.11.0@sha256:fbec75de11c255213fa08d80fb166abe73d851fff631c51c0079872967720699
      - name: Prepare Safe Outputs Directories
        run: |
          mkdir -p "${RUNNER_TEMP}/gh-aw/safeoutputs"
          mkdir -p /tmp/gh-aw/safeoutputs
          mkdir -p /tmp/gh-aw/mcp-logs/safeoutputs
      - name: Generate Safe Outputs Config
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_FILE_ROOT: "${{ runner.temp }}/gh-aw"
          GH_AW_FILE_CONFIG: "{\"files\":[{\"path\":\"safeoutputs/config.json\",\"content_env\":\"GH_AW_SAFE_OUTPUTS_CONFIG\"}]}"
          GH_AW_SAFE_OUTPUTS_CONFIG: "{\"add_comment\":{\"max\":2},\"add_labels\":{\"allowed\":[\"bundle-submission\",\"validation-passed\",\"validation-failed\",\"needs-info\"],\"issue_intent\":false,\"max\":3},\"create_pull_request\":{\"allowed_files\":[\"bundles/catalog.community.json\"],\"draft\":true,\"labels\":[\"bundle-submission\",\"automated\"],\"max\":1,\"max_patch_files\":100,\"max_patch_size\":4096,\"protect_top_level_dot_folders\":true,\"protected_files\":[\"package.json\",\"bun.lockb\",\"bunfig.toml\",\"deno.json\",\"deno.jsonc\",\"deno.lock\",\"global.json\",\"NuGet.Config\",\"Directory.Packages.props\",\"mix.exs\",\"mix.lock\",\"go.mod\",\"go.sum\",\"stack.yaml\",\"stack.yaml.lock\",\"pom.xml\",\"build.gradle\",\"build.gradle.kts\",\"settings.gradle\",\"settings.gradle.kts\",\"gradle.properties\",\"package-lock.json\",\"yarn.lock\",\"pnpm-lock.yaml\",\"npm-shrinkwrap.json\",\"requirements.txt\",\"Pipfile\",\"Pipfile.lock\",\"pyproject.toml\",\"setup.py\",\"setup.cfg\",\"Gemfile\",\"Gemfile.lock\",\"uv.lock\",\"CODEOWNERS\",\"DESIGN.md\",\"CONTRIBUTING.md\",\"SECURITY.md\",\"CODE_OF_CONDUCT.md\",\"AGENTS.md\"],\"protected_files_policy\":\"blocked\",\"title_prefix\":\"[bundle] \"},\"create_report_incomplete_issue\":{},\"missing_data\":{},\"missing_tool\":{},\"noop\":{\"max\":1,\"report-as-issue\":\"false\"},\"remove_labels\":{\"allowed\":[\"validation-passed\",\"validation-failed\",\"needs-info\"]},\"report_incomplete\":{}}"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'create_files.cjs'));
            await main();
      - name: Generate Safe Outputs Tools
        env:
          GH_AW_TOOLS_META_JSON: |
            {
              "description_suffixes": {
                "add_comment": " CONSTRAINTS: Maximum 2 comment(s) can be added. Supports reply_to_id for discussion threading.",
                "add_labels": " CONSTRAINTS: Maximum 3 label(s) can be added. Only these labels are allowed: [\"bundle-submission\" \"validation-passed\" \"validation-failed\" \"needs-info\"].",
                "create_pull_request": " CONSTRAINTS: Maximum 1 pull request(s) can be created. Title will be prefixed with \"[bundle] \". Labels [\"bundle-submission\" \"automated\"] will be automatically added. PRs will be created as drafts.",
                "remove_labels": " CONSTRAINTS: Only these labels can be removed: [validation-passed validation-failed needs-info]."
              },
              "repo_params": {},
              "dynamic_tools": []
            }
          GH_AW_VALIDATION_JSON: |
            {
              "add_comment": {
                "defaultMax": 1,
                "fields": {
                  "body": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 65000
                  },
                  "comment_id": {
                    "optionalPositiveInteger": true
                  },
                  "item_number": {
                    "issueOrPRNumber": true
                  },
                  "pr": {
                    "issueOrPRNumber": true
                  },
                  "pr_number": {
                    "issueOrPRNumber": true
                  },
                  "reply_to_id": {
                    "type": "string",
                    "maxLength": 256
                  },
                  "repo": {
                    "type": "string",
                    "maxLength": 256
                  },
                  "target": {
                    "type": "string",
                    "enum": [
                      "status"
                    ]
                  },
                  "temporary_id": {
                    "type": "string",
                    "pattern": "^#?aw_[A-Za-z0-9_]{3,12}$"
                  }
                }
              },
              "add_labels": {
                "defaultMax": 5,
                "fields": {
                  "item_number": {
                    "issueNumberOrTemporaryId": true
                  },
                  "labels": {
                    "required": true,
                    "type": "array"
                  },
                  "repo": {
                    "type": "string",
                    "maxLength": 256
                  }
                }
              },
              "create_pull_request": {
                "defaultMax": 1,
                "fields": {
                  "base": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 128
                  },
                  "body": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 65000
                  },
                  "branch": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  },
                  "dependencies": {
                    "type": "array",
                    "itemType": "string",
                    "itemSanitize": true,
                    "itemMaxLength": 256
                  },
                  "draft": {
                    "type": "boolean"
                  },
                  "labels": {
                    "type": "array",
                    "itemType": "string",
                    "itemSanitize": true,
                    "itemMaxLength": 128
                  },
                  "repo": {
                    "type": "string",
                    "maxLength": 256
                  },
                  "stack_position": {
                    "optionalPositiveInteger": true
                  },
                  "stack_root": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  },
                  "temporary_id": {
                    "type": "string",
                    "pattern": "^#?aw_[A-Za-z0-9_]{3,12}$"
                  },
                  "title": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 128
                  }
                }
              },
              "missing_data": {
                "defaultMax": 20,
                "fields": {
                  "alternatives": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  },
                  "context": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  },
                  "data_type": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 128
                  },
                  "reason": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  }
                }
              },
              "missing_tool": {
                "defaultMax": 20,
                "fields": {
                  "alternatives": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 512
                  },
                  "reason": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 256
                  },
                  "tool": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 128
                  }
                }
              },
              "noop": {
                "defaultMax": 1,
                "fields": {
                  "message": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 65000
                  }
                }
              },
              "remove_labels": {
                "defaultMax": 5,
                "fields": {
                  "item_number": {
                    "issueNumberOrTemporaryId": true
                  },
                  "labels": {
                    "required": true,
                    "type": "array"
                  },
                  "repo": {
                    "type": "string",
                    "maxLength": 256
                  }
                }
              },
              "report_incomplete": {
                "defaultMax": 5,
                "fields": {
                  "details": {
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 65000
                  },
                  "reason": {
                    "required": true,
                    "type": "string",
                    "sanitize": true,
                    "maxLength": 1024
                  }
                }
              }
            }
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'generate_safe_outputs_tools.cjs'));
            await main();
      - name: Start MCP Gateway
        id: start-mcp-gateway
        env:
          GH_AW_POLICY_ALLOW_CREATE_PULL_REQUEST: ${{ vars.GH_AW_POLICY_ALLOW_CREATE_PULL_REQUEST || 'true' }}
          GH_AW_SAFE_OUTPUTS: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS }}
          GH_AW_SAFE_OUTPUTS_CONFIG_PATH: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS_CONFIG_PATH }}
          GH_AW_SAFE_OUTPUTS_TOOLS_PATH: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS_TOOLS_PATH }}
          GH_AW_SINK_VISIBILITY: ${{ steps.determine-automatic-lockdown.outputs.visibility }}
          GITHUB_MCP_SERVER_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN || secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          set -eo pipefail
          mkdir -p "${RUNNER_TEMP}/gh-aw/mcp-config"
          if [ -n "${GITHUB_EVENT_PATH:-}" ] && [ -r "${GITHUB_EVENT_PATH}" ]; then
            GH_AW_SAFEOUTPUTS_EVENT_PATH="${RUNNER_TEMP}/gh-aw/safeoutputs/github_event.json"
            cp "${GITHUB_EVENT_PATH}" "${GH_AW_SAFEOUTPUTS_EVENT_PATH}"
            export GITHUB_EVENT_PATH="${GH_AW_SAFEOUTPUTS_EVENT_PATH}"
          fi

          # Export gateway environment variables for MCP config and gateway script
          export MCP_GATEWAY_PORT="8080"
          export MCP_GATEWAY_DOMAIN="awmg-mcpg"
          export MCP_GATEWAY_HOST_DOMAIN="localhost"
          MCP_GATEWAY_AGENT_ID=$(openssl rand -base64 45 | tr -d '/+=')
          echo "::add-mask::${MCP_GATEWAY_AGENT_ID}"
          export MCP_GATEWAY_AGENT_ID
          export MCP_GATEWAY_PAYLOAD_DIR="/tmp/gh-aw/mcp-payloads"
          mkdir -p "${MCP_GATEWAY_PAYLOAD_DIR}"
          export MCP_GATEWAY_PAYLOAD_SIZE_THRESHOLD="524288"
          export MCP_GATEWAY_ALLOWED_MOUNT_ROOTS="${GITHUB_WORKSPACE}:rw,${RUNNER_TEMP}/gh-aw:ro,${RUNNER_TEMP}/gh-aw/safeoutputs:rw,/opt:ro,/tmp:rw,/usr/bin/gh:ro"
          export GH_AW_PR_HEAD_BASE_BRANCH="${GH_AW_PR_HEAD_BASE_BRANCH:-}"
          export GH_AW_PR_HEAD_BASE_SHA="${GH_AW_PR_HEAD_BASE_SHA:-}"
          export GH_AW_PR_HEAD_BASE_REPO="${GH_AW_PR_HEAD_BASE_REPO:-}"
          export GH_AW_PR_HEAD_BASE_PR_NUMBER="${GH_AW_PR_HEAD_BASE_PR_NUMBER:-}"
          export GH_AW_PR_HEAD_BASE_REF="${GH_AW_PR_HEAD_BASE_REF:-}"
          export GH_AW_PR_HEAD_REPO="${GH_AW_PR_HEAD_REPO:-}"
          export DEBUG="*"

          export GH_AW_ENGINE="copilot"
          MCP_GATEWAY_UID=$(id -u 2>/dev/null || echo '0')
          MCP_GATEWAY_GID=$(id -g 2>/dev/null || echo '0')
          source "${RUNNER_TEMP}/gh-aw/actions/resolve_docker_socket_gid.sh"
          export MCP_GATEWAY_DOCKER_COMMAND='docker run -i --rm --network bridge -p 127.0.0.1:'"${MCP_GATEWAY_PORT}"':'"${MCP_GATEWAY_PORT}"' --name awmg-mcpg --add-host host.docker.internal:host-gateway --user '"${MCP_GATEWAY_UID}"':'"${MCP_GATEWAY_GID}"' --group-add '"${DOCKER_SOCK_GID}"' -v '"${DOCKER_SOCK_PATH}"':/var/run/docker.sock -e MCP_GATEWAY_PORT -e MCP_GATEWAY_DOMAIN -e MCP_GATEWAY_AGENT_ID -e MCP_GATEWAY_PAYLOAD_DIR -e MCP_GATEWAY_PAYLOAD_SIZE_THRESHOLD -e DOCKER_HOST=unix:///var/run/docker.sock -e DEBUG -e MCP_GATEWAY_LOG_DIR -e GH_AW_MCP_LOG_DIR -e GH_AW_SAFE_OUTPUTS -e GH_AW_SAFE_OUTPUTS_CONFIG_PATH -e GH_AW_SAFE_OUTPUTS_TOOLS_PATH -e GH_AW_PR_HEAD_BASE_BRANCH -e GH_AW_PR_HEAD_BASE_SHA -e GH_AW_PR_HEAD_BASE_REPO -e GH_AW_PR_HEAD_BASE_PR_NUMBER -e GH_AW_PR_HEAD_BASE_REF -e GH_AW_PR_HEAD_REPO -e GH_AW_POLICY_ALLOW_CREATE_PULL_REQUEST -e GH_AW_ASSETS_BRANCH -e GH_AW_ASSETS_MAX_SIZE_KB -e GH_AW_ASSETS_ALLOWED_EXTS -e DEFAULT_BRANCH -e GITHUB_MCP_SERVER_TOKEN -e GITHUB_MCP_GUARD_MIN_INTEGRITY -e GITHUB_MCP_GUARD_REPOS -e GH_AW_SINK_VISIBILITY -e GITHUB_REPOSITORY -e GITHUB_SERVER_URL -e GITHUB_SHA -e GITHUB_WORKSPACE -e GITHUB_TOKEN -e GITHUB_RUN_ID -e GITHUB_RUN_NUMBER -e GITHUB_RUN_ATTEMPT -e GITHUB_JOB -e GITHUB_ACTION -e GITHUB_EVENT_NAME -e GITHUB_EVENT_PATH -e GITHUB_ACTOR -e GITHUB_ACTOR_ID -e GITHUB_TRIGGERING_ACTOR -e GITHUB_WORKFLOW -e GITHUB_WORKFLOW_REF -e GITHUB_WORKFLOW_SHA -e GITHUB_REF -e GITHUB_REF_NAME -e GITHUB_REF_TYPE -e GITHUB_HEAD_REF -e GITHUB_BASE_REF -e RUNNER_TEMP -e RUNNER_TOOL_CACHE -e MCP_GATEWAY_ALLOWED_MOUNT_ROOTS -e GITHUB_AW_OTEL_TRACE_ID -e GITHUB_AW_OTEL_PARENT_SPAN_ID -e OTEL_EXPORTER_OTLP_HEADERS -v /tmp/gh-aw/mcp-payloads:/tmp/gh-aw/mcp-payloads:rw -v /opt:/opt:ro -v /tmp:/tmp:rw -v '"${GITHUB_WORKSPACE}"':'"${GITHUB_WORKSPACE}"':rw -v '"${RUNNER_TEMP}"'/gh-aw/safeoutputs:'"${RUNNER_TEMP}"'/gh-aw/safeoutputs:rw ghcr.io/github/gh-aw-mcpg:v0.4.18'

          mkdir -p "$HOME/.copilot"
          GH_AW_NODE=$(which node 2>/dev/null || command -v node 2>/dev/null || echo node)
          cat << GH_AW_MCP_CONFIG_c64233ee83d32812_EOF | "$GH_AW_NODE" "${RUNNER_TEMP}/gh-aw/actions/start_mcp_gateway.cjs"
          {
            "mcpServers": {
              "github": {
                "type": "stdio",
                "container": "ghcr.io/github/github-mcp-server:v1.11.0",
                "env": {
                  "GITHUB_FEATURES": "fields_param",
                  "GITHUB_HOST": "${GITHUB_SERVER_URL}",
                  "GITHUB_PERSONAL_ACCESS_TOKEN": "${GITHUB_MCP_SERVER_TOKEN}",
                  "GITHUB_READ_ONLY": "1",
                  "GITHUB_TOOLSETS": "issues,repos"
                },
                "guard-policies": {
                  "allow-only": {
                    "approval-labels": ${{ steps.parse-guard-vars.outputs.approval_labels }},
                    "blocked-users": ${{ steps.parse-guard-vars.outputs.blocked_users }},
                    "min-integrity": "none",
                    "repos": "all",
                    "trusted-users": ${{ steps.parse-guard-vars.outputs.trusted_users }}
                  }
                }
              },
              "safeoutputs": {
                "type": "stdio",
                "container": "ghcr.io/github/gh-aw-node",
                "mounts": ["\${GITHUB_WORKSPACE}:\${GITHUB_WORKSPACE}:rw", "${RUNNER_TEMP}/gh-aw/safeoutputs:${RUNNER_TEMP}/gh-aw/safeoutputs:rw", "/tmp/gh-aw:/tmp/gh-aw:rw"],
                "args": ["-w", "\${GITHUB_WORKSPACE}"],
                "entrypoint": "sh",
                "entrypointArgs": ["-c", "sh ${RUNNER_TEMP}/gh-aw/safeoutputs/start_safe_outputs_mcp.sh"],
                "env": {
                  "DEBUG": "*",
                  "DEFAULT_BRANCH": "\${DEFAULT_BRANCH}",
                  "GH_AW_ASSETS_ALLOWED_EXTS": "\${GH_AW_ASSETS_ALLOWED_EXTS}",
                  "GH_AW_ASSETS_BRANCH": "\${GH_AW_ASSETS_BRANCH}",
                  "GH_AW_ASSETS_MAX_SIZE_KB": "\${GH_AW_ASSETS_MAX_SIZE_KB}",
                  "GH_AW_MCP_LOG_DIR": "\${GH_AW_MCP_LOG_DIR}",
                  "GH_AW_SAFE_OUTPUTS": "\${GH_AW_SAFE_OUTPUTS}",
                  "GH_AW_SAFE_OUTPUTS_CONFIG_PATH": "\${GH_AW_SAFE_OUTPUTS_CONFIG_PATH}",
                  "GH_AW_SAFE_OUTPUTS_TOOLS_PATH": "\${GH_AW_SAFE_OUTPUTS_TOOLS_PATH}",
                  "GH_AW_POLICY_ALLOW_CREATE_PULL_REQUEST": "\${GH_AW_POLICY_ALLOW_CREATE_PULL_REQUEST}",
                  "GH_AW_PR_HEAD_BASE_BRANCH": "\${GH_AW_PR_HEAD_BASE_BRANCH}",
                  "GH_AW_PR_HEAD_BASE_SHA": "\${GH_AW_PR_HEAD_BASE_SHA}",
                  "GH_AW_PR_HEAD_BASE_REPO": "\${GH_AW_PR_HEAD_BASE_REPO}",
                  "GH_AW_PR_HEAD_BASE_PR_NUMBER": "\${GH_AW_PR_HEAD_BASE_PR_NUMBER}",
                  "GH_AW_PR_HEAD_BASE_REF": "\${GH_AW_PR_HEAD_BASE_REF}",
                  "GH_AW_PR_HEAD_REPO": "\${GH_AW_PR_HEAD_REPO}",
                  "GITHUB_EVENT_NAME": "\${GITHUB_EVENT_NAME}",
                  "GITHUB_EVENT_PATH": "\${GITHUB_EVENT_PATH}",
                  "GITHUB_REPOSITORY": "\${GITHUB_REPOSITORY}",
                  "GITHUB_SHA": "\${GITHUB_SHA}",
                  "GITHUB_TOKEN": "\${GITHUB_TOKEN}",
                  "GITHUB_WORKSPACE": "\${GITHUB_WORKSPACE}",
                  "RUNNER_TEMP": "\${RUNNER_TEMP}"
                },
                "guard-policies": {
                  "write-sink": {
                    "accept": [
                      "*"
                    ],
                    "sink-visibility": "${GH_AW_SINK_VISIBILITY}"
                  }
                }
              }
            },
            "gateway": {
              "port": $MCP_GATEWAY_PORT,
              "domain": "${MCP_GATEWAY_DOMAIN}",
              "agentId": "${MCP_GATEWAY_AGENT_ID}",
              "payloadDir": "${MCP_GATEWAY_PAYLOAD_DIR}",
              "startupTimeout": 120,
              "opentelemetry": {
                "endpoint": "${OTEL_EXPORTER_OTLP_ENDPOINT}",
                "traceId": "${GITHUB_AW_OTEL_TRACE_ID}",
                "spanId": "${GITHUB_AW_OTEL_PARENT_SPAN_ID}"
              }
            }
          }
          GH_AW_MCP_CONFIG_c64233ee83d32812_EOF
      - name: Mount MCP servers as CLIs
        id: mount-mcp-clis
        continue-on-error: true
        env:
          MCP_GATEWAY_AGENT_ID: ${{ steps.start-mcp-gateway.outputs.gateway-agent-id }}
          MCP_GATEWAY_DOMAIN: ${{ steps.start-mcp-gateway.outputs.gateway-domain }}
          MCP_GATEWAY_PORT: ${{ steps.start-mcp-gateway.outputs.gateway-port }}
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io);
            const { main } = require(path.join(actionsDir, 'mount_mcp_as_cli.cjs'));
            await main();
      - name: Clean credentials
        continue-on-error: true
        run: bash "${RUNNER_TEMP}/gh-aw/actions/clean_git_credentials.sh"
      - name: Audit pre-agent workspace
        id: pre_agent_audit
        continue-on-error: true
        run: bash "${RUNNER_TEMP}/gh-aw/actions/audit_pre_agent_workspace.sh"
      - name: Execute GitHub Copilot CLI
        id: agentic_execution
        # Copilot CLI tool arguments (sorted):
        # --allow-tool github
        # --allow-tool safeoutputs
        # --allow-tool shell(cat)
        # --allow-tool shell(curl:*)
        # --allow-tool shell(date)
        # --allow-tool shell(echo)
        # --allow-tool shell(git add:*)
        # --allow-tool shell(git branch:*)
        # --allow-tool shell(git checkout:*)
        # --allow-tool shell(git commit:*)
        # --allow-tool shell(git merge:*)
        # --allow-tool shell(git rm:*)
        # --allow-tool shell(git status)
        # --allow-tool shell(git switch:*)
        # --allow-tool shell(github:*)
        # --allow-tool shell(grep)
        # --allow-tool shell(head)
        # --allow-tool shell(jq)
        # --allow-tool shell(ls)
        # --allow-tool shell(printf)
        # --allow-tool shell(pwd)
        # --allow-tool shell(python3)
        # --allow-tool shell(safeoutputs:*)
        # --allow-tool shell(sha256sum)
        # --allow-tool shell(sort)
        # --allow-tool shell(tail)
        # --allow-tool shell(uniq)
        # --allow-tool shell(wc)
        # --allow-tool shell(yq)
        # --allow-tool web_fetch
        # --allow-tool write
        timeout-minutes: ${{ fromJSON(vars.GH_AW_DEFAULT_TIMEOUT_MINUTES || '20') }}
        run: |
          set -o pipefail
          printf '%s' "$(date +%s%3N)" > /tmp/gh-aw/agent_cli_start_ms.txt
          trap 'gh_aw_exit_code=$?; mkdir -p /tmp/gh-aw >/dev/null 2>&1 || true; printf "%s" "$gh_aw_exit_code" > /tmp/gh-aw/agent_execution_exit_code.txt || true; rm -f "$HOME/.copilot/settings.json"; if [ "$gh_aw_exit_code" -ne 0 ]; then echo "::error::Agent execution exited with code $gh_aw_exit_code"; fi' EXIT
          mkdir -p "$HOME/.copilot"
          printf '%s' '{"builtInAgents":{"rubberDuck":false}}' > "$HOME/.copilot/settings.json"
          export XDG_CONFIG_HOME="$HOME"
          export GH_AW_MCP_CONFIG="$HOME/.copilot/mcp-config.json"
          GH_AW_COPILOT_SRC="$(command -v copilot 2>/dev/null || true)"
          if [ -z "$GH_AW_COPILOT_SRC" ] || [ ! -x "$GH_AW_COPILOT_SRC" ]; then
            echo "GitHub Copilot CLI executable not found on PATH after installation" >&2
            exit 127
          fi
          GH_AW_COPILOT_BIN="${RUNNER_TEMP}/gh-aw/bin/copilot"
          mkdir -p "${RUNNER_TEMP}/gh-aw/bin"
          if [ "$GH_AW_COPILOT_SRC" != "$GH_AW_COPILOT_BIN" ]; then
            cp "$GH_AW_COPILOT_SRC" "$GH_AW_COPILOT_BIN"
          fi
          chmod 755 "$GH_AW_COPILOT_BIN"

          touch /tmp/gh-aw/agent-step-summary.md
          GH_AW_NODE_BIN=$(command -v node 2>/dev/null || true)
          export GH_AW_NODE_BIN
          export COPILOT_API_KEY="$COPILOT_DUMMY_BYOK"
          (umask 177 && touch /tmp/gh-aw/agent-stdio.log)
          GH_AW_MAX_AI_CREDITS="${GH_AW_MAX_AI_CREDITS:-1000}"
          if [[ ! "$GH_AW_MAX_AI_CREDITS" =~ ^[0-9]+$ ]]; then
            GH_AW_MAX_AI_CREDITS="1000"
          fi
          printf '%s\n' "{\"\$schema\":\"https://github.com/github/gh-aw-firewall/releases/download/v0.28.14/awf-config.schema.json\",\"network\":{\"allowDomains\":[\"api.snapcraft.io\",\"archive.ubuntu.com\",\"azure.archive.ubuntu.com\",\"codeload.github.com\",\"crl.geotrust.com\",\"crl.globalsign.com\",\"crl.identrust.com\",\"crl.sectigo.com\",\"crl.thawte.com\",\"crl.usertrust.com\",\"crl.verisign.com\",\"crl3.digicert.com\",\"crl4.digicert.com\",\"crls.ssl.com\",\"github.com\",\"json-schema.org\",\"json.schemastore.org\",\"keyserver.ubuntu.com\",\"ocsp.digicert.com\",\"ocsp.geotrust.com\",\"ocsp.globalsign.com\",\"ocsp.identrust.com\",\"ocsp.sectigo.com\",\"ocsp.ssl.com\",\"ocsp.thawte.com\",\"ocsp.usertrust.com\",\"ocsp.verisign.com\",\"packagecloud.io\",\"packages.cloud.google.com\",\"packages.microsoft.com\",\"ppa.launchpad.net\",\"raw.githubusercontent.com\",\"release-assets.githubusercontent.com\",\"s.symcb.com\",\"s.symcd.com\",\"security.ubuntu.com\",\"ts-crl.ws.symantec.com\",\"ts-ocsp.ws.symantec.com\",\"www.googleapis.com\"],\"isolation\":true,\"topologyAttach\":[\"awmg-mcpg\"]},\"apiProxy\":{\"enabled\":true,\"enableTokenSteering\":true,\"maxRuns\":500,\"maxAiCredits\":${GH_AW_MAX_AI_CREDITS},\"maxCacheMisses\":5,\"models\":{\"agent\":[\"sonnet-6x\",\"gpt-5.4\",\"gpt-5.5\",\"gpt-5.6\",\"gpt-5.3\",\"gemini-pro\",\"any\"],\"antigravity\":[\"copilot/antigravity*\",\"google/antigravity*\",\"gemini/antigravity*\"],\"any\":[\"copilot/*\",\"anthropic/*\",\"openai/*\",\"google/*\",\"gemini/*\"],\"auto\":[\"copilot/auto\",\"large\"],\"claude\":[\"agent\"],\"codex\":[\"agent\"],\"coding\":[\"copilot/gpt-5*codex*\",\"openai/gpt-5*codex*\",\"gpt-5-codex\",\"kimi\"],\"computer-use\":[\"copilot/*computer-use*\",\"google/*computer-use*\",\"gemini/*computer-use*\",\"openai/*computer-use*\"],\"copilot\":[\"agent\"],\"deep-research\":[\"copilot/deep-research*\",\"copilot/o3-deep-research*\",\"copilot/o4-mini-deep-research*\",\"google/deep-research*\",\"gemini/deep-research*\",\"openai/o3-deep-research*\",\"openai/o4-mini-deep-research*\"],\"detection\":[\"small\"],\"evals\":[\"small\"],\"fable\":[\"copilot/*fable*\",\"anthropic/*fable*\"],\"gemini\":[\"agent\"],\"gemini-3-flash\":[\"copilot/gemini-3*flash*\",\"google/gemini-3*flash*\",\"gemini/gemini-3*flash*\"],\"gemini-3-pro\":[\"copilot/gemini-3*pro*\",\"google/gemini-3*pro*\",\"google/nano-banana*\",\"gemini/gemini-3*pro*\"],\"gemini-3.1-flash\":[\"copilot/gemini-3.1*flash*\",\"google/gemini-3.1*flash*\",\"gemini/gemini-3.1*flash*\"],\"gemini-3.1-pro\":[\"copilot/gemini-3.1*pro*\",\"google/gemini-3.1*pro*\",\"gemini/gemini-3.1*pro*\"],\"gemini-3.5-flash\":[\"copilot/gemini-3.5*flash*\",\"google/gemini-3.5*flash*\",\"gemini/gemini-3.5*flash*\"],\"gemini-3.6-flash\":[\"copilot/gemini-3.6*flash*\",\"google/gemini-3.6*flash*\",\"gemini/gemini-3.6*flash*\"],\"gemini-3.7-flash\":[\"copilot/gemini-3.7*flash*\",\"google/gemini-3.7*flash*\",\"gemini/gemini-3.7*flash*\"],\"gemini-flash\":[\"copilot/gemini-*flash*\",\"google/gemini-*flash*\",\"gemini/gemini-*flash*\"],\"gemini-flash-lite\":[\"copilot/gemini-*flash*lite*\",\"google/gemini-*flash*lite*\",\"gemini/gemini-*flash*lite*\"],\"gemini-omni\":[\"copilot/gemini-omni*\",\"google/gemini-omni*\",\"gemini/gemini-omni*\"],\"gemini-pro\":[\"copilot/gemini-*pro*\",\"google/gemini-*pro*\",\"gemini/gemini-*pro*\"],\"gemma\":[\"copilot/gemma*\",\"google/gemma*\",\"gemini/gemma*\"],\"gpt-5\":[\"copilot/gpt-5*\",\"openai/gpt-5*\"],\"gpt-5-codex\":[\"copilot/gpt-5*codex*\",\"openai/gpt-5*codex*\"],\"gpt-5-mini\":[\"copilot/gpt-5*mini*\",\"openai/gpt-5*mini*\"],\"gpt-5-nano\":[\"copilot/gpt-5*nano*\",\"openai/gpt-5*nano*\"],\"gpt-5-pro\":[\"copilot/gpt-5*pro*\",\"openai/gpt-5*pro*\"],\"gpt-5.1\":[\"copilot/gpt-5.1*\",\"openai/gpt-5.1*\"],\"gpt-5.2\":[\"copilot/gpt-5.2*\",\"openai/gpt-5.2*\"],\"gpt-5.3\":[\"copilot/gpt-5.3*\",\"openai/gpt-5.3*\"],\"gpt-5.4\":[\"copilot/gpt-5.4*\",\"openai/gpt-5.4*\"],\"gpt-5.5\":[\"copilot/gpt-5.5*\",\"openai/gpt-5.5*\"],\"gpt-5.6\":[\"copilot/gpt-5.6*\",\"openai/gpt-5.6*\"],\"grok\":[\"copilot/*grok*\",\"openai/*grok*\"],\"haiku\":[\"copilot/*haiku*\",\"anthropic/*haiku*\"],\"image-generation\":[\"copilot/gpt-image*\",\"openai/gpt-image*\",\"openai/chatgpt-image*\",\"copilot/gemini-*image*\",\"google/gemini-*image*\",\"gemini/gemini-*image*\",\"google/imagen*\"],\"kimi\":[\"copilot/kimi*\",\"openai/kimi*\"],\"kiwi\":[\"copilot/kiwi*\",\"openai/kiwi*\"],\"large\":[\"sonnet\",\"gpt-5-pro\",\"gpt-5\",\"gemini-pro\"],\"lyria\":[\"google/lyria*\",\"gemini/lyria*\",\"copilot/lyria*\"],\"mai-code\":[\"copilot/MAI-Code*\",\"copilot/mai-code*\",\"openai/MAI-Code*\"],\"mai-code-1-flash-picker\":[\"copilot/MAI-Code-1-Flash-picker*\",\"copilot/mai-code-1-flash-picker*\",\"openai/MAI-Code-1-Flash-picker*\"],\"mini\":[\"haiku\",\"gpt-5-mini\",\"gpt-5-nano\",\"gemini-flash-lite\"],\"nano-banana\":[\"copilot/nano-banana*\",\"google/nano-banana*\",\"gemini/nano-banana*\"],\"opus\":[\"copilot/*opus*\",\"anthropic/*opus*\"],\"opusplan\":[\"opus?effort=high\"],\"raptor-mini\":[\"copilot/raptor*\",\"openai/raptor*\"],\"reasoning\":[\"copilot/o1*\",\"copilot/o3*\",\"copilot/o4*\",\"openai/o1*\",\"openai/o3*\",\"openai/o4*\"],\"robotics\":[\"copilot/*robotics*\",\"google/*robotics*\",\"gemini/*robotics*\"],\"small\":[\"mini\"],\"small-agent\":[\"haiku\",\"gpt-5-mini\",\"gemini-flash\"],\"sonnet\":[\"copilot/*sonnet*\",\"anthropic/*sonnet*\"],\"sonnet-6x\":[\"copilot/*sonnet-4.5*\",\"copilot/*sonnet-4.6*\",\"copilot/*sonnet-5*\",\"copilot/*sonnet-4-5-*\",\"anthropic/*sonnet-4-5-*\",\"copilot/*sonnet-4-6*\",\"anthropic/*sonnet-4-6*\",\"anthropic/*sonnet-5*\"],\"summarization\":[\"haiku\",\"gpt-5-mini\",\"gemini-flash-lite\",\"mini\"],\"veo\":[\"google/veo*\",\"gemini/veo*\"],\"vision\":[\"copilot/gemini-*image*\",\"google/gemini-*image*\",\"gemini/gemini-*image*\",\"copilot/gemini-*flash*\",\"google/gemini-*flash*\",\"gemini/gemini-*flash*\"]}},\"container\":{\"imageTag\":\"0.28.14,squid=sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5,agent=sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98,api-proxy=sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5,cli-proxy=sha256:3a379c5e96e29499c815e9dd2a71334d01c326a9b73991c76544fda9cae35c34\"},\"logging\":{\"proxyLogsDir\":\"/tmp/gh-aw/sandbox/firewall/logs\",\"auditDir\":\"/tmp/gh-aw/sandbox/firewall/audit\"}}" > "${RUNNER_TEMP}/gh-aw/awf-config.json"
          cp "${RUNNER_TEMP}/gh-aw/awf-config.json" /tmp/gh-aw/awf-config.json
          export GH_AW_MODELS_JSON_PATH="/tmp/gh-aw/models.json"
          GH_AW_DOCKER_HOST=""
          if [[ "${DOCKER_HOST:-}" =~ ^tcp:// ]]; then
            GH_AW_DOCKER_HOST="${DOCKER_HOST}"
          fi
          if [[ "${DOCKER_HOST:-}" =~ ^tcp:// ]]; then
            GH_AW_CHROOT_BINARIES_SOURCE_PATH="${RUNNER_TEMP}/gh-aw" GH_AW_CHROOT_IDENTITY_HOME="${RUNNER_TEMP}/gh-aw/home" node "${RUNNER_TEMP}/gh-aw/actions/patch_awf_chroot_config.cjs"
          fi
          GH_AW_TOOL_CACHE_MOUNT=""
          GH_AW_TOOL_CACHE="${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE must be set}"
          if [ -d "$GH_AW_TOOL_CACHE" ]; then
            if [[ "$GH_AW_TOOL_CACHE" != /opt/* ]]; then
              GH_AW_TOOL_CACHE_MOUNT="$GH_AW_TOOL_CACHE:$GH_AW_TOOL_CACHE:ro"
            fi
          fi
          # shellcheck disable=SC1003,SC2016,SC2086
          GH_AW_AWF_ENGINE_NAME=copilot \
          GH_AW_AWF_HARNESS_MARKER='[copilot-harness]' \
          GH_AW_AWF_LOG_FILE=/tmp/gh-aw/agent-stdio.log \
          GH_AW_AWF_ATTEMPT_LOG_NAME=copilot \
          bash "${RUNNER_TEMP}/gh-aw/actions/run_awf_with_startup_retries.sh" -- \
            awf --config "${RUNNER_TEMP}/gh-aw/awf-config.json" --container-workdir "${GITHUB_WORKSPACE}" --mount "${RUNNER_TEMP}/gh-aw:${RUNNER_TEMP}/gh-aw:ro" --mount "${RUNNER_TEMP}/gh-aw:/host${RUNNER_TEMP}/gh-aw:ro" ${GH_AW_TOOL_CACHE_MOUNT:+--mount "$GH_AW_TOOL_CACHE_MOUNT"} ${GH_AW_DOCKER_HOST:+--docker-host "$GH_AW_DOCKER_HOST"} --env-all --exclude-env ACTIONS_ID_TOKEN_REQUEST_TOKEN --exclude-env ACTIONS_ID_TOKEN_REQUEST_URL --exclude-env COPILOT_GITHUB_TOKEN --exclude-env GITHUB_MCP_SERVER_TOKEN --exclude-env MCP_GATEWAY_AGENT_ID --mount /tmp/gh-aw:/tmp/gh-aw:rw --log-level info --skip-pull \
            -- /bin/bash -c 'set +o histexpand; export PATH="${RUNNER_TEMP}/gh-aw/mcp-cli/bin:$PATH" && : "${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE must be set}"; GH_AW_TOOL_CACHE="$RUNNER_TOOL_CACHE"; GH_AW_TOOL_BINS="$(find "$GH_AW_TOOL_CACHE" -maxdepth 5 -type d -name bin 2>/dev/null | tr '\''\n'\'' '\'':'\'')"; GH_AW_TOOL_BINS="${GH_AW_TOOL_BINS%:}"; export PATH="$PATH${GH_AW_TOOL_BINS:+:}$GH_AW_TOOL_BINS"; [ -n "$GOROOT" ] && export PATH="$GOROOT/bin:$PATH" || true; [ -n "$ERLANG_HOME" ] && export PATH="$ERLANG_HOME/bin:$PATH" || true && GH_AW_NODE_EXEC="${GH_AW_NODE_BIN:-}"; if [ -z "$GH_AW_NODE_EXEC" ] || [ ! -x "$GH_AW_NODE_EXEC" ]; then GH_AW_NODE_EXEC="$(command -v node 2>/dev/null || true)"; fi; if [ -z "$GH_AW_NODE_EXEC" ]; then echo "node runtime missing on this runner — check runtimes.node in workflow YAML" >&2; exit 127; fi; GH_AW_NPM_GLOBAL_ROOT="$(npm root -g 2>/dev/null || true)"; if [ -n "$GH_AW_NPM_GLOBAL_ROOT" ]; then export NODE_PATH="${GH_AW_NPM_GLOBAL_ROOT}${NODE_PATH:+:${NODE_PATH}}"; fi; "$GH_AW_NODE_EXEC" "${RUNNER_TEMP}/gh-aw/actions/copilot_harness.cjs" "${RUNNER_TEMP}/gh-aw/bin/copilot" --add-dir /tmp/gh-aw/ --log-level all --log-dir /tmp/gh-aw/sandbox/agent/logs/ --no-ask-user --allow-tool github --allow-tool safeoutputs --allow-tool '\''shell(cat)'\'' --allow-tool '\''shell(curl:*)'\'' --allow-tool '\''shell(date)'\'' --allow-tool '\''shell(echo)'\'' --allow-tool '\''shell(git add:*)'\'' --allow-tool '\''shell(git branch:*)'\'' --allow-tool '\''shell(git checkout:*)'\'' --allow-tool '\''shell(git commit:*)'\'' --allow-tool '\''shell(git merge:*)'\'' --allow-tool '\''shell(git rm:*)'\'' --allow-tool '\''shell(git status)'\'' --allow-tool '\''shell(git switch:*)'\'' --allow-tool '\''shell(github:*)'\'' --allow-tool '\''shell(grep)'\'' --allow-tool '\''shell(head)'\'' --allow-tool '\''shell(jq)'\'' --allow-tool '\''shell(ls)'\'' --allow-tool '\''shell(printf)'\'' --allow-tool '\''shell(pwd)'\'' --allow-tool '\''shell(python3)'\'' --allow-tool '\''shell(safeoutputs:*)'\'' --allow-tool '\''shell(sha256sum)'\'' --allow-tool '\''shell(sort)'\'' --allow-tool '\''shell(tail)'\'' --allow-tool '\''shell(uniq)'\'' --allow-tool '\''shell(wc)'\'' --allow-tool '\''shell(yq)'\'' --allow-tool web_fetch --allow-tool write --allow-all-paths --allow-url=https://github.com --allow-url=https://codeload.github.com --allow-url=https://release-assets.githubusercontent.com --allow-url=https://raw.githubusercontent.com --add-dir "${GITHUB_WORKSPACE}" --prompt-file /tmp/gh-aw/aw-prompts/prompt.txt'
        env:
          AWF_REFLECT_ENABLED: 1
          COPILOT_AGENT_RUNNER_TYPE: STANDALONE
          COPILOT_DUMMY_BYOK: dummy-byok-key-for-offline-mode
          COPILOT_GITHUB_TOKEN: ${{ secrets.COPILOT_GITHUB_TOKEN }}
          COPILOT_MODEL: ${{ vars.GH_AW_MODEL_AGENT_COPILOT || vars.GH_AW_DEFAULT_MODEL_COPILOT || 'auto' }}
          GH_AW_LLM_PROVIDER: github
          GH_AW_MAX_AI_CREDITS: ${{ vars.GH_AW_DEFAULT_MAX_AI_CREDITS || '1000' }}
          GH_AW_MAX_TURNS: ${{ vars.GH_AW_DEFAULT_MAX_TURNS || '' }}
          GH_AW_PHASE: agent
          GH_AW_PROMPT: /tmp/gh-aw/aw-prompts/prompt.txt
          GH_AW_SAFE_OUTPUTS: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS }}
          GH_AW_TIMEOUT_MINUTES: ${{ fromJSON(vars.GH_AW_DEFAULT_TIMEOUT_MINUTES || '20') }}
          GH_AW_VERSION: v0.88.7
          GITHUB_API_URL: ${{ github.api_url }}
          GITHUB_AW: true
          GITHUB_COPILOT_INTEGRATION_ID: agentic-workflows
          GITHUB_HEAD_REF: ${{ github.head_ref }}
          GITHUB_MCP_SERVER_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN || secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          GITHUB_REF_NAME: ${{ github.ref_name }}
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_STEP_SUMMARY: /tmp/gh-aw/agent-step-summary.md
          GITHUB_WORKSPACE: ${{ github.workspace }}
          GIT_AUTHOR_EMAIL: github-actions[bot]@users.noreply.github.com
          GIT_AUTHOR_NAME: github-actions[bot]
          GIT_COMMITTER_EMAIL: github-actions[bot]@users.noreply.github.com
          GIT_COMMITTER_NAME: github-actions[bot]
          RUNNER_TEMP: ${{ runner.temp }}
          TRACEPARENT: ${{ env.GITHUB_AW_OTEL_TRACE_ID != '' && env.GITHUB_AW_OTEL_PARENT_SPAN_ID != '' && format('00-{0}-{1}-01', env.GITHUB_AW_OTEL_TRACE_ID, env.GITHUB_AW_OTEL_PARENT_SPAN_ID) || '' }}
      - name: Detect agent errors
        if: always()
        id: detect-agent-errors
        continue-on-error: true
        env:
          GH_AW_AGENTIC_EXECUTION_OUTCOME: ${{ steps.agentic_execution.outcome }}
          GH_AW_ENGINE_STEP_TIMEOUT_MINUTES: ${{ fromJSON(vars.GH_AW_DEFAULT_TIMEOUT_MINUTES || '20') }}
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'detect_agent_errors.cjs'));
            await main();
      - name: Configure Git credentials
        env:
          GITHUB_REPOSITORY: ${{ github.repository }}
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_TOKEN: ${{ github.token }}
        run: bash "${RUNNER_TEMP}/gh-aw/actions/configure_git_credentials.sh"
      - name: Copy Copilot session state files to logs
        if: always()
        continue-on-error: true
        run: bash "${RUNNER_TEMP}/gh-aw/actions/copy_copilot_session_state.sh"
      - name: Stop MCP Gateway
        if: always()
        continue-on-error: true
        env:
          MCP_GATEWAY_PORT: ${{ steps.start-mcp-gateway.outputs.gateway-port }}
          MCP_GATEWAY_AGENT_ID: ${{ steps.start-mcp-gateway.outputs.gateway-agent-id }}
          GATEWAY_PID: ${{ steps.start-mcp-gateway.outputs.gateway-pid }}
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/stop_mcp_gateway.sh" "$GATEWAY_PID"
      - name: Redact secrets in logs
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'redact_secrets.cjs'));
            await main();
        env:
          GH_AW_SECRET_NAMES: 'COPILOT_GITHUB_TOKEN,GH_AW_GITHUB_MCP_SERVER_TOKEN,GH_AW_GITHUB_TOKEN,GITHUB_TOKEN'
          SECRET_COPILOT_GITHUB_TOKEN: ${{ secrets.COPILOT_GITHUB_TOKEN }}
          SECRET_GH_AW_GITHUB_MCP_SERVER_TOKEN: ${{ secrets.GH_AW_GITHUB_MCP_SERVER_TOKEN }}
          SECRET_GH_AW_GITHUB_TOKEN: ${{ secrets.GH_AW_GITHUB_TOKEN }}
          SECRET_GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      - name: Append agent step summary
        if: always()
        run: bash "${RUNNER_TEMP}/gh-aw/actions/append_agent_step_summary.sh"
      - name: Copy Safe Outputs
        if: always()
        env:
          GH_AW_SAFE_OUTPUTS: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS }}
        run: |
          mkdir -p /tmp/gh-aw
          cp "$GH_AW_SAFE_OUTPUTS" /tmp/gh-aw/safeoutputs.jsonl 2>/dev/null || true
      - name: Ingest agent output
        id: collect_output
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_SAFE_OUTPUTS: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS }}
          GH_AW_ALLOWED_DOMAINS: "api.snapcraft.io,archive.ubuntu.com,azure.archive.ubuntu.com,codeload.github.com,crl.geotrust.com,crl.globalsign.com,crl.identrust.com,crl.sectigo.com,crl.thawte.com,crl.usertrust.com,crl.verisign.com,crl3.digicert.com,crl4.digicert.com,crls.ssl.com,github.com,json-schema.org,json.schemastore.org,keyserver.ubuntu.com,ocsp.digicert.com,ocsp.geotrust.com,ocsp.globalsign.com,ocsp.identrust.com,ocsp.sectigo.com,ocsp.ssl.com,ocsp.thawte.com,ocsp.usertrust.com,ocsp.verisign.com,packagecloud.io,packages.cloud.google.com,packages.microsoft.com,ppa.launchpad.net,raw.githubusercontent.com,release-assets.githubusercontent.com,s.symcb.com,s.symcd.com,security.ubuntu.com,ts-crl.ws.symantec.com,ts-ocsp.ws.symantec.com,www.googleapis.com"
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_API_URL: ${{ github.api_url }}
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'collect_ndjson_output.cjs'));
            await main();
      - name: Parse agent logs for step summary
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: /tmp/gh-aw/sandbox/agent/logs/
          GH_AW_SAFE_OUTPUTS: ${{ steps.set-runtime-paths.outputs.GH_AW_SAFE_OUTPUTS }}
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'parse_copilot_log.cjs'));
            await main();
      - name: Parse MCP Gateway logs for step summary
        if: always()
        id: parse-mcp-gateway
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'parse_mcp_gateway_log.cjs'));
            await main();
      - name: Print firewall logs
        if: always()
        continue-on-error: true
        env:
          AWF_LOGS_DIR: /tmp/gh-aw/sandbox/firewall/logs
        run: bash "${RUNNER_TEMP}/gh-aw/actions/print_firewall_logs.sh" --rootless
      - name: Parse token usage for step summary
        if: always()
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'parse_token_usage.cjs'));
            await main();
      - name: Print AWF reflect summary
        if: always()
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'awf_reflect_summary.cjs'));
            await main();
      - name: Generate observability summary
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'generate_observability_summary.cjs'));
            await main(core);
      - name: Write agent output placeholder if missing
        if: always()
        run: |
          if [ ! -f /tmp/gh-aw/agent_output.json ]; then
            echo '{"items":[]}' > /tmp/gh-aw/agent_output.json
          fi
      # Small dedicated copy of the agent output so safe-output processing
      # survives a failed or timed-out upload of the larger agent artifact
      - name: Upload agent output fallback artifact
        if: always()
        continue-on-error: true
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: agent-output-fallback
          path: |
            /tmp/gh-aw/agent_output.json
            /tmp/gh-aw/safeoutputs.jsonl
          if-no-files-found: ignore
      - name: Upload agent artifacts
        if: always()
        continue-on-error: true
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: agent
          path: |
            /tmp/gh-aw/aw-prompts/prompt.txt
            /tmp/gh-aw/sandbox/agent/logs/
            /tmp/gh-aw/redacted-urls.log
            /tmp/gh-aw/mcp-logs/
            /tmp/gh-aw/proxy-logs/
            !/tmp/gh-aw/proxy-logs/proxy-tls/
            /tmp/gh-aw/agent_usage.json
            /tmp/gh-aw/agent-stdio.log
            /tmp/gh-aw/pre-agent-audit.txt
            /tmp/gh-aw/github_rate_limits.jsonl
            /tmp/gh-aw/otel.jsonl
            /tmp/gh-aw/otlp-export-errors.jsonl
            /tmp/gh-aw/safeoutputs.jsonl
            /tmp/gh-aw/agent_output.json
            /tmp/gh-aw/aw-*.patch
            /tmp/gh-aw/aw-*.bundle
            /tmp/gh-aw/awf-config.json
            /tmp/gh-aw/sandbox/firewall/logs/
            /tmp/gh-aw/sandbox/firewall/audit/
            /tmp/gh-aw/sandbox/firewall/awf-reflect.json
          if-no-files-found: ignore

  conclusion:
    needs:
      - activation
      - agent
      - detection
      - safe_outputs
    if: >
      always() && (needs.agent.result != 'skipped' || needs.activation.outputs.lockdown_check_failed == 'true' ||
      needs.activation.outputs.oauth_token_check_failed == 'true' || needs.activation.outputs.stale_lock_file_failed == 'true' ||
      needs.activation.outputs.secret_verification_result == 'failed' || needs.activation.outputs.daily_ai_credits_exceeded == 'true')
    runs-on: ubuntu-slim
    permissions:
      actions: read
      contents: write
      issues: write
      pull-requests: write
    concurrency:
      group: "gh-aw-conclusion-add-community-bundle"
      cancel-in-progress: false
      queue: max
    env:
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
    outputs:
      incomplete_count: ${{ steps.report_incomplete.outputs.incomplete_count }}
      noop_message: ${{ steps.noop.outputs.noop_message }}
      tools_reported: ${{ steps.missing_tool.outputs.tools_reported }}
      total_count: ${{ steps.missing_tool.outputs.total_count }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
          trace-id: ${{ needs.activation.outputs.setup-trace-id }}
          parent-span-id: ${{ needs.activation.outputs.setup-parent-span-id || needs.activation.outputs.setup-span-id }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Mark bundle submission passed after PR creation
        if: needs.safe_outputs.result == 'success' && needs.safe_outputs.outputs.created_pr_number != ''
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const issue = { ...context.repo, issue_number: context.payload.issue.number };
            const labels = await github.paginate(github.rest.issues.listLabelsOnIssue, issue);
            for (const name of ['validation-failed', 'needs-info']) {
              if (labels.some(label => label.name === name)) {
                await github.rest.issues.removeLabel({ ...issue, name });
              }
            }
            await github.rest.issues.addLabels({ ...issue, labels: ['validation-passed'] });
      - name: Download agent output artifact
        id: download-agent-output
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: "{agent,agent-output-fallback}"
          merge-multiple: true
          path: /tmp/gh-aw/
      - name: Setup agent output environment variable
        id: setup-agent-output-env
        if: steps.download-agent-output.outcome == 'success'
        run: |
          mkdir -p /tmp/gh-aw/
          find "/tmp/gh-aw/" -type f -print
          if [ -f "/tmp/gh-aw/agent_output.json" ]; then
            echo "GH_AW_AGENT_OUTPUT=/tmp/gh-aw/agent_output.json" >> "$GITHUB_OUTPUT"
          fi
      - name: Download detection artifact
        id: download-detection-artifact
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: detection
          path: /tmp/gh-aw/threat-detection/
      - name: Download Safe Outputs Items Manifest
        id: download-safe-outputs-manifest
        if: always()
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: safe-outputs-items
          merge-multiple: true
          path: /tmp/gh-aw/
      - name: Collect usage artifact files
        if: always()
        continue-on-error: true
        run: bash "${RUNNER_TEMP}/gh-aw/actions/collect_usage_artifact_files.sh"
      - name: Upload usage artifact
        if: always()
        continue-on-error: true
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: usage
          path: |
            /tmp/gh-aw/usage/aw_info.json
            /tmp/gh-aw/usage/aw-info.jsonl
            /tmp/gh-aw/usage/agent_usage.json
            /tmp/gh-aw/usage/agent_usage.jsonl
            /tmp/gh-aw/usage/detection_usage.jsonl
            /tmp/gh-aw/usage/evals.jsonl
            /tmp/gh-aw/usage/graders/grader_manifest.json
            /tmp/gh-aw/usage/graders/grader_results.json
            /tmp/gh-aw/usage/github_rate_limits.jsonl
            /tmp/gh-aw/usage/agent/token_usage.jsonl
            /tmp/gh-aw/usage/detection/token_usage.jsonl
            /tmp/gh-aw/usage/activity/summary.json
          if-no-files-found: ignore
      - name: Restore daily AIC usage cache
        id: restore-daily-aic-cache-conclusion
        if: always()
        continue-on-error: true
        uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          key: agentic-workflow-usage-addcommunitybundle-${{ github.run_id }}
          restore-keys: agentic-workflow-usage-addcommunitybundle-
          path: /tmp/gh-aw/agentic-workflow-usage-cache.jsonl
      - name: Write daily AIC usage cache entry
        id: write-daily-aic-cache
        if: always()
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          github-token: ${{ github.token }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context);
            const { main } = require(path.join(actionsDir, 'write_daily_aic_usage_cache.cjs'));
            await main();
      - name: Save daily AIC usage cache
        id: save-daily-aic-cache
        if: always()
        continue-on-error: true
        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          key: agentic-workflow-usage-addcommunitybundle-${{ github.run_id }}
          path: /tmp/gh-aw/agentic-workflow-usage-cache.jsonl
      - name: Upload daily AIC usage cache artifact
        id: upload-daily-aic-cache
        if: always()
        continue-on-error: true
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: aic-usage-cache
          path: /tmp/gh-aw/agentic-workflow-usage-cache.jsonl
          if-no-files-found: ignore
          retention-days: 7
      - name: Process no-op messages
        id: noop
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_NOOP_MAX: "1"
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
          GH_AW_RUN_URL: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
          GH_AW_AGENT_CONCLUSION: ${{ needs.agent.result }}
          GH_AW_NOOP_REPORT_AS_ISSUE: "false"
          GH_AW_AIC: ${{ needs.agent.outputs.aic }}
          GH_AW_THREAT_DETECTION_AIC: ${{ needs.detection.outputs.aic }}
          GH_AW_AMBIENT_CONTEXT: ${{ needs.agent.outputs.ambient_context }}
          GH_AW_WORKFLOW_ID: "add-community-bundle"
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'handle_noop_message.cjs'));
            await main();
      - name: Log detection run
        id: detection_runs
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
          GH_AW_RUN_URL: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
          GH_AW_DETECTION_CONCLUSION: ${{ needs.detection.outputs.detection_conclusion }}
          GH_AW_DETECTION_REASON: ${{ needs.detection.outputs.detection_reason }}
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'handle_detection_runs.cjs'));
            await main();
      - name: Record missing tool
        id: missing_tool
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_MISSING_TOOL_CREATE_ISSUE: "true"
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'missing_tool.cjs'));
            await main();
      - name: Record incomplete
        id: report_incomplete
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_REPORT_INCOMPLETE_CREATE_ISSUE: "true"
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'report_incomplete_handler.cjs'));
            await main();
      - name: Handle agent failure
        id: handle_agent_failure
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
          GH_AW_RUN_URL: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
          GH_AW_AGENT_CONCLUSION: ${{ needs.agent.result }}
          GH_AW_WORKFLOW_ID: "add-community-bundle"
          GH_AW_ACTION_FAILURE_ISSUE_EXPIRES_HOURS: "0"
          GH_AW_ENGINE_ID: "copilot"
          GH_AW_SECRET_VERIFICATION_RESULT: ${{ needs.activation.outputs.secret_verification_result }}
          GH_AW_ENGINE_SECRET_FAILURE_MESSAGE: "**Alternative**: If your organization has a Copilot subscription, you can avoid the need for a personal access token by adding a top-level `permissions` block to your workflow file. This enables Copilot inference through the org using the built-in GitHub Actions token.\n\n```yaml\npermissions:\n  copilot-requests: write\n```\n\nSee: https://github.github.com/gh-aw/reference/engines/#github-copilot-default"
          GH_AW_CHECKOUT_PR_SUCCESS: ${{ needs.agent.outputs.checkout_pr_success }}
          GH_AW_EFFECTIVE_TOKENS: ${{ needs.agent.outputs.effective_tokens || '' }}
          GH_AW_AI_CREDITS_RATE_LIMIT_ERROR: ${{ needs.agent.outputs.ai_credits_rate_limit_error || 'false' }}
          GH_AW_UNKNOWN_MODEL_AI_CREDITS: ${{ needs.agent.outputs.unknown_model_ai_credits || 'false' }}
          GH_AW_AIC: ${{ needs.agent.outputs.aic }}
          GH_AW_THREAT_DETECTION_AIC: ${{ needs.detection.outputs.aic }}
          GH_AW_MAX_AI_CREDITS: ${{ vars.GH_AW_DEFAULT_MAX_AI_CREDITS || '1000' }}
          GH_AW_INFERENCE_ACCESS_ERROR: ${{ needs.agent.outputs.inference_access_error }}
          GH_AW_MCP_POLICY_ERROR: ${{ needs.agent.outputs.mcp_policy_error }}
          GH_AW_AGENTIC_ENGINE_TIMEOUT: ${{ needs.agent.outputs.agentic_engine_timeout }}
          GH_AW_MODEL_NOT_SUPPORTED_ERROR: ${{ needs.agent.outputs.model_not_supported_error }}
          GH_AW_HTTP_400_RESPONSE_ERROR: ${{ needs.agent.outputs.http_400_response_error }}
          GH_AW_MAX_CACHE_MISSES_EXCEEDED: ${{ needs.agent.outputs.max_cache_misses_exceeded }}
          GH_AW_MISSING_MODEL_PRICING_ERROR: ${{ needs.agent.outputs.missing_model_pricing_error }}
          GH_AW_MISSING_MODEL_PRICING_MODEL_NAME: ${{ needs.agent.outputs.missing_model_pricing_model_name }}
          GH_AW_SHELL_EXPANSION_GUARD_REJECTED: ${{ needs.agent.outputs.shell_expansion_guard_rejected }}
          GH_AW_ENGINE_API_HOSTS: "api.enterprise.githubcopilot.com,api.githubcopilot.com,api.business.githubcopilot.com,api.individual.githubcopilot.com"
          GH_AW_CODE_PUSH_FAILURE_ERRORS: ${{ needs.safe_outputs.outputs.code_push_failure_errors }}
          GH_AW_CODE_PUSH_FAILURE_COUNT: ${{ needs.safe_outputs.outputs.code_push_failure_count }}
          GH_AW_LOCKDOWN_CHECK_FAILED: ${{ needs.activation.outputs.lockdown_check_failed }}
          GH_AW_OAUTH_TOKEN_CHECK_FAILED: ${{ needs.activation.outputs.oauth_token_check_failed }}
          GH_AW_STALE_LOCK_FILE_FAILED: ${{ needs.activation.outputs.stale_lock_file_failed }}
          GH_AW_DAILY_AI_CREDITS_EXCEEDED: ${{ needs.activation.outputs.daily_ai_credits_exceeded }}
          GH_AW_DAILY_AI_CREDITS_TOTAL_EFFECTIVE_TOKENS: ${{ needs.activation.outputs.daily_ai_credits_total_effective_tokens }}
          GH_AW_DAILY_AI_CREDITS_THRESHOLD: ${{ needs.activation.outputs.daily_ai_credits_threshold }}
          GH_AW_GROUP_REPORTS: "false"
          GH_AW_FAILURE_REPORT_AS_ISSUE: "true"
          GH_AW_MISSING_TOOL_REPORT_AS_FAILURE: "true"
          GH_AW_MISSING_DATA_REPORT_AS_FAILURE: "true"
          GH_AW_TIMEOUT_MINUTES: "${{ fromJSON(vars.GH_AW_DEFAULT_TIMEOUT_MINUTES || '20') }}"
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'handle_agent_failure.cjs'));
            await main();
      - name: Report failed jobs
        id: report_failed_jobs
        if: always()
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
          GH_AW_RUN_URL: ${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}
          GH_AW_REPORT_FAILED_JOBS: "true"
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'report_failed_jobs.cjs'));
            await main();

  detection:
    needs:
      - activation
      - agent
    if: always() && needs.agent.result != 'skipped'
    runs-on: ubuntu-latest
    permissions:
      contents: read
    timeout-minutes: 10
    env:
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
    outputs:
      aic: ${{ steps.parse_detection_token_usage.outputs.aic }}
      detection_conclusion: ${{ steps.detection_conclusion.outputs.conclusion }}
      detection_reason: ${{ steps.detection_conclusion.outputs.reason }}
      detection_success: ${{ steps.detection_conclusion.outputs.success }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
          trace-id: ${{ needs.activation.outputs.setup-trace-id }}
          parent-span-id: ${{ needs.activation.outputs.setup-parent-span-id || needs.activation.outputs.setup-span-id }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Download activation artifact
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: activation
          path: /tmp/gh-aw
      - name: Download agent output artifact
        id: download-agent-output
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: "{agent,agent-output-fallback}"
          merge-multiple: true
          path: /tmp/gh-aw/
      - name: Setup agent output environment variable
        id: setup-agent-output-env
        if: steps.download-agent-output.outcome == 'success'
        run: |
          mkdir -p /tmp/gh-aw/
          find "/tmp/gh-aw/" -type f -print
          if [ -f "/tmp/gh-aw/agent_output.json" ]; then
            echo "GH_AW_AGENT_OUTPUT=/tmp/gh-aw/agent_output.json" >> "$GITHUB_OUTPUT"
          fi
      - name: Checkout repository for patch context
        if: needs.agent.outputs.has_patch == 'true'
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      # --- Threat Detection ---
      - name: Clean stale firewall files from agent artifact
        run: |
          rm -rf /tmp/gh-aw/sandbox/firewall/logs
          rm -rf /tmp/gh-aw/sandbox/firewall/audit
      - name: Download container images
        run: bash "${RUNNER_TEMP}/gh-aw/actions/download_docker_images.sh" ghcr.io/github/gh-aw-firewall/agent:0.28.14@sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98 ghcr.io/github/gh-aw-firewall/api-proxy:0.28.14@sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5 ghcr.io/github/gh-aw-firewall/squid:0.28.14@sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5
      - name: Check if detection needed
        id: detection_guard
        if: always()
        env:
          OUTPUT_TYPES: ${{ needs.agent.outputs.output_types }}
          HAS_PATCH: ${{ needs.agent.outputs.has_patch }}
        run: |
          if [[ -n "$OUTPUT_TYPES" || "$HAS_PATCH" == "true" ]]; then
            echo "run_detection=true" >> "$GITHUB_OUTPUT"
            echo "Detection will run: output_types=$OUTPUT_TYPES, has_patch=$HAS_PATCH"
          else
            echo "run_detection=false" >> "$GITHUB_OUTPUT"
            echo "Detection skipped: no agent outputs or patches to analyze"
          fi
      - name: Clear MCP Config for detection
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        run: |
          rm -f "${RUNNER_TEMP}/gh-aw/mcp-config/mcp-servers.json"
          rm -f "$HOME/.copilot/mcp-config.json"
          rm -f "$GITHUB_WORKSPACE/.gemini/settings.json"
      - name: Prepare threat detection files
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/prepare_threat_detection_files.sh"
      - name: Setup threat detection
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          WORKFLOW_DESCRIPTION: "Process community bundle submission issues - validate, add to catalog, and open a PR for maintainer review"
          HAS_PATCH: ${{ needs.agent.outputs.has_patch }}
          GH_AW_DETECTION_CONTINUE_ON_ERROR: "false"
          GH_AW_DETECTION_SKIP_PROMPT_SUMMARY: "true"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'setup_threat_detection.cjs'));
            await main();
      - name: Ensure threat-detection directory and log
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        run: |
          mkdir -p /tmp/gh-aw/threat-detection
          touch /tmp/gh-aw/threat-detection/detection.log
      - name: Install AWF binary
        run: bash "${RUNNER_TEMP}/gh-aw/actions/install_awf_binary.sh" v0.28.14 --rootless
      - name: Setup Node.js
        uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: '24'
          package-manager-cache: false
      - name: Install GitHub Copilot CLI
        run: bash "${RUNNER_TEMP}/gh-aw/actions/install_copilot_cli.sh"
        env:
          GH_HOST: github.com
          GH_AW_COMPILED_VERSION: v0.88.7
      - name: Install threat-detect binary
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/install_threat_detect_binary.sh" v0.5.1
      - name: Execute threat detection with AWF
        id: detection_agentic_execution
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        continue-on-error: true
        timeout-minutes: 10
        env:
          AWF_REFLECT_ENABLED: 1
          COPILOT_AGENT_RUNNER_TYPE: STANDALONE
          COPILOT_DUMMY_BYOK: dummy-byok-key-for-offline-mode
          COPILOT_GITHUB_TOKEN: ${{ secrets.COPILOT_GITHUB_TOKEN }}
          COPILOT_MODEL: detection
          GH_AW_HARNESS_MAX_RETRIES: 0
          GH_AW_LLM_PROVIDER: github
          GH_AW_MAX_AI_CREDITS: ${{ vars.GH_AW_DEFAULT_DETECTION_MAX_AI_CREDITS || '400' }}
          GH_AW_MAX_TURNS: ${{ vars.GH_AW_DEFAULT_MAX_TURNS || '' }}
          GH_AW_PHASE: detection
          GH_AW_PROMPT: /tmp/gh-aw/aw-prompts/prompt.txt
          GH_AW_TIMEOUT_MINUTES: 10
          GH_AW_VERSION: v0.88.7
          GITHUB_API_URL: ${{ github.api_url }}
          GITHUB_AW: true
          GITHUB_COPILOT_INTEGRATION_ID: agentic-workflows
          GITHUB_HEAD_REF: ${{ github.head_ref }}
          GITHUB_REF_NAME: ${{ github.ref_name }}
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_STEP_SUMMARY: /tmp/gh-aw/agent-step-summary.md
          GITHUB_WORKSPACE: ${{ github.workspace }}
          GIT_AUTHOR_EMAIL: github-actions[bot]@users.noreply.github.com
          GIT_AUTHOR_NAME: github-actions[bot]
          GIT_COMMITTER_EMAIL: github-actions[bot]@users.noreply.github.com
          GIT_COMMITTER_NAME: github-actions[bot]
          RUNNER_TEMP: ${{ runner.temp }}
          TRACEPARENT: ${{ env.GITHUB_AW_OTEL_TRACE_ID != '' && env.GITHUB_AW_OTEL_PARENT_SPAN_ID != '' && format('00-{0}-{1}-01', env.GITHUB_AW_OTEL_TRACE_ID, env.GITHUB_AW_OTEL_PARENT_SPAN_ID) || '' }}
          WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          WORKFLOW_DESCRIPTION: "Process community bundle submission issues - validate, add to catalog, and open a PR for maintainer review"
          HAS_PATCH: ${{ needs.agent.outputs.has_patch }}
          GH_AW_DETECTION_CONTINUE_ON_ERROR: "false"
        run: |
          set -o pipefail
          printf '%s' "$(date +%s%3N)" > /tmp/gh-aw/agent_cli_start_ms.txt
          GH_AW_COPILOT_SRC="$(command -v copilot 2>/dev/null || true)"
          if [ -z "$GH_AW_COPILOT_SRC" ] || [ ! -x "$GH_AW_COPILOT_SRC" ]; then
            echo "GitHub Copilot CLI executable not found on PATH after installation" >&2
            exit 127
          fi
          GH_AW_COPILOT_BIN="${RUNNER_TEMP}/gh-aw/bin/copilot"
          mkdir -p "${RUNNER_TEMP}/gh-aw/bin"
          if [ "$GH_AW_COPILOT_SRC" != "$GH_AW_COPILOT_BIN" ]; then
            cp "$GH_AW_COPILOT_SRC" "$GH_AW_COPILOT_BIN"
          fi
          chmod 755 "$GH_AW_COPILOT_BIN"

          (umask 177 && touch /tmp/gh-aw/threat-detection/detection.log)
          GH_AW_MAX_AI_CREDITS="${GH_AW_MAX_AI_CREDITS:-400}"
          if [[ ! "$GH_AW_MAX_AI_CREDITS" =~ ^[0-9]+$ ]]; then
            GH_AW_MAX_AI_CREDITS="400"
          fi
          printf '%s\n' "{\"\$schema\":\"https://github.com/github/gh-aw-firewall/releases/download/v0.28.14/awf-config.schema.json\",\"apiProxy\":{\"enabled\":true,\"enableTokenSteering\":true,\"maxRuns\":500,\"maxAiCredits\":${GH_AW_MAX_AI_CREDITS},\"maxCacheMisses\":5,\"models\":{\"agent\":[\"sonnet-6x\",\"gpt-5.4\",\"gpt-5.5\",\"gpt-5.6\",\"gpt-5.3\",\"gemini-pro\",\"any\"],\"antigravity\":[\"copilot/antigravity*\",\"google/antigravity*\",\"gemini/antigravity*\"],\"any\":[\"copilot/*\",\"anthropic/*\",\"openai/*\",\"google/*\",\"gemini/*\"],\"auto\":[\"copilot/auto\",\"large\"],\"claude\":[\"agent\"],\"codex\":[\"agent\"],\"coding\":[\"copilot/gpt-5*codex*\",\"openai/gpt-5*codex*\",\"gpt-5-codex\",\"kimi\"],\"computer-use\":[\"copilot/*computer-use*\",\"google/*computer-use*\",\"gemini/*computer-use*\",\"openai/*computer-use*\"],\"copilot\":[\"agent\"],\"deep-research\":[\"copilot/deep-research*\",\"copilot/o3-deep-research*\",\"copilot/o4-mini-deep-research*\",\"google/deep-research*\",\"gemini/deep-research*\",\"openai/o3-deep-research*\",\"openai/o4-mini-deep-research*\"],\"detection\":[\"small\"],\"evals\":[\"small\"],\"fable\":[\"copilot/*fable*\",\"anthropic/*fable*\"],\"gemini\":[\"agent\"],\"gemini-3-flash\":[\"copilot/gemini-3*flash*\",\"google/gemini-3*flash*\",\"gemini/gemini-3*flash*\"],\"gemini-3-pro\":[\"copilot/gemini-3*pro*\",\"google/gemini-3*pro*\",\"google/nano-banana*\",\"gemini/gemini-3*pro*\"],\"gemini-3.1-flash\":[\"copilot/gemini-3.1*flash*\",\"google/gemini-3.1*flash*\",\"gemini/gemini-3.1*flash*\"],\"gemini-3.1-pro\":[\"copilot/gemini-3.1*pro*\",\"google/gemini-3.1*pro*\",\"gemini/gemini-3.1*pro*\"],\"gemini-3.5-flash\":[\"copilot/gemini-3.5*flash*\",\"google/gemini-3.5*flash*\",\"gemini/gemini-3.5*flash*\"],\"gemini-3.6-flash\":[\"copilot/gemini-3.6*flash*\",\"google/gemini-3.6*flash*\",\"gemini/gemini-3.6*flash*\"],\"gemini-3.7-flash\":[\"copilot/gemini-3.7*flash*\",\"google/gemini-3.7*flash*\",\"gemini/gemini-3.7*flash*\"],\"gemini-flash\":[\"copilot/gemini-*flash*\",\"google/gemini-*flash*\",\"gemini/gemini-*flash*\"],\"gemini-flash-lite\":[\"copilot/gemini-*flash*lite*\",\"google/gemini-*flash*lite*\",\"gemini/gemini-*flash*lite*\"],\"gemini-omni\":[\"copilot/gemini-omni*\",\"google/gemini-omni*\",\"gemini/gemini-omni*\"],\"gemini-pro\":[\"copilot/gemini-*pro*\",\"google/gemini-*pro*\",\"gemini/gemini-*pro*\"],\"gemma\":[\"copilot/gemma*\",\"google/gemma*\",\"gemini/gemma*\"],\"gpt-5\":[\"copilot/gpt-5*\",\"openai/gpt-5*\"],\"gpt-5-codex\":[\"copilot/gpt-5*codex*\",\"openai/gpt-5*codex*\"],\"gpt-5-mini\":[\"copilot/gpt-5*mini*\",\"openai/gpt-5*mini*\"],\"gpt-5-nano\":[\"copilot/gpt-5*nano*\",\"openai/gpt-5*nano*\"],\"gpt-5-pro\":[\"copilot/gpt-5*pro*\",\"openai/gpt-5*pro*\"],\"gpt-5.1\":[\"copilot/gpt-5.1*\",\"openai/gpt-5.1*\"],\"gpt-5.2\":[\"copilot/gpt-5.2*\",\"openai/gpt-5.2*\"],\"gpt-5.3\":[\"copilot/gpt-5.3*\",\"openai/gpt-5.3*\"],\"gpt-5.4\":[\"copilot/gpt-5.4*\",\"openai/gpt-5.4*\"],\"gpt-5.5\":[\"copilot/gpt-5.5*\",\"openai/gpt-5.5*\"],\"gpt-5.6\":[\"copilot/gpt-5.6*\",\"openai/gpt-5.6*\"],\"grok\":[\"copilot/*grok*\",\"openai/*grok*\"],\"haiku\":[\"copilot/*haiku*\",\"anthropic/*haiku*\"],\"image-generation\":[\"copilot/gpt-image*\",\"openai/gpt-image*\",\"openai/chatgpt-image*\",\"copilot/gemini-*image*\",\"google/gemini-*image*\",\"gemini/gemini-*image*\",\"google/imagen*\"],\"kimi\":[\"copilot/kimi*\",\"openai/kimi*\"],\"kiwi\":[\"copilot/kiwi*\",\"openai/kiwi*\"],\"large\":[\"sonnet\",\"gpt-5-pro\",\"gpt-5\",\"gemini-pro\"],\"lyria\":[\"google/lyria*\",\"gemini/lyria*\",\"copilot/lyria*\"],\"mai-code\":[\"copilot/MAI-Code*\",\"copilot/mai-code*\",\"openai/MAI-Code*\"],\"mai-code-1-flash-picker\":[\"copilot/MAI-Code-1-Flash-picker*\",\"copilot/mai-code-1-flash-picker*\",\"openai/MAI-Code-1-Flash-picker*\"],\"mini\":[\"haiku\",\"gpt-5-mini\",\"gpt-5-nano\",\"gemini-flash-lite\"],\"nano-banana\":[\"copilot/nano-banana*\",\"google/nano-banana*\",\"gemini/nano-banana*\"],\"opus\":[\"copilot/*opus*\",\"anthropic/*opus*\"],\"opusplan\":[\"opus?effort=high\"],\"raptor-mini\":[\"copilot/raptor*\",\"openai/raptor*\"],\"reasoning\":[\"copilot/o1*\",\"copilot/o3*\",\"copilot/o4*\",\"openai/o1*\",\"openai/o3*\",\"openai/o4*\"],\"robotics\":[\"copilot/*robotics*\",\"google/*robotics*\",\"gemini/*robotics*\"],\"small\":[\"mini\"],\"small-agent\":[\"haiku\",\"gpt-5-mini\",\"gemini-flash\"],\"sonnet\":[\"copilot/*sonnet*\",\"anthropic/*sonnet*\"],\"sonnet-6x\":[\"copilot/*sonnet-4.5*\",\"copilot/*sonnet-4.6*\",\"copilot/*sonnet-5*\",\"copilot/*sonnet-4-5-*\",\"anthropic/*sonnet-4-5-*\",\"copilot/*sonnet-4-6*\",\"anthropic/*sonnet-4-6*\",\"anthropic/*sonnet-5*\"],\"summarization\":[\"haiku\",\"gpt-5-mini\",\"gemini-flash-lite\",\"mini\"],\"veo\":[\"google/veo*\",\"gemini/veo*\"],\"vision\":[\"copilot/gemini-*image*\",\"google/gemini-*image*\",\"gemini/gemini-*image*\",\"copilot/gemini-*flash*\",\"google/gemini-*flash*\",\"gemini/gemini-*flash*\"]}},\"container\":{\"imageTag\":\"0.28.14,squid=sha256:2ce8df3abf3e9b76e9c0cf5863da41f1ab3f89b20ad14b988806ab89e7bf2cd5,agent=sha256:f7df036c86575527b61f3f7df91c4412349a12b2a74988d929eafa2999230c98,api-proxy=sha256:6f95e2234dd9bd6333a8ff28ccea7ecf0204acd4a09108723844dbd2bf6268c5,cli-proxy=sha256:3a379c5e96e29499c815e9dd2a71334d01c326a9b73991c76544fda9cae35c34\"},\"logging\":{\"proxyLogsDir\":\"/tmp/gh-aw/sandbox/firewall/logs\",\"auditDir\":\"/tmp/gh-aw/sandbox/firewall/audit\"}}" > "${RUNNER_TEMP}/gh-aw/awf-config.json"
          cp "${RUNNER_TEMP}/gh-aw/awf-config.json" /tmp/gh-aw/awf-config.json
          export GH_AW_MODELS_JSON_PATH="/tmp/gh-aw/models.json"
          GH_AW_DOCKER_HOST=""
          if [[ "${DOCKER_HOST:-}" =~ ^tcp:// ]]; then
            GH_AW_DOCKER_HOST="${DOCKER_HOST}"
          fi
          if [[ "${DOCKER_HOST:-}" =~ ^tcp:// ]]; then
            _GH_AW_CHROOT_JSON=$(jq -c --arg src "${RUNNER_TEMP}/gh-aw" --arg user "$(id -un)" --argjson uid "$(id -u)" --argjson gid "$(id -g)" --arg home "${RUNNER_TEMP}/gh-aw/home" '.chroot={"binariesSourcePath":$src,"identity":{"user":$user,"uid":$uid,"gid":$gid,"home":$home}}' "${RUNNER_TEMP}/gh-aw/awf-config.json") || { echo "chroot config patch failed" >&2; exit 1; }
            printf '%s\n' "$_GH_AW_CHROOT_JSON" > "${RUNNER_TEMP}/gh-aw/awf-config.json"
          fi
          GH_AW_TOOL_CACHE_MOUNT=""
          GH_AW_TOOL_CACHE="${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE must be set}"
          if [ -d "$GH_AW_TOOL_CACHE" ]; then
            if [[ "$GH_AW_TOOL_CACHE" != /opt/* ]]; then
              GH_AW_TOOL_CACHE_MOUNT="$GH_AW_TOOL_CACHE:$GH_AW_TOOL_CACHE:ro"
            fi
          fi
          # shellcheck disable=SC1003,SC2016,SC2086
          awf --config "${RUNNER_TEMP}/gh-aw/awf-config.json" --container-workdir "${GITHUB_WORKSPACE}" --mount "${RUNNER_TEMP}/gh-aw:${RUNNER_TEMP}/gh-aw:ro" --mount "${RUNNER_TEMP}/gh-aw:/host${RUNNER_TEMP}/gh-aw:ro" ${GH_AW_TOOL_CACHE_MOUNT:+--mount "$GH_AW_TOOL_CACHE_MOUNT"} ${GH_AW_DOCKER_HOST:+--docker-host "$GH_AW_DOCKER_HOST"} --env-all --exclude-env ACTIONS_ID_TOKEN_REQUEST_TOKEN --exclude-env ACTIONS_ID_TOKEN_REQUEST_URL --exclude-env COPILOT_GITHUB_TOKEN --mount /tmp/gh-aw:/tmp/gh-aw:rw --mount /tmp/gh-aw/threat-detection:/tmp/gh-aw/threat-detection:rw --log-level info --skip-pull \
            -- /bin/bash -c 'set +o histexpand; export PATH="${RUNNER_TEMP}/gh-aw/bin:$PATH" && : "${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE must be set}"; GH_AW_TOOL_CACHE="$RUNNER_TOOL_CACHE"; GH_AW_TOOL_BINS="$(find "$GH_AW_TOOL_CACHE" -maxdepth 5 -type d -name bin 2>/dev/null | tr '\''\n'\'' '\'':'\'')"; GH_AW_TOOL_BINS="${GH_AW_TOOL_BINS%:}"; export PATH="$PATH${GH_AW_TOOL_BINS:+:}$GH_AW_TOOL_BINS"; [ -n "$GOROOT" ] && export PATH="$GOROOT/bin:$PATH" || true; [ -n "$ERLANG_HOME" ] && export PATH="$ERLANG_HOME/bin:$PATH" || true && threat-detect --engine copilot --output /tmp/gh-aw/threat-detection/detection_result.json /tmp/gh-aw/threat-detection' 2>&1 | tee -a /tmp/gh-aw/threat-detection/detection.log
      - name: Render detection log
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'render_detection_log.cjs'));
            await main();
      - name: Copy detection firewall logs
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        continue-on-error: true
        run: |
          mkdir -p /tmp/gh-aw/threat-detection/sandbox/firewall
          if [ -d /tmp/gh-aw/sandbox/firewall/logs ]; then mkdir -p /tmp/gh-aw/threat-detection/sandbox/firewall/logs && cp -r /tmp/gh-aw/sandbox/firewall/logs/. /tmp/gh-aw/threat-detection/sandbox/firewall/logs/; fi
          if [ -d /tmp/gh-aw/sandbox/firewall/audit ]; then mkdir -p /tmp/gh-aw/threat-detection/sandbox/firewall/audit && cp -r /tmp/gh-aw/sandbox/firewall/audit/. /tmp/gh-aw/threat-detection/sandbox/firewall/audit/; fi
      - name: Upload threat detection artifact
        if: always() && steps.detection_guard.outputs.run_detection == 'true'
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: detection
          path: |
            /tmp/gh-aw/threat-detection/detection_result.json
            /tmp/gh-aw/threat-detection/sandbox/firewall/logs/
            /tmp/gh-aw/threat-detection/sandbox/firewall/audit/
          if-no-files-found: ignore
      - name: Parse threat detection token usage for step summary
        id: parse_detection_token_usage
        if: always()
        continue-on-error: true
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_TOKEN_USAGE_SUMMARY_TITLE: Threat Detection Token Usage
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'parse_token_usage.cjs'));
            await main();
      - name: Conclude threat detection
        id: detection_conclusion
        if: always()
        env:
          RUN_DETECTION: ${{ steps.detection_guard.outputs.run_detection }}
          DETECTION_AGENTIC_EXECUTION_OUTCOME: ${{ steps.detection_agentic_execution.outcome }}
          GH_AW_DETECTION_CONTINUE_ON_ERROR: "false"
        run: |
          bash "${RUNNER_TEMP}/gh-aw/actions/conclude_threat_detection.sh" /tmp/gh-aw/threat-detection/detection_result.json

  pre_activation:
    if: github.event_name != 'issues' || github.event.action != 'labeled' || github.event.label.name == 'bundle-submission'
    runs-on: ubuntu-slim
    env:
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
    outputs:
      activated: ${{ steps.check_membership.outputs.is_team_member == 'true' && steps.check_skip_bots.outputs.skip_bots_ok == 'true' }}
      matched_command: ''
      setup-parent-span-id: ${{ steps.setup.outputs.parent-span-id || steps.setup.outputs.span-id }}
      setup-span-id: ${{ steps.setup.outputs.span-id }}
      setup-trace-id: ${{ steps.setup.outputs.trace-id }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Check team membership for workflow
        id: check_membership
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_REQUIRED_ROLES: "admin,maintainer,write"
        with:
          github-token: ${{ secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'check_membership.cjs'));
            await main();
      - name: Check skip-bots
        id: check_skip_bots
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_SKIP_BOTS: "github-actions,copilot-swe-agent,Copilot,copilot,@app/copilot-swe-agent,dependabot"
          GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
        with:
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'check_skip_bots.cjs'));
            await main();

  safe_outputs:
    needs:
      - activation
      - agent
      - detection
    if: (!cancelled()) && needs.agent.result != 'skipped' && needs.detection.result == 'success'
    runs-on: ubuntu-slim
    permissions:
      contents: write
      issues: write
      pull-requests: write
    timeout-minutes: 45
    env:
      GH_AW_AGENT_AIC: ${{ needs.agent.outputs.aic }}
      GH_AW_AIC: ${{ needs.agent.outputs.aic }}
      GH_AW_AMBIENT_CONTEXT: ${{ needs.agent.outputs.ambient_context }}
      GH_AW_CALLER_WORKFLOW_ID: "${{ github.repository }}/add-community-bundle"
      GH_AW_DETECTION_CONCLUSION: ${{ needs.detection.outputs.detection_conclusion }}
      GH_AW_DETECTION_REASON: ${{ needs.detection.outputs.detection_reason }}
      GH_AW_EFFECTIVE_TOKENS: ${{ needs.agent.outputs.effective_tokens }}
      GH_AW_ENGINE_ID: "copilot"
      GH_AW_ENGINE_MODEL: ${{ needs.agent.outputs.model }}
      GH_AW_RUNTIME_FEATURES: ${{ vars.GH_AW_RUNTIME_FEATURES }}
      GH_AW_THREAT_DETECTION_AIC: ${{ needs.detection.outputs.aic }}
      GH_AW_WORKFLOW_EMOJI: "📦"
      GH_AW_WORKFLOW_ID: "add-community-bundle"
      GH_AW_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
      GH_AW_WORKFLOW_SOURCE_URL: "${{ github.server_url }}/${{ github.repository }}/blob/${{ github.ref_name }}/.github/workflows/add-community-bundle.md"
    outputs:
      code_push_failure_count: ${{ steps.process_safe_outputs.outputs.code_push_failure_count }}
      code_push_failure_errors: ${{ steps.process_safe_outputs.outputs.code_push_failure_errors }}
      comment_id: ${{ steps.process_safe_outputs.outputs.comment_id }}
      comment_url: ${{ steps.process_safe_outputs.outputs.comment_url }}
      create_discussion_error_count: ${{ steps.process_safe_outputs.outputs.create_discussion_error_count }}
      create_discussion_errors: ${{ steps.process_safe_outputs.outputs.create_discussion_errors }}
      created_pr_number: ${{ steps.process_safe_outputs.outputs.created_pr_number }}
      created_pr_url: ${{ steps.process_safe_outputs.outputs.created_pr_url }}
      process_safe_outputs_items_applied: ${{ steps.process_safe_outputs.outputs.items_applied }}
      process_safe_outputs_items_cancelled: ${{ steps.process_safe_outputs.outputs.items_cancelled }}
      process_safe_outputs_items_deferred: ${{ steps.process_safe_outputs.outputs.items_deferred }}
      process_safe_outputs_items_failed: ${{ steps.process_safe_outputs.outputs.items_failed }}
      process_safe_outputs_items_skipped: ${{ steps.process_safe_outputs.outputs.items_skipped }}
      process_safe_outputs_items_succeeded: ${{ steps.process_safe_outputs.outputs.items_succeeded }}
      process_safe_outputs_items_warnings: ${{ steps.process_safe_outputs.outputs.items_warnings }}
      process_safe_outputs_processed_count: ${{ steps.process_safe_outputs.outputs.processed_count }}
      process_safe_outputs_status: ${{ steps.process_safe_outputs.outputs.status }}
      process_safe_outputs_temporary_id_map: ${{ steps.process_safe_outputs.outputs.temporary_id_map }}
    steps:
      - name: Setup Scripts
        id: setup
        uses: github/gh-aw-actions/setup@5e508589e03a7757a7e05b26e834292f5445bfb6 # v0.88.7
        with:
          destination: ${{ runner.temp }}/gh-aw/actions
          job-name: ${{ github.job }}
          trace-id: ${{ needs.activation.outputs.setup-trace-id }}
          parent-span-id: ${{ needs.activation.outputs.setup-parent-span-id || needs.activation.outputs.setup-span-id }}
        env:
          GH_AW_SETUP_WORKFLOW_NAME: "Add Community Bundle from Issue Submission"
          GH_AW_CURRENT_WORKFLOW_REF: ${{ github.repository }}/.github/workflows/add-community-bundle.lock.yml@${{ github.ref }}
          GH_AW_INFO_VERSION: "1.0.80"
          GH_AW_INFO_AWF_VERSION: "v0.28.14"
          GH_AW_INFO_ENGINE_ID: "copilot"
      - name: Mask OTLP telemetry headers
        run: bash "${RUNNER_TEMP}/gh-aw/actions/mask_otlp_headers.sh"
      - name: Download agent output artifact
        id: download-agent-output
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: "{agent,agent-output-fallback}"
          merge-multiple: true
          path: /tmp/gh-aw/
      - name: Setup agent output environment variable
        id: setup-agent-output-env
        if: steps.download-agent-output.outcome == 'success'
        run: |
          mkdir -p /tmp/gh-aw/
          find "/tmp/gh-aw/" -type f -print
          if [ -f "/tmp/gh-aw/agent_output.json" ]; then
            echo "GH_AW_AGENT_OUTPUT=/tmp/gh-aw/agent_output.json" >> "$GITHUB_OUTPUT"
          fi
      - name: Download patch artifact
        continue-on-error: true
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: agent
          path: /tmp/gh-aw/
      - name: Checkout repository
        if: (!cancelled()) && needs.agent.result != 'skipped' && contains(needs.agent.outputs.output_types, 'create_pull_request')
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: true
          fetch-depth: 0
          token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
      - name: Configure Git credentials
        if: (!cancelled()) && needs.agent.result != 'skipped' && contains(needs.agent.outputs.output_types, 'create_pull_request')
        env:
          GITHUB_REPOSITORY: ${{ github.repository }}
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GIT_TOKEN: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
        run: bash "${RUNNER_TEMP}/gh-aw/actions/configure_git_credentials.sh"
      - name: Configure GH_HOST for enterprise compatibility
        id: ghes-host-config
        shell: bash
        run: | # zizmor: ignore[github-env] - GITHUB_SERVER_URL is set by GitHub Actions, not user input.
          # Derive GH_HOST from GITHUB_SERVER_URL so the gh CLI targets the correct
          # GitHub instance (GHES/GHEC). On github.com this is a harmless no-op.
          GH_HOST="${GITHUB_SERVER_URL#https://}"
          GH_HOST="${GH_HOST#http://}"
          echo "GH_HOST=${GH_HOST}" >> "$GITHUB_ENV"
      - name: Process Safe Outputs
        id: process_safe_outputs
        uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9.0.0
        env:
          GH_AW_AGENT_OUTPUT: ${{ steps.setup-agent-output-env.outputs.GH_AW_AGENT_OUTPUT }}
          GH_AW_COMMENT_ID: ${{ needs.activation.outputs.comment_id }}
          GH_AW_ALLOWED_DOMAINS: "api.snapcraft.io,archive.ubuntu.com,azure.archive.ubuntu.com,codeload.github.com,crl.geotrust.com,crl.globalsign.com,crl.identrust.com,crl.sectigo.com,crl.thawte.com,crl.usertrust.com,crl.verisign.com,crl3.digicert.com,crl4.digicert.com,crls.ssl.com,github.com,json-schema.org,json.schemastore.org,keyserver.ubuntu.com,ocsp.digicert.com,ocsp.geotrust.com,ocsp.globalsign.com,ocsp.identrust.com,ocsp.sectigo.com,ocsp.ssl.com,ocsp.thawte.com,ocsp.usertrust.com,ocsp.verisign.com,packagecloud.io,packages.cloud.google.com,packages.microsoft.com,ppa.launchpad.net,raw.githubusercontent.com,release-assets.githubusercontent.com,s.symcb.com,s.symcd.com,security.ubuntu.com,ts-crl.ws.symantec.com,ts-ocsp.ws.symantec.com,www.googleapis.com"
          GITHUB_SERVER_URL: ${{ github.server_url }}
          GITHUB_API_URL: ${{ github.api_url }}
          GH_AW_SAFE_OUTPUTS_HANDLER_CONFIG: "{\"add_comment\":{\"max\":2},\"add_labels\":{\"allowed\":[\"bundle-submission\",\"validation-passed\",\"validation-failed\",\"needs-info\"],\"issue_intent\":false,\"max\":3},\"create_pull_request\":{\"allowed_files\":[\"bundles/catalog.community.json\"],\"draft\":true,\"labels\":[\"bundle-submission\",\"automated\"],\"max\":1,\"max_patch_files\":100,\"max_patch_size\":4096,\"protect_top_level_dot_folders\":true,\"protected_files\":[\"package.json\",\"bun.lockb\",\"bunfig.toml\",\"deno.json\",\"deno.jsonc\",\"deno.lock\",\"global.json\",\"NuGet.Config\",\"Directory.Packages.props\",\"mix.exs\",\"mix.lock\",\"go.mod\",\"go.sum\",\"stack.yaml\",\"stack.yaml.lock\",\"pom.xml\",\"build.gradle\",\"build.gradle.kts\",\"settings.gradle\",\"settings.gradle.kts\",\"gradle.properties\",\"package-lock.json\",\"yarn.lock\",\"pnpm-lock.yaml\",\"npm-shrinkwrap.json\",\"requirements.txt\",\"Pipfile\",\"Pipfile.lock\",\"pyproject.toml\",\"setup.py\",\"setup.cfg\",\"Gemfile\",\"Gemfile.lock\",\"uv.lock\",\"CODEOWNERS\",\"DESIGN.md\",\"CONTRIBUTING.md\",\"SECURITY.md\",\"CODE_OF_CONDUCT.md\",\"AGENTS.md\"],\"protected_files_policy\":\"blocked\",\"title_prefix\":\"[bundle] \"},\"create_report_incomplete_issue\":{},\"missing_data\":{},\"missing_tool\":{},\"noop\":{\"max\":1,\"report-as-issue\":\"false\"},\"remove_labels\":{\"allowed\":[\"validation-passed\",\"validation-failed\",\"needs-info\"]},\"report_incomplete\":{}}"
          GH_AW_CI_TRIGGER_TOKEN: ${{ secrets.GH_AW_CI_TRIGGER_TOKEN }}
        with:
          github-token: ${{ secrets.GH_AW_GITHUB_TOKEN || secrets.GITHUB_TOKEN }}
          script: |
            const path = require('path');
            const actionsDir = path.join(process.env.RUNNER_TEMP, 'gh-aw', 'actions');
            const { setupGlobals } = require(path.join(actionsDir, 'setup_globals.cjs'));
            setupGlobals(core, github, context, exec, io, getOctokit);
            const { main } = require(path.join(actionsDir, 'process_safe_outputs.cjs'));
            await main();
      - name: Upload Safe Outputs Items
        if: always()
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: safe-outputs-items
          path: |
            /tmp/gh-aw/safe-output-items.jsonl
            /tmp/gh-aw/temporary-id-map.json
            /tmp/gh-aw/safe-output-errors.json
          if-no-files-found: ignore


===== ARQUIVO: .github/workflows/catalog-assign.yml =====
name: "Catalog: Notify submission"

on:
  issues:
    types: [opened, labeled]

jobs:
  notify:
    if: >
      (github.event.action == 'opened' && (
        contains(github.event.issue.labels.*.name, 'extension-submission') ||
        contains(github.event.issue.labels.*.name, 'preset-submission') ||
        contains(github.event.issue.labels.*.name, 'bundle-submission') ||
        contains(github.event.issue.labels.*.name, 'workflow-step-submission')
      )) ||
      (github.event.action == 'labeled' && (
        github.event.label.name == 'extension-submission' ||
        github.event.label.name == 'preset-submission' ||
        github.event.label.name == 'bundle-submission' ||
        github.event.label.name == 'workflow-step-submission'
      ))
    runs-on: ubuntu-latest
    permissions:
      issues: write
    steps:
      - uses: actions/github-script@3a2844b7e9c422d3c10d287c895573f7108da1b3 # v9
        with:
          script: |
            const marker = '<!-- catalog-assign-bot -->';

            // Post team notification if not already posted
            const comments = await github.paginate(
              github.rest.issues.listComments,
              {
                owner: context.repo.owner,
                repo: context.repo.repo,
                issue_number: context.issue.number,
              }
            );
            if (!comments.some(c => c.body && c.body.includes(marker))) {
              await github.rest.issues.createComment({
                owner: context.repo.owner,
                repo: context.repo.repo,
                issue_number: context.issue.number,
                body: marker + '\ncc @github/spec-kit-maintainers — new catalog submission for review.',
              });
            }


===== ARQUIVO: .github/workflows/codeql.yml =====
name: "CodeQL"

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  analyze:
    name: Analyze
    runs-on: ubuntu-latest
    permissions:
      security-events: write
      contents: read
    strategy:
      fail-fast: false
      matrix:
        language: [ 'actions', 'python' ]
    steps:
      - name: Checkout repository
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - name: Initialize CodeQL
        uses: github/codeql-action/init@915412ff23e8b7659517e607487dbeae018f2934 # v4
        with:
          languages: ${{ matrix.language }}

      - name: Perform CodeQL Analysis
        uses: github/codeql-action/analyze@915412ff23e8b7659517e607487dbeae018f2934 # v4
        with:
          category: "/language:${{ matrix.language }}"


===== ARQUIVO: .github/workflows/docs.yml =====
# Build and deploy DocFX documentation to GitHub Pages
name: Deploy Documentation to Pages

on:
  # Runs on pushes targeting the default branch
  push:
    branches: ["main"]
    paths:
      - 'docs/**'
      - 'extensions/catalog.community.json'
      - 'integrations/catalog.community.json'
      - 'presets/catalog.community.json'
      - 'bundles/catalog.community.json'
      - 'workflows/catalog.community.json'
      - 'workflows/step-catalog.community.json'
      - '.github/workflows/docs.yml'

  # Allows you to run this workflow manually from the Actions tab
  workflow_dispatch:

  schedule:
    - cron: "17 4 * * 1"

# Sets permissions of the GITHUB_TOKEN to allow deployment to GitHub Pages
permissions:
  contents: read
  pages: write
  id-token: write

# Allow only one concurrent deployment, skipping runs queued between the run in-progress and latest queued.
# However, do NOT cancel in-progress runs as we want to allow these production deployments to complete.
concurrency:
  group: "pages"
  cancel-in-progress: false

jobs:
  # Build job
  build:
    if: github.repository == 'github/spec-kit'
    runs-on: ubuntu-latest
    steps:
      - name: Checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0 # Fetch all history for git info

      - name: Setup .NET
        uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: '8.x'

      - name: Setup DocFX
        run: dotnet tool install -g docfx

      - name: Generate community extension documentation
        run: python3 docs/generate_extensions.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Generate community integration documentation
        run: python3 docs/generate_integrations.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Generate community preset documentation
        run: python3 docs/generate_presets.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Generate community bundle documentation
        run: python3 docs/generate_bundles.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Generate community workflow documentation
        run: python3 docs/generate_workflows.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Generate community workflow step documentation
        run: python3 docs/generate_workflow_steps.py --fetch-stars
        env:
          GH_TOKEN: ${{ github.token }}

      - name: Build with DocFX
        run: |
          cd docs
          docfx docfx.json

      - name: Setup Pages
        uses: actions/configure-pages@45bfe0192ca1faeb007ade9deae92b16b8254a0d # v6

      - name: Upload artifact
        uses: actions/upload-pages-artifact@fc324d3547104276b827a68afc52ff2a11cc49c9 # v5
        with:
          path: 'docs/_site'

  # Deploy job
  deploy:
    if: github.repository == 'github/spec-kit'
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    runs-on: ubuntu-latest
    needs: build
    steps:
      - name: Deploy to GitHub Pages
        id: deployment
        uses: actions/deploy-pages@368f82528645a54fb793d4d04e342629a3f51346 # v5


===== ARQUIVO: .github/workflows/extension-version-guard.yml =====
name: Extension Version Guard

permissions:
  contents: read

# Bundled extensions only reach existing installs through a version bump:
# `specify extension update` compares the semver in extensions/catalog.json
# against the installed copy and reports "Up to date" whenever they match.
# Content changes shipped without a bump go silently stale on every
# project that already installed the extension (#4345). This guard turns
# "please remember to bump" into a merge requirement.
#
# Deliberately no `paths:` filter: a required status check that is skipped
# by path filtering stays in "Expected" state and blocks every PR that does
# not touch extensions/**. The check runs on every pull request instead and
# the script reports success when nothing under extensions/ changed.
on:
  pull_request:

jobs:
  version-bump:
    runs-on: ubuntu-latest
    steps:
      - name: Checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          # The pull_request checkout is GitHub's merge of the PR head into
          # the base tip. Depth 2 also fetches both parents of that merge
          # commit, so HEAD^1 - the base the merge was actually built on -
          # is available to diff against.
          fetch-depth: 2

      - name: Set up Python
        uses: actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 # v7.0.0
        with:
          python-version: "3.14"

      - name: Install check dependencies
        run: python -m pip install --quiet pyyaml packaging

      # Diff against the merge commit's first parent, NOT against
      # github.event.pull_request.base.sha. The payload SHA is the base tip
      # from when the PR was opened and is not refreshed when the base branch
      # moves, while refs/pull/N/merge is rebuilt against the current tip.
      # Diffing the stale SHA against the fresh merge commit attributes
      # unrelated base-branch drift to the PR (observed on #4395: two
      # unbumped extension changes merged to main were blamed on a PR that
      # never touched them). HEAD^1 is by construction the base the merge
      # was built on.
      - name: Check bundled extension version bumps
        run: |
          set -euo pipefail
          if ! git rev-parse --verify --quiet HEAD^2 >/dev/null; then
            echo "::error::HEAD is not the pull request merge commit; cannot determine the PR base"
            exit 1
          fi
          python .github/scripts/check_extension_version_bump.py HEAD^1


===== ARQUIVO: .github/workflows/lint.yml =====
name: Lint & Security
permissions:
  contents: read

on:
  push:
    branches: ["main"]
  pull_request:
  schedule:
    - cron: "17 4 * * 1"
  workflow_dispatch:

jobs:
  checks:
    name: Lint & dependency audit
    if: ${{ github.event_name != 'schedule' }}
    runs-on: ubuntu-latest
    env:
      DOC_GLOBS: |
        docs/**/*.md
        README.md
        README.zh-CN.md
        README.ja.md
        README.ko.md
        CODE_OF_CONDUCT.md
        CONTRIBUTING.md
        DEVELOPMENT.md
        SECURITY.md
        SUPPORT.md
        spec-driven.md
        presets/*.md
        workflows/*.md
    steps:
      - name: Checkout
        id: checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0

      - name: Install uv
        id: uv
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        uses: astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951 # v10.4.2

      - name: Set up Python
        id: python
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        uses: actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 # v7.0.0
        with:
          python-version: "3.14"

      - name: Check FileHelper migration boundaries
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' && steps.python.outcome == 'success' }}
        env:
          FILE_HELPER_DIFF_BASE: ${{ github.event.before || '' }}
          FILE_HELPER_DIFF_HEAD: ${{ github.sha }}
        shell: bash
        run: |
          set -euo pipefail
          if [ "$GITHUB_EVENT_NAME" = pull_request ]; then
            FILE_HELPER_DIFF_HEAD=$(git rev-parse HEAD)
            FILE_HELPER_DIFF_BASE=$(git rev-parse HEAD^1)
          elif [ -n "$FILE_HELPER_DIFF_BASE" ] && [ "$FILE_HELPER_DIFF_BASE" != "0000000000000000000000000000000000000000" ]; then
            git fetch --no-tags origin "$FILE_HELPER_DIFF_BASE"
          fi
          python .github/scripts/check_file_helper_migration.py \
            --base "$FILE_HELPER_DIFF_BASE" \
            --head "$FILE_HELPER_DIFF_HEAD"

      # Explicit prerequisites let independent checks finish after a failure
      # without masking that failure or continuing after cancellation.
      # Audit committed inputs before Markdownlint can execute repository
      # JavaScript configuration in this shared workspace.
      - name: Check committed audit requirements are current
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' && steps.uv.outcome == 'success' && steps.python.outcome == 'success' }}
        env:
          DEPENDENCY_DIFF_BASE: ${{ github.event.pull_request.base.sha || github.event.before || '' }}
          DEPENDENCY_DIFF_HEAD: ${{ github.event.pull_request.head.sha || github.sha }}
          GENERATED_REQUIREMENTS: ${{ runner.temp }}/security-audit-requirements.txt
        run: python .github/scripts/check_security_requirements.py

      - name: Run pip-audit (committed requirements)
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' && steps.uv.outcome == 'success' && steps.python.outcome == 'success' }}
        run: uvx --from pip-audit==2.10.0 pip-audit --disable-pip --require-hashes -r .github/security-audit-requirements.txt --progress-spinner off

      - name: Run ruff check
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' && steps.uv.outcome == 'success' && steps.python.outcome == 'success' }}
        run: uvx ruff@0.15.0 check src tests

      - name: Run git diff --check
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        shell: bash
        env:
          EVENT_NAME: ${{ github.event_name }}
          PR_BASE_SHA: ${{ github.event.pull_request.base.sha }}
          PUSH_BEFORE_SHA: ${{ github.event.before }}
          GITHUB_SHA: ${{ github.sha }}
        run: |
          set -euo pipefail

          if [ "$EVENT_NAME" = "pull_request" ]; then
            git fetch --no-tags origin "+${PR_BASE_SHA}:refs/checks/pr-base"
            git diff --check refs/checks/pr-base HEAD
          elif [ "$EVENT_NAME" = "workflow_dispatch" ]; then
            git diff-tree --check --no-commit-id --root --diff-merges=first-parent -r "$GITHUB_SHA"
          elif [ "$PUSH_BEFORE_SHA" = "0000000000000000000000000000000000000000" ]; then
            git diff-tree --check --no-commit-id --root -r "$GITHUB_SHA"
          else
            git fetch --no-tags origin "+${PUSH_BEFORE_SHA}:refs/checks/push-before"
            git diff --check refs/checks/push-before HEAD
          fi

      # Documentation only. Commands, skills, prompt templates, agent
      # instructions (AGENTS.md) and .github/ content are inputs to coding
      # agents rather than prose, and are deliberately left unlinted so a
      # documentation pass never reformats them. Add new documentation
      # paths to the DOC_GLOBS list above.
      - name: Verify the documentation globs match files
        id: documentation-globs
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        shell: bash
        run: |
          set -euo pipefail
          shopt -s globstar nullglob

          # Checked per glob, not on the total: one stale entry among several
          # still leaves that part of the documentation unlinted, which is the
          # failure #4526 was about.
          count=0
          empty=()
          while IFS= read -r glob; do
            [ -z "$glob" ] && continue
            matched=0
            for path in $glob; do
              [ -f "$path" ] && matched=$((matched + 1))
            done
            # An array, not a string: nullglob is on, so re-expanding an
            # unquoted list of unmatched globs would erase it.
            [ "$matched" -eq 0 ] && empty+=("$glob")
            count=$((count + matched))
          done <<< "$DOC_GLOBS"

          echo "documentation files matched: $count"
          if [ ${#empty[@]} -gt 0 ]; then
            for glob in "${empty[@]}"; do
              echo "::error::markdownlint glob matches no files: $glob (see #4526)"
            done
            exit 1
          fi

      - name: Run markdownlint-cli2
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' && steps.documentation-globs.outcome == 'success' }}
        uses: DavidAnson/markdownlint-cli2-action@3ce8f712b5d8f31acd8e201be6d97e3d2bb23eb7 # v25.1.0
        with:
          globs: ${{ env.DOC_GLOBS }}

      # shellcheck is preinstalled on ubuntu-latest runners.
      # Start at --severity=error to block real bugs without flagging style
      # (notably SC2155). Tighten in a follow-up after cleanup.
      - name: Run shellcheck on shell scripts
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        run: git ls-files -z -- '*.sh' | xargs -0 shellcheck --severity=error

      # macOS ships bash 3.2, where bash 4+ case-modification parameter
      # expansions error with "bad substitution". shellcheck assumes bash 4+
      # from the shebang and cannot flag these, so guard explicitly; use tr
      # for portable case conversion.
      - name: Reject bash 4+ case-modification expansions
        if: ${{ !cancelled() && steps.checkout.outcome == 'success' }}
        run: |
          matches=$(git ls-files -z -- '*.sh' | xargs -0 grep -nE '\$\{[A-Za-z_][A-Za-z0-9_]*(\[[^]]*\])?(\^\^?|,,?|~~?|@[UuLl])[^}]*\}' || true)
          if [ -n "$matches" ]; then
            echo "Found bash 4+ case-modification expansion(s); use tr for portability (macOS ships bash 3.2):"
            echo "$matches"
            exit 1
          fi

  dependency-audit-scheduled:
    name: Dependency audit scheduled (${{ matrix.os }}, Python ${{ matrix.python-version }})
    if: ${{ github.event_name == 'schedule' }}
    runs-on: ${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest]
        python-version: ["3.11", "3.12", "3.13", "3.14", "3.15"]
    steps:
      - name: Checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - name: Install uv
        uses: astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951 # v10.4.2

      - name: Set up Python ${{ matrix.python-version }}
        uses: actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 # v7.0.0
        with:
          python-version: ${{ matrix.python-version }}

      # Keep live per-platform resolution separate from the deterministic
      # committed snapshot used by push, pull request, and manual runs.
      - name: Compile scheduled audit requirements
        shell: pwsh
        run: |
          uv pip compile pyproject.toml --extra test --python-version "${{ matrix.python-version }}" --upgrade --generate-hashes --quiet --output-file "${{ runner.temp }}/spec-kit-audit-requirements.txt"

      - name: Run pip-audit (scheduled live resolution)
        shell: pwsh
        run: uvx --from pip-audit==2.10.0 pip-audit --disable-pip --require-hashes -r "${{ runner.temp }}/spec-kit-audit-requirements.txt" --progress-spinner off


===== ARQUIVO: .github/workflows/publish-pypi.yml =====
name: Publish to PyPI

on:
  workflow_dispatch:
    inputs:
      tag:
        description: 'Release tag to publish (e.g., v0.10.1)'
        required: true
        type: string

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      actions: write
    steps:
      - name: Verify tag format
        env:
          TAG: ${{ inputs.tag }}
        run: |
          if [[ ! "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
            echo "Error: '$TAG' is not a valid release tag (expected vX.Y.Z)"
            exit 1
          fi

      - name: Checkout release tag
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          ref: refs/tags/${{ inputs.tag }}

      - name: Install uv
        uses: astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951 # v10.4.2

      - name: Set up Python
        uses: actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 # v7.0.0
        with:
          python-version: "3.13"

      - name: Verify tag matches package version
        env:
          TAG: ${{ inputs.tag }}
        run: |
          TAG_VERSION="${TAG#v}"
          PROJECT_VERSION="$(python -c 'import tomllib; print(tomllib.load(open("pyproject.toml","rb"))["project"]["version"])')"
          if [[ "$TAG_VERSION" != "$PROJECT_VERSION" ]]; then
            echo "Error: Tag version ($TAG_VERSION) does not match pyproject.toml version ($PROJECT_VERSION)"
            exit 1
          fi

      - name: Build package
        run: uv build

      - name: Upload build artifacts
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a # v7.0.1
        with:
          name: dist
          path: dist/
          if-no-files-found: error

  publish:
    needs: build
    runs-on: ubuntu-latest
    environment: pypi
    permissions:
      id-token: write
      actions: read
    steps:
      - name: Download build artifacts
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: dist
          path: dist/

      - name: Install uv
        uses: astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951 # v10.4.2

      - name: Publish to PyPI
        run: uv publish


===== ARQUIVO: .github/workflows/release-trigger.yml =====
name: Release Trigger

on:
  workflow_dispatch:
    inputs:
      version:
        description: 'Version to release (e.g., 0.1.11). Leave empty to auto-increment patch version.'
        required: false
        type: string

jobs:
  bump-version:
    runs-on: ubuntu-latest
    permissions:
      contents: write
      pull-requests: write
    steps:
      - name: Checkout repository
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0
          token: ${{ secrets.RELEASE_PAT }}

      - name: Configure Git
        run: |
          git config user.name "github-actions[bot]"
          git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

      - name: Determine version
        id: version
        env:
          INPUT_VERSION: ${{ github.event.inputs.version }}
        run: |
          if [[ -n "$INPUT_VERSION" ]]; then
            # Manual version specified - strip optional v prefix
            VERSION="${INPUT_VERSION#v}"
            # Validate strict semver format to prevent injection
            if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
              echo "Error: Invalid version format '$VERSION'. Must be X.Y.Z (e.g. 1.2.3 or v1.2.3)"
              exit 1
            fi
            echo "version=$VERSION" >> $GITHUB_OUTPUT
            echo "tag=v$VERSION" >> $GITHUB_OUTPUT
            echo "Using manual version: $VERSION"
          else
            # Auto-increment patch version
            LATEST_TAG=$(git describe --tags --abbrev=0 2>/dev/null || echo "v0.0.0")
            echo "Latest tag: $LATEST_TAG"

            # Extract version number and increment
            VERSION=$(echo $LATEST_TAG | sed 's/v//')
            IFS='.' read -ra VERSION_PARTS <<< "$VERSION"
            MAJOR=${VERSION_PARTS[0]:-0}
            MINOR=${VERSION_PARTS[1]:-0}
            PATCH=${VERSION_PARTS[2]:-0}

            # Increment patch version
            PATCH=$((PATCH + 1))
            NEW_VERSION="$MAJOR.$MINOR.$PATCH"

            echo "version=$NEW_VERSION" >> $GITHUB_OUTPUT
            echo "tag=v$NEW_VERSION" >> $GITHUB_OUTPUT
            echo "Auto-incremented version: $NEW_VERSION"
          fi

      - name: Check if tag already exists
        run: |
          if git rev-parse "${{ steps.version.outputs.tag }}" >/dev/null 2>&1; then
            echo "Error: Tag ${{ steps.version.outputs.tag }} already exists!"
            exit 1
          fi

      - name: Create release branch
        run: |
          BRANCH="chore/release-${{ steps.version.outputs.tag }}"
          git checkout -b "$BRANCH"
          echo "branch=$BRANCH" >> $GITHUB_ENV

      - name: Update pyproject.toml
        run: |
          sed -i "s/version = \".*\"/version = \"${{ steps.version.outputs.version }}\"/" pyproject.toml
          echo "Updated pyproject.toml to version ${{ steps.version.outputs.version }}"

      - name: Update CHANGELOG.md
        run: |
          if [ -f "CHANGELOG.md" ]; then
            DATE=$(date +%Y-%m-%d)

            # Get the previous tag by sorting all version tags numerically
            # (git describe --tags only finds tags reachable from HEAD,
            #  which misses tags on unmerged release branches)
            PREVIOUS_TAG=$(git tag -l 'v*' --sort=-version:refname | head -n 1)

            echo "Generating changelog from commits..."
            if [[ -n "$PREVIOUS_TAG" ]]; then
              echo "Changes since $PREVIOUS_TAG"
              COMMITS=$(git log --oneline "$PREVIOUS_TAG"..HEAD --no-merges --pretty=format:"- %s" 2>/dev/null || echo "- Initial release")
            else
              echo "No previous tag found - this is the first release"
              COMMITS="- Initial release"
            fi

            # Create new changelog entry — insert after the marker comment
            NEW_ENTRY=$(printf '%s\n' \
              "" \
              "## [${{ steps.version.outputs.version }}] - $DATE" \
              "" \
              "### Changed" \
              "" \
              "$COMMITS")

            awk -v entry="$NEW_ENTRY" '/<!-- insert new changelog below this comment -->/ { print; print entry; next } {print}' CHANGELOG.md > CHANGELOG.md.tmp
            mv CHANGELOG.md.tmp CHANGELOG.md

            echo "✅ Updated CHANGELOG.md with commits since $PREVIOUS_TAG"
          else
            echo "No CHANGELOG.md found"
          fi

      - name: Commit version bump
        run: |
          if [ -f "CHANGELOG.md" ]; then
            git add pyproject.toml CHANGELOG.md
          else
            git add pyproject.toml
          fi

          if git diff --cached --quiet; then
            echo "No changes to commit"
          else
            git commit -m "chore: bump version to ${{ steps.version.outputs.version }}"
            echo "Changes committed"
          fi

      - name: Create and push tag
        run: |
          git tag -a "${{ steps.version.outputs.tag }}" -m "Release ${{ steps.version.outputs.tag }}"
          git push origin "${{ env.branch }}"
          git push origin "${{ steps.version.outputs.tag }}"
          echo "Branch ${{ env.branch }} and tag ${{ steps.version.outputs.tag }} pushed"

      - name: Bump to dev version
        id: dev_version
        run: |
          IFS='.' read -r MAJOR MINOR PATCH <<< "${{ steps.version.outputs.version }}"
          NEXT_DEV="$MAJOR.$MINOR.$((PATCH + 1)).dev0"
          echo "dev_version=$NEXT_DEV" >> $GITHUB_OUTPUT
          sed -i "s/version = \".*\"/version = \"$NEXT_DEV\"/" pyproject.toml
          git add pyproject.toml
          if git diff --cached --quiet; then
            echo "No dev version changes to commit"
          else
            git commit -m "chore: begin $NEXT_DEV development"
            git push origin "${{ env.branch }}"
            echo "Bumped to dev version $NEXT_DEV"
          fi

      - name: Open pull request
        env:
          GITHUB_TOKEN: ${{ secrets.RELEASE_PAT }}
        run: |
          gh pr create \
            --base main \
            --head "${{ env.branch }}" \
            --title "chore: release ${{ steps.version.outputs.version }}, begin ${{ steps.dev_version.outputs.dev_version }} development" \
            --body "Automated release of ${{ steps.version.outputs.version }}.

          This PR was created by the Release Trigger workflow. The git tag \`${{ steps.version.outputs.tag }}\` has already been pushed and the release artifacts are being built.

          Merging this PR will set \`main\` to \`${{ steps.dev_version.outputs.dev_version }}\` so that development installs are clearly marked as pre-release."

      - name: Summary
        run: |
          echo "✅ Version bumped to ${{ steps.version.outputs.version }}"
          echo "✅ Tag ${{ steps.version.outputs.tag }} created and pushed"
          echo "✅ Dev version set to ${{ steps.dev_version.outputs.dev_version }}"
          echo "✅ PR opened to merge version bump into main"
          echo "🚀 Release workflow is building artifacts from the tag"


===== ARQUIVO: .github/workflows/release.yml =====
name: Create Release

on:
  push:
    tags:
      - 'v*'

jobs:
  release:
    runs-on: ubuntu-latest
    permissions:
      contents: write
    steps:
      - name: Checkout repository
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0
          token: ${{ secrets.GITHUB_TOKEN }}

      - name: Extract version from tag
        id: version
        run: |
          VERSION=${GITHUB_REF#refs/tags/}
          if [[ ! "$VERSION" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
            echo "Error: '$VERSION' is not a valid release tag (expected vX.Y.Z)"
            exit 1
          fi
          echo "tag=$VERSION" >> "$GITHUB_OUTPUT"
          echo "Building release for $VERSION"

      - name: Check if release already exists
        id: check_release
        run: |
          if gh release view "$VERSION" >/dev/null 2>&1; then
            echo "exists=true" >> $GITHUB_OUTPUT
            echo "Release $VERSION already exists, skipping..."
          else
            echo "exists=false" >> $GITHUB_OUTPUT
            echo "Release $VERSION does not exist, proceeding..."
          fi
        env:
          VERSION: ${{ steps.version.outputs.tag }}
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}

      - name: Generate release notes
        if: steps.check_release.outputs.exists == 'false'
        env:
          VERSION: ${{ steps.version.outputs.tag }}
        run: |
          VERSION_NO_V=${VERSION#v}

          # Find previous tag
          PREVIOUS_TAG=$(git tag -l 'v*' --sort=-version:refname | grep -v "^${VERSION}$" | head -n 1)
          if [ -z "$PREVIOUS_TAG" ]; then
            PREVIOUS_TAG=""
          fi

          # Get commits since previous tag
          if [ -z "$PREVIOUS_TAG" ]; then
            COMMIT_COUNT=$(git rev-list --count HEAD)
            if [ "$COMMIT_COUNT" -gt 20 ]; then
              COMMITS=$(git log --oneline --pretty=format:"- %s" --no-merges HEAD~20..HEAD)
            else
              COMMITS=$(git log --oneline --pretty=format:"- %s" --no-merges)
            fi
          else
            COMMITS=$(git log --oneline --pretty=format:"- %s" --no-merges "$PREVIOUS_TAG"..HEAD)
          fi

          cat > release_notes.md << NOTES_EOF
          ## Install

          \`\`\`bash
          uv tool install specify-cli --from git+https://github.com/github/spec-kit.git@${VERSION}
          specify init my-project
          \`\`\`

          NOTES_EOF

          echo "## What's Changed" >> release_notes.md
          echo "" >> release_notes.md
          echo "$COMMITS" >> release_notes.md

      - name: Create GitHub Release
        if: steps.check_release.outputs.exists == 'false'
        run: |
          VERSION_NO_V=${VERSION#v}
          gh release create "$VERSION" \
            --title "Spec Kit - $VERSION_NO_V" \
            --notes-file release_notes.md
        env:
          VERSION: ${{ steps.version.outputs.tag }}
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}


===== ARQUIVO: .github/workflows/stale.yml =====
name: 'Close stale issues and PRs'

on:
  schedule:
    - cron: '0 0 * * *' # Run daily at midnight UTC
  workflow_dispatch: # Allow manual triggering

permissions:
  actions: write
  issues: write
  pull-requests: write

jobs:
  stale:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/stale@4391f3da665fdf50b6810c1a66712fb9ba21aa93 # v11.0.0
        with:
          # Days of inactivity before an issue or PR becomes stale
          days-before-stale: 30
          # Days of inactivity before a stale issue or PR is closed (after being marked stale)
          days-before-close: 30

          # Stale issue settings
          stale-issue-message: >-
            This issue has been automatically marked as stale because it has had no activity for 30 days.
            It will be closed in 30 days unless there is a substantive update. If the problem still applies,
            please provide updated context such as whether it is still reproducible, the affected version or
            environment, its current impact, and any new reproduction details. A comment that only states that
            the issue is "still relevant" does not give maintainers enough information to reconsider it.
          close-issue-message: >-
            This issue has been automatically closed after 60 days without activity. To request reconsideration,
            please provide updated reproduction details, the currently affected version or environment, and the
            present impact. Ask a maintainer to reopen this issue if it is fundamentally the same problem. If the
            scope or reproduction has materially changed, create a new issue, link this one, and explain what has
            changed.
          stale-issue-label: 'stale'

          # Stale PR settings
          stale-pr-message: >-
            This pull request has been automatically marked as stale because it has had no activity for 30 days.
            It will be closed in 30 days unless there is a substantive update. If you intend to continue, please
            describe the current status, address or acknowledge outstanding feedback, and confirm whether the
            branch can be updated and the change remains ready for review. A comment that only states that the
            pull request is "still relevant" does not provide enough context for maintainers.
          close-pr-message: >-
            This pull request has been automatically closed after 60 days without activity. To request
            reconsideration, please explain why the change is still needed, confirm that the implementation is
            current and ready for review, and address any outstanding feedback or conflicts. Ask a maintainer to
            reopen this pull request if the existing branch and approach remain valid. Otherwise, create a new pull
            request, link this one, and explain what has changed.
          stale-pr-label: 'stale'

          # Exempt issues and PRs with these labels from being marked as stale
          exempt-issue-labels: 'pinned,security'
          exempt-pr-labels: 'pinned,security'

          # Only issues or PRs with all of these labels are checked
          # Leave empty to check all issues and PRs
          any-of-labels: ''

          # Operations per run (helps avoid rate limits)
          operations-per-run: 250


===== ARQUIVO: .github/workflows/test.yml =====
name: Test Python

permissions:
  contents: read

on:
  push:
    branches: ["main"]
  pull_request:
  workflow_dispatch:
  schedule:
    - cron: "17 4 * * 1"

jobs:
  pytest:
    runs-on: ${{ matrix.os }}
    defaults:
      run:
        shell: pwsh
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
        python-version: ${{ fromJSON((github.event_name == 'schedule' || github.event_name == 'workflow_dispatch') && '["3.11", "3.12", "3.13", "3.14", "3.15"]' || '["3.11", "3.14", "3.15"]') }}
        exclude: ${{ fromJSON(github.event_name == 'workflow_dispatch' && '[]' || '[{"os":"windows-latest","python-version":"3.11"},{"os":"macos-latest","python-version":"3.11"}]') }}
    steps:
      - name: Checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - name: Install uv
        uses: astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951 # v10.4.2

      - name: Set up Python ${{ matrix.python-version }}
        uses: actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97 # v7.0.0
        with:
          python-version: ${{ matrix.python-version }}

      - name: Install dependencies
        run: uv sync --extra test

      # On windows-latest, bash tests auto-skip unless Git-for-Windows
      # bash (MSYS2/MINGW) is detected. The WSL launcher is rejected
      # because it cannot handle native Windows paths in test fixtures.
      # See tests/conftest.py::_has_working_bash() for details.
      - name: Run tests
        env:
          SPECKIT_TEST_REQUIRE_PWSH: "1"
        run: uv run pytest -n auto

