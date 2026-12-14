# PACOTE: Motor de workflows (parte A: comandos, execucao, pacotes, mcp)
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/workflows/__init__.py
src/specify_cli/workflows/_archive_install.py
src/specify_cli/workflows/_catalog_cache.py
src/specify_cli/workflows/_command_resume_state.py
src/specify_cli/workflows/_command_run_ownership.py
src/specify_cli/workflows/_commands.py
src/specify_cli/workflows/_execution.py
src/specify_cli/workflows/_mcp.py
src/specify_cli/workflows/_operation_list.py
src/specify_cli/workflows/_package_install.py
src/specify_cli/workflows/_package_registry.py
src/specify_cli/workflows/_storage.py
src/specify_cli/workflows/base.py
src/specify_cli/workflows/command_add.py
src/specify_cli/workflows/command_definition.py
src/specify_cli/workflows/command_disable.py
src/specify_cli/workflows/command_enable.py
src/specify_cli/workflows/command_info.py
src/specify_cli/workflows/command_list.py
src/specify_cli/workflows/command_remove.py
src/specify_cli/workflows/command_resolve.py
src/specify_cli/workflows/command_resume.py
src/specify_cli/workflows/command_run.py
src/specify_cli/workflows/command_search.py
src/specify_cli/workflows/command_status.py
src/specify_cli/workflows/command_update.py
src/specify_cli/workflows/composition.py
src/specify_cli/workflows/engine.py
src/specify_cli/workflows/mcp_list.py

===== ARQUIVO: src/specify_cli/workflows/__init__.py =====
"""Workflow engine for multi-step, resumable automation workflows.

Provides:
- ``StepBase`` — abstract base every step type must implement.
- ``StepContext`` — execution context passed to each step.
- ``StepResult`` — return value from step execution.
- ``STEP_REGISTRY`` — maps ``type_key`` to ``StepBase`` subclass instances.
- ``WorkflowEngine`` — orchestrator that loads, validates, and executes
  workflow YAML definitions.
- ``load_custom_steps`` — loads community-installed step types into STEP_REGISTRY.
"""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .base import StepBase

# Maps step type_key → StepBase instance.
STEP_REGISTRY: dict[str, StepBase] = {}


def _register_step(step: StepBase) -> None:
    """Register a step type instance in the global registry.

    Raises ``ValueError`` for falsy keys and ``KeyError`` for duplicates.
    """
    key = step.type_key
    if not key:
        raise ValueError("Cannot register step type with an empty type_key.")
    if key in STEP_REGISTRY:
        raise KeyError(f"Step type with key {key!r} is already registered.")
    STEP_REGISTRY[key] = step


def get_step_type(type_key: str) -> StepBase | None:
    """Return the step type for *type_key*, or ``None`` if not registered."""
    return STEP_REGISTRY.get(type_key)


# -- Register built-in step types ----------------------------------------

def _register_builtin_steps() -> None:
    """Register all built-in step types."""
    from .step.command import CommandStep
    from .step.do_while import DoWhileStep
    from .step.fan_in import FanInStep
    from .step.fan_out import FanOutStep
    from .step.gate import GateStep
    from .step.github import GitHubStep
    from .step.workflow import WorkflowStep
    from .step.if_then import IfThenStep
    from .step.init import InitStep
    from .step.prompt import PromptStep
    from .step.shell import ShellStep
    from .step.slot import SlotStep
    from .step.switch import SwitchStep
    from .step.while_loop import WhileStep

    _register_step(CommandStep())
    _register_step(DoWhileStep())
    _register_step(FanInStep())
    _register_step(FanOutStep())
    _register_step(GateStep())
    _register_step(GitHubStep())
    _register_step(WorkflowStep())
    _register_step(IfThenStep())
    _register_step(InitStep())
    _register_step(PromptStep())
    _register_step(ShellStep())
    _register_step(SlotStep())
    _register_step(SwitchStep())
    _register_step(WhileStep())


_register_builtin_steps()

# The step types Spec Kit ships, snapshotted before any community step can be
# loaded. ``load_custom_steps`` adds project-installed ids to the process-global
# ``STEP_REGISTRY`` and refreshes them for each project, so it cannot answer
# "is this bundled with Spec Kit?" in a long-lived process: a step loaded for one
# project would look built-in for the next. Callers that need the immutable set
# (e.g. the bundler's reference checker) must use this instead.
BUILTIN_STEP_TYPES: frozenset[str] = frozenset(STEP_REGISTRY)
_CUSTOM_STEP_MODULES: set[str] = set()


def _import_package(module_name: str, package_dir: Path):
    """Import an installed package under an isolated synthetic module name."""
    import importlib.util
    import sys

    init_py = Path(package_dir) / "__init__.py"
    spec = importlib.util.spec_from_file_location(
        module_name,
        init_py,
        submodule_search_locations=[str(package_dir)],
    )
    if spec is None or spec.loader is None:
        raise ImportError(f"Could not create an import specification for '{package_dir}'")
    module = importlib.util.module_from_spec(spec)
    module.__package__ = module_name
    sys.modules[module_name] = module
    try:
        spec.loader.exec_module(module)  # type: ignore[union-attr]
    except BaseException:
        _drop_modules({module_name})
        raise
    return module


def _drop_modules(module_names: set[str] | list[str] | tuple[str, ...]) -> None:
    """Remove synthetic modules and their relative-import children."""
    import sys

    for module_name in module_names:
        sys.modules.pop(module_name, None)
        prefix = module_name + "."
        for loaded_name in [name for name in sys.modules if name.startswith(prefix)]:
            sys.modules.pop(loaded_name, None)


def _unload_custom_steps() -> None:
    """Clear custom registrations and synthetic imports from a prior project."""
    for type_key in tuple(STEP_REGISTRY):
        if type_key not in BUILTIN_STEP_TYPES:
            del STEP_REGISTRY[type_key]
    _drop_modules(_CUSTOM_STEP_MODULES)
    _CUSTOM_STEP_MODULES.clear()


def load_custom_steps(project_root: Path) -> list[str]:
    """Load community-installed custom step types into STEP_REGISTRY.

    Scans ``.specify/workflows/steps/`` for installed step packages.
    Each valid package must contain ``step.yml`` (with a ``step.type_key``
    field) and ``__init__.py`` (a ``StepBase`` subclass).

    Returns a list of type_keys that were successfully loaded.
    Silently skips packages that fail to import or validate.
    """
    import hashlib as _hashlib
    import re as _re

    _unload_custom_steps()
    steps_dir = Path(project_root) / ".specify" / "workflows" / "steps"

    # Defense-in-depth: refuse to execute step code from a symlinked
    # parent directory under .specify/workflows/steps, which could redirect
    # the import outside the project root and bypass the install-time
    # symlink guard.  Check symlinks *before* is_dir() since the latter
    # follows symlinks and would stat an external target.
    _current = Path(project_root)
    for _part in (".specify", "workflows", "steps"):
        _current = _current / _part
        if _current.is_symlink():
            return []

    if not steps_dir.is_dir():
        return []

    loaded: list[str] = []
    for step_dir in steps_dir.iterdir():
        # Check symlinks before is_dir() since the latter follows symlinks
        # and would stat an external target through a symlinked directory.
        if step_dir.is_symlink():
            continue
        if not step_dir.is_dir():
            continue
        step_yml = step_dir / "step.yml"
        init_py = step_dir / "__init__.py"
        if step_yml.is_symlink() or init_py.is_symlink():
            continue
        if not step_yml.is_file() or not init_py.is_file():
            continue

        try:
            import yaml as _yaml

            meta = _yaml.safe_load(step_yml.read_text(encoding="utf-8")) or {}
            step_meta = meta.get("step", {})
            type_key = step_meta.get("type_key", "")
            if not type_key:
                continue

            # Skip if already registered (e.g. built-in or previously loaded)
            if type_key in STEP_REGISTRY:
                continue

            # Sanitize type_key so the synthetic module name is a valid identifier
            # (e.g. "test-custom" → "_speckit_custom_step_test_custom_<hash>").
            # The 8-char SHA-256 hash of the original type_key makes the name
            # collision-resistant when different type_keys produce the same
            # sanitized form (e.g. "a-b" and "a_b" both sanitize to "a_b" but
            # have different hashes).
            safe_key = _re.sub(r"[^A-Za-z0-9_]", "_", type_key)
            key_hash = _hashlib.sha256(type_key.encode()).hexdigest()[:8]
            module_name = f"_speckit_custom_step_{safe_key}_{key_hash}"

            # Treat the step directory as a proper package so that relative
            # imports inside the step (e.g. ``from .helpers import …``) work.
            module = _import_package(module_name, step_dir)
            registered = False
            try:
                # Find the StepBase subclass in the module
                from .base import StepBase as _StepBase

                step_class = None
                for attr_name in dir(module):
                    attr = getattr(module, attr_name)
                    try:
                        if (
                            isinstance(attr, type)
                            and issubclass(attr, _StepBase)
                            and attr is not _StepBase
                            and getattr(attr, "type_key", "") == type_key
                        ):
                            step_class = attr
                            break
                    except TypeError:
                        continue

                if step_class is None:
                    continue

                _register_step(step_class())
                loaded.append(type_key)
                registered = True
                _CUSTOM_STEP_MODULES.add(module_name)
            finally:
                # If the step wasn't successfully registered (failed import,
                # no matching StepBase subclass, or registration error), remove
                # the synthetic module — and any submodules loaded via relative
                # imports (e.g. ``from .helpers import …``) — from sys.modules so
                # a broken/skipped step package leaves no lingering import state
                # behind.
                if not registered:
                    _drop_modules({module_name})
        except Exception:  # noqa: BLE001, S112
            # Silently skip broken step packages at load time
            continue

    return loaded


def load_workflow_functions(project_root: Path) -> list[str]:
    """Load project-installed workflow expression functions."""
    from .function.loader import load_workflow_functions as loader

    return loader(project_root)


===== ARQUIVO: src/specify_cli/workflows/_archive_install.py =====
"""CLI flow shared by ``workflow step add --from`` and ``workflow function add --from``.

Downloading an archive from a URL, confirming trust, extracting it safely and
handing the package root to the kind's installer is identical for every package
kind that contains executable Python. The kind-specific parts are supplied as
:class:`ArchiveHooks`; naming and the error type come from the shared
:class:`~specify_cli.workflows._package_install.PackageSpec`.

This module is a CLI layer (it prompts and prints); the domain installers it
calls stay CLI-independent.
"""

from __future__ import annotations

import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from . import _commands as cli
from ._package_install import PackageSpec


@dataclass(frozen=True)
class ArchiveRequest:
    """What to install from which URL."""

    project_root: Path
    package_id: str
    url: str
    force: bool = False


@dataclass(frozen=True)
class ArchiveHooks:
    """Package-kind steps of the URL flow."""

    preflight: Callable[[Path, str, bool], Any]  # (root, id, force) -> None; rejects early
    resolve_root: Callable[[Path], Path]  # extracted dir -> package dir
    install: Callable[[Path, str, Path, bool], dict[str, Any]]  # (root, id, pkg, force)


def _cleanup_download_tmp_path(tmp_path: Path | None, spec: PackageSpec) -> None:
    """Best-effort unlink of a partially-downloaded archive temp file.

    A cleanup ``OSError`` must never replace/mask whatever error or interrupt is
    already propagating -- warn about it and keep going.
    """
    if tmp_path is None:
        return
    try:
        tmp_path.unlink(missing_ok=True)
    except OSError as cleanup_exc:
        cli.console.print(
            "[yellow]Warning:[/yellow] Could not remove temporary "
            f"{spec.lower} download file: {cli._escape_markup(str(cleanup_exc))} "
            f"(path: {cli._escape_markup(str(tmp_path))})"
        )


def install_from_archive_url(
    request: ArchiveRequest, spec: PackageSpec, hooks: ArchiveHooks
) -> dict[str, Any]:
    """Install a package archive from a direct URL and return its registry entry."""
    import tempfile
    from urllib.parse import urlparse

    from rich.panel import Panel

    from specify_cli.authentication.github_http import (
        resolve_github_release_asset_api_url as _resolve_gh_asset,
    )
    from specify_cli.authentication.http import (
        github_provider_hosts as _github_provider_hosts,
    )
    from specify_cli.authentication.http import open_url as _open_url

    project_root, package_id, from_url, force = (
        request.project_root, request.package_id, request.url, request.force,
    )
    error = spec.error

    try:
        parsed = urlparse(from_url)
        hostname = parsed.hostname
        _ = parsed.port
    except ValueError:
        raise error(f"Invalid URL: {from_url}") from None
    if not hostname:
        raise error(f"Invalid URL: {from_url}")
    if not cli.is_https_or_localhost_http(from_url):
        raise error(
            "URL must use HTTPS for security. HTTP is only allowed for "
            "loopback URLs."
        )

    # Reject before the trust prompt and before any network request.
    hooks.preflight(project_root, package_id, force)

    # Prompt BEFORE any request (and before any spinner) so the user can see
    # and answer it; a declined prompt issues no request and exits 0.
    kind = spec.kind_label.lower()
    cli.console.print()
    cli.console.print(
        Panel(
            f"[bold]You are installing a workflow {kind} directly from an "
            f"external URL.\nA {spec.lower} package contains executable Python.[/bold]\n\n"
            f"URL: {cli._escape_markup(from_url)}\n\n"
            f"Only install {spec.lower} packages from sources you trust.",
            title="[bold yellow]⚠ Untrusted Source[/bold yellow]",
            border_style="yellow",
            padding=(1, 2),
        )
    )
    cli.console.print()
    if not cli.typer.confirm("Continue with installation?", default=False):
        cli.console.print("Cancelled")
        raise cli.typer.Exit(0)

    download_url = from_url
    extra_headers = None
    tmp_path: Path | None = None
    extract_tmp: tempfile.TemporaryDirectory[str] | None = None
    committed = False
    try:
        resolved_url = _resolve_gh_asset(
            from_url,
            _open_url,
            timeout=30,
            github_hosts=_github_provider_hosts(),
            redirect_validator=cli._reject_insecure_download_redirect,
        )
        if resolved_url:
            download_url = resolved_url
            extra_headers = {"Accept": "application/octet-stream"}

        with _open_url(
            download_url,
            timeout=30,
            extra_headers=extra_headers,
            redirect_validator=cli._reject_insecure_download_redirect,
        ) as resp:
            final_url = resp.geturl()
            if not cli.is_https_or_localhost_http(final_url):
                raise error(f"URL redirected to non-HTTPS: {final_url}")
            content_type = (
                resp.getheader("Content-Type")
                if hasattr(resp, "getheader")
                else None
            )
            declarations = [
                ("requested URL", from_url, cli.archive_format_from_name(from_url)),
                ("final URL", final_url, cli.archive_format_from_name(final_url)),
                (
                    "Content-Type",
                    content_type or "",
                    cli.archive_format_from_content_type(content_type),
                ),
            ]
            recognized = [item for item in declarations if item[2] is not None]
            archive_format = recognized[0][2] if recognized else None
            if any(item[2] != archive_format for item in recognized):
                details = ", ".join(
                    f"{label} declares {declared}"
                    for label, _value, declared in recognized
                )
                raise error(f"Archive format mismatch: {details}")
            downloaded = cli.read_response_limited(
                resp,
                error_type=ValueError,
                label=f"{spec.lower} archive download",
            )

        with tempfile.NamedTemporaryFile(
            suffix=cli.archive_suffix(archive_format) if archive_format else ".archive",
            delete=False,
        ) as tmp:
            tmp_path = Path(tmp.name)
            tmp.write(downloaded)

        try:
            extract_tmp = tempfile.TemporaryDirectory(
                prefix=f"speckit-{spec.lower}-archive-"
            )
        except OSError as exc:
            raise error(
                f"Failed to create temporary {spec.lower} archive directory: {exc}"
            ) from exc
        extracted_root = Path(extract_tmp.name)
        try:
            # safe_extract_archive re-detects and confirms the archive bytes.
            cli.safe_extract_archive(
                tmp_path,
                extracted_root,
                source_name=recognized[0][1] if recognized else None,
                content_type=content_type,
            )
            package_root = hooks.resolve_root(extracted_root)
            entry = hooks.install(project_root, package_id, package_root, force)
            committed = True
        finally:
            primary_error = sys.exc_info()[1]
            try:
                extract_tmp.cleanup()
            except OSError as cleanup_exc:
                if extract_tmp.name and Path(extract_tmp.name).exists():
                    detail = (
                        f"{cli._escape_markup(str(cleanup_exc))} "
                        f"(path: {cli._escape_markup(extract_tmp.name)})"
                    )
                    cli.console.print(
                        "[yellow]Warning:[/yellow] Could not remove temporary "
                        f"{spec.lower} archive directory: {detail}"
                    )
                if primary_error is None and not committed:
                    raise error(
                        f"Failed to remove temporary {spec.lower} archive directory: "
                        f"{cleanup_exc}"
                    ) from cleanup_exc
                # Do not raise from cleanup: the primary installation error
                # (if any) is already propagating, and after commit the install
                # has succeeded. The warning above reports the residual path.
    except cli.typer.Exit:
        raise
    except error:
        raise
    except Exception as exc:
        raise error(f"Failed to install {spec.lower} from URL: {exc}") from exc
    finally:
        _cleanup_download_tmp_path(tmp_path, spec)

    return entry


===== ARQUIVO: src/specify_cli/workflows/_catalog_cache.py =====
"""Confined filesystem I/O shared by workflow and step catalog caches."""

from __future__ import annotations

import errno
import json
import os
import stat
from collections.abc import Callable, Iterator
from contextlib import ExitStack, contextmanager
from pathlib import Path
from typing import Any
from uuid import uuid4

from specify_cli._file_handles import _windows_handle


@contextmanager
def _cache_directory(
    root: Path, directory: Path, *, create: bool
) -> Iterator[int | Path]:
    relative = directory.relative_to(root)
    if ".." in relative.parts:
        raise OSError(errno.EINVAL, "Catalog cache escapes project root")
    root = root.resolve()
    if os.name == "nt":
        with ExitStack() as stack:
            current = root
            stack.enter_context(_windows_handle(current, directory=True))
            for part in relative.parts:
                current = current / part
                try:
                    stack.enter_context(_windows_handle(current, directory=True))
                except FileNotFoundError:
                    if not create:
                        raise
                    try:
                        current.mkdir()
                    except FileExistsError:
                        pass
                    stack.enter_context(_windows_handle(current, directory=True))
            yield current
        return

    if not (
        getattr(os, "O_NOFOLLOW", 0)
        and getattr(os, "O_DIRECTORY", 0)
        and {os.open, os.mkdir, os.rename, os.unlink} <= os.supports_dir_fd
    ):
        raise OSError(
            errno.ENOTSUP, "Safe catalog cache I/O is unsupported on this platform"
        )
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | getattr(os, "O_CLOEXEC", 0)
    parent = os.open(root, flags)
    try:
        for part in relative.parts:
            try:
                child = os.open(part, flags, dir_fd=parent)
            except FileNotFoundError:
                if not create:
                    raise
                try:
                    os.mkdir(part, dir_fd=parent)
                except FileExistsError:
                    pass
                child = os.open(part, flags, dir_fd=parent)
            os.close(parent)
            parent = child
        yield parent
    finally:
        os.close(parent)


def read_cache_json(
    root: Path,
    path: Path,
    *,
    object_pairs_hook: Callable[[list[tuple[str, Any]]], dict[str, Any]] | None = None,
) -> Any:
    """Read a regular cache leaf without following links or swapped ancestors."""
    with _cache_directory(root, path.parent, create=False) as directory_fd:
        if isinstance(directory_fd, Path):
            path = directory_fd / path.name
            with (
                _windows_handle(path, directory=False),
                open(path, encoding="utf-8") as stream,
            ):
                return json.load(stream, object_pairs_hook=object_pairs_hook)
        flags = (
            os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | getattr(os, "O_CLOEXEC", 0)
        )
        fd = os.open(path.name, flags, dir_fd=directory_fd)
        try:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise OSError(
                    errno.EINVAL, "Catalog cache leaf is not a regular file", str(path)
                )
            stream = os.fdopen(fd, encoding="utf-8")
        except BaseException:
            os.close(fd)
            raise
        with stream:
            return json.load(stream, object_pairs_hook=object_pairs_hook)


def write_cache_json(
    root: Path, path: Path, payload: dict[str, Any], *, indent: int | None = None
) -> None:
    """Atomically replace a cache leaf, never truncating its previous inode."""
    content = json.dumps(payload, indent=indent)
    with _cache_directory(root, path.parent, create=True) as directory:
        directory_fd = None if isinstance(directory, Path) else directory
        temporary = f".{path.name}.{uuid4().hex}.tmp"
        staged = directory / temporary if isinstance(directory, Path) else temporary
        destination = (
            directory / path.name if isinstance(directory, Path) else path.name
        )
        flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_CLOEXEC", 0)
        flags |= getattr(os, "O_NOFOLLOW", 0)
        fd = os.open(staged, flags, 0o600, dir_fd=directory_fd)
        try:
            try:
                stream = os.fdopen(fd, "w", encoding="utf-8")
            except BaseException:
                os.close(fd)
                raise
            with stream:
                stream.write(content)
            # replace operates on directory entries, not the destination's
            # referent, even if a symlink is installed just before this call.
            os.replace(
                staged, destination, src_dir_fd=directory_fd, dst_dir_fd=directory_fd
            )
        finally:
            try:
                os.unlink(staged, dir_fd=directory_fd)
            except FileNotFoundError:
                pass


===== ARQUIVO: src/specify_cli/workflows/_command_resume_state.py =====
"""Resume-private installed-workflow owner state resolution."""

from __future__ import annotations

import os
from pathlib import Path


def _path_has_symlink_component(path: Path) -> bool:
    """Return whether any component of an absolute path is a symlink."""
    absolute = Path(os.path.abspath(path))
    current = Path(absolute.anchor)
    for part in absolute.parts[1:]:
        current /= part
        if current.is_symlink():
            return True
    return False


def _resolve_run_owner_root(
    installed_registry_root: str | None, project_root: Path
) -> Path:
    """Determine which project's registry gates resuming a run.

    ``installed_registry_root`` is only ever persisted when the run's
    installed workflow genuinely belongs to a *different* project than the
    one whose ``runs/`` directory holds this run's own state (a direct
    external workflow-file invocation) -- see ``workflow_run``. The common
    case (an installed workflow run from its own project) stores ``None``,
    so a later project rename/move is transparently picked up here by
    falling back to the *current* ``project_root`` instead of a stale
    absolute path baked in at run start.

    A persisted cross-project root that no longer exists cannot be safely
    rediscovered and must fail closed instead of consulting the unrelated
    project that happens to store the run state.
    """
    if installed_registry_root:
        candidate = Path(installed_registry_root)
        if (
            candidate.is_absolute()
            and not _path_has_symlink_component(candidate)
            and candidate.is_dir()
        ):
            return candidate
        raise ValueError(
            "Installed workflow owner is unavailable; cannot safely resume"
        )
    return project_root


===== ARQUIVO: src/specify_cli/workflows/_command_run_ownership.py =====
"""Run-private installed-workflow ownership resolution."""

from __future__ import annotations

import os
from pathlib import Path

from . import _commands as cli


def _same_existing_path(left: Path, right: Path) -> bool:
    """Return whether two existing paths identify the same filesystem entry."""
    try:
        return os.path.samefile(left, right)
    except OSError:
        return left == right


def _scan_for_workflow_owner(parts: tuple[str, ...]) -> int | None:
    """Find the *nearest* (innermost) ``.specify/workflows/<id>`` owner in
    *parts*, scanning from the end of the path.

    Scanning from the end (rather than stopping at the first match from the
    start) matters for a project nested beneath an unrelated outer path that
    happens to reuse the same ``.specify``/``workflows`` segment names: the
    first-from-start match would pick the outer directory and the wrong
    workflow ID, silently missing the real (inner) owner's disabled check.

    Returns the index of the owning ``.specify`` segment, or ``None`` if no
    owner segment is present.
    """
    for i in range(len(parts) - 3, -1, -1):
        if (
            parts[i].casefold() == ".specify"
            and parts[i + 1].casefold() == "workflows"
        ):
            return i
    return None


def _expand_first_symlink_target(path: Path) -> Path | None:
    """Expand one symlink component while preserving the remaining path."""
    parts = path.parts
    current = Path(path.anchor) if path.is_absolute() else Path()
    start = 1 if path.is_absolute() else 0
    for index in range(start, len(parts)):
        current = current / parts[index]
        if not current.is_symlink():
            continue
        try:
            target = Path(os.readlink(current))
        except OSError:
            return None
        if not target.is_absolute():
            target = current.parent / target
        expanded = target.joinpath(*parts[index + 1 :])
        return Path(os.path.normpath(str(expanded.absolute())))
    return None


def _resolve_installed_workflow_ownership(
    source_path: Path, err
) -> tuple[Path | None, str | None]:
    """Map a direct ``workflow.yml`` *source_path* back to the installed
    workflow (``registry_root``, ``registered_id``) it belongs to, if any.

    A registered path can point at installed storage three ways, all of
    which must receive the same registry disabled-check:

    1. Lexically: the path's own (symlink-preserving) segments identify
       ``.specify/workflows/<id>`` -- collapsing ``..``/``.`` but
       never resolving symlinks, so a symlinked ``workflow.yml`` leaf (or
       symlinked ``<id>`` directory) inside the owned tree is caught by the
       inward-symlink refusal below rather than silently followed.
    2. Via an intermediate alias target whose lexical path identifies
       ``.specify/workflows/<id>`` before a symlinked storage ancestor is
       resolved away.
    3. Via an outward-pointing alias whose fully resolved target lands
       inside legitimate installed storage, even though the raw invocation
       path has no ownership segments.

    Returns ``(None, None)`` when neither applies -- a genuinely standalone
    external workflow file, which is allowed to run unchecked.
    """
    def ownership_for(candidate: Path) -> tuple[Path, str] | None:
        parts = candidate.parts
        i = _scan_for_workflow_owner(parts)
        if i is None:
            return None
        registry_root = (
            Path(*parts[:i]) if i else Path(candidate.anchor or ".")
        )
        candidate_specify = Path(*parts[: i + 1])
        candidate_workflows = Path(*parts[: i + 2])
        candidate_id_dir = Path(*parts[: i + 3])
        canonical_specify = registry_root / ".specify"
        canonical_workflows = canonical_specify / "workflows"
        # The path-derived registry_root here may differ from the cwd's
        # project_root already checked by _reject_unsafe_workflow_storage
        # (e.g. this path points into another project entirely, or this
        # project's own .specify is itself a symlink to an
        # attacker-controlled tree) -- check it explicitly rather than
        # trusting that cwd-scoped guard, and don't rely on
        # WorkflowRegistry's own symlinked-parent handling as the safety
        # signal here: it fails closed by raising OSError at construction
        # time (see catalog.py's _load), but that surfaces as an opaque
        # exception rather than this guard's clean, specific CLI error for
        # the actual owning project root.
        cli._reject_unsafe_dir(canonical_specify, ".specify")
        cli._reject_unsafe_dir(canonical_workflows, ".specify/workflows")
        cli._reject_unsafe_dir(candidate_specify, ".specify")
        cli._reject_unsafe_dir(candidate_workflows, ".specify/workflows")
        try:
            if not os.path.samefile(candidate_specify, canonical_specify):
                return None
            if not os.path.samefile(
                candidate_workflows, canonical_workflows
            ):
                return None
        except OSError:
            return None
        registry = cli._open_workflow_registry(registry_root, err)
        registered_id = None
        for workflow_id in registry.list():
            if (
                not isinstance(workflow_id, str)
                or workflow_id in cli._RESERVED_WORKFLOW_IDS
                or not cli._WORKFLOW_ID_PATTERN.fullmatch(workflow_id)
            ):
                continue
            try:
                if os.path.samefile(
                    candidate_id_dir,
                    canonical_workflows / workflow_id,
                ):
                    registered_id = workflow_id
                    break
            except OSError:
                continue
        if registered_id is None:
            return None
        # A legitimately installed workflow's own directory tree never
        # contains a symlink (workflow add/remove both refuse one at
        # install time); one appearing here means the file actually loaded
        # below would not be the file this ownership match is based on, so
        # refuse rather than silently mismatch.
        for k in range(i + 2, len(parts) + 1):
            if Path(*parts[:k]).is_symlink():
                err.print(
                    "[red]Error:[/red] Refusing to run: "
                    f".specify/workflows/{cli._escape_markup(registered_id)} "
                    "contains a symlinked path component"
                )
                raise cli.typer.Exit(1)
        return registry_root, registered_id

    lexical = Path(os.path.normpath(str(source_path.absolute())))
    ownership = ownership_for(lexical)
    if ownership is not None:
        return ownership

    # Inspect each intermediate symlink target before fully resolving it.
    # Full resolution can erase .specify/workflows ownership segments when
    # one of those storage directories is itself a symlink.
    candidate = lexical
    seen = {candidate}
    for _ in range(40):
        expanded = _expand_first_symlink_target(candidate)
        if expanded is None or expanded in seen:
            break
        ownership = ownership_for(expanded)
        if ownership is not None:
            return ownership
        seen.add(expanded)
        candidate = expanded

    # A fully resolved target may still land in legitimate installed
    # storage through an unrelated-looking alias.
    try:
        resolved = source_path.resolve(strict=False)
    except (OSError, RuntimeError):
        return None, None
    if resolved == lexical:
        # Nothing on this path is a symlink; already covered above.
        return None, None
    ownership = ownership_for(resolved)
    return ownership if ownership is not None else (None, None)


===== ARQUIVO: src/specify_cli/workflows/_commands.py =====
"""Shared infrastructure and registration for ``specify workflow`` commands.

Decorated handlers live in command modules matching the CLI surface. Thin
forwarders preserve established direct-import and monkeypatch boundaries.
"""
from __future__ import annotations

import contextlib
import json
import math
import os
import re
import sys
from pathlib import Path, PurePosixPath as PurePosixPath
from typing import TYPE_CHECKING, Any

import typer
import yaml
from rich.markup import escape as _escape_markup

from .._console import console, err_console
from .._download_security import (
    archive_format_from_content_type,
    archive_format_from_name,
    archive_suffix as archive_suffix,
    detect_archive_format,
    is_https_or_localhost_http,
    is_safe_download_redirect,
    read_response_limited,
    safe_extract_archive,
)
from .._project import _resolve_init_dir_override as _resolve_init_dir_override
from ..shared_infra import verify_archive_sha256

if TYPE_CHECKING:
    from .engine import RunState

workflow_app = typer.Typer(
    name="workflow",
    help="Manage and run automation workflows",
    add_completion=False,
)


def _error_console(json_output: bool):
    """Console for error text: stderr under ``--json`` so the JSON stdout
    stream stays parseable, the normal console otherwise. Mirrors the
    stderr-only error routing already used by ``specify bundle``.
    """
    return err_console if json_output else console


def _load_project_workflow_plugins_or_exit(
    project_root: Path, *, json_output: bool = False, run_id: str | None = None
) -> None:
    """Load project workflow steps and expression functions before validation."""
    from . import load_custom_steps
    from .function import WorkflowFunctionError, load_workflow_functions

    try:
        # Package imports may write diagnostics. Keep them off a JSON run's
        # stdout, but render the expected failure after this context exits.
        with _stdout_to_stderr_when(json_output):
            load_custom_steps(project_root)
            load_workflow_functions(project_root)
    except (WorkflowFunctionError, OSError) as exc:
        # OSError (an unreadable steps or functions directory or package file)
        # was rendered by run/resume's integration-load handler before plugin
        # loading moved ahead of it; keep that behavior for every entry point.
        _fail_integration_load(exc, json_output=json_output, run_id=run_id)


def _print_package_error(exc: Exception) -> None:
    """Render a package install/remove failure: retained notes as warnings, then the error."""
    for note in getattr(exc, "__notes__", ()):
        console.print(f"[yellow]Warning:[/yellow] {_escape_markup(note)}")
    console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")


def _fail_integration_load(exc: Exception, *, json_output: bool, run_id: str | None = None):
    """Surface adapter failures before a workflow run state can be created."""
    if json_output:
        _emit_workflow_json({
            "run_id": run_id,
            "workflow_id": None,
            "status": "failed",
            "current_step_id": None,
            "current_step_index": None,
            "error": str(exc),
        })
    else:
        console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
    raise typer.Exit(1) from exc


def _fail_workflow_execution(
    exc: Exception, *, json_output: bool, state: Any, resume: bool = False,
):
    """Report execution failures with the actual, context-local run state."""
    if json_output:
        payload = _workflow_run_payload(state) if state is not None else {
            "run_id": None, "workflow_id": None,
            "current_step_id": None, "current_step_index": None,
        }
        payload.update(status="failed", error=str(exc))
        _emit_workflow_json(payload)
    else:
        label = "Resume failed" if resume else "Workflow failed"
        console.print(f"[red]{label}:[/red] {_escape_markup(str(exc))}")
    raise typer.Exit(1) from exc


def _fail_recorded_run(
    exc: Exception, *, json_output: bool, state: Any, resume: bool = False,
) -> None:
    """Report *exc* as the run's outcome when the engine recorded it as one.

    ``WorkflowEngine.execute``/``resume`` persist an exception raised while
    steps run (an expression error, say) as the run's ``failed`` status and
    error, and mark that exception on the in-memory state, before re-raising
    it. Errors raised before that point, such as input validation or a refused
    resume, are not marked even when a loaded failed run carries the same
    message, so this returns and the caller reports them as before.
    """
    if state is not None and getattr(state, "_recorded_exception", None) is exc:
        _fail_workflow_execution(
            exc, json_output=json_output, state=state, resume=resume
        )


def _open_workflow_registry(project_root: Path, out=None):
    """Construct a WorkflowRegistry, exiting cleanly on an unreadable file.

    WorkflowRegistry fails closed (raises OSError) at construction when its
    file can't be read, rather than falling back to an empty registry a
    caller could mistake for "nothing installed". Every CLI command that
    opens a registry needs this same clean-error boundary.
    """
    from .catalog import WorkflowRegistry

    try:
        return WorkflowRegistry(project_root)
    except OSError as exc:
        (out or console).print(
            f"[red]Error:[/red] Failed to read workflow registry: {_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)


def _require_enabled_workflow(
    registry_root: Path, workflow_id: str, out: Any
) -> bool:
    """Fail closed for corrupted or explicitly disabled registry entries."""
    metadata = _open_workflow_registry(registry_root, out).get(workflow_id)
    if metadata is not None and not isinstance(metadata, dict):
        out.print(
            f"[red]Error:[/red] Registry entry for "
            f"'{_escape_markup(workflow_id)}' is corrupted"
        )
        raise typer.Exit(1)
    if isinstance(metadata, dict) and not metadata.get("enabled", True):
        out.print(
            f"[red]Error:[/red] Workflow '{_escape_markup(workflow_id)}' is disabled. "
            f"Enable with: specify workflow enable {_escape_markup(workflow_id)}"
        )
        raise typer.Exit(1)
    return metadata is not None


def _resolve_run_owner_root(
    installed_registry_root: str | None, project_root: Path
) -> Path:
    """Forward to the resume-private owner-state resolver."""
    from ._command_resume_state import _resolve_run_owner_root as resolver

    return resolver(installed_registry_root, project_root)


def _parse_input_values(
    input_values: list[str] | None, *, json_output: bool = False
) -> dict[str, Any]:
    """Parse repeated ``key=value`` CLI inputs into a dict.

    Shared by ``workflow run`` and ``workflow resume``. Exits with an error
    on any entry missing ``=``.
    """
    inputs: dict[str, Any] = {}
    for kv in input_values or []:
        if "=" not in kv:
            _error_console(json_output).print(
                f"[red]Error:[/red] Invalid input format: {kv!r} (expected key=value)"
            )
            raise typer.Exit(1)
        key, _, value = kv.partition("=")
        inputs[key.strip()] = value.strip()
    return inputs


def _reject_unsafe_dir(path: Path, label: str) -> None:
    """Refuse to proceed when *path* is a symlink or an existing non-directory.

    A symlinked ``.specify`` (or ``.specify/workflows``) could redirect
    workflow writes outside the project root, so any command that creates or
    writes files beneath it must bail first. Absence is tolerated — the caller
    creates the directory — only an existing-but-wrong target is rejected.
    """
    if path.is_symlink():
        err_console.print(f"[red]Error:[/red] Refusing to use symlinked {label} path")
        raise typer.Exit(1)
    if path.exists() and not path.is_dir():
        err_console.print(f"[red]Error:[/red] {label} path exists but is not a directory")
        raise typer.Exit(1)


def _reject_unsafe_workflow_storage(project_root: Path) -> None:
    """Refuse symlinked workflow storage directories before workflow commands run."""
    from ._storage import WorkflowStorageError, validate_workflow_storage

    try:
        validate_workflow_storage(project_root)
    except WorkflowStorageError as exc:
        err_console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1) from exc


def _resolve_installed_workflow_ownership(
    source_path: Path, err
) -> tuple[Path | None, str | None]:
    """Forward to the run-private installed-workflow ownership resolver."""
    from ._command_run_ownership import (
        _resolve_installed_workflow_ownership as resolver,
    )
    return resolver(source_path, err)


_WORKFLOW_ID_PATTERN = re.compile(r"^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$")
_RESERVED_WORKFLOW_IDS: frozenset[str] = frozenset({"overlays", "runs", "steps", "functions"})


def _reject_insecure_download_redirect(old_url: str, new_url: str) -> None:
    """Reject insecure redirects before they are followed."""
    import urllib.error

    if is_safe_download_redirect(old_url, new_url):
        return
    raise urllib.error.URLError(
        "redirect target must use HTTPS without entering a local target; "
        "loopback HTTP may only redirect from another loopback URL"
    )


# Workflow YAML definitions are small step/metadata text, not binaries, so
# this is generous headroom against a malicious or misbehaving server -- not
# a ceiling any legitimate workflow definition should ever approach.
_MAX_WORKFLOW_YAML_BYTES = 5 * 1024 * 1024  # 5 MiB
_DOWNLOAD_CHUNK_SIZE = 65536


def _read_response_within_limit(response, max_bytes: int | None = None) -> bytes:
    """Read *response* fully, enforcing *max_bytes* via bounded streaming.

    A ``Content-Length`` header is checked up front to fail fast, but it is
    never trusted alone: the actual bytes read are also counted as they
    stream in, so a chunked or ``Content-Length``-less response that lies
    about (or omits) its size still cannot exceed the limit.

    ``max_bytes`` defaults to ``None`` (resolved to the module-level
    ``_MAX_WORKFLOW_YAML_BYTES`` at call time, not at function-definition
    time) so tests can override the effective limit via monkeypatching the
    module attribute.
    """
    if max_bytes is None:
        max_bytes = _MAX_WORKFLOW_YAML_BYTES
    content_length = None
    getheader = getattr(response, "getheader", None)
    if callable(getheader):
        try:
            raw_length = getheader("Content-Length")
        except Exception:
            raw_length = None
        if raw_length is not None:
            try:
                content_length = int(raw_length)
            except (TypeError, ValueError):
                content_length = None
    if content_length is not None and content_length > max_bytes:
        raise ValueError(
            f"response declared {content_length} bytes, exceeding the "
            f"{max_bytes}-byte workflow size limit"
        )

    chunks: list[bytes] = []
    total = 0
    while True:
        chunk = response.read(_DOWNLOAD_CHUNK_SIZE)
        if not chunk:
            break
        total += len(chunk)
        if total > max_bytes:
            raise ValueError(f"response exceeds the {max_bytes}-byte workflow size limit")
        chunks.append(chunk)
    return b"".join(chunks)


def _workflow_yaml_is_declared(
    source_name: str, content_type: str | None
) -> bool:
    """Return whether response metadata explicitly identifies workflow YAML."""
    from urllib.parse import urlparse

    path = urlparse(source_name).path.casefold()
    media_type = (content_type or "").split(";", 1)[0].strip().casefold()
    return path.endswith((".yml", ".yaml")) or media_type in {
        "application/yaml",
        "application/x-yaml",
        "text/yaml",
        "text/x-yaml",
    }


def _sniff_workflow_archive_format(data: bytes):
    """Return a supported archive format when suffixless response bytes match."""
    from io import BytesIO

    try:
        return detect_archive_format(
            Path("workflow-download"),
            archive_file=BytesIO(data),
        )
    except ValueError:
        return None


def _enforce_workflow_yaml_size(data: bytes) -> None:
    if len(data) > _MAX_WORKFLOW_YAML_BYTES:
        raise ValueError(
            f"response exceeds the {_MAX_WORKFLOW_YAML_BYTES}-byte workflow size limit"
        )


def _validate_workflow_id_or_exit(workflow_id: str) -> None:
    """Validate that ``workflow_id`` is a safe installed-workflow directory name."""
    if (
        workflow_id in _RESERVED_WORKFLOW_IDS
        or not _WORKFLOW_ID_PATTERN.fullmatch(workflow_id)
    ):
        console.print(
            f"[red]Error:[/red] Invalid workflow ID: {_escape_markup(repr(workflow_id))}"
        )
        raise typer.Exit(1)


def _safe_workflow_id_dir(workflows_dir: Path, workflow_id: str) -> Path:
    """Validate the per-id install directory before any write and return it.

    Installs write to ``workflows_dir / <id> / workflow.yml``. The ``<id>``
    segment comes from a workflow YAML or catalog key, so it must be checked
    before ``mkdir``/copy/download follows a symlink outside the project root.
    Rejects, with a clean ``typer.Exit``:

    - an ``<id>`` that is a symlink or an existing non-directory
      (the latter would otherwise make ``mkdir`` raise);
    - an ``<id>`` that is not a single workflow-id path segment or collides
      with internal workflow storage directories;
    - an ``<id>`` that escapes ``workflows_dir`` (path traversal);
    - an ``<id>/workflow.yml`` leaf that is a symlink or an existing
      non-file (either would otherwise make the later write/copy raise).

    The symlink/non-directory check runs *before* ``resolve()`` so a symlinked
    ``<id>`` reports as a symlink rather than misleadingly as path traversal.
    ``workflow_id`` is markup-escaped in output to avoid Rich markup injection.
    """
    safe_id = _escape_markup(workflow_id)
    _validate_workflow_id_or_exit(workflow_id)

    dest_dir = workflows_dir / workflow_id
    _reject_unsafe_dir(dest_dir, f".specify/workflows/{safe_id}")
    try:
        dest_dir.resolve().relative_to(workflows_dir.resolve())
    except ValueError:
        # Escape the repr (not the raw id) so backslashes added by repr cannot
        # re-expose markup brackets to Rich.
        console.print(
            f"[red]Error:[/red] Invalid workflow ID: {_escape_markup(repr(workflow_id))}"
        )
        raise typer.Exit(1)
    workflow_yml = dest_dir / "workflow.yml"
    if workflow_yml.is_symlink():
        console.print(
            "[red]Error:[/red] Refusing to write through symlinked "
            f".specify/workflows/{safe_id}/workflow.yml"
        )
        raise typer.Exit(1)
    if workflow_yml.exists() and not workflow_yml.is_file():
        console.print(
            "[red]Error:[/red] "
            f".specify/workflows/{safe_id}/workflow.yml exists but is not a file"
        )
        raise typer.Exit(1)
    return dest_dir


class _StagedWorkflowFile:
    """Exclusive staging inode kept open until its atomic commit."""

    def __init__(self, path: Path, fd: int) -> None:
        self.path = path
        self.fd = fd

    def _write(self, chunks) -> None:
        os.lseek(self.fd, 0, os.SEEK_SET)
        os.ftruncate(self.fd, 0)
        for chunk in chunks:
            view = memoryview(chunk)
            while view:
                written = os.write(self.fd, view)
                if written <= 0:
                    raise OSError("Failed to write staged workflow file")
                view = view[written:]

    def write_bytes(self, data: bytes) -> None:
        self._write((data,))

    def verify_path(self) -> None:
        import stat

        try:
            path_stat = self.path.stat(follow_symlinks=False)
            open_stat = os.fstat(self.fd)
        except OSError as exc:
            raise OSError(
                "Staged workflow file changed before commit"
            ) from exc
        if (
            not stat.S_ISREG(path_stat.st_mode)
            or path_stat.st_dev != open_stat.st_dev
            or path_stat.st_ino != open_stat.st_ino
        ):
            raise OSError("Staged workflow file changed before commit")

    def set_mode(self, mode: int) -> None:
        if hasattr(os, "fchmod"):
            os.fchmod(self.fd, mode)

    def close(self) -> None:
        if self.fd < 0:
            return
        fd, self.fd = self.fd, -1
        try:
            os.close(fd)
        except OSError:
            pass


def _stage_workflow_file(
    dest_dir: Path, *, use_project_file_mode: bool = False
) -> _StagedWorkflowFile:
    """Reserve a same-directory staging file so new/updated workflow.yml
    content can be written and validated without ever touching (and risking
    truncating) an existing destination file before the final atomic swap.
    Shared by the local-install and catalog-install paths.

    If dest_dir did not already exist, this call creates it; if mkstemp then
    fails (disk full/EMFILE/quota), the freshly-created directory is removed
    again via a guarded rmdir (never a broad rmtree, so any concurrently
    written content is left untouched) before the original OSError is
    re-raised unchanged. A pre-existing dest_dir (reinstall) is never
    touched by this cleanup. For catalog-created files,
    ``use_project_file_mode`` recreates the reserved path exclusively with
    mode 0666 so the process umask supplies the normal project-file mode.
    The final descriptor remains open so callers write to and verify the
    reserved inode rather than reopening a replaceable pathname."""
    import tempfile

    created_dir = not dest_dir.exists()
    dest_dir.mkdir(parents=True, exist_ok=True)
    fd = -1
    staged_file: Path | None = None
    try:
        fd, tmp_name = tempfile.mkstemp(dir=dest_dir, prefix=".workflow.yml.", suffix=".tmp")
        staged_file = Path(tmp_name)
        if use_project_file_mode:
            os.close(fd)
            fd = -1
            staged_file.unlink()
            flags = os.O_RDWR | os.O_CREAT | os.O_EXCL
            flags |= getattr(os, "O_NOFOLLOW", 0)
            fd = os.open(staged_file, flags, 0o666)
    except OSError:
        if fd >= 0:
            try:
                os.close(fd)
            except OSError:
                pass
        if staged_file is not None:
            try:
                staged_file.unlink(missing_ok=True)
            except OSError:
                pass
        if created_dir:
            try:
                dest_dir.rmdir()
            except OSError as cleanup_exc:
                console.print(
                    "[yellow]Warning:[/yellow] Failed to remove incomplete "
                    f"workflow directory: {_escape_markup(str(cleanup_exc))}"
                )
        raise
    assert staged_file is not None
    return _StagedWorkflowFile(staged_file, fd)


@contextlib.contextmanager
def _workflow_install_transaction(project_root: Path):
    """Serialize workflow file swaps with their registry updates."""
    from ..shared_infra import _exclusive_project_lock

    with _exclusive_project_lock(
        project_root, ".workflow-install.lock", context="workflow install"
    ):
        yield


def _commit_workflow_file(
    staged_file: Path | _StagedWorkflowFile,
    dest_file: Path,
    existed_before: bool,
) -> Path | None:
    """Atomically swap ``staged_file`` onto ``dest_file``. If a prior file
    existed, it is first renamed to a unique sibling (path returned) so a
    later failure (e.g. registry.add()) can restore it via rename instead
    of a content rewrite -- the destination is never truncated/overwritten
    in place. If the second rename fails after the first succeeded, the
    prior file is put back immediately so dest_file is never left simply
    missing."""
    staged_path = (
        staged_file.path
        if isinstance(staged_file, _StagedWorkflowFile)
        else staged_file
    )
    if isinstance(staged_file, _StagedWorkflowFile):
        staged_file.verify_path()
    if existed_before and dest_file.exists():
        import tempfile

        dest_state = dest_file.stat(follow_symlinks=False)
        mode = dest_state.st_mode & 0o7777
        if isinstance(staged_file, _StagedWorkflowFile):
            staged_file.set_mode(mode)
        else:
            staged_path.chmod(mode)
        fd, backup_name = tempfile.mkstemp(
            dir=dest_file.parent,
            prefix=f".{dest_file.name}.",
            suffix=".bak",
        )
        try:
            placeholder_state = os.fstat(fd)
        finally:
            os.close(fd)
        backup_file = Path(backup_name)
        try:
            os.replace(dest_file, backup_file)
        except BaseException as move_exc:
            backup_state = None
            try:
                backup_state = backup_file.stat(follow_symlinks=False)
            except OSError:
                pass
            if (
                backup_state is not None
                and os.path.samestat(dest_state, backup_state)
            ):
                try:
                    os.replace(backup_file, dest_file)
                except OSError as restore_exc:
                    raise OSError(
                        f"Failed to stage prior workflow ({move_exc}); failed "
                        f"to restore it from {backup_file} ({restore_exc}). "
                        f"The prior workflow remains at {backup_file}."
                    ) from restore_exc
            elif (
                backup_state is not None
                and os.path.samestat(placeholder_state, backup_state)
            ):
                try:
                    backup_file.unlink(missing_ok=True)
                except OSError:
                    pass
            raise
        try:
            if isinstance(staged_file, _StagedWorkflowFile):
                staged_file.verify_path()
                # Windows cannot replace an open file. Verify through the
                # exclusive descriptor, then close immediately before rename.
                staged_file.close()
            os.replace(staged_path, dest_file)
        except BaseException as commit_exc:
            try:
                os.replace(backup_file, dest_file)
            except OSError as restore_exc:
                raise OSError(
                    f"Failed to commit workflow file ({commit_exc}); failed "
                    f"to restore the prior workflow from {backup_file} "
                    f"({restore_exc}). The prior workflow remains at "
                    f"{backup_file}."
                ) from restore_exc
            raise
        return backup_file
    if isinstance(staged_file, _StagedWorkflowFile):
        staged_file.verify_path()
        staged_file.close()
    os.replace(staged_path, dest_file)
    return None


def _discard_staged_workflow_file(
    staged_file: Path | _StagedWorkflowFile,
    dest_dir: Path,
    existed_before: bool,
) -> None:
    """Clean up after a pre-commit failure (staged_file was never swapped
    onto dest_file): remove the staged file, and for a fresh install (no
    prior directory) remove the now-orphaned dest_dir too. A genuine
    removal failure must propagate (not be swallowed) so the safe wrapper
    below can warn instead of silently leaving an orphan; a dest_dir
    already absent is not itself an error."""
    staged_path = (
        staged_file.path
        if isinstance(staged_file, _StagedWorkflowFile)
        else staged_file
    )
    if isinstance(staged_file, _StagedWorkflowFile):
        staged_file.close()
    staged_path.unlink(missing_ok=True)
    if not existed_before and dest_dir.exists():
        import errno

        try:
            dest_dir.rmdir()
        except OSError as exc:
            # Another concurrent install may already have committed content
            # into this once-fresh directory. Never recursively delete it.
            if exc.errno not in (errno.ENOTEMPTY, errno.EEXIST):
                raise


def _rollback_committed_workflow_file(
    dest_file: Path, dest_dir: Path, existed_before: bool, backup_file: Path | None
) -> None:
    """Undo a successful _commit_workflow_file swap after a later failure
    (registry.add()): restore the prior file via rename, remove the newly
    committed file for a reinstall over a pre-existing empty directory
    (no backup), or remove the new file and then its directory when empty
    for a fresh install. A genuine removal failure must propagate (not be
    swallowed) so the safe wrapper below can warn instead of silently
    leaving an orphan; a dest_dir already absent is not itself an error."""
    if backup_file is not None:
        os.replace(backup_file, dest_file)
    else:
        dest_file.unlink(missing_ok=True)
        if not existed_before and dest_dir.exists():
            import errno

            try:
                dest_dir.rmdir()
            except OSError as exc:
                # Another installer may have staged a sibling before taking
                # the transaction lock. Preserve it rather than recursively
                # deleting the shared directory during this rollback.
                if exc.errno not in (errno.ENOTEMPTY, errno.EEXIST):
                    raise


def _safe_discard_staged_workflow_file(
    staged_file: Path | _StagedWorkflowFile,
    dest_dir: Path,
    existed_before: bool,
) -> None:
    """Guarded wrapper: a cleanup failure must be reported, never crash or
    silently mask the original install error that triggered it."""
    try:
        _discard_staged_workflow_file(staged_file, dest_dir, existed_before)
    except OSError as exc:
        console.print(
            "[yellow]Warning:[/yellow] Failed to clean up incomplete workflow "
            f"install: {_escape_markup(str(exc))}"
        )


def _safe_rollback_committed_workflow_file(
    dest_file: Path, dest_dir: Path, existed_before: bool, backup_file: Path | None
) -> None:
    """Guarded wrapper: a rollback failure must be reported, never crash or
    silently claim the prior workflow file was restored when it wasn't."""
    try:
        _rollback_committed_workflow_file(dest_file, dest_dir, existed_before, backup_file)
    except OSError as exc:
        console.print(
            "[yellow]Warning:[/yellow] Failed to restore prior workflow file "
            f"after registry update failure: {_escape_markup(str(exc))}"
        )


def _discard_committed_backup_file(backup_file: Path | None) -> None:
    """Once registry.add()/registry.remove() has durably succeeded after a
    _commit_workflow_file() swap, the renamed-aside prior file is no longer
    needed for rollback -- it must be discarded, not left as a permanent
    orphan sibling that every future reinstall would silently accumulate or
    clobber. A cleanup failure here must not turn an already-successful
    install into a reported failure; it's reported as a warning, consistent
    with workflow_remove's post-commit cleanup semantics. A fresh install
    (backup_file is None) is a no-op."""
    if backup_file is None:
        return
    try:
        backup_file.unlink(missing_ok=True)
    except OSError as exc:
        console.print(
            "[yellow]Warning:[/yellow] Workflow installed, but its backup file "
            f"could not be cleaned up: {_escape_markup(str(exc))}. Remove it "
            f"manually: {_escape_markup(str(backup_file))}"
        )


def _workflow_package_root(extracted_root: Path) -> Path:
    """Resolve a root-level or single-nested workflow package."""
    if (extracted_root / "workflow.yml").is_file():
        return extracted_root
    entries = list(extracted_root.iterdir())
    if (
        len(entries) == 1
        and entries[0].is_dir()
        and not entries[0].is_symlink()
        and (entries[0] / "workflow.yml").is_file()
    ):
        return entries[0]
    raise ValueError(
        "Archive must contain workflow.yml at its root or in exactly one "
        "top-level directory"
    )


def _validate_local_workflow_package(package_dir: Path) -> None:
    """Reject links and special files before copying a local package."""
    import stat

    for root, dirnames, filenames in os.walk(package_dir, followlinks=False):
        root_path = Path(root)
        for name in [*dirnames, *filenames]:
            path = root_path / name
            mode = path.lstat().st_mode
            if stat.S_ISLNK(mode):
                raise ValueError(f"Workflow package contains symlink: {path}")
            if not stat.S_ISDIR(mode) and not stat.S_ISREG(mode):
                raise ValueError(f"Workflow package contains unsupported file: {path}")


def _workflow_versions_match(actual: object, expected: str) -> bool:
    """Compare workflow versions without treating equivalent spellings as changes."""
    from packaging import version as pkg_version

    try:
        return pkg_version.Version(str(actual)) == pkg_version.Version(expected)
    except pkg_version.InvalidVersion:
        return str(actual) == expected


def _install_workflow_package(
    project_root: Path,
    workflows_dir: Path,
    package_dir: Path,
    source_label: str,
    *,
    expected_id: str | None = None,
    expected_version: str | None = None,
    expected_requires: dict[str, Any] | None = None,
    exact_version: bool = False,
    expected_installed_version: str | None = None,
    catalog_info: dict[str, Any] | None = None,
) -> None:
    """Validate and atomically install a complete workflow package directory."""
    import shutil
    import tempfile

    from .engine import WorkflowDefinition, validate_workflow

    workflow_file = package_dir / "workflow.yml"
    try:
        _validate_local_workflow_package(package_dir)
        workflow_bytes = workflow_file.read_bytes()
        definition = WorkflowDefinition.from_string(workflow_bytes.decode("utf-8"))
    except (OSError, UnicodeDecodeError, ValueError, yaml.YAMLError) as exc:
        console.print(
            f"[red]Error:[/red] Invalid workflow package: "
            f"{_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)

    errors = validate_workflow(definition)
    if errors:
        console.print("[red]Error:[/red] Workflow validation failed:")
        for error in errors:
            console.print(f"  • {_escape_markup(str(error))}")
        raise typer.Exit(1)
    if not isinstance(definition.id, str) or not definition.id.strip():
        console.print("[red]Error:[/red] Workflow definition has an empty or missing 'id'")
        raise typer.Exit(1)
    if expected_id is not None and definition.id != expected_id:
        console.print(
            f"[red]Error:[/red] Workflow ID in YAML "
            f"({_escape_markup(repr(definition.id))}) does not match the requested "
            f"workflow ID ({_escape_markup(repr(expected_id))})."
        )
        raise typer.Exit(1)
    if expected_version is not None and not (
        str(definition.version) == expected_version
        if exact_version
        else _workflow_versions_match(definition.version, expected_version)
    ):
        console.print(
            f"[red]Error:[/red] Downloaded workflow version "
            f"({_escape_markup(str(definition.version))}) does not match the catalog "
            f"version ({_escape_markup(expected_version)})."
        )
        raise typer.Exit(1)
    if expected_requires is not None and definition.requires != expected_requires:
        console.print(
            "[red]Error:[/red] Downloaded workflow requirements do not match "
            "the selected catalog release."
        )
        raise typer.Exit(1)

    dest_dir = _safe_workflow_id_dir(workflows_dir, definition.id)
    staged_dir = Path(
        tempfile.mkdtemp(prefix=f".{definition.id}.installing-", dir=workflows_dir)
    )
    try:
        package_root = package_dir.resolve()

        def ignore_reserved_package_entries(
            source: str, names: list[str]
        ) -> set[str]:
            if Path(source).resolve() == package_root and "overlays" in names:
                return {"overlays"}
            return set()

        shutil.copytree(
            package_dir,
            staged_dir,
            dirs_exist_ok=True,
            ignore=ignore_reserved_package_entries,
        )
    except OSError as exc:
        shutil.rmtree(staged_dir, ignore_errors=True)
        console.print(
            f"[red]Error:[/red] Failed to stage workflow package: "
            f"{_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)

    backup_dir: Path | None = None
    try:
        with _workflow_install_transaction(project_root):
            registry = _open_workflow_registry(project_root)
            existing = registry.get(definition.id)
            if expected_installed_version is not None and (
                not isinstance(existing, dict)
                or existing.get("source") != "catalog"
                or not _workflow_versions_match(
                    existing.get("version"), expected_installed_version
                )
            ):
                console.print(
                    f"[yellow]Warning:[/yellow] Workflow "
                    f"'{_escape_markup(definition.id)}' changed during update; "
                    "rerun the command."
                )
                raise typer.Exit(1)
            if dest_dir.exists():
                backup_dir = Path(
                    tempfile.mkdtemp(
                        prefix=f".{definition.id}.backup-",
                        dir=workflows_dir,
                    )
                )
                backup_dir.rmdir()
                os.replace(dest_dir, backup_dir)
            try:
                os.replace(staged_dir, dest_dir)
            except BaseException:
                if backup_dir is not None:
                    os.replace(backup_dir, dest_dir)
                    backup_dir = None
                raise

            entry = {
                "name": definition.name,
                "version": definition.version,
                "description": definition.description,
                "source": source_label,
            }
            if catalog_info is not None:
                entry.update(
                    {
                        "source": "catalog",
                        "catalog_name": catalog_info.get("_catalog_name", ""),
                        "url": catalog_info.get("url", ""),
                    }
                )
            if isinstance(existing, dict) and not existing.get("enabled", True):
                entry["enabled"] = False
            try:
                registry.add(definition.id, entry)
            except (OSError, TypeError, ValueError):
                failed_dir: Path | None = None
                try:
                    failed_dir = Path(
                        tempfile.mkdtemp(
                            prefix=f".{definition.id}.failed-",
                            dir=workflows_dir,
                        )
                    )
                    failed_dir.rmdir()
                    os.replace(dest_dir, failed_dir)
                    if backup_dir is not None:
                        os.replace(backup_dir, dest_dir)
                        backup_dir = None
                except OSError as rollback_exc:
                    console.print(
                        "[yellow]Warning:[/yellow] Failed to fully restore the prior "
                        f"workflow package: {_escape_markup(str(rollback_exc))}"
                    )
                finally:
                    if failed_dir is not None and failed_dir.exists():
                        try:
                            shutil.rmtree(failed_dir)
                        except OSError as cleanup_exc:
                            console.print(
                                "[yellow]Warning:[/yellow] Could not remove failed "
                                f"workflow package: {_escape_markup(str(cleanup_exc))}"
                            )
                raise
    except typer.Exit:
        raise
    except (OSError, TypeError, ValueError) as exc:
        console.print(
            f"[red]Error:[/red] Failed to install workflow package: "
            f"{_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)
    finally:
        if staged_dir.exists():
            shutil.rmtree(staged_dir, ignore_errors=True)

    if backup_dir is not None:
        try:
            shutil.rmtree(backup_dir)
        except OSError as exc:
            console.print(
                "[yellow]Warning:[/yellow] Workflow installed, but its backup "
                f"directory could not be removed: {_escape_markup(str(exc))}"
            )
    console.print(
        f"[green]✓[/green] Workflow '{_escape_markup(definition.name)}' "
        f"({_escape_markup(definition.id)}) installed"
    )


# Root helper re-fetched at call time so test monkeypatching of
# `specify_cli._require_specify_project` keeps working after the move.
def _require_specify_project(*args, **kwargs):
    from .. import _require_specify_project as _f

    project_root = _f(*args, **kwargs)
    _reject_unsafe_workflow_storage(project_root)
    return project_root


def _failed_step_error(state: Any) -> str | None:
    """Terminal error for a failed/aborted run, if any.

    Returns the run-level error persisted by the engine at the moment
    the run terminated. Returns ``None`` for non-terminal statuses so
    the caller can print unconditionally.
    """
    if getattr(state.status, "value", state.status) not in ("failed", "aborted"):
        return None
    return getattr(state, "error", None)


def _workflow_run_payload(state: Any) -> dict[str, Any]:
    """Machine-readable summary of a run/resume outcome."""
    payload = {
        "run_id": state.run_id,
        "workflow_id": state.workflow_id,
        "status": state.status.value,
        "current_step_id": state.current_step_id,
        "current_step_index": state.current_step_index,
    }
    gate = _gate_outcome(state)
    if gate is not None:
        payload["gate"] = gate
    error = _failed_step_error(state)
    if error is not None:
        payload["error"] = error
    if getattr(state, "execution", None):
        from ._execution import scope_summaries

        scopes = scope_summaries(state.execution, state.status.value)
        if scopes:
            payload["workflow_scopes"] = scopes
    return payload


def _is_gate_step(step: dict[str, Any]) -> bool:
    """Whether a recorded step result is a gate.

    Prefers the persisted ``type`` field, but when it is absent — a run paused
    by an older version, whose step record predates ``type`` being stored —
    falls back to the gate's unique output signature: only ``GateStep`` writes
    an ``on_reject`` key. A record carrying a *different* known ``type`` is not
    a gate, so the fallback applies only when ``type`` is missing entirely.
    """
    step_type = step.get("type")
    if step_type == "gate":
        return True
    if step_type:
        return False
    output = step.get("output")
    return isinstance(output, dict) and "on_reject" in output


def _gate_outcome(state: Any) -> dict[str, Any] | None:
    """Gate detail for the structured outcome, when the run rests at a gate.

    A paused or gate-aborted run is otherwise indistinguishable from any
    other pause/abort in the machine-readable payload; surfacing the gate's
    prompt, options, and (after an interactive choice) the decision lets
    orchestrators drive review gates without parsing the human-facing stream.
    """
    # Two run states rest *on* a gate: `paused` (awaiting a decision) and
    # `aborted` (a gate rejected with `on_reject: abort` — the only path that
    # sets ABORTED, leaving current_step_id on that gate). Any other status —
    # notably `completed`/`failed` — must be suppressed: current_step_id is
    # not cleared when a run whose last executed step was a gate moves on, so
    # without this guard it would surface stale detail (run/resume/status).
    if getattr(state.status, "value", state.status) not in ("paused", "aborted"):
        return None
    step = (getattr(state, "step_results", None) or {}).get(state.current_step_id)
    step_id = state.current_step_id
    scope_path = None
    if getattr(state, "execution", None):
        from ._execution import active_step

        active = active_step(state.execution)
        if active is None:
            return None
        path, node, step_id = active
        scope_path = path[:-1]
        step = node.get("result")
    if not isinstance(step, dict) or not _is_gate_step(step):
        return None
    output = step.get("output") or {}
    # `message`, `options`, and `choice` may be non-string YAML literals in
    # legacy or synthetic records, so
    # normalise all three for a stable JSON schema: message → str, options →
    # list[str] | None, choice → str | None (None means no decision yet).
    message = output.get("message")
    choice = output.get("choice")
    detail = {
        "step_id": step_id,
        "message": None if message is None else str(message),
        "options": _normalize_gate_options(output.get("options")),
        "choice": None if choice is None else str(choice),
    }
    if scope_path:
        detail["scope_path"] = scope_path
    return detail


def _normalize_gate_options(options: Any) -> list[str] | None:
    """Normalise a gate's ``options`` to a stable ``list[str]`` (or ``None``).

    A valid gate stores a list, but an unvalidated workflow could leave a
    scalar or tuple. ``None`` stays ``None`` (no options); a list/tuple maps
    each element through ``str``; any other scalar becomes a single-element
    list — so the emitted JSON schema is always ``list[str] | None``. A bare
    string is treated as one option, never iterated character-by-character.
    """
    if options is None:
        return None
    if isinstance(options, (list, tuple)):
        return [str(o) for o in options]
    return [str(options)]


def _run_outcome_exit_code(status_value: str) -> int:
    """Exit code for a finished run/resume: non-zero on terminal failure.

    ``failed`` and ``aborted`` map to 1 so scripts and orchestrators can
    rely on the process exit code; ``completed`` and ``paused`` map to 0
    (paused is a legitimate waiting state, not a failure).
    """
    return 1 if status_value in ("failed", "aborted") else 0


# Real workflow definitions are tiny (largest shipped: ~67 nodes); this leaves
# >1000x headroom while capping the expansion of alias graphs. Callers that
# emit user-authored definitions pass it as ``max_nodes``.
_MAX_JSON_NODES = 100000

# Byte cap on each emitted definition. Nodes do not bound size: one alias can
# repeat a large scalar or deeply indented container many times, so the cap is
# enforced on the encoded output itself rather than estimated per value type.
_MAX_JSON_BYTES = 5 * 1024 * 1024

# Response-wide cap across all definitions of one response. Generous on
# purpose: many small bound workflow calls must pass, while a loop or fan-out
# repeating a near-limit definition must not multiply into gigabytes.
_MAX_RESPONSE_BYTES = 32 * 1024 * 1024

# Character cap on a non-string mapping key once stringified. Aliases rebuild
# every mapping, so an oversized key would otherwise be re-created per alias
# before the byte budget runs.
_MAX_JSON_KEY_CHARS = 256


class _ResponseBudget:
    """Bytes a whole response may use across several converted payloads."""

    def __init__(self, max_bytes: int | None = None) -> None:
        self.max_bytes = _MAX_RESPONSE_BYTES if max_bytes is None else max_bytes
        self.used = 0


def _check_json_byte_budget(
    plain: Any, response: _ResponseBudget | None = None
) -> None:
    """Raise ``ValueError`` once *plain* encodes to more than the byte cap.

    The encoding is streamed and discarded, so memory stays bounded even when
    aliases expand a small input into a huge document, and no value type can
    escape the budget. When *response* is given, the encoded size also counts
    against that shared response-wide budget.
    """
    total = 0
    for chunk in json.JSONEncoder(indent=2).iterencode(plain):
        total += len(chunk)
        if total > _MAX_JSON_BYTES:
            raise ValueError(
                "Workflow JSON output is too large to represent: it "
                f"exceeds {_MAX_JSON_BYTES} bytes"
            )
    if response is not None:
        response.used += total
        if response.used > response.max_bytes:
            raise ValueError(
                "Workflow JSON output is too large to represent: the "
                f"response exceeds {response.max_bytes} bytes"
            )


def _plain_workflow_json(
    payload: Any,
    *,
    max_nodes: int | None = None,
    response: _ResponseBudget | None = None,
) -> Any:
    """Convert *payload* to plain JSON-representable values.

    YAML-native scalars that JSON cannot represent (e.g. dates), mapping
    keys, and non-finite floats are stringified, so output is always plain
    JSON. Binary values are replaced by a ``<binary: N bytes>`` placeholder
    rather than emitted, and sets become lists sorted so that output does
    not depend on hash randomization.

    JSON has no way to share a reference, so a YAML alias graph must be
    duplicated into a tree; a non-recursive alias DAG can therefore expand
    exponentially even though it is linear on disk. Cycle detection alone
    lets that terminate, so a caller emitting user-authored definitions passes
    ``max_nodes`` to bound the expansion instead of rejecting every reused
    alias. The byte budget is measured by streaming the encoded output, so it
    covers every value type. Each call has its own node and byte budget, so
    independent definitions can be budgeted separately; an optional shared
    ``response`` budget additionally caps their combined encoded size. The budget is opt-in:
    payloads such as ``workflow status --json`` grow with the number of runs
    and must not be capped. Excessive nesting depth is always reported as
    ``ValueError``.
    """
    remaining_nodes = max_nodes
    # Set members are encoded once as sort keys; this total spans alias visits.
    set_key_bytes = 0

    def json_key(key: Any) -> str:
        """Canonicalize a mapping key to the property name json.dumps emits."""
        if isinstance(key, str):
            return key
        if isinstance(key, (bytes, bytearray)):
            return f"<binary: {len(key)} bytes>"
        if isinstance(key, (int, float, bool)) or key is None:
            text = json.dumps(key)
        else:
            text = str(key)
        if max_nodes is not None and len(text) > _MAX_JSON_KEY_CHARS:
            raise ValueError(
                "Workflow JSON output is too large to represent: a mapping "
                f"key exceeds {_MAX_JSON_KEY_CHARS} characters"
            )
        return text

    def plain_json(value: Any, active_containers: set[int]) -> Any:
        nonlocal remaining_nodes, set_key_bytes
        if remaining_nodes is not None:
            remaining_nodes -= 1
            if remaining_nodes < 0:
                raise ValueError(
                    "Workflow JSON output is too large to represent: it "
                    f"exceeds {max_nodes} nodes"
                )
        if isinstance(value, dict):
            container_id = id(value)
            if container_id in active_containers:
                raise ValueError(
                    "Workflow JSON output cannot represent recursive YAML aliases"
                )
            active_containers.add(container_id)
            try:
                result: dict[str, Any] = {}
                for key, item in value.items():
                    canonical = json_key(key)
                    if canonical in result:
                        raise ValueError(
                            "Workflow JSON output cannot represent duplicate "
                            f"mapping key {canonical!r}"
                        )
                    result[canonical] = plain_json(item, active_containers)
                return result
            finally:
                active_containers.remove(container_id)
        if isinstance(value, float) and not math.isfinite(value):
            return str(value)
        if isinstance(value, (list, tuple)):
            container_id = id(value)
            if container_id in active_containers:
                raise ValueError(
                    "Workflow JSON output cannot represent recursive YAML aliases"
                )
            active_containers.add(container_id)
            try:
                return [plain_json(item, active_containers) for item in value]
            finally:
                active_containers.remove(container_id)
        if isinstance(value, (bytes, bytearray)):
            return f"<binary: {len(value)} bytes>"
        if isinstance(value, (set, frozenset)):
            items = [plain_json(item, active_containers) for item in value]
            keyed = []
            for item in items:
                encoded = json.dumps(item)
                if max_nodes is not None:
                    set_key_bytes += len(encoded)
                    if set_key_bytes > _MAX_JSON_BYTES:
                        raise ValueError(
                            "Workflow JSON output is too large to represent: "
                            f"it exceeds {_MAX_JSON_BYTES} bytes"
                        )
                keyed.append((encoded, item))
            keyed.sort(key=lambda pair: pair[0])
            return [item for _, item in keyed]
        if isinstance(value, (str, int, float)) or value is None:
            return value
        return str(value)

    try:
        plain = plain_json(payload, set())
        if max_nodes is not None:
            _check_json_byte_budget(plain, response)
        return plain
    except RecursionError:
        raise ValueError(
            "Workflow JSON output is nested too deeply to represent"
        ) from None


def _emit_workflow_json(
    payload: dict[str, Any], *, max_nodes: int | None = None
) -> None:
    """Write a workflow payload as machine-readable JSON to stdout.

    Uses the builtin ``print`` rather than ``console.print`` so Rich
    markup interpretation, syntax highlighting, and line-wrapping can
    never alter the emitted JSON. See ``_plain_workflow_json`` for the
    value conversion and the opt-in ``max_nodes`` budget.
    """
    plain = _plain_workflow_json(payload, max_nodes=max_nodes)
    try:
        text = json.dumps(plain, indent=2)
    except RecursionError:
        raise ValueError(
            "Workflow JSON output is nested too deeply to represent"
        ) from None
    print(text)


def _load_run_state(run_id: str, project_root: Path) -> RunState:
    """Load a run's state; raise ValueError with a user-facing message on failure."""
    from .engine import RunState

    try:
        return RunState.load(run_id, project_root)
    except FileNotFoundError:
        raise ValueError(f"Run not found: {run_id}") from None
    except OSError as exc:
        raise ValueError(str(exc)) from exc
    except json.JSONDecodeError as exc:
        # Newer interpreters report pathological nesting as a decode error
        # rather than RecursionError.
        raise ValueError(f"Invalid run state for {run_id}: {exc}") from None
    except RecursionError:
        raise ValueError(
            f"Invalid run state for {run_id}: nested too deeply"
        ) from None


@contextlib.contextmanager
def _stdout_to_stderr_when(active: bool):
    """Redirect everything written to stdout onto stderr while *active*.

    Suppressing the banner and the step-start callback is not enough to
    keep a ``--json`` stream clean: individual steps may still write to
    stdout while the engine runs — the gate step prints its prompt,
    and the prompt step runs a subprocess that inherits the process's
    stdout file descriptor. Either would corrupt the single JSON object.

    Redirecting at the file-descriptor level (``dup2``) captures both
    Python-level writes and inherited-fd subprocess output, so step
    progress lands on stderr (still visible to a human) while stdout
    carries only the emitted JSON. A no-op when *active* is false.
    """
    if not active:
        yield
        return
    sys.stdout.flush()
    saved_stdout_fd = os.dup(1)
    try:
        os.dup2(2, 1)  # fd 1 (stdout) now points at fd 2 (stderr)
        with contextlib.redirect_stdout(sys.stderr):
            yield
    finally:
        sys.stdout.flush()
        os.dup2(saved_stdout_fd, 1)  # restore the real stdout
        os.close(saved_stdout_fd)


def _install_workflow_from_catalog(
    project_root: Path,
    workflows_dir: Path,
    workflow_id: str,
    expected_version: str | None = None,
    expected_installed_version: str | None = None,
    requested_version: str | None = None,
    selected_info: dict | None = None,
) -> None:
    """Download, validate, and register a catalog workflow.

    Shared by ``workflow add`` and ``workflow update``. Raises ``typer.Exit``
    on any failure; the registry entry is only written on full success.
    ``expected_version``, when given, rejects a downloaded workflow whose
    version does not match the catalog version that triggered the install.
    ``expected_installed_version``, when given by ``workflow update``, aborts
    if another process changes the installed source or version before commit.
    ``selected_info`` is a bundle-selected catalog record, used without a
    second catalog lookup while retaining the same download and commit checks.
    """
    from .catalog import WorkflowCatalog, WorkflowCatalogError
    from .engine import WorkflowDefinition

    safe_wf_id = _escape_markup(workflow_id)

    if selected_info is not None:
        info = selected_info
    else:
        catalog = WorkflowCatalog(project_root)
        try:
            info = (
                catalog.get_workflow_info(workflow_id, requested_version)
                if requested_version is not None
                else catalog.get_workflow_info(workflow_id)
            )
        except WorkflowCatalogError as exc:
            console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
            raise typer.Exit(1)

    if not info:
        if requested_version is not None:
            console.print(
                f"[red]Error:[/red] Workflow '{safe_wf_id}' version "
                f"'{_escape_markup(requested_version)}' not found in the winning catalog."
            )
            raise typer.Exit(1)
        console.print(f"[red]Error:[/red] Workflow '{safe_wf_id}' not found in catalog")
        raise typer.Exit(1)

    if requested_version is not None:
        expected_version = info["version"]

    if not info.get("_install_allowed", True):
        console.print(f"[yellow]Warning:[/yellow] Workflow '{safe_wf_id}' is from a discovery-only catalog")
        console.print("Direct installation is not enabled for this catalog source.")
        raise typer.Exit(1)

    workflow_url = info.get("url")
    if not workflow_url:
        console.print(f"[red]Error:[/red] Workflow '{safe_wf_id}' does not have an install URL in the catalog")
        raise typer.Exit(1)
    if not isinstance(workflow_url, str):
        # Untrusted catalog payload; a non-string would crash urlparse below.
        console.print(
            f"[red]Error:[/red] Workflow '{safe_wf_id}' has a malformed install URL."
        )
        raise typer.Exit(1)

    # Validate URL scheme (HTTPS required, HTTP allowed for localhost only)
    from urllib.parse import urlparse

    try:
        parsed_url = urlparse(workflow_url)
        parsed_url.port
    except ValueError:
        console.print(
            f"[red]Error:[/red] Workflow '{safe_wf_id}' has a malformed install URL."
        )
        raise typer.Exit(1)
    if not is_https_or_localhost_http(workflow_url):
        console.print(
            f"[red]Error:[/red] Workflow '{safe_wf_id}' has an invalid install URL. "
            "Only HTTPS URLs are allowed, except HTTP for localhost/loopback."
        )
        raise typer.Exit(1)

    # Reject path traversal, symlinked <id>, and a symlinked workflow.yml leaf
    # before any mkdir/download writes beneath the install directory.
    workflow_dir = _safe_workflow_id_dir(workflows_dir, workflow_id)
    workflow_file = workflow_dir / "workflow.yml"

    # Captured before any mkdir/download writes so every failure branch below
    # can tell a fresh install from a reinstall-over-an-existing-one,
    # mirroring _validate_and_install_local's existed-before-aware cleanup.
    existed_before = workflow_dir.is_dir()

    try:
        staged_file = _stage_workflow_file(
            workflow_dir,
            use_project_file_mode=not workflow_file.exists(),
        )
    except OSError as exc:
        console.print(
            f"[red]Error:[/red] Failed to install workflow '{safe_wf_id}' from catalog: "
            f"{_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)

    original_workflow_url = workflow_url
    downloaded_archive_format = None
    archive_content_type = None
    try:
        from specify_cli.authentication.http import open_url as _open_url
        from specify_cli.authentication.http import github_provider_hosts as _github_provider_hosts
        from specify_cli.authentication.github_http import (
            resolve_github_release_asset_api_url as _resolve_gh_asset,
        )

        _wf_cat_extra_headers = None
        _resolved_workflow_url = _resolve_gh_asset(
            workflow_url,
            _open_url,
            timeout=30,
            github_hosts=_github_provider_hosts(),
            redirect_validator=_reject_insecure_download_redirect,
        )
        if _resolved_workflow_url:
            workflow_url = _resolved_workflow_url
            _wf_cat_extra_headers = {"Accept": "application/octet-stream"}

        with _open_url(
            workflow_url,
            timeout=30,
            extra_headers=_wf_cat_extra_headers,
            redirect_validator=_reject_insecure_download_redirect,
        ) as response:
            # Validate final URL after redirects
            final_url = response.geturl()
            if not is_https_or_localhost_http(final_url):
                _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
                console.print(
                    f"[red]Error:[/red] Workflow '{safe_wf_id}' redirected to non-HTTPS URL: {_escape_markup(final_url)}"
                )
                raise typer.Exit(1)
            archive_content_type = (
                response.getheader("Content-Type")
                if hasattr(response, "getheader")
                else None
            )
            downloaded_archive_format = (
                archive_format_from_name(final_url)
                or archive_format_from_name(original_workflow_url)
                or archive_format_from_content_type(archive_content_type)
            )
            # Written to the staging file, never workflow_file directly, so a
            # reinstall's prior working copy is never touched until the
            # atomic commit below runs.
            if downloaded_archive_format is not None:
                downloaded_content = read_response_limited(
                    response,
                    error_type=ValueError,
                    label=f"workflow '{workflow_id}' archive download",
                )
            elif _workflow_yaml_is_declared(final_url, archive_content_type):
                downloaded_content = _read_response_within_limit(response)
            else:
                downloaded_content = read_response_limited(
                    response,
                    error_type=ValueError,
                    label=f"workflow '{workflow_id}' download",
                )
                downloaded_archive_format = _sniff_workflow_archive_format(
                    downloaded_content
                )
                if downloaded_archive_format is None:
                    _enforce_workflow_yaml_size(downloaded_content)
            staged_file.write_bytes(downloaded_content)
    except typer.Exit:
        raise
    except Exception as exc:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(f"[red]Error:[/red] Failed to install workflow '{safe_wf_id}' from catalog: {_escape_markup(str(exc))}")
        raise typer.Exit(1)

    try:
        verify_archive_sha256(
            downloaded_content, info.get("sha256"), workflow_id, ValueError
        )
    except ValueError as exc:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
        raise typer.Exit(1)

    if downloaded_archive_format is not None:
        try:
            import tempfile
            from io import BytesIO

            with tempfile.TemporaryDirectory(
                prefix="speckit-workflow-archive-"
            ) as extract_dir:
                extracted_root = Path(extract_dir)
                safe_extract_archive(
                    staged_file.path,
                    extracted_root,
                    archive_file=BytesIO(downloaded_content),
                    source_name=original_workflow_url,
                    content_type=archive_content_type,
                )
                package_root = _workflow_package_root(extracted_root)
                _safe_discard_staged_workflow_file(
                    staged_file,
                    workflow_dir,
                    existed_before,
                )
                _install_workflow_package(
                    project_root,
                    workflows_dir,
                    package_root,
                    workflow_url,
                    expected_id=workflow_id,
                    expected_version=expected_version,
                    expected_requires=(
                        info.get("requires") if requested_version is not None else None
                    ),
                    exact_version=requested_version is not None,
                    expected_installed_version=expected_installed_version,
                    catalog_info={**info, "url": workflow_url},
                )
        except typer.Exit:
            raise
        except (OSError, ValueError) as exc:
            _safe_discard_staged_workflow_file(
                staged_file,
                workflow_dir,
                existed_before,
            )
            console.print(
                f"[red]Error:[/red] Invalid workflow archive: "
                f"{_escape_markup(str(exc))}"
            )
            raise typer.Exit(1)
        return

    # Validate the downloaded workflow (still staged, not yet committed)
    # before registering.
    try:
        definition = WorkflowDefinition.from_string(
            downloaded_content.decode("utf-8")
        )
    except (UnicodeDecodeError, ValueError, yaml.YAMLError) as exc:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(f"[red]Error:[/red] Downloaded workflow is invalid: {_escape_markup(str(exc))}")
        raise typer.Exit(1)

    from .engine import validate_workflow
    errors = validate_workflow(definition)
    if errors:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print("[red]Error:[/red] Downloaded workflow validation failed:")
        for err in errors:
            console.print(f"  \u2022 {_escape_markup(str(err))}")
        raise typer.Exit(1)

    # Enforce that the workflow's internal ID matches the catalog key
    if definition.id and definition.id != workflow_id:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(
            f"[red]Error:[/red] Workflow ID in YAML ({_escape_markup(repr(definition.id))}) "
            f"does not match catalog key ({_escape_markup(repr(workflow_id))}). "
            f"The catalog entry may be misconfigured."
        )
        raise typer.Exit(1)

    # A stale or misconfigured URL can serve a different version than the
    # catalog advertised; without this check `update` would report success
    # while leaving the old version installed (or even downgrading).
    if expected_version is not None and not (
        str(definition.version) == expected_version
        if requested_version is not None
        else _workflow_versions_match(definition.version, expected_version)
    ):
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(
            f"[red]Error:[/red] Downloaded workflow version ({_escape_markup(str(definition.version))}) "
            f"does not match the catalog version ({_escape_markup(expected_version)}). "
            f"The catalog entry may be stale or misconfigured."
        )
        raise typer.Exit(1)
    if (
        requested_version is not None
        and "requires" in info
        and definition.requires != info["requires"]
    ):
        _safe_discard_staged_workflow_file(
            staged_file, workflow_dir, existed_before
        )
        console.print(
            "[red]Error:[/red] Downloaded workflow requirements do not match "
            "the selected catalog release."
        )
        raise typer.Exit(1)

    try:
        transaction = _workflow_install_transaction(project_root)
        with transaction:
            transaction_existed_before = (
                existed_before or workflow_file.exists()
            )
            transaction_registry = _open_workflow_registry(project_root)
            if expected_installed_version is not None:
                current = transaction_registry.get(workflow_id)
                if (
                    not isinstance(current, dict)
                    or current.get("source") != "catalog"
                    or not _workflow_versions_match(
                        current.get("version"), expected_installed_version
                    )
                ):
                    console.print(
                        f"[yellow]Warning:[/yellow] Workflow '{safe_wf_id}' "
                        "changed during update; rerun the command to use its "
                        "current source and version."
                    )
                    raise typer.Exit(1)
            # Commit the staged download onto workflow_file via an atomic
            # swap. A prior file is renamed aside for registry rollback.
            try:
                backup_file = _commit_workflow_file(
                    staged_file, workflow_file, transaction_existed_before
                )
            except OSError as exc:
                _safe_discard_staged_workflow_file(
                    staged_file, workflow_dir, existed_before
                )
                console.print(
                    f"[red]Error:[/red] Failed to install workflow "
                    f"'{safe_wf_id}' from catalog: {_escape_markup(str(exc))}"
                )
                raise typer.Exit(1)

            entry = {
                "name": definition.name or info.get("name", workflow_id),
                "version": definition.version or info.get("version", "0.0.0"),
                "description": definition.description
                or info.get("description", ""),
                "source": "catalog",
                "catalog_name": info.get("_catalog_name", ""),
                "url": workflow_url,
            }
            # Preserve a prior disabled state across updates/reinstalls.
            existing = transaction_registry.get(workflow_id)
            if isinstance(existing, dict) and not existing.get(
                "enabled", True
            ):
                entry["enabled"] = False
            try:
                transaction_registry.add(workflow_id, entry)
            except (OSError, TypeError, ValueError) as exc:
                _safe_rollback_committed_workflow_file(
                    workflow_file,
                    workflow_dir,
                    transaction_existed_before,
                    backup_file,
                )
                console.print(
                    f"[red]Error:[/red] Failed to update workflow registry for "
                    f"'{_escape_markup(workflow_id)}': "
                    f"{_escape_markup(str(exc))}"
                )
                raise typer.Exit(1)
            # Registry update succeeded while the transaction lock is held.
            _discard_committed_backup_file(backup_file)
    except typer.Exit:
        _safe_discard_staged_workflow_file(
            staged_file, workflow_dir, existed_before
        )
        raise
    except OSError as exc:
        _safe_discard_staged_workflow_file(staged_file, workflow_dir, existed_before)
        console.print(
            f"[red]Error:[/red] Failed to lock workflow install "
            f"'{safe_wf_id}': "
            f"{_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)
    console.print(
        f"[green]✓[/green] Workflow '{_escape_markup(str(info.get('name', workflow_id)))}' "
        "installed from catalog"
    )


def _set_workflow_enabled(workflow_id: str, enabled: bool) -> None:
    """Update enabled state from a fresh registry snapshot while locked."""
    project_root = _require_specify_project()
    safe_id = _escape_markup(workflow_id)
    try:
        with _workflow_install_transaction(project_root):
            registry = _open_workflow_registry(project_root)
            metadata = registry.get(workflow_id)
            if metadata is None:
                console.print(
                    f"[red]Error:[/red] Workflow '{safe_id}' is not installed"
                )
                raise typer.Exit(1)
            if not isinstance(metadata, dict):
                console.print(
                    f"[red]Error:[/red] Registry entry for '{safe_id}' "
                    "is corrupted"
                )
                raise typer.Exit(1)
            current = bool(metadata.get("enabled", True))
            state = "enabled" if enabled else "disabled"
            if current is enabled:
                console.print(
                    f"[yellow]Workflow '{safe_id}' is already {state}[/yellow]"
                )
                raise typer.Exit(0)
            try:
                registry.add(workflow_id, {**metadata, "enabled": enabled})
            except OSError as exc:
                console.print(
                    f"[red]Error:[/red] Failed to update workflow registry "
                    f"for '{safe_id}': {_escape_markup(str(exc))}"
                )
                raise typer.Exit(1)
    except OSError as exc:
        console.print(
            f"[red]Error:[/red] Failed to lock workflow registry for "
            f"'{safe_id}': {_escape_markup(str(exc))}"
        )
        raise typer.Exit(1)
    state = "enabled" if enabled else "disabled"
    console.print(f"[green]✓[/green] Workflow '{safe_id}' {state}")


# Compatibility forwarders for established public and direct-call paths.
def workflow_add(*args, **kwargs):
    from .command_add import workflow_add as command

    return command(*args, **kwargs)


def workflow_remove(*args, **kwargs):
    from .command_remove import workflow_remove as command

    return command(*args, **kwargs)


def workflow_status(*args, **kwargs):
    from .command_status import workflow_status as command

    return command(*args, **kwargs)


def workflow_enable(*args, **kwargs):
    from .command_enable import workflow_enable as command

    return command(*args, **kwargs)


def workflow_disable(*args, **kwargs):
    from .command_disable import workflow_disable as command

    return command(*args, **kwargs)


def workflow_step_add(*args, **kwargs):
    from .step.command_add import workflow_step_add as command

    return command(*args, **kwargs)


def workflow_step_remove(*args, **kwargs):
    from .step.command_remove import workflow_step_remove as command

    return command(*args, **kwargs)


def register(app: typer.Typer) -> None:
    """Attach the workflow command group to the root Typer app."""
    from .catalog import register as register_catalog
    from .function import register as register_function
    from .overlay import register as register_overlay
    from .step import register as register_step

    register_catalog(workflow_app)
    register_step(workflow_app)
    register_function(workflow_app)
    register_overlay(workflow_app)

    # isort: off
    from . import command_run  # noqa: F401 -- registers handler
    from . import command_resume  # noqa: F401 -- registers handler
    from . import command_status  # noqa: F401 -- registers handler
    from . import command_definition  # noqa: F401 -- registers handler
    from . import command_list  # noqa: F401 -- registers handler
    from . import command_add  # noqa: F401 -- registers handler
    from . import command_remove  # noqa: F401 -- registers handler
    from . import command_update  # noqa: F401 -- registers handler
    from . import command_enable  # noqa: F401 -- registers handler
    from . import command_disable  # noqa: F401 -- registers handler
    from . import command_search  # noqa: F401 -- registers handler
    from . import command_info  # noqa: F401 -- registers handler
    from . import command_resolve  # noqa: F401 -- registers handler
    # isort: on

    app.add_typer(workflow_app, name="workflow")


===== ARQUIVO: src/specify_cli/workflows/_execution.py =====
"""A persisted execution tree, traversed identically on first execution and resume.

An occurrence owns its result and descendants. Authored names are only aliases
in an expression context; tree positions distinguish repeated executions.
"""

from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from copy import deepcopy
from dataclasses import dataclass, replace
import threading
from typing import Any

import yaml

from specify_cli.integrations._capture import cancel_captures

from .base import StepContext, StepResult, StepStatus
from .composition import (
    CallError,
    bind_inputs,
    evaluate_outputs,
    resolve_target,
    validate_runtime_call,
)
from .expressions import evaluate_condition, evaluate_expression

HALTING = {"paused", "failed", "aborted"}
EXECUTION_VERSION = 2

def unknown_step_error(kind):
    return f"Unknown step type: {kind!r}"


class CheckpointError(RuntimeError):
    """Persistence failed; reload the authoritative disk checkpoint before retrying."""


def sequence(steps: list[dict[str, Any]]) -> dict[str, Any]:
    return {
        "source": yaml.safe_dump(steps, sort_keys=False),
        "nodes": [{"phase": "ready"} for _ in steps],
    }


def occurrences(steps: list[dict[str, Any]]) -> dict[str, Any]:
    """Create occurrence storage that shares its parent's immutable source."""
    return {"nodes": [{"phase": "ready"} for _ in steps]}


def new_execution(
    steps: list[dict[str, Any]], offset: int, initial: dict[str, Any]
) -> dict[str, Any]:
    """Create the persisted root execution tree."""
    return {
        "version": EXECUTION_VERSION,
        "sequence": sequence(steps),
        "offset": max(0, offset),
        "initial": deepcopy(initial),
    }


def steps_of(seq: dict[str, Any]) -> Any:
    """Read the persisted YAML source for one execution sequence."""
    return yaml.safe_load(seq["source"])


LOOP_TYPES = frozenset({"while", "do-while"})
TRANSITIONS = {
    "begin": (frozenset({"ready", "blocked", "children", "outputs"}), frozenset()),
    "expand": (frozenset({"ready", "blocked"}), frozenset({"result", "children", "template"})),
    "bind": (frozenset({"ready", "blocked"}), frozenset({"binding", "children"})),
    "rebind": (frozenset({"children", "blocked", "outputs"}), frozenset({"binding"})),
    "iterate": (frozenset({"children"}), frozenset({"children"})),
    "outputs": (frozenset({"children", "blocked", "outputs"}), frozenset()),
    "finish": (frozenset({"ready", "blocked", "children", "outputs"}), frozenset({"result", "outcome", "error"})),
    "settle": (frozenset({"children"}), frozenset({"outcome", "error", "fan_results"})),
    "leave": (frozenset({"ready", "blocked", "children", "outputs", "done"}), frozenset()),
}


def shares_source(kind, index):
    """Whether child ``index`` reads its steps from the parent occurrence."""
    return kind in {"workflow", "fan-out"} or (kind in LOOP_TYPES and index > 0)


def child_steps(config, node, index):
    """Read a child sequence from its position in the parent occurrence."""
    kind = config.get("type")
    if not shares_source(kind, index):
        return steps_of(node["children"][index])
    if kind == "workflow":
        return yaml.safe_load(node["binding"]["definition"])["steps"]
    if kind == "fan-out":
        template = yaml.safe_load(node["template"])
        return [{"id": "item", **template}]
    return steps_of(node["children"][0])


def child_path(config, path, item):
    """Return a child's reporting path from its parent occurrence."""
    return (
        [*path, str(item)]
        if config.get("type") in {"fan-out"} | LOOP_TYPES
        else path
    )


def walk_execution(
    seq,
    path=(),
    *,
    children_first=False,
    skip_done=False,
    steps=None,
    loop_alias=None,
):
    """Yield execution occurrences with one shared path and ID rule.

    Each item is ``(config, node, path, step_id)``; ``step_id`` is the
    occurrence ID used by events, relative to the enclosing workflow scope.
    """
    steps = steps_of(seq) if steps is None else steps
    for index, (config, node) in enumerate(zip(steps, seq["nodes"])):
        if skip_done and node["phase"] == "done":
            continue
        name = config.get("id", f"step-{index}")
        here = [*path, name]
        qualified = qualified_id(name, loop_alias)
        kind = config.get("type", "command")
        if not children_first:
            yield config, node, here, qualified
        for item, child in enumerate(node.get("children", [])):
            yield from walk_execution(
                child,
                child_path(config, here, item),
                children_first=children_first,
                skip_done=skip_done,
                steps=child_steps(config, node, item),
                loop_alias=(
                    (qualified, item)
                    if kind == "fan-out"
                    else loop_alias_for(kind, qualified, item)
                ),
            )
        if children_first:
            yield config, node, here, qualified


def check_sequence(seq, steps=None, *, shared=False):
    """Walk a stored sequence, checking every occurrence and its descendants."""
    if not isinstance(seq, dict) or (shared and "source" in seq):
        raise ValueError("Invalid execution sequence")
    if shared:
        if not isinstance(steps, list):
            raise ValueError("Invalid shared execution source")
    else:
        if not isinstance(seq.get("source"), str):
            raise ValueError("Invalid execution sequence")
        steps = steps_of(seq)
    nodes = seq.get("nodes")
    if (
        not isinstance(steps, list)
        or not all(isinstance(s, dict) for s in steps)
        or not isinstance(nodes, list)
        or len(nodes) != len(steps)
    ):
        raise ValueError("Invalid execution sequence length or steps")
    for step, node in zip(steps, nodes):
        check_node(step, node)
        for index, child in enumerate(node.get("children", [])):
            if shares_source(step.get("type"), index):
                check_sequence(child, child_steps(step, node, index), shared=True)
            else:
                check_sequence(child)


def check_node(step, node, *, changed=None, new_children=()):
    """Validate one occurrence and its direct children without walking descendants.

    On a transition, unchanged YAML sources and existing child shapes were
    checked when they were created or loaded. Load checks everything.
    """
    if not isinstance(node, dict) or node.get("phase") not in {
        "ready", "children", "outputs", "blocked", "done",
    }:
        raise ValueError("Invalid execution phase")
    result = node.get("result")
    if result is not None and (
        not isinstance(result, dict)
        or result.get("status") not in {s.value for s in StepStatus}
        or not isinstance(result.get("output"), dict)
    ):
        raise ValueError("Invalid execution result")
    if node["phase"] == "done" and result is None:
        raise ValueError("Completed execution lacks a result")
    if "active" in node and type(node["active"]) is not bool:
        raise ValueError("Invalid execution activity")
    if node["phase"] == "done" and node.get("active"):
        raise ValueError("Completed execution is still active")
    if node.get("outcome", "completed") not in {"completed", *HALTING}:
        raise ValueError("Invalid execution outcome")
    if node["phase"] == "done" and node.get("outcome", "completed") != "completed":
        raise ValueError("Completed execution has a blocking outcome")
    if node["phase"] == "blocked" and (
        result is None or result["status"] not in {"failed", "paused"}
        or node.get("outcome") not in HALTING
    ):
        raise ValueError("Blocked execution lacks a blocking result")
    children = node.get("children", [])
    if not isinstance(children, list):
        raise ValueError("Invalid execution children")
    kind = step.get("type")
    if "fan_results" in node and (
        kind != "fan-out" or not isinstance(node["fan_results"], list)
    ):
        raise ValueError("Invalid fan-out aggregate results")
    if "template" in node and (kind != "fan-out" or not isinstance(node["template"], str)):
        raise ValueError("Invalid fan-out template")
    binding = node.get("binding")
    if binding is not None:
        if kind != "workflow" or not isinstance(binding, dict):
            raise ValueError("Invalid workflow binding")
        if changed is None or "binding" in changed:
            source = binding.get("definition")
            if not isinstance(source, str):
                raise ValueError("Invalid bound workflow definition or inputs")
            bound_definition = yaml.safe_load(source)
            if (
                not isinstance(bound_definition, dict)
                or not isinstance(bound_definition.get("workflow"), dict)
                or not isinstance(binding.get("workflow"), str)
                or not binding["workflow"]
                or bound_definition["workflow"].get("id") != binding.get("workflow")
                or not isinstance(binding.get("inputs"), dict)
                or "workflow_dir" not in binding
                or not isinstance(binding["workflow_dir"], (str, type(None)))
                or len(children) != 1
                or not isinstance(bound_definition.get("steps"), list)
            ):
                raise ValueError("Invalid bound workflow definition or inputs")
    elif kind == "workflow" and children:
        raise ValueError("Workflow children require a binding")
    if kind == "fan-out" and children and (changed is None or "template" in changed):
        source = node.get("template")
        template = yaml.safe_load(source) if isinstance(source, str) else None
        if not isinstance(template, dict):
            raise ValueError("Invalid fan-out template")
    if changed is None or new_children:
        shared_steps = None
        for index, child in enumerate(children):
            if changed is not None and not any(child is fresh for fresh in new_children):
                continue
            if shares_source(kind, index):
                if shared_steps is None:
                    shared_steps = child_steps(step, node, index)
                check_sequence_shape(child, shared_steps, shared=True)
            else:
                check_sequence_shape(child)
    handled_child_failure = (
        kind == "workflow" and step.get("continue_on_error") is True
        and node.get("outcome") == "completed" and result is not None
        and result["status"] == "failed"
    )
    if node["phase"] == "done" and not handled_child_failure:
        for child in children:
            if any(nested["phase"] != "done" for nested in child["nodes"]):
                raise ValueError("Completed execution has unfinished children")
    if node["phase"] == "outputs" and binding is None:
        raise ValueError("Output finalization requires a workflow binding")
    if node["phase"] == "children" and (
        not children or (binding is None and result is None)
    ):
        raise ValueError("Expanded execution lacks its children or result")
    if node["phase"] == "ready" and (result is not None or children or binding):
        raise ValueError("Unstarted execution already has progress")
    if kind == "fan-out" and children:
        items = (result or {}).get("output", {}).get("items")
        if not isinstance(items, list) or len(items) != len(children):
            raise ValueError("Fan-out items do not match execution children")


def check_sequence_shape(seq, steps=None, *, shared=False):
    """Check a newly attached child sequence without visiting its nodes' descendants."""
    if not isinstance(seq, dict) or (shared and "source" in seq):
        raise ValueError("Invalid execution sequence")
    if shared:
        if not isinstance(steps, list):
            raise ValueError("Invalid shared execution source")
    else:
        if not isinstance(seq.get("source"), str):
            raise ValueError("Invalid execution sequence")
        steps = steps_of(seq)
    nodes = seq.get("nodes")
    if (
        not isinstance(steps, list) or not all(isinstance(s, dict) for s in steps)
        or not isinstance(nodes, list) or len(nodes) != len(steps)
    ):
        raise ValueError("Invalid execution sequence length or steps")


def validate_execution(tree: Any, *, workflow_steps=None, current_step_index=None) -> None:
    """Validate stored structure without importing a project's custom steps."""

    try:
        if not isinstance(tree, dict) or tree.get("version") != EXECUTION_VERSION:
            raise ValueError("Unsupported execution version")
        offset = tree.get("offset", 0)
        if (
            type(offset) is not int
            or offset < 0
            or not isinstance(tree.get("initial", {}), dict)
        ):
            raise ValueError("Invalid execution offset or initial aliases")
        check_sequence(tree["sequence"])
        if workflow_steps is not None:
            if offset >= len(workflow_steps) or offset > current_step_index:
                raise ValueError("Invalid execution offset for workflow position")
            if steps_of(tree["sequence"]) != workflow_steps[offset:]:
                raise ValueError("Invalid execution state: root sequence differs from workflow snapshot")
    except (KeyError, TypeError, yaml.YAMLError, RecursionError) as exc:
        raise ValueError(f"Invalid execution state: {exc}") from exc


def active_step(tree):
    """First unfinished leaf in execution order, including nested workflow scopes.

    Returns ``(path, node, step_id)``.
    """
    for _, node, path, step_id in walk_execution(
        tree["sequence"], children_first=True, skip_done=True
    ):
        return path, node, step_id
    return None


def bound_scopes(tree):
    """Yield (path, binding, node) for every bound workflow call, in execution order."""
    for _, node, path, _ in walk_execution(tree["sequence"]):
        if binding := node.get("binding"):
            yield path, binding, node


def scope_summaries(tree, run_status="running"):
    """Report workflow boundaries without exposing private inputs or results.

    Only an unfinished scope containing the active occurrence inherits a
    terminal run status; completed scopes retain their recorded result.
    """
    summaries = []
    active = active_step(tree)
    active_path = active[0] if active is not None else ()
    for path, binding, node in bound_scopes(tree):
        output = node.get("result", {}).get("output", {})
        status = output.get("status")
        if status is None:
            status = (
                run_status
                if run_status in HALTING and active_path[:len(path)] == path
                else "running"
            )
        summaries.append(
            {
                "scope_path": path,
                "workflow_id": binding["workflow"],
                "status": status,
            }
        )
    return summaries


def child_context_for_call(parent, binding, definition):
    """Create the private context for one bound workflow call."""
    return StepContext(
        inputs=binding["inputs"],
        project_root=parent.project_root,
        run_id=parent.run_id,
        is_resume=parent.is_resume,
        inside_fan_out=parent.inside_fan_out,
        workflow_dir=binding["workflow_dir"],
        default_integration=definition.default_integration,
        default_model=definition.default_model,
        default_options=definition.default_options,
        default_reasoning_effort=definition.default_reasoning_effort,
        default_context_size=definition.default_context_size,
    )


def qualified_id(name, loop_alias=None):
    """Return the public occurrence ID of a loop-iteration or fan-out-item step."""
    if loop_alias is None:
        return name
    return f"{loop_alias[0]}:{name}:{loop_alias[1]}"


def loop_alias_for(kind, qualified, iteration):
    """Qualify direct body steps of later loop iterations (4.6)."""
    return (qualified, iteration) if kind in LOOP_TYPES and iteration else None


def result_view(node):
    """Public result, distinct from the frozen result used to execute children."""
    result = node["result"]
    if "fan_results" in node:
        return {**result, "output": {**result["output"], "results": node["fan_results"]}}
    return result


def _shutdown_workers(
    pool: ThreadPoolExecutor, pending: Any, *, interrupted: bool
) -> None:
    """Cancel *pending* fan-out futures and wait for the running workers.

    Ctrl+C raises ``KeyboardInterrupt`` in this thread only, and captured CLIs
    run in their own session or job, so a worker's capture would run on while
    the pool waits for it. After an interruption, before the wait or during
    it, the workers' captures are killed and the wait is repeated.
    """
    for future in list(pending):
        future.cancel()
    if not interrupted:
        try:
            pool.shutdown(wait=True)
            return
        except KeyboardInterrupt:
            with cancel_captures():
                pool.shutdown(wait=True)
            raise
    with cancel_captures():
        pool.shutdown(wait=True)


@dataclass(frozen=True)
class Occurrence:
    """One invocation, never stored on a shared step implementation."""

    config: dict
    node: dict
    context: StepContext
    ancestry: tuple
    path: tuple
    public: bool
    qualified: str


@dataclass(frozen=True)
class SubtreeResult:
    outcome: str
    error: str | None
    outputs: list | None = None


@dataclass(frozen=True)
class MissingImplementation:
    error: str


class Execution:
    def __init__(self, engine, state, registry, *, rebind=False):
        self.engine, self.state, self.registry = engine, state, registry
        self.rebind = rebind

    def project(self, context, name, result, *, public, qualified):
        """Apply an occurrence result to its local and public views."""
        context.steps[name] = result
        if public:
            self.state.step_results[name] = result
            if qualified != name:
                context.steps[qualified] = result
                self.state.step_results[qualified] = result

    def project_alias(self, context, name, result):
        """Project a fan-out item result into its enclosing workflow scope."""
        context.steps[name] = result

    def transition(
        self,
        operation,
        occurrence,
        changes=None,
        *,
        publish=False,
        announce=True,
    ):
        """The only writer of occurrence progress and its checkpointed views.

        Phase is the continuation point; active marks entry into that continuation.
        Own-step results and subtree outcomes deliberately remain distinct.
        Validate the candidate before changing memory or writing anything.
        """
        node = occurrence.node
        with self.state._lock:
            if self.state._checkpoint_failed:
                raise CheckpointError("A previous checkpoint failed")
            phases, fields = TRANSITIONS[operation]
            if node["phase"] not in phases:
                raise ValueError(f"Invalid {operation} transition from {node['phase']}")
            if set(changes or {}) - fields:
                raise ValueError(f"Invalid fields for {operation} transition")
            candidate = {**node, **(changes or {})}
            if operation in {"expand", "bind"}:
                candidate["phase"] = "children"
            elif operation == "outputs":
                candidate["phase"] = "outputs"
            elif operation in {"finish", "settle"}:
                candidate["phase"] = (
                    "done" if candidate["outcome"] == "completed"
                    else "blocked" if operation == "finish" else "children"
                )
            if operation == "begin":
                candidate["active"] = True
                if (
                    node["phase"] == "blocked"
                    and occurrence.config.get("type") == "workflow"
                ):
                    # A call's recorded result summarizes its previous attempt
                    # and is stale once the call is re-entered, whether or not
                    # that attempt bound it: a bound call continues at its
                    # children, an unbound call binds again from ready. A leaf
                    # step's record describes that same step (for example a
                    # pending gate's prompt) and stays until finish replaces it.
                    for key in ("result", "outcome", "error"):
                        candidate.pop(key, None)
                    candidate["phase"] = (
                        "children" if candidate.get("binding") else "ready"
                    )
            elif operation in {"finish", "settle", "leave"}:
                candidate["active"] = False
            previous = node.get("children", [])
            new_children = ()
            if "children" in (changes or {}):
                existing = {id(child) for child in previous}
                new_children = tuple(
                    child for child in candidate["children"] if id(child) not in existing
                )
            # The same node rules are checked when a checkpoint is loaded.
            check_node(occurrence.config, candidate, changed=set(changes or ()),
                       new_children=new_children)
            node.clear()
            node.update(candidate)
            if operation == "begin":
                self.state.current_step_id = occurrence.qualified
            if publish and "result" in node:
                self.project(
                    occurrence.context,
                    occurrence.config["id"],
                    result_view(node),
                    public=occurrence.public,
                    qualified=occurrence.qualified,
                )
            # Leave is memory-only and best-effort; the run-level handler
            # checkpoints the unwound tree on an exception.
            # Do not insert a second checkpoint between completion and its event.
            if operation != "leave":
                self.state.save()
        if announce:
            self.notify(operation, occurrence, publish=publish)

    def notify(self, operation, occurrence, *, publish):
        """Post-checkpoint notifications; never responsible for persistence."""
        config, node = occurrence.config, occurrence.node
        kind = config.get("type", "command")
        args = occurrence.qualified, occurrence.path, occurrence.ancestry
        if operation == "begin":
            label = kind if kind == "workflow" else config.get("command", "") or kind
            self.emit("step_started", *args, type=kind, callback_label=label)
        elif operation in {"expand", "finish"}:
            result = node["result"]
            if publish:
                self.emit("step_completed", *args, status=result["status"])
            if result["status"] == "failed":
                event = {
                    "aborted": "workflow_aborted",
                    "completed": "step_continue_on_error",
                }.get(node.get("outcome"), "step_failed")
                self.emit(event, *args, error=result.get("error"))

    def emit(
        self,
        event,
        qualified,
        path,
        ancestry,
        *,
        callback_label=None,
        **fields,
    ):
        """Emit one step event and its optional start callback."""
        entry = {"event": event, "step_id": qualified, **fields}
        if len(ancestry) > 1:
            entry.update(execution_path=list(path), workflow_id=ancestry[-1])
        self.state.append_log(entry)
        if callback_label is not None and self.engine.on_step_start is not None:
            with self.engine._callback_lock:
                self.engine.on_step_start(qualified, callback_label)

    def run(
        self,
        seq,
        context,
        ancestry,
        *,
        path=(),
        public=True,
        root=False,
        loop_alias=None,
        steps=None,
    ):
        steps = steps_of(seq) if steps is None else steps
        for index, (config, node) in enumerate(zip(steps, seq["nodes"])):
            config = {"id": f"step-{index}", **config}
            name = config["id"]
            occurrence = (*path, index)
            qualified = qualified_id(name, loop_alias)
            if root and node["phase"] != "done":
                with self.state._lock:
                    self.state.current_step_index = index + self.state.execution.get(
                        "offset", 0
                    )
            outcome = self.step(
                config,
                node,
                context,
                ancestry,
                occurrence,
                public,
                qualified,
            )
            if outcome in HALTING:
                return outcome, node.get("error")
        return "completed", None

    def run_children(self, config, node, context, ancestry, path, public, qualified):
        """Run or replay persisted child sequences in order."""
        kind = config.get("type", "command")
        for iteration, child in enumerate(node.get("children", [])):
            outcome, error = self.run(
                child,
                context,
                ancestry,
                path=(*path, iteration),
                public=public,
                loop_alias=loop_alias_for(kind, qualified, iteration),
                steps=child_steps(config, node, iteration),
            )
            if outcome in HALTING:
                return outcome, error
        return "completed", None

    def step(self, config, node, context, ancestry, path, public, qualified):
        name = config.get("id", "step-0")
        kind = config.get("type", "command")
        if node["phase"] == "done":
            self.project(
                context, name, result_view(node), public=public, qualified=qualified
            )
            if kind == "fan-out" and node.get("children"):
                self.fan_out(
                    config,
                    node,
                    context,
                    ancestry,
                    path,
                    public,
                    qualified,
                    sequential=True,
                )
            elif kind not in {"workflow", "fan-out"}:
                self.run_children(
                    config, node, context, ancestry, path, public, qualified
                )
            return "completed"
        if node.get("outcome") == "aborted":
            # Replay the result the aborted occurrence projected when it ran, so
            # its fan-out item keeps its published output (see run_item).
            if node.get("result") is not None:
                self.project(
                    context, name, result_view(node), public=public, qualified=qualified
                )
            return "aborted"

        occurrence = Occurrence(config, node, context, ancestry, path, public, qualified)
        calls = kind == "workflow"
        try:
            # Workflow calls are announced on every entry, including resumed bound calls.
            self.transition(
                "begin", occurrence,
                announce=node["phase"] in {"ready", "blocked"} or calls,
            )
            result = self.workflow(occurrence) if calls else self.execute_step(occurrence)
            return self.finish(occurrence, result)
        except BaseException:
            if node.get("active"):
                try:
                    self.transition("leave", occurrence)
                except Exception:
                    pass  # A crash-shaped active node is valid on resume.
            raise

    def execute_step(self, occurrence):
        config, node, context = occurrence.config, occurrence.node, occurrence.context
        ancestry, path = occurrence.ancestry, occurrence.path
        public, qualified = occurrence.public, occurrence.qualified
        name, kind = config["id"], config.get("type", "command")

        if node["phase"] in {"ready", "blocked"}:
            impl = self.registry.get(kind)
            if impl is None:
                # Terminal: only step_failed, no projected result.
                # The node keeps its result so resume can retry after reinstalling.
                error = unknown_step_error(kind)
                return MissingImplementation(error)
            result = impl.execute(config, context)
            expansion = {}
            if kind == "fan-out":
                # Definitions belong to the tree, never to JSON result records.
                output = dict(result.output)
                template = output.pop("step_template", {})
                expansion["template"] = yaml.safe_dump(template, sort_keys=False)
                result = replace(result, output=output)
            if result.status in {StepStatus.FAILED, StepStatus.PAUSED}:
                return result
            children = [sequence(result.next_steps)] if result.next_steps else []
            if kind == "fan-out":
                children = (
                    [occurrences([template]) for _ in result.output.get("items", [])]
                    if template
                    else []
                )
            data = self.record(config, result, context)
            if not children:
                if kind == "fan-out":
                    result.output = {**result.output, "results": []}
                return result
            self.transition(
                "expand", occurrence,
                {"result": data, "children": children, **expansion},
                publish=True,
            )
        else:
            self.project(
                context, name, result_view(node), public=public, qualified=qualified
            )

        if kind == "fan-out":
            outcome, error, outputs = self.fan_out(
                config, node, context, ancestry, path, public, qualified
            )
        else:
            outcome, error = self.run_children(
                config, node, context, ancestry, path, public, qualified
            )
            if outcome == "completed" and kind in LOOP_TYPES:
                limit = config.get("max_iterations", 10)
                if isinstance(limit, bool) or not isinstance(limit, int) or limit < 1:
                    limit = 10
                while len(node["children"]) < limit and evaluate_condition(
                    config.get("condition", False), context
                ):
                    child = occurrences(steps_of(node["children"][0]))
                    self.transition("iterate", occurrence, {"children": [*node["children"], child]})
                    outcome, error = self.run(
                        child,
                        context,
                        ancestry,
                        path=(*path, len(node["children"]) - 1),
                        public=public,
                        loop_alias=loop_alias_for(
                            kind, qualified, len(node["children"]) - 1
                        ),
                        steps=child_steps(config, node, len(node["children"]) - 1),
                    )
                    if outcome in HALTING:
                        break
        return SubtreeResult(outcome, error, outputs if kind == "fan-out" else None)

    @staticmethod
    def record(config, result, context):
        output = result.output
        data = {
            "type": config.get("type", "command"),
            "integration": output.get("integration")
            or config.get("integration")
            or context.default_integration,
            "model": output.get("model")
            or config.get("model")
            or context.default_model,
            "options": output.get("options") or config.get("options", {}),
            "input": output.get("input") or config.get("input", {}),
            "output": output,
            "status": result.status.value,
            "error": result.error,
        }
        if config.get("type") == "workflow":
            # A call result exposes neither caller defaults nor private inputs (4.3).
            data.update(integration=None, model=None, options={}, input={})
        if data["type"] == "command" and "integration_args" in output:
            data.update(
                integration_args=output["integration_args"],
                integration_options=output["integration_options"],
            )
        return data

    def finish(self, occurrence, result):
        config, context = occurrence.config, occurrence.context
        if isinstance(result, SubtreeResult):
            self.transition(
                "settle", occurrence,
                {"outcome": result.outcome, "error": result.error,
                 **({"fan_results": result.outputs} if result.outputs is not None else {})},
                publish=result.outputs is not None,
            )
            return result.outcome
        missing = isinstance(result, MissingImplementation)
        if missing:
            result = StepResult(StepStatus.FAILED, error=result.error)
        outcome = "completed"
        if result.status == StepStatus.PAUSED:
            outcome = "paused"
        elif result.status == StepStatus.FAILED:
            outcome = "aborted" if result.output.get("aborted") else "failed"
            if not missing and outcome == "failed" and config.get("continue_on_error") is True:
                outcome = "completed"
        self.transition(
            "finish", occurrence,
            {
                "result": self.record(config, result, context),
                "outcome": outcome,
                "error": result.error,
            },
            publish=not missing,
        )
        return outcome

    def workflow(self, occurrence):
        from .engine import WorkflowDefinition, workflow_dir_for

        config, node, context = occurrence.config, occurrence.node, occurrence.context
        ancestry, path = occurrence.ancestry, occurrence.path
        binding = node.get("binding")
        target = binding["workflow"] if binding else config.get("workflow")
        if binding is None:
            try:
                validate_runtime_call(config)
                target = evaluate_expression(target, context)
                definition = resolve_target(self.state.project_root, target, ancestry)
                binding = {
                    "workflow": target,
                    "definition": yaml.safe_dump(definition.data, sort_keys=False),
                    "inputs": bind_inputs(self.engine, definition, config, context),
                    "workflow_dir": workflow_dir_for(definition),
                }
                self.transition(
                    "bind", occurrence,
                    {
                        "binding": binding,
                        "children": [occurrences(definition.steps)],
                    },
                )
            except CallError as exc:
                target = target if isinstance(target, str) else repr(target)
                return StepResult(
                    StepStatus.FAILED,
                    output={"workflow": target, "status": "failed", "error": str(exc)},
                    error=str(exc),
                )
        else:
            definition = WorkflowDefinition(yaml.safe_load(binding["definition"]))
            if self.rebind:
                inputs = bind_inputs(
                    self.engine, definition, config, context, binding["inputs"]
                )
                binding = {**binding, "inputs": inputs}
                self.transition("rebind", occurrence, {"binding": binding})
        child_context = child_context_for_call(context, binding, definition)
        outcome, error = self.run(
            node["children"][0],
            child_context,
            (*ancestry, target),
            path=(*path, "workflow"),
            public=False,
            steps=child_steps(config, node, 0),
        )
        output = {"workflow": target, "status": outcome}
        if outcome == "completed":
            self.transition("outputs", occurrence)
            try:
                output.update(evaluate_outputs(definition, child_context))
            except CallError as exc:
                output.update(status="failed", error=str(exc))
                return StepResult(StepStatus.FAILED, output=output, error=str(exc))
        elif outcome == "aborted":
            output["aborted"] = True
        if error is not None:
            output["error"] = error
        status = (
            StepStatus.COMPLETED
            if outcome == "completed"
            else StepStatus.PAUSED
            if outcome == "paused"
            else StepStatus.FAILED
        )
        return StepResult(status, output=output, error=error)

    def fan_out(
        self, config, node, context, ancestry, path, public, qualified, *, sequential=False
    ):
        output = node["result"]["output"]
        items = output.get("items", [])
        try:
            workers = max(1, int(output.get("max_concurrency", 1)))
        except (TypeError, ValueError, OverflowError):
            workers = 1
        if sequential:
            workers = 1
        workers = min(workers, len(items))
        initial = deepcopy(context.steps)
        # Children always consume the frozen expansion result. Aggregate outputs
        # belong to the reporting view, never to the item execution context.
        for key in {config.get("id", "step-0"), qualified}:
            if key in initial:
                initial[key] = deepcopy(node["result"])
        halted = threading.Event()
        template_name = child_steps(config, node, 0)[0]["id"]

        def run_item(index):
            local = replace(
                context, steps=deepcopy(initial), item=items[index], inside_fan_out=True
            )
            local_name = template_name
            inherited = local.steps.get(local_name)
            child = node["children"][index]
            outcome, error = self.run(
                child,
                local,
                ancestry,
                path=(*path, "item", index),
                public=False,
                loop_alias=(qualified, index),
                steps=child_steps(config, node, index),
            )
            if outcome in HALTING:
                halted.set()
            record = child["nodes"][0].get("result")
            if record is not None:
                record = result_view(child["nodes"][0])
            # Expose only results projected by the item traversal. Missing step
            # implementations keep an internal retry record but publish nothing.
            if local.steps.get(local_name) is inherited:
                record = None
            if record is not None:
                # Projection only (E2): persisted by the next commit, rebuilt on replay.
                with self.state._lock:
                    self.project_alias(
                        context,
                        f"{qualified}:{template_name}:{index}",
                        record,
                    )
                    if public:
                        self.state.step_results[
                            f"{qualified}:{template_name}:{index}"
                        ] = record
            return outcome, error, (record or {}).get("output", {})

        results = []
        if workers <= 1:
            for index in range(len(items)):
                outcome, error, value = run_item(index)
                results.append(value)
                if outcome in HALTING:
                    return outcome, error, results
            return "completed", None, results

        def run_item_guarded(index):
            try:
                return run_item(index)
            except BaseException:
                halted.set()
                raise

        pool = ThreadPoolExecutor(max_workers=workers)
        futures = {}
        interrupted = False
        try:
            futures.update(
                (i, pool.submit(run_item_guarded, i)) for i in range(workers)
            )
            for index in range(len(items)):
                outcome, error, value = futures.pop(index).result()
                results.append(value)
                if outcome in HALTING:
                    return outcome, error, results
                following = index + workers
                if following < len(items) and not halted.is_set():
                    futures[following] = pool.submit(run_item_guarded, following)
        except KeyboardInterrupt:
            # Anywhere in submission or collection, not only in result().
            interrupted = True
            raise
        finally:
            _shutdown_workers(pool, futures.values(), interrupted=interrupted)
        return "completed", None, results


===== ARQUIVO: src/specify_cli/workflows/_mcp.py =====
"""Explicit MCP dispositions for the complete ``specify workflow`` hierarchy.

Only workflow.list has a shared operation and adapter. Unavailable records
describe the conservative union of CLI paths, not a future MCP contract.

Effect boundaries worth retaining when adapters are introduced:

* Project resolution does not load integrations by default
  (``specify_cli._require_specify_project``).
* Run/resume explicitly load integrations, custom steps and workflow functions
  before execution. Add/update also import these workflow plugins while
  validating workflow definitions.
* Catalog search/info can write project caches. Authenticated HTTP can invoke
  ``az account get-access-token`` through the configured Azure CLI provider,
  so even discovery/download paths may require execution capability.
* Catalog configuration and overlay operations are local; step installation
  copies/validates Python packages without importing them. Its HTTP source
  paths can nevertheless invoke the authentication provider.

Unavailable entries retain prospective tool names for parity checks only;
they do not expand MCP discovery or the legacy server command catalog.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from mcp.server import MCPServer

from ._operation_list import WORKFLOW_LIST_OPERATION
from .mcp_list import register as register_list

WorkflowDisposition = Literal["available", "unavailable", "excluded"]
WorkflowCapability = Literal[
    "local-read", "project-write", "execution", "self-modifying"
]
WorkflowNetworkAccess = Literal["none", "optional", "required"]


@dataclass(frozen=True)
class WorkflowToolInventory:
    """One hierarchy-owned MCP disposition for a registered workflow CLI leaf."""

    operation_id: str
    cli_path: str
    mcp_tool_name: str
    disposition_reason: str | None
    capabilities: frozenset[WorkflowCapability]
    network_access: WorkflowNetworkAccess
    contract_version: str | None = None
    disposition: WorkflowDisposition = "unavailable"


_LOCAL_READ: frozenset[WorkflowCapability] = frozenset({"local-read"})
_LOCAL_WRITE: frozenset[WorkflowCapability] = frozenset({"local-read", "project-write"})
_WRITE_AND_EXECUTION: frozenset[WorkflowCapability] = frozenset(
    {"local-read", "project-write", "execution"}
)

WORKFLOW_TOOLS = (
    WorkflowToolInventory(
        operation_id="workflow.add",
        cli_path="specify workflow add",
        mcp_tool_name="specify_workflow_add",
        disposition_reason=(
            "Source selection, custom-step loading, trust prompts and transactional "
            "installation remain CLI-owned; no shared typed add operation or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.definition",
        cli_path="specify workflow definition",
        mcp_tool_name="specify_workflow_definition",
        disposition_reason=(
            "Run-scoped root and bound-definition export, per-definition JSON "
            "budgeting and CLI error mapping stay in command_definition; no shared "
            "typed definition operation or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.disable",
        cli_path="specify workflow disable",
        mcp_tool_name="specify_workflow_disable",
        disposition_reason=(
            "The registry mutation uses _commands._set_workflow_enabled with CLI "
            "errors/output; no shared typed disable operation or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.enable",
        cli_path="specify workflow enable",
        mcp_tool_name="specify_workflow_enable",
        disposition_reason=(
            "The registry mutation uses _commands._set_workflow_enabled with CLI "
            "errors/output; no shared typed enable operation or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.info",
        cli_path="specify workflow info",
        mcp_tool_name="specify_workflow_info",
        disposition_reason=(
            "Installed-definition/catalog selection and result rendering remain in "
            "command_info; no shared typed info operation or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.list",
        cli_path="specify workflow list",
        mcp_tool_name="specify_workflow_list",
        disposition_reason=None,
        disposition="available",
        contract_version=WORKFLOW_LIST_OPERATION.contract_version,
        capabilities=WORKFLOW_LIST_OPERATION.capabilities,
        network_access=WORKFLOW_LIST_OPERATION.network_access,
    ),
    WorkflowToolInventory(
        operation_id="workflow.remove",
        cli_path="specify workflow remove",
        mcp_tool_name="specify_workflow_remove",
        disposition_reason=(
            "Staged directory removal and attempted directory recovery after registry "
            "failure remain in command_remove; no shared typed remove operation or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.resolve",
        cli_path="specify workflow resolve",
        mcp_tool_name="specify_workflow_resolve",
        disposition_reason=(
            "overlay.operations.workflow_resolve renders CLI diagnostics and returns "
            "a dictionary or None; no shared typed resolve outcome or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.resume",
        cli_path="specify workflow resume",
        mcp_tool_name="specify_workflow_resume",
        disposition_reason=(
            "Owner-root resolution, integration loading and CLI input/error mapping "
            "surround WorkflowEngine.resume; no shared typed resume contract or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.run",
        cli_path="specify workflow run",
        mcp_tool_name="specify_workflow_run",
        disposition_reason=(
            "Integration/custom-step loading, inputs and CLI error handling surround "
            "WorkflowEngine.execute; no shared typed run contract or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.search",
        cli_path="specify workflow search",
        mcp_tool_name="specify_workflow_search",
        disposition_reason=(
            "WorkflowCatalog.search supplies catalog data but command_search owns "
            "mapping/rendering; no shared typed search outcome or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.status",
        cli_path="specify workflow status",
        mcp_tool_name="specify_workflow_status",
        disposition_reason=(
            "RunState.load/list_runs results and JSON/error mapping are assembled in "
            "command_status; no shared typed status operation or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.update",
        cli_path="specify workflow update",
        mcp_tool_name="specify_workflow_update",
        disposition_reason=(
            "Custom-step loading, version selection, confirmation and installation "
            "remain CLI-owned; no shared typed update operation or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    # Catalog configuration reads/writes URLs; it does not fetch their contents.
    WorkflowToolInventory(
        operation_id="workflow.catalog.add",
        cli_path="specify workflow catalog add",
        mcp_tool_name="specify_workflow_catalog_add",
        disposition_reason=(
            "WorkflowCatalog.add_catalog mutates configuration, but its command-level "
            "request/error/outcome contract and MCP adapter are not defined."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.catalog.list",
        cli_path="specify workflow catalog list",
        mcp_tool_name="specify_workflow_catalog_list",
        disposition_reason=(
            "WorkflowCatalog.get_catalog_configs returns dictionaries rendered by the "
            "CLI; no shared typed catalog-list outcome or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.catalog.remove",
        cli_path="specify workflow catalog remove",
        mcp_tool_name="specify_workflow_catalog_remove",
        disposition_reason=(
            "WorkflowCatalog.remove_catalog owns configuration edits, but the CLI "
            "maps arguments/errors; no shared typed removal contract or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.add",
        cli_path="specify workflow overlay add",
        mcp_tool_name="specify_workflow_overlay_add",
        disposition_reason=(
            "workflow_overlay_add stages overlay files but prints CLI diagnostics and "
            "returns Path or None; no shared typed add contract or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.disable",
        cli_path="specify workflow overlay disable",
        mcp_tool_name="specify_workflow_overlay_disable",
        disposition_reason=(
            "workflow_overlay_disable uses CLI-bound overlay mutation/error helpers; "
            "no shared typed disable outcome or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.enable",
        cli_path="specify workflow overlay enable",
        mcp_tool_name="specify_workflow_overlay_enable",
        disposition_reason=(
            "workflow_overlay_enable uses CLI-bound overlay mutation/error helpers; "
            "no shared typed enable outcome or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.list",
        cli_path="specify workflow overlay list",
        mcp_tool_name="specify_workflow_overlay_list",
        disposition_reason=(
            "workflow_overlay_list prints CLI diagnostics and returns dictionaries "
            "or None; no shared typed list outcome or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.remove",
        cli_path="specify workflow overlay remove",
        mcp_tool_name="specify_workflow_overlay_remove",
        disposition_reason=(
            "workflow_overlay_remove deletes local files with CLI-bound error reporting; "
            "no shared typed remove outcome or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.overlay.set-priority",
        cli_path="specify workflow overlay set-priority",
        mcp_tool_name="specify_workflow_overlay_set_priority",
        disposition_reason=(
            "workflow_overlay_set_priority uses CLI-bound YAML mutation/error helpers; "
            "no shared typed priority-change outcome or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.function.add",
        cli_path="specify workflow function add",
        mcp_tool_name="specify_workflow_function_add",
        disposition_reason=(
            "Function package source/trust selection and executable-code installation remain "
            "CLI-owned; no typed function-add operation or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.function.list",
        cli_path="specify workflow function list",
        mcp_tool_name="specify_workflow_function_list",
        disposition_reason=(
            "Function metadata listing is currently CLI-rendered; no shared typed list "
            "operation or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.function.remove",
        cli_path="specify workflow function remove",
        mcp_tool_name="specify_workflow_function_remove",
        disposition_reason=(
            "Function package removal and registry mutation remain CLI-owned; no typed "
            "function-remove operation or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.add",
        cli_path="specify workflow step add",
        mcp_tool_name="specify_workflow_step_add",
        disposition_reason=(
            "Package validation/install helpers exist, but source/trust selection and "
            "command-level outcomes remain CLI-owned; no typed add contract or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.info",
        cli_path="specify workflow step info",
        mcp_tool_name="specify_workflow_step_info",
        disposition_reason=(
            "Builtin/installed/catalog selection and result rendering remain in "
            "command_info; no shared typed step-info outcome or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.list",
        cli_path="specify workflow step list",
        mcp_tool_name="specify_workflow_step_list",
        disposition_reason=(
            "The CLI combines STEP_REGISTRY and StepRegistry dictionaries for display; "
            "no shared typed step-list outcome or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.remove",
        cli_path="specify workflow step remove",
        mcp_tool_name="specify_workflow_step_remove",
        disposition_reason=(
            "Registry removal, direct package deletion and attempted registry restoration "
            "on deletion failure remain in command_remove; no shared typed step-remove "
            "operation or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.search",
        cli_path="specify workflow step search",
        mcp_tool_name="specify_workflow_step_search",
        disposition_reason=(
            "StepCatalog.search supplies catalog data but the CLI maps/renders it; "
            "no shared typed step-search outcome or MCP adapter."
        ),
        capabilities=_WRITE_AND_EXECUTION,
        network_access="optional",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.catalog.add",
        cli_path="specify workflow step catalog add",
        mcp_tool_name="specify_workflow_step_catalog_add",
        disposition_reason=(
            "StepCatalog.add_catalog mutates configuration, but its command-level "
            "request/error/outcome contract and MCP adapter are not defined."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.catalog.list",
        cli_path="specify workflow step catalog list",
        mcp_tool_name="specify_workflow_step_catalog_list",
        disposition_reason=(
            "StepCatalog.get_catalog_configs returns dictionaries rendered by the CLI; "
            "no shared typed step-catalog-list outcome or MCP adapter."
        ),
        capabilities=_LOCAL_READ,
        network_access="none",
    ),
    WorkflowToolInventory(
        operation_id="workflow.step.catalog.remove",
        cli_path="specify workflow step catalog remove",
        mcp_tool_name="specify_workflow_step_catalog_remove",
        disposition_reason=(
            "StepCatalog.remove_catalog edits configuration, but the CLI maps "
            "arguments/errors; no shared typed removal contract or MCP adapter."
        ),
        capabilities=_LOCAL_WRITE,
        network_access="none",
    ),
)


def register(server: MCPServer, *, launch_directory: Path) -> None:
    """Register only the workflow list operation from its owning hierarchy."""
    record = next(
        item for item in WORKFLOW_TOOLS if item.operation_id == "workflow.list"
    )
    if record.disposition == "available":
        register_list(
            server, launch_directory=launch_directory, tool_name=record.mcp_tool_name
        )


===== ARQUIVO: src/specify_cli/workflows/_operation_list.py =====
"""Shared, read-only application operation for installed workflow listing."""

from __future__ import annotations

from dataclasses import dataclass
from contextlib import ExitStack
from itertools import islice
from pathlib import Path
import stat
from typing import Literal

from .._file_policy import ProjectPolicyError, project_files
from ._storage import WorkflowStorageError, validate_workflow_storage
from .catalog import WorkflowRegistry

WORKFLOW_LIST_MAX_LIMIT = 1000


@dataclass(frozen=True)
class WorkflowListRequest:
    project_directory: Path
    # CLI retains its complete listing. MCP supplies an explicit bounded limit.
    limit: int | None = None


@dataclass(frozen=True)
class WorkflowListEntry:
    id: str
    name: str
    version: str
    description: str | None
    enabled: bool
    kind: Literal["workflow"] = "workflow"


@dataclass(frozen=True)
class WorkflowListWarning:
    workflow_id: str
    message: str
    code: Literal["invalid_registry_entry"] = "invalid_registry_entry"
    kind: Literal["warning"] = "warning"


@dataclass(frozen=True)
class WorkflowListResult:
    # Warnings stay in registry order, including an all-invalid registry.
    items: tuple[WorkflowListEntry | WorkflowListWarning, ...]
    truncated: bool = False


class WorkflowListError(Exception):
    """Expected operation failure; adapters own presentation and sanitization."""

    def __init__(self, code: str, message: str) -> None:
        self.code = code
        self.details: dict[str, str] = {}
        self.retryable = False
        super().__init__(message)


@dataclass(frozen=True)
class WorkflowListOperationDescriptor:
    operation_id: Literal["workflow.list"]
    contract_version: Literal["1"]
    request_type: type[WorkflowListRequest]
    result_type: type[WorkflowListResult]
    warning_types: tuple[type[WorkflowListWarning], ...]
    error_types: tuple[type[WorkflowListError], ...]
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


WORKFLOW_LIST_OPERATION = WorkflowListOperationDescriptor(
    operation_id="workflow.list",
    contract_version="1",
    request_type=WorkflowListRequest,
    result_type=WorkflowListResult,
    warning_types=(WorkflowListWarning,),
    error_types=(WorkflowListError,),
    capabilities=frozenset({"local-read"}),
    network_access="none",
)


def list_workflows(request: WorkflowListRequest) -> WorkflowListResult:
    """Read the registry without importing custom steps or repairing its contents."""
    root = request.project_directory
    if not isinstance(root, Path) or not root.is_absolute():
        raise WorkflowListError(
            "invalid_project_directory", "project_directory must be an absolute path"
        )
    limit = request.limit
    if limit is not None and (
        type(limit) is not int or not 1 <= limit <= WORKFLOW_LIST_MAX_LIMIT
    ):
        raise WorkflowListError(
            "invalid_limit", f"limit must be between 1 and {WORKFLOW_LIST_MAX_LIMIT}"
        )
    with ExitStack() as owners:
        try:
            # Unlike is_dir(), stat() preserves permission errors on Python 3.14.
            try:
                root_is_directory = stat.S_ISDIR(root.stat().st_mode)
            except (FileNotFoundError, NotADirectoryError, ValueError):
                root_is_directory = False
            if not root_is_directory:
                raise WorkflowListError(
                    "not_a_spec_kit_project",
                    "Not a Spec Kit project (no .specify/ directory)",
                )
            files = owners.enter_context(project_files(root))
            if not (root / ".specify").is_dir():
                raise WorkflowListError(
                    "not_a_spec_kit_project",
                    "Not a Spec Kit project (no .specify/ directory)",
                )
            validate_workflow_storage(root)
        except (ProjectPolicyError, WorkflowStorageError, OSError) as exc:
            raise WorkflowListError("unsafe_workflow_storage", str(exc)) from exc

        try:
            installed = WorkflowRegistry(root, read_files=files).list()
        except OSError as exc:
            raise WorkflowListError(
                "workflow_registry_read_failed", f"Failed to read workflow registry: {exc}"
            ) from exc

    items: list[WorkflowListEntry | WorkflowListWarning] = []
    selected = installed.items() if limit is None else islice(installed.items(), limit)
    for workflow_id, metadata in selected:
        if not isinstance(metadata, dict):
            items.append(
                WorkflowListWarning(
                    workflow_id=workflow_id,
                    message=f"Skipping corrupted registry entry '{workflow_id}'.",
                )
            )
            continue
        description = metadata.get("description", "")
        items.append(
            WorkflowListEntry(
                id=workflow_id,
                name=str(metadata.get("name", workflow_id)),
                version=str(metadata.get("version", "?")),
                description=str(description) if description else None,
                enabled=bool(metadata.get("enabled", True)),
            )
        )
    return WorkflowListResult(
        items=tuple(items), truncated=limit is not None and len(installed) > limit
    )


===== ARQUIVO: src/specify_cli/workflows/_package_install.py =====
"""Shared install mechanics for project-installed workflow packages.

Step packages and function packages are both directories of executable Python
plus a manifest, installed under ``.specify/workflows/<kind>s/<id>/`` and
recorded in a registry. This module owns what is identical for both: path and
symlink safety, package-tree walking and copying, the staged install flow, the
project lock, and replacement/rollback.

What differs per package kind is described by three small value objects:

* :class:`PackageSpec` -- static identity (naming, error type, size limits).
* :class:`PackageRules` -- the kind's semantics (where it lives, how a manifest
  is validated, which collisions are rejected, what registry entry is stored).
* :class:`StagingOps` -- the filesystem mechanics; :meth:`StagingOps.standard`
  supplies the shared implementations and callers override single members only
  when they must (the step installer does so to keep its established patch
  points).

:func:`install_package` combines them with an :class:`InstallRequest`. The module
is CLI-independent: it never prints and never raises ``typer.Exit``; failures
use ``spec.error``.
"""

from __future__ import annotations

import contextlib
import functools
import os
import shutil
import stat
import sys
import tempfile
import warnings
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import Any, ContextManager

# Files/dirs never inspected, copied into, or counted as part of an installed
# package; excluded directories are pruned without being entered. Mirrors
# ``bundles/packager.py`` ``EXCLUDE_NAMES``.
EXCLUDE_NAMES: frozenset[str] = frozenset({".git", "__pycache__", ".DS_Store"})

_COPY_CHUNK_BYTES = 64 * 1024


# ---------------------------------------------------------------------------
# Value objects
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class PackageLimits:
    """Ceilings applied uniformly to catalog, local, and archive sources."""

    max_files: int
    max_bytes: int
    max_depth: int


@dataclass(frozen=True)
class PackageSpec:
    """Static identity of a package kind.

    ``noun`` is the capitalized kind name (``"Step"``, ``"Function"``) used to
    build user-facing messages; ``kind_label`` names an installed item
    (``"Step type"``, ``"Function package"``). Directory, lock and staging
    names are derived from ``noun`` so they cannot drift apart.
    """

    noun: str
    kind_label: str
    error: type[Exception]
    limits: PackageLimits
    registry_errors: tuple[type[Exception], ...] = (OSError, TypeError, ValueError)
    excludes: frozenset[str] = EXCLUDE_NAMES

    @property
    def lower(self) -> str:
        return self.noun.lower()

    @property
    def directory(self) -> str:
        return f"{self.lower}s"

    @property
    def remove_command(self) -> str:
        return f"specify workflow {self.lower} remove"

    @property
    def work_prefix(self) -> str:
        return f".speckit-{self.lower}-install-"

    @property
    def lock_name(self) -> str:
        return f".{self.lower}-install.lock"


@dataclass(frozen=True)
class PackageLocation:
    """Where a package is installed: the kind's base directory and its slot."""

    base_dir: Path
    destination: Path


@dataclass(frozen=True)
class InstallRequest:
    """What is being installed."""

    project_root: Path
    package_id: str
    package_dir: Path
    force: bool = False


@dataclass(frozen=True)
class PackageRules:
    """Package-kind semantics supplied to :func:`install_package`.

    ``check_destination`` rejects by id and destination state (built-ins,
    duplicates); ``check_contents`` rejects by manifest content (for example
    claimed names) and is optional.
    """

    locate: Callable[[Path, str], PackageLocation]
    open_registry: Callable[[Path], Any]
    check_destination: Callable[..., None]  # (registry, id, location, *, force)
    validate: Callable[[Path, str], Any]  # (package_dir, id) -> parsed manifest
    build_entry: Callable[[Any], dict[str, Any]]  # parsed manifest -> registry entry
    check_contents: Callable[..., None] | None = None  # (registry, id, manifest, *, force)


@dataclass(frozen=True)
class StagingOps:
    """Filesystem mechanics of an install."""

    copy: Callable[[Path, Path], None]
    publish: Callable[..., None]  # (destination, staged, registry, id, entry, *, force)
    transaction: Callable[[Path], ContextManager[None]]

    @classmethod
    def standard(cls, spec: PackageSpec) -> StagingOps:
        return cls(
            copy=functools.partial(copy_package_tree, spec=spec),
            publish=functools.partial(replace_install, spec=spec),
            transaction=functools.partial(install_transaction, spec=spec),
        )


@dataclass(frozen=True)
class RemoveRequest:
    """What is being removed."""

    project_root: Path
    package_id: str


@dataclass(frozen=True)
class RemoveHooks:
    """Package-kind steps of a removal; ``transaction`` defaults to the shared lock."""

    open_registry: Callable[[Path], Any]
    transaction: Callable[[Path], ContextManager[None]] | None = None


@dataclass(frozen=True)
class RemovalOutcome:
    """Result of a removal; ``orphaned`` means the directory had no registry entry."""

    destination: Path
    orphaned: bool


# ---------------------------------------------------------------------------
# Lock, directories and destination safety
# ---------------------------------------------------------------------------


@contextlib.contextmanager
def install_transaction(project_root: Path, spec: PackageSpec) -> Iterator[None]:
    """Serialize package directory and registry mutations (install and remove)."""
    from ..shared_infra import _exclusive_project_lock

    # Only acquisition failures are reported as lock errors; exceptions raised
    # by the caller's critical section propagate unchanged. The message is
    # operation-neutral because both install and remove share this lock; callers
    # that add their own context should report ``exc.__cause__`` instead.
    with contextlib.ExitStack() as stack:
        try:
            stack.enter_context(
                _exclusive_project_lock(
                    Path(project_root), spec.lock_name, context=spec.lower
                )
            )
        except OSError as exc:
            raise spec.error(f"Failed to acquire the {spec.lower} lock: {exc}") from exc
        yield


def resolve_base_dir(project_root: Path, spec: PackageSpec) -> Path:
    """Resolve ``.specify/workflows/<kind>s`` refusing symlinked parent dirs."""
    project_root = Path(project_root)
    project_root_resolved = project_root.resolve()
    base_unresolved = project_root / ".specify" / "workflows" / spec.directory

    current = project_root
    for part in (".specify", "workflows", spec.directory):
        current = current / part
        if current.is_symlink():
            raise spec.error(
                f"Refusing to use symlinked {spec.lower} directory '{current}'"
            )
        if current.exists() and not current.is_dir():
            raise spec.error(
                f"{spec.noun} directory path is not a directory: '{current}'"
            )

    base_dir = base_unresolved.resolve()
    try:
        base_dir.relative_to(project_root_resolved)
    except ValueError:
        raise spec.error(
            f"{spec.noun} directory escapes project root: '{base_dir}'"
        ) from None
    return base_dir


def resolve_destination(base_dir: Path, package_id: str, spec: PackageSpec) -> Path:
    """Return the canonical destination directory for ``package_id``."""
    destination = base_dir / package_id
    try:
        rel_parts = destination.relative_to(base_dir).parts
    except ValueError:
        raise spec.error(f"Invalid {spec.lower} id '{package_id}'") from None
    if rel_parts != (package_id,):
        raise spec.error(f"Invalid {spec.lower} id '{package_id}'")
    return destination


def reject_unsafe_destination(destination: Path, spec: PackageSpec) -> None:
    """Refuse a symlink (including dangling) or non-directory destination."""
    if destination.is_symlink():
        raise spec.error(
            f"Refusing to install {spec.lower} through a symlinked path: "
            f"'{destination}'"
        )
    if destination.exists() and not destination.is_dir():
        raise spec.error(
            f"{spec.noun} install path exists but is not a directory: '{destination}'"
        )


def reject_source_overlap(package_dir: Path, destination: Path, spec: PackageSpec) -> None:
    """Reject a source that resolves to (or contains) the install destination.

    A ``--force`` replacement would otherwise delete the source before it can
    be copied.
    """
    try:
        source_resolved = package_dir.resolve()
        dest_resolved = destination.resolve()
    except OSError as exc:
        raise spec.error(
            f"Failed to resolve {spec.lower} package path: {exc}"
        ) from exc
    if source_resolved == dest_resolved or dest_resolved.is_relative_to(
        source_resolved
    ):
        raise spec.error(
            f"{spec.noun} package source resolves to the install destination: "
            f"'{package_dir}'"
        )


# ---------------------------------------------------------------------------
# Package shape + safety validation
# ---------------------------------------------------------------------------


def entry_limit_error(spec: PackageSpec) -> Exception:
    return spec.error(
        f"{spec.noun} package contains too many entries, exceeding the "
        f"{spec.limits.max_files}-entry limit (files and directories combined)"
    )


def scan_retained_entries(
    directory: Path, budget: int, spec: PackageSpec
) -> list[os.DirEntry]:
    """Return *directory*'s retained children, sorted by name.

    Streams the listing and drops ``EXCLUDE_NAMES`` without inspecting them.
    Raises the entry-limit error as soon as more than *budget* retained
    entries are seen, so an oversized directory is never fully materialized
    or sorted. ``OSError`` propagates to the caller.
    """
    entries: list[os.DirEntry] = []
    with os.scandir(directory) as iterator:
        for entry in iterator:
            if entry.name in spec.excludes:
                continue
            if len(entries) >= budget:
                raise entry_limit_error(spec)
            entries.append(entry)
    entries.sort(key=lambda entry: entry.name)
    return entries


def walk_package_tree(package_dir: Path, spec: PackageSpec):
    """Yield ``(path, is_dir)`` for every retained descendant of *package_dir*.

    Excluded names are pruned without being entered or inspected, matching
    ``bundles/packager.py``; their contents are never staged, so they are not
    part of the package. Every retained entry discovered counts against the
    entry limit before its directory listing is sorted, which bounds traversal
    work by the entry ceiling. Never follows a symlink. Raises ``spec.error`` on
    any symlink, object that is neither a regular file nor a directory,
    nesting deeper than the depth limit, or too many entries. Iterative so deep
    trees cannot exhaust the Python recursion limit.
    """
    limits = spec.limits
    discovered = 0

    def _children(current: Path, depth: int):
        nonlocal discovered
        try:
            entries = scan_retained_entries(
                current, limits.max_files - discovered, spec
            )
        except OSError as exc:
            raise spec.error(
                f"Failed to read {spec.lower} package directory '{current}': {exc}"
            ) from exc
        discovered += len(entries)
        return [(entry, depth) for entry in reversed(entries)]

    stack = _children(package_dir, 1)
    while stack:
        entry, depth = stack.pop()
        try:
            mode = entry.stat(follow_symlinks=False).st_mode
        except OSError as exc:
            raise spec.error(
                f"Failed to inspect {spec.lower} package entry '{entry.path}': {exc}"
            ) from exc
        path = Path(entry.path)
        if stat.S_ISLNK(mode):
            raise spec.error(f"{spec.noun} package contains symlink: {path}")
        if stat.S_ISDIR(mode):
            if depth > limits.max_depth:
                raise spec.error(
                    f"{spec.noun} package exceeds the {limits.max_depth}-level "
                    "directory depth limit"
                )
            yield path, True
            stack.extend(_children(path, depth + 1))
        elif stat.S_ISREG(mode):
            yield path, False
        else:
            raise spec.error(f"{spec.noun} package contains unsupported file: {path}")


def check_package_shape(
    package_dir: Path, spec: PackageSpec, required_files: tuple[str, ...]
) -> None:
    """Validate a materialized package directory's shape, symlinks and limits.

    Raises ``spec.error`` on any shape, symlink, limit or path violation. Never
    imports or executes package code; manifest content is the caller's concern.
    """
    package_dir = Path(package_dir)

    if package_dir.is_symlink():
        raise spec.error(
            f"Refusing to install from a symlinked package directory: '{package_dir}'"
        )
    if not package_dir.is_dir():
        raise spec.error(f"{spec.noun} package directory not found: '{package_dir}'")

    for required in required_files:
        required_path = package_dir / required
        if required_path.is_symlink():
            raise spec.error(
                f"{spec.noun} package '{required}' must be a regular file, not a symlink"
            )
        if not required_path.is_file():
            raise spec.error(
                f"{spec.noun} package is missing required file '{required}' at its root"
            )

    # The walk enforces the entry ceiling itself; only bytes are summed here.
    retained_bytes = 0
    for path, is_dir in walk_package_tree(package_dir, spec):
        if is_dir:
            continue
        try:
            retained_bytes += path.lstat().st_size
        except OSError as exc:
            raise spec.error(
                f"Failed to inspect {spec.lower} package file '{path}': {exc}"
            ) from exc
        if retained_bytes > spec.limits.max_bytes:
            raise spec.error(
                f"{spec.noun} package exceeds the {spec.limits.max_bytes}-byte total "
                "size limit"
            )


def resolve_package_root(
    extracted_root: Path, spec: PackageSpec, manifest_name: str
) -> Path:
    """Resolve a root-level or single-nested package directory."""
    extracted_root = Path(extracted_root)
    root_manifest = extracted_root / manifest_name
    if root_manifest.is_file() and not root_manifest.is_symlink():
        return extracted_root
    try:
        entries = list(extracted_root.iterdir())
    except OSError as exc:
        raise spec.error(f"Failed to inspect archive contents: {exc}") from exc
    if len(entries) == 1:
        candidate = entries[0]
        candidate_manifest = candidate / manifest_name
        if (
            candidate.is_dir()
            and not candidate.is_symlink()
            and candidate_manifest.is_file()
            and not candidate_manifest.is_symlink()
        ):
            return candidate
    raise spec.error(
        f"archive must contain {manifest_name} at its root or in exactly one "
        "top-level directory"
    )


# ---------------------------------------------------------------------------
# Collision / duplicate preflight
# ---------------------------------------------------------------------------


def check_duplicate(
    registry: Any,
    package_id: str,
    destination: Path,
    *,
    force: bool,
    spec: PackageSpec,
) -> None:
    """Reject case-insensitive aliases and, without ``force``, existing installs."""
    folded_id = package_id.casefold()
    try:
        registered_ids = registry.list()
    except (AttributeError, TypeError):
        registered_ids = ()
    for registered_id in registered_ids:
        if (
            isinstance(registered_id, str)
            and registered_id != package_id
            and registered_id.casefold() == folded_id
        ):
            raise spec.error(
                f"{spec.noun} ID '{package_id}' collides case-insensitively with "
                f"registered {spec.lower} ID '{registered_id}'; use the exact "
                "registered ID with --force"
            )

    try:
        destination_exists = destination.exists()
        for existing_path in destination.parent.iterdir():
            existing_name = existing_path.name
            if existing_name == package_id:
                continue
            aliases_destination = (
                destination_exists and existing_path.samefile(destination)
            )
            if existing_name.casefold() != folded_id and not aliases_destination:
                continue
            raise spec.error(
                f"{spec.noun} ID '{package_id}' collides case-insensitively or "
                f"resolves to the same filesystem path as existing {spec.lower} "
                f"directory '{existing_name}'"
            )
    except FileNotFoundError:
        pass
    except OSError as exc:
        raise spec.error(
            f"Failed to inspect existing {spec.lower} directories: {exc}"
        ) from exc

    if force:
        return
    if registry.is_installed(package_id):
        raise spec.error(
            f"{spec.kind_label} '{package_id}' is already installed. Remove it "
            f"first with: {spec.remove_command} {package_id}"
        )
    if destination.exists():
        raise spec.error(
            f"{spec.noun} directory already exists at '{destination}'. Remove it "
            f"manually or use: {spec.remove_command} {package_id}"
        )


# ---------------------------------------------------------------------------
# Staging + commit
# ---------------------------------------------------------------------------


def copy_package_tree(
    source_dir: Path,
    target_dir: Path,
    spec: PackageSpec,
    *,
    copy_file: Callable[[str, Path, int, int], int] | None = None,
) -> None:
    """Copy *source_dir* into *target_dir*, skipping excludes.

    Refuses to follow a symlink encountered mid-copy so a source swapped after
    validation cannot smuggle external content into the staged package, and
    re-enforces the depth, entry, and byte budgets. Entries count against the
    entry budget as each listing is streamed, before it is sorted, so an
    oversized source directory is rejected without being fully read. Iterative
    so a deep tree cannot exhaust the Python recursion limit.

    ``copy_file(source, target, expected_mode, remaining_bytes)`` copies one
    inspected regular file and returns the bytes written.
    """
    limits = spec.limits
    if copy_file is None:
        copy_file = functools.partial(copy_regular_file, spec=spec)

    remaining_bytes = limits.max_bytes
    discovered_entries = 0
    pending = [(source_dir, target_dir, 0)]
    while pending:
        current, destination, depth = pending.pop()
        if depth > limits.max_depth:
            raise spec.error(
                f"{spec.noun} package exceeds the {limits.max_depth}-level "
                "directory depth limit"
            )
        try:
            destination.mkdir(parents=True, exist_ok=True)
        except OSError as exc:
            raise spec.error(f"Failed to stage {spec.lower} package: {exc}") from exc
        try:
            entries = scan_retained_entries(
                current, limits.max_files - discovered_entries, spec
            )
        except OSError as exc:
            raise spec.error(f"Failed to stage {spec.lower} package: {exc}") from exc
        discovered_entries += len(entries)
        for entry in entries:
            try:
                mode = entry.stat(follow_symlinks=False).st_mode
            except OSError as exc:
                raise spec.error(
                    f"Failed to stage {spec.lower} package: {exc}"
                ) from exc
            target = destination / entry.name
            if stat.S_ISLNK(mode):
                raise spec.error(f"{spec.noun} package contains symlink: {entry.path}")
            if not (stat.S_ISDIR(mode) or stat.S_ISREG(mode)):
                raise spec.error(
                    f"{spec.noun} package contains unsupported file: {entry.path}"
                )
            if stat.S_ISDIR(mode):
                pending.append((Path(entry.path), target, depth + 1))
            else:
                remaining_bytes -= copy_file(entry.path, target, mode, remaining_bytes)


def copy_regular_file(
    source: str,
    target: Path,
    expected_mode: int,
    remaining_bytes: int,
    spec: PackageSpec,
) -> int:
    """Copy an inspected regular file within the remaining package byte budget."""
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)
    try:
        fd = os.open(source, flags)
    except OSError as exc:
        raise spec.error(f"Failed to stage {spec.lower} package: {exc}") from exc
    try:
        opened = os.fstat(fd)
        source_state = os.stat(source, follow_symlinks=False)
        if (
            not stat.S_ISREG(opened.st_mode)
            or not stat.S_ISREG(source_state.st_mode)
            or opened.st_dev != source_state.st_dev
            or opened.st_ino != source_state.st_ino
            or stat.S_IFMT(source_state.st_mode) != stat.S_IFMT(expected_mode)
        ):
            raise spec.error(
                f"{spec.noun} package file changed while staging: {source}"
            )
        copied_bytes = 0
        with os.fdopen(fd, "rb", closefd=False) as source_file, target.open(
            "xb"
        ) as target_file:
            while True:
                chunk = source_file.read(
                    min(_COPY_CHUNK_BYTES, remaining_bytes - copied_bytes + 1)
                )
                if not chunk:
                    break
                if copied_bytes + len(chunk) > remaining_bytes:
                    raise spec.error(
                        f"{spec.noun} package exceeds the {spec.limits.max_bytes}-byte "
                        "total size limit while staging"
                    )
                target_file.write(chunk)
                copied_bytes += len(chunk)
        return copied_bytes
    except OSError as exc:
        raise spec.error(f"Failed to stage {spec.lower} package: {exc}") from exc
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


def replace_install(
    destination: Path,
    staged_dir: Path,
    registry: Any,
    package_id: str,
    entry: dict[str, Any],
    *,
    force: bool,
    spec: PackageSpec,
) -> None:
    """Publish the staged package and record its registry entry."""
    if destination.exists():
        if not force:
            raise spec.error(
                f"{spec.noun} directory already exists at '{destination}'. Remove it "
                f"manually or use: {spec.remove_command} {package_id}"
            )
        # --force replacement: the replacement is fully staged and validated,
        # so it is safe to remove the previous installation now.
        try:
            shutil.rmtree(destination)
        except OSError as exc:
            raise spec.error(
                f"Failed to remove the existing {spec.lower} installation at "
                f"'{destination}': {exc}. Reinstall from the original source with "
                "--force."
            ) from exc
        try:
            os.replace(staged_dir, destination)
        except OSError as exc:
            raise spec.error(
                f"Failed to publish the replacement for {spec.kind_label.lower()} "
                f"'{package_id}': {exc}. The previous installation was removed; "
                "reinstall from the original source with --force."
            ) from exc
        try:
            registry.add(package_id, entry)
        except spec.registry_errors as exc:
            raise spec.error(
                f"Failed to update the {spec.lower} registry for '{package_id}': "
                f"{exc}. The package was replaced but the registry metadata was not "
                "updated; reinstall from the original source with --force."
            ) from exc
        return

    try:
        os.replace(staged_dir, destination)
    except OSError as exc:
        raise spec.error(
            f"Failed to install {spec.lower} '{package_id}': {exc}"
        ) from exc

    try:
        registry.add(package_id, entry)
    except spec.registry_errors as exc:
        # Fresh install: roll back the just-published directory so the system
        # is not left with an unregistered package on disk.
        try:
            shutil.rmtree(destination)
        except OSError as cleanup_exc:
            raise spec.error(
                f"Failed to update the {spec.lower} registry for '{package_id}': "
                f"{exc}. The unregistered package remains at '{destination}' because "
                f"rollback failed: {cleanup_exc}. Remove it manually before "
                "reinstalling."
            ) from exc
        raise spec.error(str(exc)) from exc


def install_package(
    request: InstallRequest,
    spec: PackageSpec,
    rules: PackageRules,
    ops: StagingOps | None = None,
) -> dict[str, Any]:
    """Validate, stage, and commit a package; return the persisted registry entry.

    The order is the contract: reject unsafe or conflicting targets, validate
    the source before creating any project directory, copy it into a private
    work directory, re-validate the complete staged copy (the source may have
    changed while it was copied), then take the project lock and re-run every
    conflict check against freshly read state immediately before publishing.
    """
    ops = ops or StagingOps.standard(spec)
    root, package_id, force = request.project_root, request.package_id, request.force

    package_dir = Path(request.package_dir)
    if package_dir.is_symlink():
        raise spec.error(
            f"Refusing to install from a symlinked package directory: '{package_dir}'"
        )
    if not package_dir.is_dir():
        raise spec.error(f"{spec.noun} package directory not found: '{package_dir}'")

    location = rules.locate(root, package_id)
    reject_source_overlap(package_dir, location.destination, spec)
    registry = rules.open_registry(root)
    rules.check_destination(registry, package_id, location, force=force)

    # Validate source and all caller-controlled metadata before creating any
    # project directories. The staged metadata is used for the final entry.
    manifest = rules.validate(package_dir, package_id)
    rules.build_entry(manifest)
    if rules.check_contents is not None:
        rules.check_contents(registry, package_id, manifest, force=force)

    try:
        location.base_dir.mkdir(parents=True, exist_ok=True)
        work_dir = Path(
            tempfile.mkdtemp(prefix=spec.work_prefix, dir=location.base_dir)
        )
    except OSError as exc:
        raise spec.error(f"Failed to create staging directory: {exc}") from exc

    staged_dir = work_dir / "staged"
    committed = False
    try:
        ops.copy(package_dir, staged_dir)
        staged_manifest = rules.validate(staged_dir, package_id)
        entry = rules.build_entry(staged_manifest)
        # Serialize destination and registry changes. Source downloads/copying
        # stay outside the lock, but all state that can conflict is reloaded and
        # checked again immediately before publication.
        with ops.transaction(root):
            locked = rules.locate(root, package_id)
            if locked.base_dir != location.base_dir:
                raise spec.error(
                    f"{spec.noun} directory changed while staging; reinstall from "
                    "the original source"
                )
            registry = rules.open_registry(root)
            rules.check_destination(registry, package_id, locked, force=force)
            if rules.check_contents is not None:
                rules.check_contents(registry, package_id, staged_manifest, force=force)
            ops.publish(
                locked.destination, staged_dir, registry, package_id, entry, force=force
            )
            committed = True
    finally:
        primary_error = sys.exc_info()[1]
        try:
            shutil.rmtree(work_dir)
        except OSError as cleanup_exc:
            if work_dir.exists():
                message = (
                    f"Could not remove {spec.lower} staging directory '{work_dir}': "
                    f"{cleanup_exc}"
                )
                if primary_error is not None:
                    primary_error.add_note(message)
                elif committed:
                    warnings.warn(message, UserWarning, stacklevel=2)
                else:
                    raise spec.error(message) from cleanup_exc

    return entry


def remove_package(
    request: RemoveRequest, spec: PackageSpec, hooks: RemoveHooks
) -> RemovalOutcome:
    """Remove a package directory and its registry entry under the project lock.

    The registry and directory are resolved after the lock is acquired, so a
    concurrent install cannot be lost or resurrected by a stale snapshot. The
    registry entry is removed first and restored verbatim if deleting the
    directory fails, so a later install is not blocked by an orphaned directory.
    Failures raise ``spec.error``; advisory detail that should be shown
    alongside it is attached as exception notes.
    """
    root, package_id = request.project_root, request.package_id
    transaction = hooks.transaction or functools.partial(install_transaction, spec=spec)
    with contextlib.ExitStack() as stack:
        try:
            stack.enter_context(transaction(root))
        except spec.error as exc:
            # Report the underlying acquisition error so the message is not
            # prefixed twice by the helper's own lock-failure text.
            raise spec.error(
                f"Failed to lock {spec.lower} removal '{package_id}': "
                f"{exc.__cause__ or exc}"
            ) from exc
        return remove_package_locked(request, spec, hooks)


def remove_package_locked(
    request: RemoveRequest, spec: PackageSpec, hooks: RemoveHooks
) -> RemovalOutcome:
    """The removal itself; the caller must already hold the project lock.

    Exposed for callers that run inside their own locked section (for example
    a bundle refresh that snapshots and restores around the removal).
    """
    root, package_id = request.project_root, request.package_id
    registry = hooks.open_registry(root)
    in_registry = registry.is_installed(package_id)

    base_dir = resolve_base_dir(root, spec)
    destination = (base_dir / package_id).resolve()
    # Defense-in-depth: even though the id was validated, ensure the resolved
    # directory is a single child of the base directory and not the base itself.
    try:
        rel_parts = destination.relative_to(base_dir).parts
    except ValueError:
        raise spec.error(f"Invalid {spec.lower} id '{package_id}'") from None
    if rel_parts != (package_id,):
        raise spec.error(f"Invalid {spec.lower} id '{package_id}'")

    dir_exists = destination.exists()
    if not in_registry and not dir_exists:
        raise spec.error(f"{spec.kind_label} '{package_id}' is not installed")

    def _delete_failure(exc: OSError) -> Exception:
        return spec.error(
            f"Failed to remove {spec.lower} directory {destination}: {exc}"
        )

    if not in_registry:
        # The registry was likely reset due to corruption. No registry write is
        # needed; just delete the orphaned directory.
        try:
            shutil.rmtree(destination)
        except OSError as exc:
            failure = _delete_failure(exc)
            failure.add_note(_orphan_note(package_id))
            raise failure from exc
        return RemovalOutcome(destination, orphaned=True)

    metadata = registry.get(package_id)
    try:
        registry.remove(package_id)
    except registry.ERROR as exc:
        raise spec.error(str(exc)) from exc
    if dir_exists:
        try:
            shutil.rmtree(destination)
        except OSError as exc:
            failure = _delete_failure(exc)
            try:
                if metadata is not None:
                    registry.restore(package_id, metadata)
            except Exception as restore_exc:  # noqa: BLE001
                failure.add_note(
                    f"Failed to restore registry entry for '{package_id}' after "
                    f"directory removal failure: {restore_exc}"
                )
            raise failure from exc
    return RemovalOutcome(destination, orphaned=False)


def _orphan_note(package_id: str) -> str:
    return (
        f"'{package_id}' has no registry entry (registry may have been reset). "
        "Removing the orphaned directory."
    )


def orphan_warning(package_id: str) -> str:
    """Advisory shown when a removal deleted a directory that had no registry entry."""
    return _orphan_note(package_id)


===== ARQUIVO: src/specify_cli/workflows/_package_registry.py =====
"""Persistent registry shared by installed workflow package kinds.

Step packages and function packages are recorded the same way: a JSON file
beside the installed package directories, written atomically and never through
a symlinked path. A kind subclasses :class:`PackageRegistry` and names its
file, directory, record key and error type; persistence and record mutation
(including rollback of the in-memory state when a write fails) live here once.
"""

from __future__ import annotations

import copy
import json
import os
import stat
import tempfile
from datetime import UTC, datetime
from pathlib import Path
from typing import Any, ClassVar


class PackageRegistry:
    """Registry of installed packages under ``.specify/workflows/<DIRECTORY>``."""

    REGISTRY_FILE: ClassVar[str]
    RECORDS_KEY: ClassVar[str]  # top-level key holding the id -> metadata mapping
    DIRECTORY: ClassVar[str]  # directory name under ``.specify/workflows``
    LABEL: ClassVar[str]  # lowercase kind name used in messages
    ERROR: ClassVar[type[Exception]]  # raised when the registry cannot be written
    SCHEMA_VERSION: ClassVar[str] = "1.0"

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.base_dir = project_root / ".specify" / "workflows" / self.DIRECTORY
        self.registry_path = self.base_dir / self.REGISTRY_FILE
        self.data = self._load()

    @property
    def _records(self) -> dict[str, Any]:
        return self.data[self.RECORDS_KEY]

    def _has_symlinked_parent(self) -> bool:
        """Return True if any directory under .specify/workflows/<kind> is a symlink."""
        current = self.project_root
        for part in (".specify", "workflows", self.DIRECTORY):
            current = current / part
            if current.is_symlink():
                return True
        return False

    def _load(self) -> dict[str, Any]:
        """Load registry from disk or create default."""
        default_registry: dict[str, Any] = {
            "schema_version": self.SCHEMA_VERSION,
            self.RECORDS_KEY: {},
        }
        # Defense-in-depth: refuse to read the registry if any parent directory
        # is a symlink, which could redirect the read outside the project root.
        if self._has_symlinked_parent():
            return default_registry
        # Defense-in-depth: also refuse to read a symlinked registry file,
        # which could redirect the read outside the project root.
        if self.registry_path.is_symlink():
            return default_registry
        if self.registry_path.exists():
            try:
                with open(self.registry_path, encoding="utf-8") as f:
                    data = json.load(f)
                # Validate shape: must be a dict with a dict records field
                if not isinstance(data, dict):
                    return default_registry
                if not isinstance(data.get(self.RECORDS_KEY), dict):
                    data[self.RECORDS_KEY] = {}
                return data
            except (json.JSONDecodeError, ValueError, OSError, UnicodeError):
                return default_registry
        return default_registry

    def save(self) -> None:
        """Persist registry atomically without truncating an existing file."""
        if self._has_symlinked_parent() or self.registry_path.is_symlink():
            raise self.ERROR(
                f"Refusing to write {self.LABEL} registry through a symlinked path."
            )
        fd = -1
        tmp: str | None = None
        try:
            self.base_dir.mkdir(parents=True, exist_ok=True)
            fd, tmp = tempfile.mkstemp(
                dir=str(self.registry_path.parent),
                prefix=f".{self.registry_path.name}.",
                suffix=".tmp",
            )
            # Keep the exclusive descriptor open while writing and checking the
            # path so a replaced temporary file can never be committed.
            with os.fdopen(os.dup(fd), "w", encoding="utf-8") as f:
                json.dump(self.data, f, indent=2)
                f.flush()
                os.fsync(f.fileno())
            try:
                if self.registry_path.exists():
                    existing = self.registry_path.stat(follow_symlinks=False)
                    if stat.S_ISREG(existing.st_mode) and hasattr(os, "fchmod"):
                        os.fchmod(fd, stat.S_IMODE(existing.st_mode))
                    if stat.S_ISREG(existing.st_mode) and hasattr(os, "fchown"):
                        try:
                            os.fchown(fd, existing.st_uid, existing.st_gid)
                        except PermissionError:
                            pass
            except OSError:
                # Persisting valid data is more important than preserving mode
                # or ownership metadata when that best-effort operation fails.
                pass
            staged = os.stat(tmp, follow_symlinks=False)
            opened = os.fstat(fd)
            if (
                not stat.S_ISREG(staged.st_mode)
                or staged.st_dev != opened.st_dev
                or staged.st_ino != opened.st_ino
            ):
                raise OSError(f"Staged {self.LABEL} registry changed before commit")
            os.close(fd)
            fd = -1
            os.replace(tmp, self.registry_path)
            tmp = None
        except (OSError, TypeError, ValueError) as exc:
            raise self.ERROR(
                f"Failed to write {self.LABEL} registry at {self.registry_path}: {exc}"
            ) from exc
        finally:
            if fd >= 0:
                try:
                    os.close(fd)
                except OSError:
                    pass
            if tmp is not None:
                try:
                    os.unlink(tmp)
                except OSError:
                    pass

    def add(self, package_id: str, metadata: dict[str, Any]) -> None:
        """Add or update an installed package entry."""
        records = self._records
        raw_existing = records.get(package_id)
        had_entry = package_id in records
        # Corrupted-but-parseable registries may hold non-dict entries; treat
        # them as absent rather than crashing on existing.get() (mirrors
        # WorkflowRegistry.add).
        existing = raw_existing if isinstance(raw_existing, dict) else {}
        metadata_to_store = copy.deepcopy(metadata)
        metadata_to_store["installed_at"] = existing.get(
            "installed_at", datetime.now(UTC).isoformat()
        )
        metadata_to_store["updated_at"] = datetime.now(UTC).isoformat()
        records[package_id] = metadata_to_store
        try:
            self.save()
        except (self.ERROR, TypeError, ValueError):
            if had_entry:
                records[package_id] = raw_existing
            else:
                del records[package_id]
            raise

    def remove(self, package_id: str) -> bool:
        """Remove an installed package entry. Returns True if found."""
        records = self._records
        if package_id in records:
            removed_entry = records[package_id]
            del records[package_id]
            try:
                self.save()
            except (self.ERROR, TypeError, ValueError):
                records[package_id] = removed_entry
                raise
            return True
        return False

    def restore(self, package_id: str, metadata: dict[str, Any]) -> None:
        """Put back a previously removed entry verbatim and persist it.

        Used to undo a removal whose filesystem step failed; unlike ``add`` it
        keeps the original timestamps.
        """
        self._records[package_id] = metadata
        self.save()

    def get(self, package_id: str) -> dict[str, Any] | None:
        """Get metadata for an installed package."""
        return self._records.get(package_id)

    def list(self) -> dict[str, dict[str, Any]]:
        """Return all installed packages."""
        return dict(self._records)

    def is_installed(self, package_id: str) -> bool:
        """Check if a package is installed."""
        return package_id in self._records


===== ARQUIVO: src/specify_cli/workflows/_storage.py =====
"""Transport-neutral validation of existing workflow storage boundaries."""

from pathlib import Path


class WorkflowStorageError(ValueError):
    """A workflow storage directory is symlinked or has the wrong type."""


def validate_workflow_storage(project_root: Path) -> None:
    """Check storage without creating directories or following child symlinks."""
    for suffix in (
        ".specify",
        ".specify/workflows",
        ".specify/workflows/runs",
        ".specify/workflows/overlays",
    ):
        path = project_root / suffix
        if path.is_symlink():
            raise WorkflowStorageError(f"Refusing to use symlinked {suffix} path")
        if path.exists() and not path.is_dir():
            raise WorkflowStorageError(f"{suffix} path exists but is not a directory")


===== ARQUIVO: src/specify_cli/workflows/base.py =====
"""Base classes for workflow step types.

Provides:
- ``StepBase`` — abstract base every step type must implement.
- ``StepContext`` — execution context passed to each step.
- ``StepResult`` — return value from step execution.
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from enum import Enum
from typing import Any


class StepStatus(str, Enum):
    """Status of a step execution."""

    PENDING = "pending"
    RUNNING = "running"
    COMPLETED = "completed"
    FAILED = "failed"
    SKIPPED = "skipped"
    PAUSED = "paused"


class RunStatus(str, Enum):
    """Status of a workflow run."""

    CREATED = "created"
    RUNNING = "running"
    PAUSED = "paused"
    COMPLETED = "completed"
    FAILED = "failed"
    ABORTED = "aborted"


@dataclass
class StepContext:
    """Execution context passed to each step.

    Contains everything the step needs to resolve expressions, dispatch
    commands, and record results.
    """

    #: Resolved workflow inputs (from user prompts / defaults).
    inputs: dict[str, Any] = field(default_factory=dict)

    #: Accumulated step results keyed by step ID. Each entry is the dict the
    #: engine persists per step:
    #: ``{"type": ..., "integration": ..., "model": ..., "options": ...,
    #:   "input": ..., "output": ..., "status": ...}``.
    steps: dict[str, dict[str, Any]] = field(default_factory=dict)

    #: Current fan-out item (set only inside fan-out iterations).
    item: Any = None

    #: Whether the current step is executing inside a fan-out template.
    inside_fan_out: bool = False

    #: Fan-in aggregated results (set only for fan-in steps).
    fan_in: dict[str, Any] = field(default_factory=dict)

    #: Workflow-level default integration key.
    default_integration: str | None = None

    #: Workflow-level default model.
    default_model: str | None = None

    #: Workflow-level default options.
    default_options: dict[str, Any] = field(default_factory=dict)

    #: Project root path.
    project_root: str | None = None

    #: Current run ID.
    run_id: str | None = None

    #: Whether the engine is re-executing the current step during resume.
    is_resume: bool = False

    #: Source directory of the workflow definition file.
    workflow_dir: str | None = None

    #: Workflow-level default reasoning effort.
    default_reasoning_effort: str | None = None

    #: Workflow-level default context size.
    default_context_size: str | None = None


@dataclass
class StepResult:
    """Return value from a step execution."""

    #: Step status.
    status: StepStatus = StepStatus.COMPLETED

    #: Output data (stored as ``steps.<id>.output``).
    output: dict[str, Any] = field(default_factory=dict)

    #: Nested steps to execute (for control-flow steps like if/then).
    next_steps: list[dict[str, Any]] = field(default_factory=list)

    #: Error message if step failed.
    error: str | None = None


class StepBase(ABC):
    """Abstract base class for workflow step types.

    Every step type — built-in or extension-provided — implements this
    interface and registers in ``STEP_REGISTRY``.

    Thread-safety: ``STEP_REGISTRY`` holds a single shared instance per type, so
    a concurrent ``fan-out`` (``max_concurrency > 1``) can invoke ``execute`` on
    the same instance from several threads at once. Implementations must be
    stateless / thread-safe — derive all per-run state from the ``config`` and
    ``context`` arguments and never mutate ``self`` in ``execute``. The built-in
    steps follow this rule.
    """

    #: Matches the ``type:`` value in workflow YAML.
    type_key: str = ""

    @abstractmethod
    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        """Execute the step with the given config and context.

        Parameters
        ----------
        config:
            The step configuration from workflow YAML.
        context:
            The execution context with inputs, accumulated step results, etc.

        Returns
        -------
        StepResult with status, output data, and optional nested steps.
        """

    def validate(self, config: dict[str, Any]) -> list[str]:
        """Validate step configuration and return a list of error messages.

        An empty list means the configuration is valid.
        """
        errors: list[str] = []
        if "id" not in config:
            errors.append("Step is missing required 'id' field.")
        return errors

    def can_resume(self, state: dict[str, Any]) -> bool:
        """Return whether this step can be resumed from the given state."""
        return True


===== ARQUIVO: src/specify_cli/workflows/command_add.py =====
"""Command handler for ``specify workflow add``."""

from __future__ import annotations

from typing import Annotated

from . import _commands as cli


def _cleanup_download_tmp_path(tmp_path: cli.Path | None) -> None:
    """Best-effort unlink of a partially-downloaded workflow temp file.

    A cleanup ``OSError`` here must never replace/mask whatever error or
    interrupt is already propagating -- warn about it and keep going.
    """
    if tmp_path is None:
        return
    try:
        tmp_path.unlink(missing_ok=True)
    except OSError as cleanup_exc:
        cli.console.print(
            "[yellow]Warning:[/yellow] Could not remove temporary "
            f"workflow download file: {cli._escape_markup(str(cleanup_exc))} "
            f"(path: {cli._escape_markup(str(tmp_path))})"
        )


def _workflow_package_has_companions(package_dir: cli.Path) -> bool:
    """Return whether a directory contains anything beyond workflow.yml."""
    return any(path.name != "workflow.yml" for path in package_dir.iterdir())


def _prepare_workflow_add(
    project_root: cli.Path, source: str, *, dev: bool, from_url: str | None,
    version: str | None, selected_catalog: bool = False,
) -> cli.Path:
    if version is not None and (
        dev or from_url is not None or (
            not selected_catalog and (
                source.startswith(("http://", "https://"))
                or cli.Path(source).exists()
            )
        )
    ):
        cli.console.print(
            "[red]Error:[/red] --version requires a workflow ID from a catalog."
        )
        raise cli.typer.Exit(1)
    if version is not None or selected_catalog:
        cli._validate_workflow_id_or_exit(source)
    cli._load_project_workflow_plugins_or_exit(project_root)
    cli._open_workflow_registry(project_root)
    workflows_dir = project_root / ".specify" / "workflows"
    if from_url is not None and not dev:
        cli._validate_workflow_id_or_exit(source)
    cli._reject_unsafe_dir(project_root / ".specify", ".specify")
    cli._reject_unsafe_dir(workflows_dir, ".specify/workflows")
    return workflows_dir


def _install_preselected_workflow(
    workflow_id: str, *, version: str | None, selected_info: dict,
) -> None:
    """Install a bundle-selected release with the normal workflow preflights."""
    project_root = cli._require_specify_project()
    workflows_dir = _prepare_workflow_add(
        project_root, workflow_id, dev=False, from_url=None,
        version=version, selected_catalog=True,
    )
    cli._install_workflow_from_catalog(
        project_root, workflows_dir, workflow_id,
        requested_version=version, selected_info=selected_info,
    )


@cli.workflow_app.command("add")
def workflow_add(
    source: str = cli.typer.Argument(..., help="Workflow ID, URL, or local path"),
    dev: bool = cli.typer.Option(
        False, "--dev", help="Install from a local workflow YAML file or directory"
    ),
    from_url: str | None = cli.typer.Option(
        None, "--from", help="Install from a custom URL"
    ),
    version: Annotated[
        str | None, cli.typer.Option(help="Install an exact catalog release")
    ] = None,
):
    """Install a workflow from catalog, URL, or local path."""
    from .engine import WorkflowDefinition

    project_root = cli._require_specify_project()
    workflows_dir = _prepare_workflow_add(
        project_root, source, dev=dev, from_url=from_url, version=version,
    )

    def _validate_and_install_local(
        yaml_path: cli.Path,
        source_label: str,
        expected_id: str | None = None,
        *,
        preserve_source_mode: bool = True,
    ) -> None:
        """Validate and install a workflow from a local YAML file."""
        try:
            with yaml_path.open("rb") as source_file:
                source_mode = cli.os.fstat(source_file.fileno()).st_mode & 0o7777
                source_content = source_file.read()
            definition = WorkflowDefinition.from_string(source_content.decode("utf-8"))
        except OSError as exc:
            cli.console.print(
                f"[red]Error:[/red] Failed to read workflow YAML: "
                f"{cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)
        except (UnicodeDecodeError, ValueError, cli.yaml.YAMLError) as exc:
            cli.console.print(
                f"[red]Error:[/red] Invalid workflow YAML: {cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)
        # Non-string ids (e.g. unquoted ``id: 123`` or ``id: 0``) fall through
        # to validate_workflow below, which reports a typed error instead of
        # crashing on ``.strip()`` here. Only None/empty/whitespace-only ids
        # are rejected as missing.
        if (
            definition.id is None
            or definition.id == ""
            or (isinstance(definition.id, str) and not definition.id.strip())
        ):
            cli.console.print(
                "[red]Error:[/red] Workflow definition has an empty or missing 'id'"
            )
            raise cli.typer.Exit(1)

        from .engine import validate_workflow

        errors = validate_workflow(definition)
        if errors:
            cli.console.print("[red]Error:[/red] Workflow validation failed:")
            for err in errors:
                cli.console.print(f"  \u2022 {cli._escape_markup(str(err))}")
            raise cli.typer.Exit(1)

        if expected_id is not None and definition.id != expected_id:
            cli.console.print(
                f"[red]Error:[/red] Workflow ID in YAML ({cli._escape_markup(repr(definition.id))}) "
                f"does not match the requested workflow ID ({cli._escape_markup(repr(expected_id))})."
            )
            raise cli.typer.Exit(1)

        dest_dir = cli._safe_workflow_id_dir(workflows_dir, definition.id)
        dest_file = dest_dir / "workflow.yml"
        existed_before = dest_dir.is_dir()

        try:
            staged_file = cli._stage_workflow_file(
                dest_dir,
                use_project_file_mode=(
                    not preserve_source_mode and not dest_file.exists()
                ),
            )
        except OSError as exc:
            cli.console.print(
                f"[red]Error:[/red] Failed to install workflow "
                f"'{cli._escape_markup(definition.id)}': {cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)

        try:
            # Write the exact bytes parsed above so a concurrent source edit
            # cannot desynchronize installed content from validated metadata.
            staged_file.write_bytes(source_content)
            if preserve_source_mode:
                staged_file.set_mode(source_mode)
        except OSError as exc:
            cli._safe_discard_staged_workflow_file(
                staged_file, dest_dir, existed_before
            )
            cli.console.print(
                f"[red]Error:[/red] Failed to install workflow "
                f"'{cli._escape_markup(definition.id)}': {cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)

        try:
            transaction = cli._workflow_install_transaction(project_root)
            with transaction:
                transaction_existed_before = existed_before or dest_file.exists()
                transaction_registry = cli._open_workflow_registry(project_root)
                # Commit the staged copy onto dest_file via an atomic swap. A
                # prior file is renamed aside so registry failure can restore it.
                try:
                    backup_file = cli._commit_workflow_file(
                        staged_file, dest_file, transaction_existed_before
                    )
                except OSError as exc:
                    cli._safe_discard_staged_workflow_file(
                        staged_file, dest_dir, existed_before
                    )
                    cli.console.print(
                        f"[red]Error:[/red] Failed to install workflow "
                        f"'{cli._escape_markup(definition.id)}': "
                        f"{cli._escape_markup(str(exc))}"
                    )
                    raise cli.typer.Exit(1)
                try:
                    entry = {
                        "name": definition.name,
                        "version": definition.version,
                        "description": definition.description,
                        "source": source_label,
                    }
                    existing = transaction_registry.get(definition.id)
                    if isinstance(existing, dict) and not existing.get("enabled", True):
                        entry["enabled"] = False
                    transaction_registry.add(definition.id, entry)
                except (OSError, TypeError, ValueError) as exc:
                    cli._safe_rollback_committed_workflow_file(
                        dest_file,
                        dest_dir,
                        transaction_existed_before,
                        backup_file,
                    )
                    cli.console.print(
                        f"[red]Error:[/red] Failed to update workflow registry for "
                        f"'{cli._escape_markup(definition.id)}': "
                        f"{cli._escape_markup(str(exc))}"
                    )
                    raise cli.typer.Exit(1)
                # Registry update succeeded while the transaction lock is held.
                cli._discard_committed_backup_file(backup_file)
        except cli.typer.Exit:
            cli._safe_discard_staged_workflow_file(
                staged_file, dest_dir, existed_before
            )
            raise
        except OSError as exc:
            cli._safe_discard_staged_workflow_file(
                staged_file, dest_dir, existed_before
            )
            cli.console.print(
                f"[red]Error:[/red] Failed to lock workflow install "
                f"'{cli._escape_markup(definition.id)}': {cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)
        cli.console.print(
            f"[green]✓[/green] Workflow '{cli._escape_markup(definition.name)}' "
            f"({cli._escape_markup(definition.id)}) installed"
        )

    # Explicit local install (mirrors `extension add --dev`). --dev takes
    # precedence over --from so a URL that would be ignored is never fetched.
    if dev:
        dev_path = cli.Path(source).expanduser()
        if dev_path.is_file() and dev_path.suffix.lower() in (".yml", ".yaml"):
            _validate_and_install_local(dev_path, str(dev_path))
            return
        if (
            dev_path.is_file()
            and cli.archive_format_from_name(str(dev_path)) is not None
        ):
            import tempfile

            with tempfile.TemporaryDirectory(
                prefix="speckit-workflow-archive-"
            ) as tmpdir:
                extracted_root = cli.Path(tmpdir)
                try:
                    cli.safe_extract_archive(dev_path, extracted_root)
                    package_root = cli._workflow_package_root(extracted_root)
                except ValueError as exc:
                    cli.console.print(
                        f"[red]Error:[/red] Invalid workflow archive: "
                        f"{cli._escape_markup(str(exc))}"
                    )
                    raise cli.typer.Exit(1)
                cli._install_workflow_package(
                    project_root,
                    workflows_dir,
                    package_root,
                    str(dev_path),
                )
            return
        if dev_path.is_dir():
            dev_wf_file = dev_path / "workflow.yml"
            if not dev_wf_file.is_file():
                cli.console.print(
                    f"[red]Error:[/red] No workflow.yml found in {cli._escape_markup(source)}"
                )
                raise cli.typer.Exit(1)
            if _workflow_package_has_companions(dev_path):
                cli._install_workflow_package(
                    project_root,
                    workflows_dir,
                    dev_path,
                    str(dev_path),
                )
            else:
                _validate_and_install_local(dev_wf_file, str(dev_path))
            return
        cli.console.print(
            "[red]Error:[/red] --dev source must be a workflow YAML file, "
            "supported archive, or directory containing workflow.yml: "
            f"{cli._escape_markup(source)}"
        )
        raise cli.typer.Exit(1)

    # Try as URL (http/https) — either the positional source is a URL, or an
    # explicit --from URL names where to fetch it (mirrors `extension add --from`).
    download_url = (
        from_url
        if from_url is not None
        else (source if source.startswith(("http://", "https://")) else None)
    )
    if download_url is not None:
        from urllib.parse import urlparse
        from specify_cli.authentication.http import open_url as _open_url

        try:
            urlparse(download_url).port
        except ValueError:
            cli.console.print(
                f"[red]Error:[/red] Invalid URL: {cli._escape_markup(download_url)}"
            )
            raise cli.typer.Exit(1)
        if not cli.is_https_or_localhost_http(download_url):
            cli.console.print(
                "[red]Error:[/red] Only HTTPS URLs are allowed, except HTTP for localhost."
            )
            raise cli.typer.Exit(1)

        if from_url is not None:
            from rich.panel import Panel

            safe_url = cli._escape_markup(from_url)
            cli.console.print()
            cli.console.print(
                Panel(
                    "[bold]You are installing a workflow from an external URL "
                    "that is not\nlisted in any of your configured workflow "
                    "catalogs.[/bold]\n\n"
                    f"URL: {safe_url}\n\n"
                    "Only install workflows from sources you trust.",
                    title="[bold yellow]⚠ Untrusted Source[/bold yellow]",
                    border_style="yellow",
                    padding=(1, 2),
                )
            )
            cli.console.print()
            if not cli.typer.confirm("Continue with installation?", default=False):
                cli.console.print("Cancelled")
                raise cli.typer.Exit(0)

        from specify_cli.authentication.github_http import (
            resolve_github_release_asset_api_url as _resolve_gh_asset,
        )
        from specify_cli.authentication.http import (
            github_provider_hosts as _github_provider_hosts,
        )

        _wf_url_extra_headers = None
        _resolved_wf_url = _resolve_gh_asset(
            download_url,
            _open_url,
            timeout=30,
            github_hosts=_github_provider_hosts(),
            redirect_validator=cli._reject_insecure_download_redirect,
        )
        if _resolved_wf_url:
            download_url = _resolved_wf_url
            _wf_url_extra_headers = {"Accept": "application/octet-stream"}

        import tempfile

        tmp_path: cli.Path | None = None
        downloaded_archive_format = None
        try:
            with _open_url(
                download_url,
                timeout=30,
                extra_headers=_wf_url_extra_headers,
                redirect_validator=cli._reject_insecure_download_redirect,
            ) as resp:
                final_url = resp.geturl()
                if not cli.is_https_or_localhost_http(final_url):
                    cli.console.print(
                        f"[red]Error:[/red] URL redirected to non-HTTPS: {cli._escape_markup(final_url)}"
                    )
                    raise cli.typer.Exit(1)
                content_type = (
                    resp.getheader("Content-Type")
                    if hasattr(resp, "getheader")
                    else None
                )
                downloaded_archive_format = (
                    cli.archive_format_from_name(final_url)
                    or cli.archive_format_from_name(download_url)
                    or cli.archive_format_from_content_type(content_type)
                )
                declared_yaml = cli._workflow_yaml_is_declared(final_url, content_type)
                suffix = (
                    cli.archive_suffix(downloaded_archive_format)
                    if downloaded_archive_format is not None
                    else ".yml"
                    if declared_yaml
                    else ".download"
                )
                with tempfile.NamedTemporaryFile(suffix=suffix, delete=False) as tmp:
                    # Assign tmp_path immediately: NamedTemporaryFile(delete=False)
                    # creates the file on disk right away, before any bytes are
                    # written, so a failure in the size-limited read below must
                    # still be able to find and remove it.
                    tmp_path = cli.Path(tmp.name)
                    if downloaded_archive_format is not None:
                        downloaded_content = cli.read_response_limited(
                            resp,
                            error_type=ValueError,
                            label="workflow archive download",
                        )
                    elif declared_yaml:
                        downloaded_content = cli._read_response_within_limit(resp)
                    else:
                        downloaded_content = cli.read_response_limited(
                            resp,
                            error_type=ValueError,
                            label="workflow download",
                        )
                        downloaded_archive_format = cli._sniff_workflow_archive_format(
                            downloaded_content
                        )
                        if downloaded_archive_format is None:
                            cli._enforce_workflow_yaml_size(downloaded_content)
                    tmp.write(downloaded_content)
        except cli.typer.Exit:
            _cleanup_download_tmp_path(tmp_path)
            raise
        except Exception as exc:
            # A cleanup failure here must never replace/mask the
            # original download error below with a raw, unhandled
            # OSError -- warn about it and keep going, exactly like the
            # later post-install finally cleanup does.
            _cleanup_download_tmp_path(tmp_path)
            cli.console.print(
                f"[red]Error:[/red] Failed to download workflow: {cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)
        except BaseException:
            # Covers KeyboardInterrupt and other non-Exception exits: the
            # temp file is already created on disk (delete=False) by this
            # point, so an interrupt during the size-limited read must still
            # unlink it rather than leaking it to the system temp directory.
            _cleanup_download_tmp_path(tmp_path)
            raise
        try:
            if downloaded_archive_format is None:
                _validate_and_install_local(
                    tmp_path,
                    download_url,
                    expected_id=source if from_url else None,
                    preserve_source_mode=False,
                )
            else:
                with tempfile.TemporaryDirectory(
                    prefix="speckit-workflow-archive-"
                ) as extract_dir:
                    extracted_root = cli.Path(extract_dir)
                    try:
                        cli.safe_extract_archive(
                            tmp_path,
                            extracted_root,
                            source_name=final_url,
                            content_type=content_type,
                        )
                        package_root = cli._workflow_package_root(extracted_root)
                    except ValueError as exc:
                        cli.console.print(
                            f"[red]Error:[/red] Invalid workflow archive: "
                            f"{cli._escape_markup(str(exc))}"
                        )
                        raise cli.typer.Exit(1)
                    cli._install_workflow_package(
                        project_root,
                        workflows_dir,
                        package_root,
                        download_url,
                        expected_id=source if from_url else None,
                    )
        finally:
            # Best-effort: _validate_and_install_local may already have
            # committed the file + registry entry (success) or already
            # raised its own clean typer.Exit (failure) by this point --
            # either way, a cleanup OSError here must never mask that
            # outcome or surface as its own unhandled failure. Warn instead,
            # same as the committed-backup cleanup above.
            try:
                tmp_path.unlink(missing_ok=True)
            except OSError as exc:
                cli.console.print(
                    "[yellow]Warning:[/yellow] Could not remove temporary "
                    f"workflow download file: {cli._escape_markup(str(exc))} "
                    f"(path: {cli._escape_markup(str(tmp_path))})"
                )
        return

    # Try as a local file/directory
    source_path = cli.Path(source)
    if source_path.exists():
        if source_path.is_file() and source_path.suffix.lower() in (".yml", ".yaml"):
            _validate_and_install_local(source_path, str(source_path))
            return
        elif (
            source_path.is_file()
            and cli.archive_format_from_name(str(source_path)) is not None
        ):
            import tempfile

            with tempfile.TemporaryDirectory(
                prefix="speckit-workflow-archive-"
            ) as tmpdir:
                extracted_root = cli.Path(tmpdir)
                try:
                    cli.safe_extract_archive(source_path, extracted_root)
                    package_root = cli._workflow_package_root(extracted_root)
                except ValueError as exc:
                    cli.console.print(
                        f"[red]Error:[/red] Invalid workflow archive: "
                        f"{cli._escape_markup(str(exc))}"
                    )
                    raise cli.typer.Exit(1)
                cli._install_workflow_package(
                    project_root,
                    workflows_dir,
                    package_root,
                    str(source_path),
                )
            return
        elif source_path.is_dir():
            wf_file = source_path / "workflow.yml"
            if not wf_file.is_file():
                cli.console.print(
                    f"[red]Error:[/red] No workflow.yml found in {cli._escape_markup(source)}"
                )
                raise cli.typer.Exit(1)
            if _workflow_package_has_companions(source_path):
                cli._install_workflow_package(
                    project_root,
                    workflows_dir,
                    source_path,
                    str(source_path),
                )
            else:
                _validate_and_install_local(wf_file, str(source_path))
            return

    # Try from catalog
    cli._install_workflow_from_catalog(
        project_root, workflows_dir, source, requested_version=version
    )


===== ARQUIVO: src/specify_cli/workflows/command_definition.py =====
"""Command handler for ``specify workflow definition``."""

from __future__ import annotations

import sys

from .._installed_list_json import InstalledListJSONCommand, emit_json_error
from .._project import ProjectResolutionError, resolve_specify_project_root
from . import _commands as cli
from ._storage import WorkflowStorageError, validate_workflow_storage


def _require_json_flag(json_output: bool) -> None:
    if not json_output:
        print(
            "specify workflow definition requires --json for now; "
            "text output is not yet implemented.",
            file=sys.stderr,
        )
        raise cli.typer.Exit(2)


@cli.workflow_app.command("definition", cls=InstalledListJSONCommand)
def workflow_definition(
    run_id: str = cli.typer.Argument(..., help="Run ID to inspect"),
    json_output: bool = cli.typer.Option(
        False,
        "--json",
        help="Emit the run's workflow definition as a JSON object on stdout.",
    ),
):
    """Show the workflow definition a run was started with."""
    _require_json_flag(json_output)
    try:
        project_root = resolve_specify_project_root()
    except ProjectResolutionError as exc:
        emit_json_error(exc)
    try:
        validate_workflow_storage(project_root)
    except WorkflowStorageError as exc:
        emit_json_error(exc)
    try:
        state = cli._load_run_state(run_id, project_root)
    except ValueError as exc:
        emit_json_error(exc)

    try:
        definition = state.load_definition()
        scopes = state.load_workflow_scopes()
    except FileNotFoundError:
        emit_json_error(ValueError(f"Run {state.run_id} has no persisted workflow definition"))
    except (OSError, ValueError, RecursionError) as exc:
        emit_json_error(ValueError(f"Invalid workflow definition for run {state.run_id}: {exc}"))

    try:
        # Budget each definition on its own so many small bound workflow calls
        # pass, and cap the response as a whole so a repeated near-limit child
        # cannot multiply into gigabytes.
        response = cli._ResponseBudget()

        def plain(d):
            return cli._plain_workflow_json(
                d.data, max_nodes=cli._MAX_JSON_NODES, response=response
            )

        cli._emit_workflow_json(
            {
                "run_id": state.run_id,
                "definition": plain(definition),
                "workflow_scopes": [
                    {"scope_path": path, "workflow_id": workflow_id, "definition": plain(d)}
                    for path, workflow_id, d in scopes
                ],
            }
        )
    except ValueError as exc:
        emit_json_error(exc)


===== ARQUIVO: src/specify_cli/workflows/command_disable.py =====
"""Command handler for ``specify workflow disable``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("disable")
def workflow_disable(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID to disable"),
):
    """Disable a workflow without removing it."""
    cli._set_workflow_enabled(workflow_id, False)
    cli.console.print(
        f"To re-enable: specify workflow enable {cli._escape_markup(workflow_id)}"
    )


===== ARQUIVO: src/specify_cli/workflows/command_enable.py =====
"""Command handler for ``specify workflow enable``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("enable")
def workflow_enable(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID to enable"),
):
    """Enable a disabled workflow."""
    cli._set_workflow_enabled(workflow_id, True)


===== ARQUIVO: src/specify_cli/workflows/command_info.py =====
"""Command handler for ``specify workflow info``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("info")
def workflow_info(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID"),
    versions: bool = cli.typer.Option(
        False, "--versions", help="Show versions available in workflow catalogs"
    ),
):
    """Show workflow details and step graph."""
    from .catalog import WorkflowCatalog, WorkflowCatalogError
    from .engine import WorkflowEngine

    project_root = cli._require_specify_project()
    if versions:
        catalog = WorkflowCatalog(project_root)
        try:
            details = catalog.get_workflow_version_details(workflow_id)
        except WorkflowCatalogError as exc:
            cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
            raise cli.typer.Exit(1)
        if details is None or not details[0]:
            cli.console.print(
                f"[red]Error:[/red] Workflow '{cli._escape_markup(workflow_id)}' not found in catalog"
            )
            raise cli.typer.Exit(1)
        available, install_allowed = details
        cli.console.print(
            f"Catalog versions for {cli._escape_markup(workflow_id)}: "
            + ", ".join(cli._escape_markup(version) for version in available)
        )
        cli.console.print(
            "  Install policy: installable"
            if install_allowed
            else "  Install policy: discovery-only (not installable)"
        )
        return

    # Check installed first
    registry = cli._open_workflow_registry(project_root)
    installed = registry.get(workflow_id)

    engine = WorkflowEngine(project_root)

    definition = None
    try:
        definition = engine.load_workflow(workflow_id)
    except FileNotFoundError:
        # Local workflow definition not found on disk; fall back to
        # catalog/registry lookup below.
        pass
    except ValueError as exc:
        cli.console.print(
            f"[red]Error:[/red] Invalid workflow: {cli._escape_markup(str(exc))}"
        )
        raise cli.typer.Exit(1)

    if definition:
        # Escape every user-controlled field: workflow.yml values (name,
        # version, author, description, integration, input names/types) are not
        # trusted, and console.print has Rich markup enabled, so an unescaped
        # `[...]` in any of them is parsed as a style tag and silently swallowed
        # (same defect fixed for the step graph below; the sibling workflow_list
        # already escapes all of these).
        cli.console.print(
            f"\n[bold cyan]{cli._escape_markup(str(definition.name))}[/bold cyan] "
            f"({cli._escape_markup(str(definition.id))})"
        )
        cli.console.print(
            f"  Version:     {cli._escape_markup(str(definition.version))}"
        )
        if definition.author:
            cli.console.print(
                f"  Author:      {cli._escape_markup(str(definition.author))}"
            )
        if definition.description:
            cli.console.print(
                f"  Description: {cli._escape_markup(str(definition.description))}"
            )
        if definition.default_integration:
            cli.console.print(
                f"  Integration: {cli._escape_markup(str(definition.default_integration))}"
            )
        if installed:
            cli.console.print("  [green]Installed[/green]")

        if definition.inputs:
            cli.console.print("\n  [bold]Inputs:[/bold]")
            for name, inp in definition.inputs.items():
                if isinstance(inp, dict):
                    req = "required" if inp.get("required") else "optional"
                    cli.console.print(
                        f"    {cli._escape_markup(str(name))} "
                        f"({cli._escape_markup(str(inp.get('type', 'string')))}) — {req}"
                    )

        if definition.steps:
            cli.console.print(f"\n  [bold]Steps ({len(definition.steps)}):[/bold]")
            for step in definition.steps:
                stype = step.get("type", "command")
                # Escape the literal bracket (\[) so Rich renders `[<type>]`
                # instead of parsing it as a style tag named after the step
                # type (which it silently swallows); escape id/type too, as
                # the sibling workflow_list does. Mirrors the `\[disabled]`
                # precedent above.
                cli.console.print(
                    f"    → {cli._escape_markup(str(step.get('id', '?')))} "
                    f"\\[{cli._escape_markup(str(stype))}]"
                )
        return

    # Try catalog
    catalog = WorkflowCatalog(project_root)
    try:
        info = catalog.get_workflow_info(workflow_id)
    except WorkflowCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if info:
        # Catalog-derived fields are untrusted; escape them so bracketed content
        # is rendered literally rather than parsed (and swallowed) as Rich markup.
        cli.console.print(
            f"\n[bold cyan]{cli._escape_markup(str(info.get('name', workflow_id)))}[/bold cyan] "
            f"({cli._escape_markup(str(workflow_id))})"
        )
        cli.console.print(
            f"  Version:     {cli._escape_markup(str(info.get('version', '?')))}"
        )
        if info.get("description"):
            cli.console.print(
                f"  Description: {cli._escape_markup(str(info['description']))}"
            )
        info_tags = info.get("tags", [])
        if isinstance(info_tags, list) and info_tags:
            safe_tags = cli._escape_markup(", ".join(str(t) for t in info_tags))
            cli.console.print(f"  Tags:        {safe_tags}")
        cli.console.print("  [yellow]Not installed[/yellow]")
    else:
        cli.console.print(
            f"[red]Error:[/red] Workflow '{cli._escape_markup(str(workflow_id))}' not found"
        )
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/command_list.py =====
"""Command handler for ``specify workflow list``."""

from __future__ import annotations

from . import _commands as cli
from . import _operation_list as operation


@cli.workflow_app.command("list")
def workflow_list():
    """List installed workflows."""
    project_root = cli._require_specify_project()
    try:
        result = operation.list_workflows(operation.WorkflowListRequest(project_root))
    except operation.WorkflowListError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1) from exc

    if not result.items:
        cli.console.print("[yellow]No workflows installed.[/yellow]")
        cli.console.print("\nInstall a workflow with:")
        cli.console.print("  [cyan]specify workflow add <workflow-id>[/cyan]")
        return

    cli.console.print("\n[bold cyan]Installed Workflows:[/bold cyan]\n")
    for item in result.items:
        if isinstance(item, operation.WorkflowListWarning):
            cli.console.print(
                f"  [yellow]Warning:[/yellow] {cli._escape_markup(item.message)}\n"
            )
            continue
        safe_id = cli._escape_markup(item.id)
        marker = "" if item.enabled else " [red]\\[disabled][/red]"
        name = cli._escape_markup(item.name)
        version = cli._escape_markup(item.version)
        cli.console.print(f"  [bold]{name}[/bold] ({safe_id}) v{version}{marker}")
        desc = item.description
        if desc:
            cli.console.print(f"    {cli._escape_markup(str(desc))}")
        cli.console.print()


===== ARQUIVO: src/specify_cli/workflows/command_remove.py =====
"""Command handler for ``specify workflow remove``."""

from __future__ import annotations

from . import _commands as cli


def _remove_workflow_locked(
    project_root: cli.Path, workflows_dir: cli.Path, workflow_id: str
) -> cli.Path | None:
    """Stage a workflow directory and persist removal while locked."""
    registry = cli._open_workflow_registry(project_root)
    safe_id = cli._escape_markup(workflow_id)
    if not registry.is_installed(workflow_id):
        cli.console.print(f"[red]Error:[/red] Workflow '{safe_id}' is not installed")
        raise cli.typer.Exit(1)

    workflow_dir_unresolved = workflows_dir / workflow_id
    if workflow_dir_unresolved.is_symlink():
        cli.console.print(
            f"[red]Error:[/red] Refusing to remove symlinked "
            f".specify/workflows/{safe_id}"
        )
        raise cli.typer.Exit(1)

    workflow_dir = workflow_dir_unresolved.resolve()
    try:
        rel_parts = workflow_dir.relative_to(workflows_dir.resolve()).parts
    except ValueError:
        cli.console.print(
            f"[red]Error:[/red] Invalid workflow ID: "
            f"{cli._escape_markup(repr(workflow_id))}"
        )
        raise cli.typer.Exit(1)
    if rel_parts != (workflow_id,):
        cli.console.print(
            f"[red]Error:[/red] Invalid workflow ID: "
            f"{cli._escape_markup(repr(workflow_id))}"
        )
        raise cli.typer.Exit(1)

    if workflow_dir.exists() and not workflow_dir.is_dir():
        cli.console.print(
            f"[red]Error:[/red] .specify/workflows/{safe_id} exists "
            "but is not a directory"
        )
        raise cli.typer.Exit(1)

    import tempfile

    staged_dir: cli.Path | None = None
    if workflow_dir.exists():
        try:
            reserved = cli.Path(
                tempfile.mkdtemp(prefix=f".{workflow_id}.removing-", dir=workflows_dir)
            )
            reserved.rmdir()
            cli.os.rename(workflow_dir, reserved)
            staged_dir = reserved
        except OSError as exc:
            cli.console.print(
                f"[red]Error:[/red] Failed to stage workflow directory "
                f"{cli._escape_markup(str(workflow_dir))} for removal: "
                f"{cli._escape_markup(str(exc))}"
            )
            raise cli.typer.Exit(1)

    try:
        registry.remove(workflow_id)
    except (OSError, TypeError, ValueError) as exc:
        if staged_dir is not None:
            try:
                cli.os.rename(staged_dir, workflow_dir)
            except OSError as restore_exc:
                cli.console.print(
                    f"[yellow]Warning:[/yellow] Failed to restore workflow "
                    "directory after registry update failure; it remains "
                    f"staged at {cli._escape_markup(str(staged_dir))}: "
                    f"{cli._escape_markup(str(restore_exc))}"
                )
        cli.console.print(
            f"[red]Error:[/red] Failed to update workflow registry for "
            f"'{safe_id}': {cli._escape_markup(str(exc))}"
        )
        raise cli.typer.Exit(1)
    return staged_dir


@cli.workflow_app.command("remove")
def workflow_remove(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID to uninstall"),
):
    """Uninstall a workflow."""
    project_root = cli._require_specify_project()
    workflows_dir = project_root / ".specify" / "workflows"
    cli._validate_workflow_id_or_exit(workflow_id)
    safe_id = cli._escape_markup(workflow_id)
    import shutil

    try:
        with cli._workflow_install_transaction(project_root):
            staged_dir = _remove_workflow_locked(
                project_root, workflows_dir, workflow_id
            )
    except OSError as exc:
        cli.console.print(
            f"[red]Error:[/red] Failed to lock workflow removal "
            f"'{safe_id}': {cli._escape_markup(str(exc))}"
        )
        raise cli.typer.Exit(1)

    cli.console.print(f"[green]✓[/green] Workflow '{workflow_id}' removed")

    # The registry has already durably committed the removal at this point,
    # so it must stand regardless of what happens below: deleting the staged
    # directory is now just cleanup, not a data-integrity concern, and a
    # failure here is reported as a warning (not an error) to avoid
    # contradicting the registry state that already succeeded.
    if staged_dir is not None:
        try:
            shutil.rmtree(staged_dir)
        except OSError as exc:
            cli.console.print(
                f"[yellow]Warning:[/yellow] Workflow '{safe_id}' was removed, but its "
                f"staged directory could not be deleted: {cli._escape_markup(str(exc))}. "
                f"Remove it manually: {cli._escape_markup(str(staged_dir))}"
            )


===== ARQUIVO: src/specify_cli/workflows/command_resolve.py =====
"""Command handler for ``specify workflow resolve``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("resolve")
def workflow_resolve_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID to resolve"),
):
    """Show layer attribution for a resolved workflow."""
    from .overlay.operations import workflow_resolve

    project_root = cli._require_specify_project()
    if workflow_resolve(project_root, workflow_id) is None:
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/command_resume.py =====
"""Command handler for ``specify workflow resume``."""

from __future__ import annotations

from . import _command_resume_state as resume_state
from . import _commands as cli


@cli.workflow_app.command("resume")
def workflow_resume(
    run_id: str = cli.typer.Argument(..., help="Run ID to resume"),
    input_values: list[str] | None = cli.typer.Option(
        None, "--input", "-i", help="Updated input values as key=value pairs"
    ),
    json_output: bool = cli.typer.Option(
        False,
        "--json",
        help="Emit the resume outcome as a single JSON object instead of formatted text.",
    ),
):
    """Resume a paused or failed workflow run."""
    from ..integrations.installer import IntegrationInstallError
    from ._execution import CheckpointError
    from .engine import RunState, WorkflowEngine

    project_root = cli._require_specify_project(load_integrations=False)
    cli._load_project_workflow_plugins_or_exit(
        project_root, json_output=json_output, run_id=run_id
    )
    try:
        engine = WorkflowEngine(project_root)
        with cli._stdout_to_stderr_when(json_output):
            engine._load_integrations()
    except (IntegrationInstallError, OSError) as exc:
        cli._fail_integration_load(exc, json_output=json_output, run_id=run_id)
    if not json_output:
        # Escape the literal bracket (\[) so Rich renders `[<step id>]` instead
        # of parsing it as a style tag named after the step id -- which it
        # silently swallows (losing the only identifying content on the line),
        # applies as formatting when the id happens to be a real style such as
        # `bold`, or raises MarkupError when the id forms a closing tag (`/`),
        # failing the whole run. Escape the interpolated values too, since both
        # come from workflow YAML. Mirrors the `\[<type>]` step-graph precedent
        # in workflow_info below.
        engine.on_step_start = lambda sid, label: cli.console.print(
            f"  \u25b8 \\[{cli._escape_markup(str(sid))}] "
            f"{cli._escape_markup(str(label))} \u2026"
        )

    inputs = cli._parse_input_values(input_values, json_output=json_output)
    err = cli._error_console(json_output)

    # Pre-load the persisted run state so a run started from an installed
    # workflow that has since been disabled cannot resume unchecked --
    # engine.resume() replays the run directly from disk with no registry
    # awareness at all, which would otherwise bypass the same disabled
    # guard `workflow run` enforces. Runs without installed_workflow_id
    # (a direct/non-installed source, or a run persisted before this field
    # existed) are unaffected and resume exactly as before.
    try:
        pre_state = RunState.load(run_id, project_root)
    except FileNotFoundError:
        err.print(f"[red]Error:[/red] Run not found: {run_id}")
        raise cli.typer.Exit(1)
    except ValueError as exc:
        err.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)
    except OSError as exc:
        err.print(f"[red]Resume failed:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if pre_state.installed_workflow_id is not None:
        try:
            owner_root = resume_state._resolve_run_owner_root(
                pre_state.installed_registry_root, project_root
            )
        except ValueError as exc:
            err.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
            raise cli.typer.Exit(1)
        cli._require_enabled_workflow(owner_root, pre_state.installed_workflow_id, err)
    elif not pre_state.installed_origin_tracked:
        if cli._require_enabled_workflow(project_root, pre_state.workflow_id, err):
            pre_state.installed_workflow_id = pre_state.workflow_id
        pre_state.installed_origin_tracked = True
        try:
            pre_state.save()
        except (OSError, CheckpointError) as exc:
            err.print(f"[red]Resume failed:[/red] {cli._escape_markup(str(exc))}")
            raise cli.typer.Exit(1)

    try:
        with cli._stdout_to_stderr_when(json_output):
            state = engine.resume(run_id, inputs or None)
    except FileNotFoundError as exc:
        if engine._execution_state.get() is not None:
            cli._fail_workflow_execution(
                exc, json_output=json_output, state=engine._execution_state.get(), resume=True,
            )
        cli._fail_integration_load(
            FileNotFoundError(f"Run not found: {run_id}"), json_output=json_output, run_id=run_id,
        )
    except IntegrationInstallError as exc:
        execution_state = engine._execution_state.get()
        if execution_state is None:
            cli._fail_integration_load(exc, json_output=json_output, run_id=run_id)
        cli._fail_workflow_execution(
            exc, json_output=json_output, state=execution_state, resume=True,
        )
    except OSError as exc:
        cli._fail_workflow_execution(
            exc, json_output=json_output, state=engine._execution_state.get(), resume=True,
        )
    except ValueError as exc:
        cli._fail_recorded_run(
            exc, json_output=json_output, state=engine._execution_state.get(), resume=True,
        )
        err.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)
    except Exception as exc:
        cli._fail_recorded_run(
            exc, json_output=json_output, state=engine._execution_state.get(), resume=True,
        )
        err.print(f"[red]Resume failed:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if json_output:
        cli._emit_workflow_json(cli._workflow_run_payload(state))
        raise cli.typer.Exit(cli._run_outcome_exit_code(state.status.value))

    status_colors = {
        "completed": "green",
        "paused": "yellow",
        "failed": "red",
        "aborted": "red",
    }
    color = status_colors.get(state.status.value, "white")
    cli.console.print(f"\n[{color}]Status: {state.status.value}[/{color}]")

    err_msg = cli._failed_step_error(state)
    if err_msg:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(err_msg)}")

    raise cli.typer.Exit(cli._run_outcome_exit_code(state.status.value))


===== ARQUIVO: src/specify_cli/workflows/command_run.py =====
"""Command handler for ``specify workflow run``."""

from __future__ import annotations

from . import _command_run_ownership as run_ownership
from . import _commands as cli


@cli.workflow_app.command("run")
def workflow_run(
    source: str = cli.typer.Argument(..., help="Workflow ID or YAML file path"),
    input_values: list[str] | None = cli.typer.Option(
        None, "--input", "-i", help="Input values as key=value pairs"
    ),
    json_output: bool = cli.typer.Option(
        False,
        "--json",
        help="Emit the run outcome as a single JSON object instead of formatted text.",
    ),
):
    """Run a workflow from an installed ID or local YAML path."""
    from ..integrations.installer import IntegrationInstallError
    from .engine import WorkflowEngine

    source_path = cli.Path(source).expanduser()
    is_file_source = (
        source_path.suffix.lower() in (".yml", ".yaml") and source_path.is_file()
    )

    if is_file_source:
        # When running a YAML file directly, use cwd as project root without
        # requiring a .specify/ project directory — unless SPECIFY_INIT_DIR
        # explicitly names a project, in which case the strict override applies.
        override = cli._resolve_init_dir_override()
        project_root = override if override is not None else cli.Path.cwd()
        from .._project import (
            ProjectResolutionError,
            preflight_project_policy,
            render_project_error,
        )

        try:
            preflight_project_policy(project_root)
        except ProjectResolutionError as exc:
            render_project_error(exc)
        cli._reject_unsafe_workflow_storage(project_root)
    else:
        project_root = cli._require_specify_project(load_integrations=False)

    cli._load_project_workflow_plugins_or_exit(project_root, json_output=json_output)
    try:
        engine = WorkflowEngine(project_root)
        with cli._stdout_to_stderr_when(json_output):
            engine._load_integrations()
    except (IntegrationInstallError, OSError) as exc:
        cli._fail_integration_load(exc, json_output=json_output)
    if not json_output:
        # Escape the literal bracket (\[) so Rich renders `[<step id>]` instead
        # of parsing it as a style tag named after the step id -- which it
        # silently swallows (losing the only identifying content on the line),
        # applies as formatting when the id happens to be a real style such as
        # `bold`, or raises MarkupError when the id forms a closing tag (`/`),
        # failing the whole run. Escape the interpolated values too, since both
        # come from workflow YAML. Mirrors the `\[<type>]` step-graph precedent
        # in workflow_info below.
        engine.on_step_start = lambda sid, label: cli.console.print(
            f"  \u25b8 \\[{cli._escape_markup(str(sid))}] "
            f"{cli._escape_markup(str(label))} \u2026"
        )

    err = cli._error_console(json_output)

    registered_id: str | None = None
    registry_root = project_root
    if not is_file_source:
        # Reject path-equivalent spellings ("align-wf/", "align-wf/.") that
        # would miss the registry lookup yet still load the installed file,
        # bypassing the disabled check below.
        if (
            source in cli._RESERVED_WORKFLOW_IDS
            or not cli._WORKFLOW_ID_PATTERN.fullmatch(source)
        ):
            err.print(
                f"[red]Error:[/red] Invalid workflow ID: {cli._escape_markup(repr(source))}"
            )
            raise cli.typer.Exit(1)
        registered_id = source
    else:
        # A direct YAML path may still point at an installed workflow's own
        # file (lexically, or via a symlinked alias pointing into installed
        # storage); map it back to its owning project and ID so the
        # disabled check below can't be silently bypassed.
        owner_root, owner_id = run_ownership._resolve_installed_workflow_ownership(
            source_path, err
        )
        if owner_id is not None:
            registry_root = owner_root
            registered_id = owner_id

    if registered_id is not None:
        cli._require_enabled_workflow(registry_root, registered_id, err)

    try:
        definition = engine.load_workflow(source_path if is_file_source else source)
    except FileNotFoundError:
        err.print(f"[red]Error:[/red] Workflow not found: {source}")
        raise cli.typer.Exit(1)
    except ValueError as exc:
        err.print(f"[red]Error:[/red] Invalid workflow: {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    # Validate
    errors = engine.validate(definition)
    if errors:
        err.print("[red]Workflow validation failed:[/red]")
        for verr in errors:
            err.print(f"  • {cli._escape_markup(str(verr))}")
        raise cli.typer.Exit(1)

    # Parse inputs
    inputs = cli._parse_input_values(input_values, json_output=json_output)

    if not json_output:
        cli.console.print(
            f"\n[bold cyan]Running workflow:[/bold cyan] "
            f"{cli._escape_markup(definition.name)} "
            f"({cli._escape_markup(definition.id)})"
        )
        cli.console.print(
            f"[dim]Version: {cli._escape_markup(definition.version)}[/dim]\n"
        )

    try:
        with cli._stdout_to_stderr_when(json_output):
            state = engine.execute(
                definition,
                inputs,
                installed_workflow_id=registered_id,
                # Only persist an explicit root when the installed workflow
                # genuinely belongs to a *different* project than the one
                # whose runs/ directory holds this run's own state (a
                # direct external workflow-file invocation) -- the common
                # case (an installed workflow run from its own project)
                # leaves this None so resume re-derives the owning root
                # from wherever the project currently is, transparently
                # surviving a project rename/move instead of baking in a
                # stale absolute path at run start.
                installed_registry_root=(
                    registry_root.resolve(strict=True)
                    if registered_id
                    and not run_ownership._same_existing_path(
                        registry_root, project_root
                    )
                    else None
                ),
            )
    except IntegrationInstallError as exc:
        execution_state = engine._execution_state.get()
        if execution_state is None:
            cli._fail_integration_load(exc, json_output=json_output)
        cli._fail_workflow_execution(exc, json_output=json_output, state=execution_state)
    except OSError as exc:
        cli._fail_workflow_execution(exc, json_output=json_output, state=engine._execution_state.get())
    except ValueError as exc:
        cli._fail_recorded_run(exc, json_output=json_output, state=engine._execution_state.get())
        err.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)
    except Exception as exc:
        cli._fail_recorded_run(exc, json_output=json_output, state=engine._execution_state.get())
        err.print(f"[red]Workflow failed:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if json_output:
        cli._emit_workflow_json(cli._workflow_run_payload(state))
        raise cli.typer.Exit(cli._run_outcome_exit_code(state.status.value))

    status_colors = {
        "completed": "green",
        "paused": "yellow",
        "failed": "red",
        "aborted": "red",
    }
    color = status_colors.get(state.status.value, "white")
    cli.console.print(f"\n[{color}]Status: {state.status.value}[/{color}]")
    cli.console.print(f"[dim]Run ID: {state.run_id}[/dim]")

    err_msg = cli._failed_step_error(state)
    if err_msg:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(err_msg)}")

    if state.status.value == "paused":
        cli.console.print(
            f"\nResume with: [cyan]specify workflow resume {state.run_id}[/cyan]"
        )

    raise cli.typer.Exit(cli._run_outcome_exit_code(state.status.value))


===== ARQUIVO: src/specify_cli/workflows/command_search.py =====
"""Command handler for ``specify workflow search``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("search")
def workflow_search(
    query: str | None = cli.typer.Argument(None, help="Search query"),
    tag: str | None = cli.typer.Option(None, "--tag", help="Filter by tag"),
    author: str | None = cli.typer.Option(None, "--author", help="Filter by author"),
):
    """Search workflow catalogs."""
    from .catalog import WorkflowCatalog, WorkflowCatalogError

    project_root = cli._require_specify_project()
    catalog = WorkflowCatalog(project_root)

    try:
        results = catalog.search(query=query, tag=tag, author=author)
    except WorkflowCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if not results:
        cli.console.print("[yellow]No workflows found.[/yellow]")
        return

    cli.console.print(f"\n[bold cyan]Workflows ({len(results)}):[/bold cyan]\n")
    for wf in results:
        name = cli._escape_markup(str(wf.get("name", wf.get("id", "?"))))
        wf_id = cli._escape_markup(str(wf.get("id", "?")))
        version = cli._escape_markup(str(wf.get("version", "?")))
        cli.console.print(f"  [bold]{name}[/bold] ({wf_id}) v{version}")
        desc = wf.get("description", "")
        if desc:
            cli.console.print(f"    {cli._escape_markup(str(desc))}")
        tags = wf.get("tags", [])
        if isinstance(tags, list) and tags:
            safe_tags = cli._escape_markup(", ".join(str(t) for t in tags))
            cli.console.print(f"    [dim]Tags: {safe_tags}[/dim]")
        cli.console.print()


===== ARQUIVO: src/specify_cli/workflows/command_status.py =====
"""Command handler for ``specify workflow status``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("status")
def workflow_status(
    run_id: str | None = cli.typer.Argument(
        None, help="Run ID to inspect (shows all if omitted)"
    ),
    json_output: bool = cli.typer.Option(
        False,
        "--json",
        help="Emit run status as a single JSON object instead of formatted text.",
    ),
):
    """Show workflow run status."""
    from .engine import WorkflowEngine

    project_root = cli._require_specify_project()
    engine = WorkflowEngine(project_root)

    if run_id:
        # Route errors to stderr under --json so the stdout JSON stream stays
        # parseable (mirrors `workflow run`/`workflow resume`); both handlers
        # fire before the json_output branch below.
        err = cli._error_console(json_output)

        try:
            state = cli._load_run_state(run_id, project_root)
        except ValueError as exc:
            err.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
            raise cli.typer.Exit(1)

        if json_output:
            # Build on the shared run/resume payload so the common fields
            # (including current_step_index) stay identical across commands.
            payload = {
                **cli._workflow_run_payload(state),
                "created_at": state.created_at,
                "updated_at": state.updated_at,
                "steps": {
                    sid: sd.get("status", "unknown")
                    for sid, sd in state.step_results.items()
                },
            }
            cli._emit_workflow_json(payload)
            return

        status_colors = {
            "completed": "green",
            "paused": "yellow",
            "failed": "red",
            "aborted": "red",
            "running": "blue",
            "created": "dim",
        }
        color = status_colors.get(state.status.value, "white")

        cli.console.print(f"\n[bold cyan]Workflow Run: {state.run_id}[/bold cyan]")
        cli.console.print(f"  Workflow: {state.workflow_id}")
        cli.console.print(f"  Status:   [{color}]{state.status.value}[/{color}]")
        cli.console.print(f"  Created:  {state.created_at}")
        cli.console.print(f"  Updated:  {state.updated_at}")

        if state.current_step_id:
            cli.console.print(
                f"  Current:  {cli._escape_markup(state.current_step_id)}"
            )

        err_msg = cli._failed_step_error(state)
        if err_msg:
            cli.console.print(f"  [red]Error:    {cli._escape_markup(err_msg)}[/red]")

        if state.step_results:
            cli.console.print(f"\n  [bold]Steps ({len(state.step_results)}):[/bold]")
            for step_id, step_data in state.step_results.items():
                s = step_data.get("status", "unknown")
                sc = {"completed": "green", "failed": "red", "paused": "yellow"}.get(
                    s, "white"
                )
                cli.console.print(
                    f"    [{sc}]●[/{sc}] {cli._escape_markup(step_id)}: {s}"
                )
        if state.execution:
            from ._execution import scope_summaries

            for scope in scope_summaries(state.execution, state.status.value):
                path = " / ".join(scope["scope_path"])
                cli.console.print(
                    f"  {cli._escape_markup(path)} → "
                    f"{cli._escape_markup(scope['workflow_id'])}: {scope['status']}"
                )
    else:
        runs = engine.list_runs()

        if json_output:
            payload = {
                "runs": [
                    {
                        "run_id": r["run_id"],
                        "workflow_id": r.get("workflow_id"),
                        "status": r.get("status", "unknown"),
                        "updated_at": r.get("updated_at"),
                    }
                    for r in runs
                ]
            }
            cli._emit_workflow_json(payload)
            return

        if not runs:
            cli.console.print("[yellow]No workflow runs found.[/yellow]")
            return

        cli.console.print("\n[bold cyan]Workflow Runs:[/bold cyan]\n")
        for run_data in runs:
            s = run_data.get("status", "unknown")
            sc = {
                "completed": "green",
                "failed": "red",
                "paused": "yellow",
                "running": "blue",
            }.get(s, "white")
            cli.console.print(
                f"  [{sc}]●[/{sc}] {run_data['run_id']}  "
                f"{run_data.get('workflow_id', '?')}  "
                f"[{sc}]{s}[/{sc}]  "
                f"[dim]{run_data.get('updated_at', '?')}[/dim]"
            )


===== ARQUIVO: src/specify_cli/workflows/command_update.py =====
"""Command handler for ``specify workflow update``."""

from __future__ import annotations

from . import _commands as cli


@cli.workflow_app.command("update")
def workflow_update(
    workflow_id: str | None = cli.typer.Argument(
        None, help="Workflow ID to update (default: all)"
    ),
):
    """Update installed workflow(s) to the latest catalog version."""
    from packaging import version as pkg_version

    from .catalog import WorkflowCatalog, WorkflowCatalogError

    project_root = cli._require_specify_project()
    cli._load_project_workflow_plugins_or_exit(project_root)
    registry = cli._open_workflow_registry(project_root)
    workflows_dir = project_root / ".specify" / "workflows"
    cli._reject_unsafe_dir(project_root / ".specify", ".specify")
    cli._reject_unsafe_dir(workflows_dir, ".specify/workflows")

    installed = registry.list()
    if workflow_id:
        if not registry.is_installed(workflow_id):
            cli.console.print(
                f"[red]Error:[/red] Workflow '{cli._escape_markup(workflow_id)}' is not installed"
            )
            raise cli.typer.Exit(1)
        targets = [workflow_id]
    else:
        targets = list(installed)

    if not targets:
        cli.console.print("[yellow]No workflows installed[/yellow]")
        raise cli.typer.Exit(0)

    catalog = WorkflowCatalog(project_root)
    cli.console.print("🔄 Checking for updates...\n")

    updates_available: list[dict[str, str]] = []
    checked = 0
    for wf_id in targets:
        safe_id = cli._escape_markup(str(wf_id))
        metadata = installed.get(wf_id)
        if not isinstance(metadata, dict):
            cli.console.print(f"⚠  {safe_id}: Registry entry is corrupted (skipping)")
            continue
        if metadata.get("source") != "catalog":
            cli.console.print(
                f"⚠  {safe_id}: Not installed from a catalog — re-add to update (skipping)"
            )
            continue
        try:
            installed_version = pkg_version.Version(str(metadata.get("version")))
        except pkg_version.InvalidVersion:
            cli.console.print(
                f"⚠  {safe_id}: Invalid installed version '{cli._escape_markup(str(metadata.get('version')))}' in registry (skipping)"
            )
            continue
        try:
            info = catalog.get_workflow_info(wf_id)
        except WorkflowCatalogError as exc:
            cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
            raise cli.typer.Exit(1)
        if not info:
            cli.console.print(f"⚠  {safe_id}: Not found in catalog (skipping)")
            continue
        if not info.get("_install_allowed", True):
            cli.console.print(
                f"⚠  {safe_id}: Updates not allowed from '{cli._escape_markup(str(info.get('_catalog_name', 'catalog')))}' (skipping)"
            )
            continue
        try:
            catalog_version = pkg_version.Version(str(info.get("version")))
        except pkg_version.InvalidVersion:
            cli.console.print(
                f"⚠  {safe_id}: Invalid catalog version '{cli._escape_markup(str(info.get('version')))}' (skipping)"
            )
            continue
        if catalog_version > installed_version:
            checked += 1
            updates_available.append(
                {
                    "id": wf_id,
                    "installed": str(installed_version),
                    "available": str(catalog_version),
                }
            )
        else:
            checked += 1
            cli.console.print(f"✓ {safe_id}: Up to date (v{installed_version})")

    if not updates_available:
        if not checked:
            cli.console.print(
                "\n[yellow]No workflows were eligible for update[/yellow]"
            )
        elif checked == len(targets):
            cli.console.print("\n[green]All workflows are up to date![/green]")
        else:
            cli.console.print(
                f"\n[green]All checked workflows are up to date[/green] "
                f"[yellow]({len(targets) - checked} skipped)[/yellow]"
            )
        raise cli.typer.Exit(0)

    cli.console.print("\n[bold]Updates available:[/bold]\n")
    for update in updates_available:
        cli.console.print(
            f"  • {cli._escape_markup(update['id'])}: {update['installed']} → {update['available']}"
        )
    cli.console.print()
    if not cli.typer.confirm("Update these workflows?"):
        cli.console.print("Cancelled")
        raise cli.typer.Exit(0)

    cli.console.print()
    failed: list[str] = []
    for update in updates_available:
        # _install_workflow_from_catalog is fully transactional (staged
        # download, atomic commit, rename-based rollback on registry
        # failure): it never leaves a partially-written workflow.yml, so
        # this loop only needs to record success/failure, not perform its
        # own backup/restore.
        try:
            cli._install_workflow_from_catalog(
                project_root,
                workflows_dir,
                update["id"],
                expected_version=update["available"],
                expected_installed_version=update["installed"],
            )
        except (cli.typer.Exit, OSError) as exc:
            if isinstance(exc, OSError):
                cli.console.print(
                    f"[red]Error:[/red] Filesystem error updating "
                    f"'{cli._escape_markup(update['id'])}': {cli._escape_markup(str(exc))}"
                )
            failed.append(update["id"])

    if failed:
        cli.console.print(
            f"\n[red]Failed to update:[/red] {', '.join(cli._escape_markup(f) for f in failed)}"
        )
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/composition.py =====
"""Typed workflow-call boundary; execution and persistence belong to the engine."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from .base import StepContext
from .expressions import evaluate_expression

RESERVED_OUTPUT_NAMES = frozenset(
    {
        "workflow",
        "status",
        "error",
        "aborted",
        "integration",
        "model",
        "options",
        "input",
    }
)
MAX_COMPOSITION_DEPTH = 16


class CallError(ValueError):
    """A treatable violation of the workflow-call boundary."""


def require_json(value: Any) -> None:
    """Reject lossy/non-JSON values, including cycles, before checkpointing."""
    try:
        encoded = json.dumps(value, allow_nan=False)
        if json.loads(encoded) != value:
            raise ValueError("JSON encoding changes the value")
    except (TypeError, ValueError, RecursionError) as exc:
        raise ValueError(f"Value is not JSON-safe: {exc}") from exc


def validate_call(config: dict[str, Any]) -> list[str]:
    from .engine import _ID_PATTERN
    from .overlay.schema import _RESERVED_WORKFLOW_IDS

    errors = []
    target = config.get("workflow")
    if not isinstance(target, str):
        errors.append("'workflow' must be a string")
    elif "{{" not in target and (
        not _ID_PATTERN.fullmatch(target) or target in _RESERVED_WORKFLOW_IDS
    ):
        errors.append("'workflow' must be an exact, safe, non-reserved workflow ID")
    mapping = config.get("input", {})
    if not isinstance(mapping, dict) or any(not isinstance(k, str) for k in mapping):
        errors.append("'input' must be a mapping with string keys")
    else:
        try:
            require_json(mapping)
        except ValueError as exc:
            errors.append(str(exc))
    return errors


def validate_runtime_call(config: dict[str, Any]) -> None:
    """Raise a call-boundary error for an invalid authored call shape."""
    errors = validate_call(config)
    if errors:
        raise CallError("; ".join(errors))


def validate_outputs(outputs: Any) -> list[str]:
    from .engine import _ID_PATTERN

    if not isinstance(outputs, dict):
        return ["'outputs' must be a mapping"]
    errors = []
    for name, entry in outputs.items():
        if not isinstance(name, str) or not _ID_PATTERN.fullmatch(name):
            errors.append(f"Output {name!r} must be a safe identifier")
        elif name in RESERVED_OUTPUT_NAMES:
            errors.append(f"Output {name!r} is reserved")
        if not isinstance(entry, dict) or set(entry) != {"value"}:
            errors.append(f"Output {name!r} must contain exactly 'value'")
        else:
            try:
                require_json(entry["value"])
            except ValueError as exc:
                errors.append(f"Output {name!r}: {exc}")
    return errors


def resolve_target(project_root: Path, target: Any, ancestry: tuple[str, ...]):
    from .catalog import WorkflowRegistry
    from .engine import _ID_PATTERN, validate_workflow
    from .overlay import WorkflowResolver
    from .overlay.schema import _RESERVED_WORKFLOW_IDS

    try:
        if not isinstance(target, str) or not _ID_PATTERN.fullmatch(target):
            raise CallError("Workflow target must be an exact safe workflow ID")
        if target in _RESERVED_WORKFLOW_IDS:
            raise CallError(f"Workflow {target!r} is reserved")
        if target in ancestry:
            raise CallError(
                f"Workflow composition cycle: {' -> '.join((*ancestry, target))}"
            )
        if len(ancestry) > MAX_COMPOSITION_DEPTH:
            raise CallError(
                f"Workflow composition exceeds maximum depth {MAX_COMPOSITION_DEPTH}"
            )
        metadata = WorkflowRegistry(project_root).get(target)
        if not isinstance(metadata, dict):
            raise CallError(f"Workflow {target!r} is not installed")
        if not metadata.get("enabled", True):
            raise CallError(f"Workflow {target!r} is disabled")
        definition = WorkflowResolver(project_root).resolve(target)
        if definition.id != target:
            raise CallError(
                f"Workflow {target!r} resolves to mismatched ID {definition.id!r}"
            )
        errors = validate_workflow(definition)
        if errors:
            raise CallError(f"Invalid workflow {target!r}: {'; '.join(errors)}")
        return definition
    except CallError:
        raise
    except (OSError, ValueError) as exc:
        raise CallError(str(exc)) from exc


def bind_inputs(
    engine,
    definition,
    config: dict[str, Any],
    context: StepContext,
    previous: dict[str, Any] | None = None,
):
    mapping = config.get("input", {})
    if not isinstance(mapping, dict) or any(not isinstance(k, str) for k in mapping):
        raise CallError("'input' must be a mapping with string keys")
    provided = {
        key: evaluate_expression(value, context) for key, value in mapping.items()
    }
    try:
        require_json(provided)
        unknown = provided.keys() - definition.inputs.keys()
        if unknown:
            raise CallError(
                f"Undeclared inputs for workflow {definition.id!r}: {sorted(unknown)}"
            )
        resolved = (
            engine._resolve_inputs(definition, provided)
            if previous is None
            else engine._merge_inputs(definition, previous, provided)
        )
        require_json(resolved)
        return resolved
    except CallError:
        raise
    except (TypeError, ValueError, RecursionError) as exc:
        raise CallError(str(exc)) from exc


def evaluate_outputs(definition, context: StepContext) -> dict[str, Any]:
    errors = validate_outputs(definition.outputs)
    if errors:
        raise CallError("; ".join(errors))
    output = {
        name: evaluate_expression(entry["value"], context)
        for name, entry in definition.outputs.items()
    }
    try:
        require_json(output)
        return output
    except (TypeError, ValueError, RecursionError) as exc:
        raise CallError(str(exc)) from exc


===== ARQUIVO: src/specify_cli/workflows/engine.py =====
"""Workflow engine — loads, validates, and executes workflow YAML definitions.

The engine is the orchestrator that:
- Parses workflow YAML definitions
- Validates step configurations and requirements
- Executes steps sequentially, dispatching to the correct step type
- Manages state persistence for resume capability
- Handles control flow (branching, loops, fan-out/fan-in)
"""

from __future__ import annotations

import json
import os
import re
import tempfile
import threading
import uuid
from contextvars import ContextVar
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import yaml

from ..integration_state import (
    default_integration_key,
    try_read_integration_json,
)
from ..integrations.base import DISPATCH_SETTINGS, dispatch_setting_value_error
from .base import RunStatus, StepContext


# -- Safe parsing ---------------------------------------------------------


def _safe_yaml_load(source: Any, label: str) -> Any:
    """``yaml.safe_load`` that reports every parse failure as ``ValueError``.

    Pathologically nested documents raise ``RecursionError``, which callers
    relying on the documented ``ValueError`` contract would not expect.
    """
    try:
        return yaml.safe_load(source)
    except yaml.YAMLError as exc:
        raise ValueError(f"Invalid YAML in {label}: {exc}") from exc
    except RecursionError:
        raise ValueError(f"Invalid YAML in {label}: nested too deeply") from None


def _safe_json_load(stream: Any, label: str) -> Any:
    """``json.load`` that reports excessive nesting as ``ValueError``.

    ``json.JSONDecodeError`` is already a ``ValueError`` and is left as is.
    """
    try:
        return json.load(stream)
    except RecursionError:
        raise ValueError(f"Invalid {label}: nested too deeply") from None


# -- Workflow Definition --------------------------------------------------


class WorkflowDefinition:
    """Parsed and validated workflow YAML definition."""

    def __init__(self, data: dict[str, Any], source_path: Path | None = None) -> None:
        self.data = data
        self.source_path = source_path

        workflow = data.get("workflow", {})
        # A present-but-non-mapping ``workflow:`` block (bare ``workflow:`` ->
        # None, or ``workflow: <str/list>``) would crash the following
        # ``workflow.get(...)`` calls with AttributeError, so construction fails
        # before any validation can run. Normalize the local to {} instead: the
        # header fields fall back to their defaults and ``validate_workflow``
        # (which reads those parsed attributes) reports the missing
        # ``workflow.id``/``workflow.name``. ``self.data`` is deliberately left
        # holding the raw value, since it is what gets written back out when a
        # definition is serialized. Mirrors the default_options guard below.
        if not isinstance(workflow, dict):
            workflow = {}
        self.id: str = workflow.get("id", "")
        self.name: str = workflow.get("name", "")
        self.version: str = workflow.get("version", "0.0.0")
        self.author: str = workflow.get("author", "")
        self.description: str = workflow.get("description", "")
        self.schema_version: str = data.get("schema_version", "1.0")

        # Defaults
        # Keep malformed values intact until ``validate_workflow`` can report
        # them. ``None`` remains the supported "no defaults" form for options
        # and retains its existing runtime representation as an empty mapping.
        self.default_integration: Any = workflow.get("integration")
        self.default_model: Any = workflow.get("model")
        self.default_reasoning_effort: Any = workflow.get("reasoning_effort")
        self.default_context_size: Any = workflow.get("context_size")
        raw_default_options = workflow.get("options")
        self.default_options: Any = (
            {} if raw_default_options is None else raw_default_options
        )

        # Advisory pre-conditions (spec-kit version / integrations a workflow
        # expects). Validated by ``validate_workflow`` (recognized keys only;
        # see ``_RECOGNIZED_REQUIRES_KEYS``) but NOT enforced at run time — they
        # are not a security boundary. In particular there is no
        # ``requires.permissions`` capability gate: shell steps always run with
        # the user's privileges.
        #
        # Holds the raw parsed value, so before ``validate_workflow`` runs it may
        # be a non-mapping (``None`` for a bare ``requires:``, a list for
        # ``requires: []``, etc.); typed ``Any`` rather than ``dict[str, Any]``
        # to avoid implying it is always a mapping at this point.
        self.requires: Any = data.get("requires", {})

        # Inputs
        self.inputs: dict[str, Any] = data.get("inputs", {})
        self.outputs: Any = data.get("outputs", {})

        # Steps
        self.steps: list[dict[str, Any]] = data.get("steps", [])

    @classmethod
    def from_yaml(cls, path: Path) -> WorkflowDefinition:
        """Load a workflow definition from a YAML file."""
        with open(path, encoding="utf-8") as f:
            data = _safe_yaml_load(f, str(path))
        if not isinstance(data, dict):
            msg = f"Workflow YAML must be a mapping, got {type(data).__name__}."
            raise ValueError(msg)
        return cls(data, source_path=path)

    @classmethod
    def from_string(cls, content: str) -> WorkflowDefinition:
        """Load a workflow definition from a YAML string."""
        data = _safe_yaml_load(content, "workflow definition")
        if not isinstance(data, dict):
            msg = f"Workflow YAML must be a mapping, got {type(data).__name__}."
            raise ValueError(msg)
        return cls(data)


def workflow_dir_for(definition: WorkflowDefinition) -> str | None:
    """Return the resolved parent directory of a workflow definition's source."""
    if definition.source_path is None:
        return None
    return str(definition.source_path.resolve().parent)


# -- Workflow Validation --------------------------------------------------

# ID format: lowercase alphanumeric with hyphens
_ID_PATTERN = re.compile(r"^[a-z0-9][a-z0-9-]*[a-z0-9]$|^[a-z0-9]$")
_WORKFLOW_VERSION_PATTERN = re.compile(r"\d+\.\d+\.\d+")


def _is_valid_workflow_version(value: object) -> bool:
    return (
        isinstance(value, str)
        and _WORKFLOW_VERSION_PATTERN.fullmatch(value) is not None
    )

# Keys accepted under a workflow's ``requires`` block: the advisory
# pre-conditions documented for workflows (``speckit_version`` and
# ``integrations``). This is the *workflow* schema only — the bundle manifest's
# ``requires`` (see ``bundler/models/manifest.py``) is a separate schema that
# also carries ``tools``/``mcp``; those are not workflow ``requires`` keys.
# Any other key — notably ``permissions`` — is rejected by ``validate_workflow``
# so it is never mistaken for an enforced runtime control.
_RECOGNIZED_REQUIRES_KEYS = frozenset({"speckit_version", "integrations"})

# Valid step types (matching STEP_REGISTRY keys)
def _get_valid_step_types() -> set[str]:
    """Return valid step types from the registry, with a built-in fallback."""
    from . import STEP_REGISTRY
    if STEP_REGISTRY:
        return set(STEP_REGISTRY.keys())
    return {
        "command", "shell", "prompt", "gate", "if", "init", "slot",
        "switch", "while", "do-while", "fan-out", "fan-in", "workflow",
    }


def _dispatch_default_errors(definition: WorkflowDefinition) -> list[str]:
    """Return validation errors for workflow defaults inherited by dispatch steps."""
    errors: list[str] = []

    if (
        definition.default_integration is not None
        and not isinstance(definition.default_integration, str)
    ):
        errors.append(
            "'workflow.integration' must be a string or null, got "
            f"{type(definition.default_integration).__name__} "
            f"({definition.default_integration!r})."
        )

    if (
        definition.default_model is not None
        and not isinstance(definition.default_model, str)
    ):
        errors.append(
            "'workflow.model' must be a string or null, got "
            f"{type(definition.default_model).__name__} "
            f"({definition.default_model!r})."
        )

    if not isinstance(definition.default_options, dict):
        errors.append(
            "'workflow.options' must be a mapping or null, got "
            f"{type(definition.default_options).__name__} "
            f"({definition.default_options!r})."
        )

    # ``null`` and ``""`` leave a dispatch setting unset, and the step checks an
    # expression once it is resolved. An error reports only a malformed value's
    # type and length.
    for name in DISPATCH_SETTINGS:
        value = getattr(definition, f"default_{name}")
        if value is None or value == "" or (isinstance(value, str) and "{{" in value):
            continue
        problem = dispatch_setting_value_error(f"workflow.{name}", value)
        if problem is not None:
            errors.append(problem)

    return errors


def validate_workflow(definition: WorkflowDefinition) -> list[str]:
    """Validate a workflow definition and return a list of error messages.

    An empty list means the workflow is valid.
    """
    from .composition import validate_outputs

    errors: list[str] = validate_outputs(definition.outputs)

    # -- Schema version ---------------------------------------------------
    # str() so an unquoted ``schema_version: 1.0`` (YAML float) is accepted —
    # rejecting it would print "Unsupported schema_version 1.0. Expected '1.0'."
    if str(definition.schema_version) != "1.0":
        errors.append(
            f"Unsupported schema_version {definition.schema_version!r}. "
            f"Expected '1.0'."
        )

    # -- Top-level fields -------------------------------------------------
    # YAML parses unquoted scalars like ``id: 123`` or ``version: 1.0`` as
    # int/float; check types before regex/string operations so authoring
    # mistakes surface as validation errors instead of tracebacks. Only
    # ``None``/empty-string count as missing so falsey non-strings
    # (``id: 0``, ``name: false``) still get the typed error.
    if definition.id is None or definition.id == "":
        errors.append("Workflow is missing 'workflow.id'.")
    elif not isinstance(definition.id, str):
        errors.append(
            f"'workflow.id' must be a string, got "
            f"{type(definition.id).__name__} ({definition.id!r})."
        )
    elif not _ID_PATTERN.fullmatch(definition.id):
        errors.append(
            f"Workflow ID {definition.id!r} must be lowercase alphanumeric "
            f"with hyphens."
        )

    if definition.name is None or definition.name == "":
        errors.append("Workflow is missing 'workflow.name'.")
    elif not isinstance(definition.name, str):
        errors.append(
            f"'workflow.name' must be a string, got "
            f"{type(definition.name).__name__} ({definition.name!r})."
        )

    if definition.version is None or definition.version == "":
        errors.append("Workflow is missing 'workflow.version'.")
    elif not isinstance(definition.version, str):
        errors.append(
            f"'workflow.version' must be a string, got "
            f"{type(definition.version).__name__} ({definition.version!r}) — "
            f'quote it in YAML (version: "1.0.0").'
        )
    elif not _is_valid_workflow_version(definition.version):
        errors.append(
            f"Workflow version {definition.version!r} is not valid "
            f"semantic versioning (expected X.Y.Z)."
        )

    # Workflow-level dispatch defaults are inherited by command and prompt
    # steps. Validate their shapes before an invalid value reaches dispatch, or
    # (for options) is silently normalized away during construction.
    errors.extend(_dispatch_default_errors(definition))

    # -- Inputs -----------------------------------------------------------
    if not isinstance(definition.inputs, dict):
        errors.append("'inputs' must be a mapping (or omitted).")
    else:
        for input_name, input_def in definition.inputs.items():
            if not isinstance(input_def, dict):
                errors.append(f"Input {input_name!r} must be a mapping.")
                continue
            input_type = input_def.get("type")
            if input_type and input_type not in ("string", "number", "boolean"):
                errors.append(
                    f"Input {input_name!r} has invalid type {input_type!r}. "
                    f"Must be 'string', 'number', or 'boolean'."
                )

            # ``enum`` must be a list. Checked here — not only via the
            # ``_coerce_input`` call below — because that call is reached only
            # when a ``default`` is present, and the ``integration: auto`` case
            # strips ``enum`` before coercing; a scalar/string ``enum`` on an
            # input with no default (or the auto-integration default) would
            # otherwise slip through here and then crash ``_resolve_inputs`` with
            # a raw ``TypeError`` at run time. ``None`` means "no enum".
            enum_values = input_def.get("enum")
            if enum_values is not None and not isinstance(enum_values, list):
                errors.append(
                    f"Input {input_name!r} has invalid 'enum': must be a list, "
                    f"got {type(enum_values).__name__}."
                )

            # Validate the default eagerly so authoring mistakes (e.g. a
            # default not in the declared enum, or a non-numeric default for
            # a number input) surface at install/validation time instead of
            # at workflow-execution time. ``"auto"`` for the integration
            # input is a runtime-resolved sentinel, so only the
            # enum-membership check is exempted for that exact case — the
            # declared type is still enforced (e.g. ``type: number`` paired
            # with ``default: "auto"`` is still rejected).
            enum_is_valid = enum_values is None or isinstance(enum_values, list)
            if "default" in input_def:
                default_value = input_def["default"]
                is_auto_integration = (
                    input_name == "integration" and default_value == "auto"
                )
                # Strip ``enum`` from the definition handed to ``_coerce_input``
                # when either:
                #   * this is the auto-integration sentinel (enum-membership is
                #     a runtime concern, exempted for ``"auto"``), or
                #   * the ``enum`` is malformed (non-list) and already reported
                #     above — leaving it in would make ``_coerce_input`` re-raise
                #     the same enum-shape error re-framed as an "invalid default"
                #     (a confusing duplicate).
                # Removing *only* ``enum`` (rather than skipping the check
                # entirely) preserves the default's type validation: a
                # ``type: string`` input with ``default: 5, enum: 5`` still
                # reports the wrong-typed default alongside the enum error,
                # instead of hiding it.
                strip_enum = is_auto_integration or not enum_is_valid
                validation_input_def: dict[str, Any] = input_def
                if strip_enum and "enum" in input_def:
                    validation_input_def = {
                        key: value
                        for key, value in input_def.items()
                        if key != "enum"
                    }
                try:
                    WorkflowEngine._coerce_input(
                        input_name, default_value, validation_input_def
                    )
                except ValueError as exc:
                    errors.append(
                        f"Input {input_name!r} has invalid default: {exc}"
                    )

    # -- Requires ---------------------------------------------------------
    # ``requires`` declares advisory pre-conditions (the spec-kit version and
    # integrations a workflow expects). Only a fixed set of keys is recognized;
    # reject anything else so authoring typos surface here instead of being
    # silently ignored at runtime. In particular ``requires.permissions`` is
    # rejected explicitly: it reads like a runtime capability gate, but no such
    # gate exists — a ``shell`` step always runs with the user's privileges, so
    # declaring it would give a false sense of sandboxing.
    #
    # Mirror ``inputs`` validation: an omitted block defaults to ``{}`` and is
    # valid, but any present-but-non-mapping value — ``requires:`` (YAML null),
    # ``requires: []`` or ``requires: ''`` — is an authoring error and must
    # surface here rather than be silently ignored at runtime.
    if not isinstance(definition.requires, dict):
        errors.append("'requires' must be a mapping (or omitted).")
    else:
        for key in definition.requires:
            if key == "permissions":
                errors.append(
                    "'requires.permissions' is not a recognized or "
                    "enforced capability gate — shell steps always run "
                    "with the user's privileges. Remove it and gate "
                    "sensitive steps with a 'gate' step instead."
                )
            elif key not in _RECOGNIZED_REQUIRES_KEYS:
                errors.append(
                    f"Unknown 'requires' key {key!r}. Recognized keys: "
                    f"{', '.join(sorted(_RECOGNIZED_REQUIRES_KEYS))}."
                )

    # -- Steps ------------------------------------------------------------
    if not isinstance(definition.steps, list):
        errors.append("'steps' must be a list.")
        return errors
    if not definition.steps:
        errors.append("Workflow has no steps defined.")

    seen_ids: set[str] = set()
    # ``input_defs`` maps declared workflow input names to their definitions —
    # used by ``_validate_steps`` to cross-reference gate ``verdict_input``
    # bindings (both that the name exists and that its ``enum`` permits the
    # reset sentinel). ``None`` means the inputs block itself is malformed
    # (already reported above); the cross-check is then disabled so one
    # authoring mistake does not cascade into N spurious "undeclared" errors.
    input_defs: dict[str, Any] | None = (
        dict(definition.inputs) if isinstance(definition.inputs, dict) else None
    )
    _validate_steps(definition.steps, seen_ids, errors, input_defs)

    return errors


def _validate_steps(
    steps: list[dict[str, Any]],
    seen_ids: set[str],
    errors: list[str],
    input_defs: dict[str, Any] | None = None,
    inside_fan_out: bool = False,
) -> None:
    """Recursively validate a list of steps.

    ``input_defs`` maps declared workflow input names to their definitions (or
    is ``None`` when the inputs block is malformed). ``inside_fan_out`` is
    threaded through nested control-flow steps so gate verdict bindings can be
    rejected anywhere inside a fan-out template.
    """
    from . import STEP_REGISTRY

    for step_config in steps:
        if not isinstance(step_config, dict):
            errors.append(f"Step must be a mapping, got {type(step_config).__name__}.")
            continue

        step_id = step_config.get("id")
        if step_id is None or step_id == "":
            errors.append("Step is missing 'id' field.")
            continue
        if not isinstance(step_id, str):
            errors.append(
                f"Step ID must be a string, got "
                f"{type(step_id).__name__} ({step_id!r})."
            )
            continue

        if ":" in step_id:
            errors.append(
                f"Step ID {step_id!r} contains ':' which is reserved "
                f"for engine-generated nested IDs (parentId:childId)."
            )

        if step_id in seen_ids:
            errors.append(f"Duplicate step ID {step_id!r}.")
        seen_ids.add(step_id)

        # Determine step type
        step_type = step_config.get("type", "command")
        if not isinstance(step_type, str):
            # Registry keys are strings. Checking an unhashable YAML value
            # (for example ``type: [shell]`` or a mapping) against the set
            # below raises a raw TypeError before validation can report the
            # authoring mistake. Guard every non-string shape first, matching
            # the typed validation already applied to workflow and step IDs.
            errors.append(
                f"Step {step_id!r}: 'type' must be a string, got "
                f"{type(step_type).__name__} ({step_type!r})."
            )
            continue
        if step_type not in _get_valid_step_types():
            errors.append(
                f"Step {step_id!r} has invalid type {step_type!r}."
            )
            continue

        # Delegate to step-specific validation
        step_impl = STEP_REGISTRY.get(step_type)
        if step_impl:
            step_errors = step_impl.validate(step_config)
            errors.extend(step_errors)

        if step_type == "slot" and inside_fan_out:
            errors.append(
                f"Slot step {step_id!r} is not supported inside fan-out "
                "templates because overlays cannot address runtime-multiplied "
                "templates."
            )

        # Validate optional `continue_on_error` field. The engine honours
        # this on any step that returns StepStatus.FAILED so the pipeline can route
        # around the failure via a downstream `if` or `switch` (or a
        # `gate` that surfaces the failure to the operator via message
        # interpolation). The field must be a literal boolean —
        # coercion from truthy strings is deliberately not supported so
        # authoring mistakes surface at validation time rather than
        # silently changing run semantics.
        if "continue_on_error" in step_config:
            coe = step_config["continue_on_error"]
            if not isinstance(coe, bool):
                errors.append(
                    f"Step {step_id!r}: 'continue_on_error' must be a "
                    f"boolean, got {type(coe).__name__}."
                )

        # Fan-in: every wait_for id must reference a step declared at or before
        # this point. An id not yet seen is either a typo (unknown step) or a
        # forward reference (the target runs after this fan-in, so its results
        # cannot exist yet) — both are wiring errors that previously surfaced as
        # a silent empty result + COMPLETED. A step that is declared but only
        # conditionally executed (e.g. inside an if/switch branch) is still
        # "seen" here, so a legitimately-empty result at runtime stays valid.
        if step_type == "fan-in":
            wait_for = step_config.get("wait_for")
            if isinstance(wait_for, list):
                for wid in wait_for:
                    if not isinstance(wid, str):
                        # A non-string entry (e.g. YAML `wait_for: [123]`) can
                        # never match a real step id, so the join is silently
                        # empty at runtime — surface it as a wiring error.
                        errors.append(
                            f"Fan-in step {step_id!r}: 'wait_for' entries must "
                            f"be step-id strings, got {type(wid).__name__} "
                            f"({wid!r})."
                        )
                    elif wid == step_id:
                        # The fan-in's own id is already in seen_ids by now, so
                        # a self-reference would pass the membership check below
                        # while still producing an empty join at runtime.
                        errors.append(
                            f"Fan-in step {step_id!r}: 'wait_for' references "
                            f"itself; a fan-in cannot wait for its own results."
                        )
                    elif wid not in seen_ids:
                        errors.append(
                            f"Fan-in step {step_id!r}: 'wait_for' references "
                            f"unknown or not-yet-declared step id {wid!r}."
                        )

        # Gate verdict_input: fan-out items cannot bind shared workflow inputs
        # as per-item verdicts. Outside fan-out, the binding must reference a
        # declared workflow input because ``_resolve_inputs`` drops undeclared
        # names at both initial run and resume. Only check a non-empty string;
        # malformed shapes are already reported by ``GateStep.validate()``.
        if step_type == "gate":
            verdict_input = step_config.get("verdict_input")
            if isinstance(verdict_input, str) and verdict_input:
                if inside_fan_out:
                    errors.append(
                        f"Gate step {step_id!r}: 'verdict_input' is not "
                        "supported inside fan-out templates."
                    )
                elif input_defs is not None and verdict_input not in input_defs:
                    errors.append(
                        f"Gate step {step_id!r}: 'verdict_input' references "
                        f"undeclared input {verdict_input!r}."
                    )
                elif input_defs is not None:
                    # ``on_reject: retry`` resets the bound input to "" before
                    # pausing, and every later resume re-resolves the persisted
                    # inputs through ``_coerce_input``. If the input declares an
                    # ``enum`` that omits "", that reset value is instantly
                    # illegal: the run pauses fine, but the next resume that
                    # supplies any input raises "value '' not in allowed
                    # values", and no verdict can be routed through the gate
                    # again. Require the enum to admit the sentinel so the
                    # retry cycle the field advertises is actually reachable.
                    verdict_def = input_defs.get(verdict_input)
                    enum_values = (
                        verdict_def.get("enum")
                        if isinstance(verdict_def, dict)
                        else None
                    )
                    if (
                        step_config.get("on_reject") == "retry"
                        and isinstance(enum_values, list)
                        and "" not in enum_values
                    ):
                        errors.append(
                            f"Gate step {step_id!r}: on_reject='retry' resets "
                            f"verdict input {verdict_input!r} to '' when the "
                            f"gate is rejected, but that input's 'enum' does "
                            f"not allow ''. Add '' to the enum or use "
                            f"on_reject='abort'/'skip'."
                        )

        # Recursively validate nested steps
        for nested_key in ("then", "else", "steps"):
            nested = step_config.get(nested_key)
            if isinstance(nested, list):
                _validate_steps(
                    nested,
                    seen_ids,
                    errors,
                    input_defs,
                    inside_fan_out=inside_fan_out,
                )

        # Validate switch cases
        cases = step_config.get("cases")
        if isinstance(cases, dict):
            for _case_key, case_steps in cases.items():
                if isinstance(case_steps, list):
                    _validate_steps(
                        case_steps,
                        seen_ids,
                        errors,
                        input_defs,
                        inside_fan_out=inside_fan_out,
                    )

        # Validate switch default
        default = step_config.get("default")
        if isinstance(default, list):
            _validate_steps(
                default,
                seen_ids,
                errors,
                input_defs,
                inside_fan_out=inside_fan_out,
            )

        # Validate fan-out nested step (template — not added to seen_ids
        # since the engine generates parentId:templateId:index at runtime)
        fan_step = step_config.get("step")
        if isinstance(fan_step, dict):
            fan_errors: list[str] = []
            _validate_steps(
                [fan_step],
                set(),
                fan_errors,
                input_defs,
                inside_fan_out=True,
            )
            errors.extend(fan_errors)


# -- Run State Persistence ------------------------------------------------


class RunState:
    """Manages workflow run state for persistence and resume."""

    # ``run_id`` is interpolated into a filesystem path (``runs/<run_id>``)
    # by both ``save()`` and ``load()``. Constrain it to a charset that
    # cannot contain path separators (``/`` ``\``), parent-directory
    # segments (``..``), or NULs — anything that could escape the
    # ``.specify/workflows/runs/`` directory or be mis-interpreted by the
    # filesystem. The first-character anchor blocks IDs that start with
    # ``-`` (which would be mistaken for a CLI flag in error messages
    # and shell completions).
    _RUN_ID_PATTERN = re.compile(r"^[a-zA-Z0-9][a-zA-Z0-9_-]*$")

    @classmethod
    def _validate_run_id(cls, run_id: str) -> None:
        """Raise ``ValueError`` if ``run_id`` is not a safe path component.

        This is the single source of truth for what counts as a valid
        ``run_id``. ``__init__`` calls it to reject malformed IDs at
        construction time; ``load`` calls it *before* interpolating the
        ID into a path so a malicious value cannot probe or read files
        outside ``.specify/workflows/runs/<run_id>/``.
        """
        if not isinstance(run_id, str) or not cls._RUN_ID_PATTERN.fullmatch(run_id):
            raise ValueError(
                f"Invalid run_id {run_id!r}: must be alphanumeric with "
                "hyphens/underscores only (and must start with an "
                "alphanumeric character)."
            )

    @staticmethod
    def _validate_installed_origin(
        installed_workflow_id: str | None,
        installed_registry_root: str | None,
    ) -> None:
        """Validate persisted installed-workflow ownership metadata."""
        if installed_workflow_id is not None:
            if not isinstance(installed_workflow_id, str):
                raise ValueError(
                    "Invalid run state: 'installed_workflow_id' must be a "
                    f"string or null, got {type(installed_workflow_id).__name__}"
                )
            if not _ID_PATTERN.fullmatch(installed_workflow_id):
                raise ValueError(
                    "Invalid run state: 'installed_workflow_id' must be a "
                    "lowercase alphanumeric workflow ID with hyphens"
                )
        if installed_registry_root is not None:
            if not isinstance(installed_registry_root, str):
                raise ValueError(
                    "Invalid run state: 'installed_registry_root' must be a "
                    f"string or null, got {type(installed_registry_root).__name__}"
                )
            if not installed_registry_root or not Path(
                installed_registry_root
            ).is_absolute():
                raise ValueError(
                    "Invalid run state: 'installed_registry_root' must be "
                    "an absolute path or null"
                )
            if installed_workflow_id is None:
                raise ValueError(
                    "Invalid run state: 'installed_registry_root' requires "
                    "'installed_workflow_id'"
                )

    def __init__(
        self,
        run_id: str | None = None,
        workflow_id: str = "",
        project_root: Path | None = None,
        installed_workflow_id: str | None = None,
        installed_registry_root: str | None = None,
        installed_origin_tracked: bool = True,
    ) -> None:
        # ``run_id is None`` (omitted) → auto-generate. An explicit empty
        # string is *not* the same as "omitted" and must be validated like
        # any other caller-provided value — otherwise ``__init__("")``
        # would silently substitute a UUID while ``load("")`` rejects, and
        # the two entry points would diverge on the empty-string vector.
        if run_id is None:
            self.run_id = str(uuid.uuid4())[:8]
        else:
            self.run_id = run_id
        self._validate_run_id(self.run_id)
        self._validate_installed_origin(
            installed_workflow_id, installed_registry_root
        )
        self.workflow_id = workflow_id
        self.project_root = project_root or Path(".")
        # Identifies the installed workflow (if any) this run was started
        # from, and the project root that owns its registry — set by
        # execute() when the source was resolved to an installed ID (see
        # workflow_run's ownership mapping). None for a direct/non-installed
        # YAML source. ``installed_origin_tracked`` distinguishes those
        # explicit None values from legacy state files that predate both
        # fields, allowing the CLI to conservatively infer same-project
        # registry ownership before resuming.
        self.installed_workflow_id = installed_workflow_id
        self.installed_registry_root = installed_registry_root
        self.installed_origin_tracked = installed_origin_tracked
        self.status = RunStatus.CREATED
        self.current_step_index = 0
        self.current_step_id: str | None = None
        self.step_results: dict[str, dict[str, Any]] = {}
        self.execution: dict[str, Any] | None = None
        self._checkpoint_failed = False
        # The exception this process just recorded as the run's failure (never
        # persisted), so the CLI can tell it apart from an older failure.
        self._recorded_exception: BaseException | None = None
        # Guards step_results mutation and save() so a concurrent fan-out cannot
        # mutate the dict while save() is serializing it (which would raise
        # "dictionary changed size during iteration").
        self._lock = threading.RLock()
        # Reentrant so an execution transition can update views and call save()
        # under the same lock. Step implementations run outside that lock.
        # Serializes append_log's list append + log.jsonl write so concurrent
        # fan-out workers cannot interleave or corrupt log lines. append_log
        # takes _lock first to observe a checkpoint failure atomically, so the
        # order is always _lock -> _log_lock and the two cannot deadlock.
        self._log_lock = threading.Lock()
        self.inputs: dict[str, Any] = {}
        self.workflow_dir: str | None = None
        self.created_at = datetime.now(timezone.utc).isoformat()
        self.updated_at = self.created_at
        self.log_entries: list[dict[str, Any]] = []
        self.error: str | None = None

    @property
    def runs_dir(self) -> Path:
        return self.project_root / ".specify" / "workflows" / "runs" / self.run_id

    @property
    def definition_path(self) -> Path:
        """Snapshot of the workflow definition the run was started with.

        Storage contract: ``resume`` and ``specify workflow definition`` both
        read this file, so its location and persisted shape must not change.
        """
        return self.runs_dir / "workflow.yml"

    def load_definition(self) -> WorkflowDefinition:
        """Load the definition persisted when this run started.

        Raises ``FileNotFoundError`` if no snapshot exists and ``ValueError``
        for invalid YAML or a non-mapping document. Never consults the
        installed workflow.
        """
        return WorkflowDefinition.from_yaml(self.definition_path)

    def load_workflow_scopes(
        self,
    ) -> list[tuple[list[str], str, WorkflowDefinition]]:
        """Bound workflow calls as ``(scope_path, workflow_id, definition)``.

        Returned in execution order, with the same ``scope_path`` and
        ``workflow_id`` that ``status`` reports. Empty when the run has no
        execution tree. Read-only: the tree is structurally validated but never
        cross-checked against the root workflow snapshot.
        Raises ``ValueError`` if the tree or a frozen definition is unusable.
        """
        tree = self.execution
        if tree is None:
            return []
        from ._execution import bound_scopes, validate_execution

        validate_execution(tree)
        scopes = []
        for path, binding, _ in bound_scopes(tree):
            scopes.append(
                (
                    path,
                    binding["workflow"],
                    WorkflowDefinition.from_string(binding["definition"]),
                )
            )
        return scopes

    def save(self) -> None:
        """Persist current state to disk.

        Held under the run lock and written atomically (temp file + ``os.replace``)
        so a concurrent fan-out can neither mutate ``step_results`` mid-serialization
        nor leave a reader observing a half-written file. Racing writers only
        contend to be last; they never corrupt.
        """
        runs_dir = self.runs_dir
        runs_dir.mkdir(parents=True, exist_ok=True)

        with self._lock:
            if self._checkpoint_failed:
                from ._execution import CheckpointError

                raise CheckpointError("A previous checkpoint failed; reload the run")
            # Stamp updated_at inside the lock so the timestamp matches the
            # snapshot this thread serializes (concurrent savers don't race it).
            self.updated_at = datetime.now(timezone.utc).isoformat()
            state_data = {
                "run_id": self.run_id,
                "workflow_id": self.workflow_id,
                "installed_workflow_id": self.installed_workflow_id,
                "installed_registry_root": self.installed_registry_root,
                "status": self.status.value,
                "current_step_index": self.current_step_index,
                "current_step_id": self.current_step_id,
                "step_results": self.step_results,
                "workflow_dir": self.workflow_dir,
                "created_at": self.created_at,
                "updated_at": self.updated_at,
                "error": self.error,
                "inputs": self.inputs,
            }
            if self.execution is not None:
                state_data["execution"] = self.execution
            try:
                self._atomic_write_json(runs_dir / "state.json", state_data)
                self._atomic_write_json(runs_dir / "inputs.json", {"inputs": self.inputs})
            except Exception as exc:
                # Only write failures poison the instance. A graceful interrupt
                # (KeyboardInterrupt) propagates unchanged: during step
                # execution, execute()/resume() pause the run and re-save from
                # memory. The setup save before execution is outside that
                # handler; an interrupt after it replaces state.json leaves the
                # run `running`.
                from ._execution import CheckpointError

                self._checkpoint_failed = True
                raise CheckpointError(str(exc)) from exc

    @staticmethod
    def _atomic_write_json(path: Path, data: dict[str, Any]) -> None:
        """Write *data* as indented JSON to *path* atomically (temp + ``os.replace``)."""
        fd, tmp = tempfile.mkstemp(
            dir=str(path.parent), prefix=f".{path.name}.", suffix=".tmp"
        )
        try:
            # Keep non-ASCII text readable in these human-auditable records;
            # backslashreplace writes a lone surrogate as its JSON \u escape.
            with os.fdopen(
                fd, "w", encoding="utf-8", errors="backslashreplace"
            ) as f:
                json.dump(data, f, indent=2, ensure_ascii=False)
            os.replace(tmp, path)
        except BaseException:
            try:
                os.unlink(tmp)
            except OSError:
                pass
            raise

    @classmethod
    def load(cls, run_id: str, project_root: Path) -> RunState:
        """Load a run state from disk.

        Validates ``run_id`` against ``_RUN_ID_PATTERN`` *before* building
        the lookup path. Without this guard, a caller passing a value like
        ``../escape`` (e.g. via ``specify workflow resume`` CLI argument)
        would interpolate path-traversal segments into
        ``runs_dir`` below, letting ``state_path.exists()`` probe arbitrary
        paths and ``json.load`` read attacker-planted JSON from outside
        the project's ``runs/`` directory. ``__init__`` already runs this
        check on the stored ``state_data["run_id"]``, but that fires
        *after* the file lookup — too late to prevent the disclosure.
        Mirrors the precedent in ``agents._ensure_within_directory``.
        """
        cls._validate_run_id(run_id)
        runs_dir = project_root / ".specify" / "workflows" / "runs" / run_id
        state_path = runs_dir / "state.json"

        try:
            with open(state_path, encoding="utf-8") as f:
                state_data = _safe_json_load(f, f"run state for {run_id}")
        except FileNotFoundError:
            msg = f"Run state not found: {state_path}"
            raise FileNotFoundError(msg)
        if not isinstance(state_data, dict):
            raise ValueError("Invalid run state: expected a JSON object")
        missing_fields = [
            field
            for field in ("run_id", "workflow_id", "status")
            if field not in state_data
        ]
        if missing_fields:
            raise ValueError(
                "Invalid run state: missing required field(s): "
                + ", ".join(missing_fields)
            )
        if state_data["run_id"] != run_id:
            raise ValueError(
                f"Invalid run state: stored run_id {state_data['run_id']!r} "
                f"does not match requested run_id {run_id!r}"
            )

        workflow_id = state_data["workflow_id"]
        if not isinstance(workflow_id, str) or not _ID_PATTERN.fullmatch(
            workflow_id
        ):
            raise ValueError(
                "Invalid run state: 'workflow_id' must be a lowercase "
                "alphanumeric workflow ID with hyphens"
            )

        has_installed_workflow_id = "installed_workflow_id" in state_data
        has_installed_registry_root = "installed_registry_root" in state_data
        if has_installed_workflow_id != has_installed_registry_root:
            raise ValueError(
                "Invalid run state: installed workflow origin fields must "
                "either both be present or both be absent"
            )

        installed_workflow_id = state_data.get("installed_workflow_id")
        installed_registry_root = state_data.get("installed_registry_root")

        step_results = state_data.get("step_results", {})
        if not isinstance(step_results, dict):
            raise ValueError(
                "Invalid run state: 'step_results' must be a JSON object"
            )
        for step_id, result in step_results.items():
            if not isinstance(result, dict):
                raise ValueError(
                    "Invalid run state: step_results record "
                    f"{step_id!r} must be a JSON object"
                )

        state = cls(
            run_id=state_data["run_id"],
            workflow_id=workflow_id,
            project_root=project_root,
            installed_workflow_id=installed_workflow_id,
            installed_registry_root=installed_registry_root,
            installed_origin_tracked=has_installed_workflow_id,
        )
        state.status = RunStatus(state_data["status"])

        # Validate the index shape before restoring it. The upper bound cannot
        # be checked until resume() loads the workflow definition and is handled
        # there. Reject bool explicitly because it subclasses int; otherwise a
        # malformed value could fail during slicing or resume from the wrong step.
        current_step_index = state_data.get("current_step_index", 0)
        if (
            isinstance(current_step_index, bool)
            or not isinstance(current_step_index, int)
            or current_step_index < 0
        ):
            raise ValueError(
                "Invalid run state: 'current_step_index' must be a "
                f"non-negative integer, got {current_step_index!r}"
            )
        state.current_step_index = current_step_index
        state.current_step_id = state_data.get("current_step_id")
        state.step_results = step_results
        state.workflow_dir = state_data.get("workflow_dir")
        state.created_at = state_data.get("created_at", "")
        state.updated_at = state_data.get("updated_at", "")
        state.error = state_data.get("error")
        state.execution = state_data.get("execution")
        if "execution" in state_data:
            from ._execution import validate_execution

            validate_execution(state.execution)

        inputs_path = runs_dir / "inputs.json"
        if "inputs" not in state_data and inputs_path.exists():
            with open(inputs_path, encoding="utf-8") as f:
                inputs_data = _safe_json_load(f, f"run inputs for {run_id}")
            if not isinstance(inputs_data, dict):
                raise ValueError(
                    "Invalid run inputs: expected a JSON object"
                )
            inputs = inputs_data.get("inputs", {})
            if not isinstance(inputs, dict):
                raise ValueError(
                    "Invalid run inputs: 'inputs' must be a JSON object"
                )
            state.inputs = inputs

        if "inputs" in state_data:
            if not isinstance(state_data["inputs"], dict):
                raise ValueError("Invalid run inputs: 'inputs' must be a JSON object")
            state.inputs = state_data["inputs"]

        return state

    def append_log(self, entry: dict[str, Any]) -> None:
        """Append a log entry to the run log.

        Held under ``_log_lock`` so concurrent fan-out workers serialize their
        list append and ``log.jsonl`` write rather than interleaving lines.
        The checkpoint-failure check shares ``_lock`` with ``save()``, so no
        worker can log once any checkpoint of this run has failed.
        """
        entry["timestamp"] = datetime.now(timezone.utc).isoformat()
        runs_dir = self.runs_dir
        runs_dir.mkdir(parents=True, exist_ok=True)
        with self._lock:
            if self._checkpoint_failed:
                from ._execution import CheckpointError

                raise CheckpointError("A previous checkpoint failed; reload the run")
            with self._log_lock:
                self.log_entries.append(entry)
                with open(
                    runs_dir / "log.jsonl",
                    "a",
                    encoding="utf-8",
                    errors="backslashreplace",
                ) as f:
                    f.write(json.dumps(entry, ensure_ascii=False) + "\n")


# -- Workflow Engine ------------------------------------------------------


class WorkflowEngine:
    """Orchestrator that loads, validates, and executes workflow definitions."""

    def __init__(self, project_root: Path | None = None) -> None:
        self.project_root = project_root or Path(".")
        self.on_step_start: Any = None  # Callable[[str, str], None] | None
        # Serializes on_step_start so a concurrent fan-out can't interleave the
        # callback's output (the CLI sets it to a console.print lambda). Uncontended
        # for sequential runs.
        self._callback_lock = threading.Lock()
        self._execution_state: ContextVar[RunState | None] = ContextVar(
            "workflow_execution_state", default=None
        )

    def _load_integrations(self) -> None:
        from ..integrations import load_installed_integrations
        from ..integrations.installer import IntegrationInstallError

        try:
            load_installed_integrations(self.project_root)
        except OSError as exc:
            raise IntegrationInstallError(f"Cannot load installed integrations: {exc}") from exc

    def load_workflow(self, source: str | Path) -> WorkflowDefinition:
        """Load a workflow from an installed ID or a local YAML path.

        Parameters
        ----------
        source:
            Either a workflow ID (looked up in the installed workflows
            directory) or a path to a YAML file.

        Returns
        -------
        A parsed ``WorkflowDefinition`` (not yet validated; call
        ``validate_workflow()`` or ``engine.validate()`` separately).

        Raises
        ------
        FileNotFoundError:
            If the workflow file cannot be found.
        ValueError:
            If the workflow YAML is invalid.
        """
        from .overlay import WorkflowResolver

        path = Path(source).expanduser()

        # Try as a direct file path first
        if path.suffix.lower() in (".yml", ".yaml") and path.is_file():
            return WorkflowDefinition.from_yaml(path)

        # Try as an installed workflow ID, resolving any overlays.
        resolver = WorkflowResolver(self.project_root)
        try:
            return resolver.resolve(str(source))
        except FileNotFoundError:
            # Fall back to the direct workflow.yml path so callers still get
            # the original error when the workflow id is not installed.
            pass

        # Legacy direct path check for workflows installed without registry entries.
        installed_path = (
            self.project_root
            / ".specify"
            / "workflows"
            / str(source)
            / "workflow.yml"
        )
        if installed_path.exists():
            return WorkflowDefinition.from_yaml(installed_path)

        msg = f"Workflow not found: {source}"
        raise FileNotFoundError(msg)

    def validate(self, definition: WorkflowDefinition) -> list[str]:
        """Validate a workflow definition."""
        return validate_workflow(definition)

    def execute(
        self,
        definition: WorkflowDefinition,
        inputs: dict[str, Any] | None = None,
        run_id: str | None = None,
        installed_workflow_id: str | None = None,
        installed_registry_root: Path | None = None,
    ) -> RunState:
        """Execute a workflow definition.

        Parameters
        ----------
        definition:
            The validated workflow definition.
        inputs:
            User-provided input values.
        run_id:
            Optional run ID (uses SPECKIT_WORKFLOW_RUN_ID when set, otherwise auto-generated).
        installed_workflow_id, installed_registry_root:
            When the run was started from an installed workflow (as opposed
            to a direct/non-installed YAML source), identifies it and its
            owning registry root so a later ``resume`` can re-check the
            registry's current disabled state before continuing — see
            ``workflow_resume``.

        Returns
        -------
        The final ``RunState`` after execution completes (or pauses).
        """
        self._execution_state.set(None)
        self._load_integrations()
        dispatch_default_errors = _dispatch_default_errors(definition)
        if dispatch_default_errors:
            raise ValueError(" ".join(dispatch_default_errors))

        from . import STEP_REGISTRY

        effective_run_id = run_id
        if effective_run_id is None:
            env_run_id = os.environ.get("SPECKIT_WORKFLOW_RUN_ID", "").strip()
            if env_run_id:
                effective_run_id = env_run_id

        state = RunState(
            run_id=effective_run_id,
            workflow_id=definition.id,
            project_root=self.project_root,
            installed_workflow_id=installed_workflow_id,
            installed_registry_root=(
                str(installed_registry_root)
                if installed_registry_root is not None
                else None
            ),
        )
        self._execution_state.set(state)

        # Validate inputs before creating or replacing any run artifacts.
        resolved_inputs = self._resolve_inputs(definition, inputs or {})

        # Persist the definition the run was started with. Storage contract
        # (see RunState.definition_path): read by resume and by
        # `specify workflow definition`; do not change location or content.
        state.runs_dir.mkdir(parents=True, exist_ok=True)
        with open(state.definition_path, "w", encoding="utf-8") as f:
            yaml.safe_dump(definition.data, f, sort_keys=False, allow_unicode=True)

        state.inputs = resolved_inputs
        workflow_dir = workflow_dir_for(definition)
        state.workflow_dir = workflow_dir
        state.status = RunStatus.RUNNING
        state.save()

        context = StepContext(
            inputs=resolved_inputs,
            default_integration=definition.default_integration,
            default_model=definition.default_model,
            default_options=definition.default_options,
            project_root=str(self.project_root),
            run_id=state.run_id,
            workflow_dir=workflow_dir,
            default_reasoning_effort=definition.default_reasoning_effort,
            default_context_size=definition.default_context_size,
        )

        # Execute steps
        try:
            self._execute_steps(definition.steps, context, state, STEP_REGISTRY)
        except KeyboardInterrupt:
            state.status = RunStatus.PAUSED
            state.append_log({"event": "workflow_interrupted"})
            state.save()
            return state
        except Exception as exc:
            if state._checkpoint_failed:
                raise
            state.status = RunStatus.FAILED
            state.error = str(exc)
            state._recorded_exception = exc
            state.append_log({"event": "workflow_failed", "error": str(exc)})
            state.save()
            raise

        if state.status == RunStatus.RUNNING:
            state.status = RunStatus.COMPLETED
        state.append_log({"event": "workflow_finished", "status": state.status.value})
        state.save()
        return state

    def resume(
        self,
        run_id: str,
        inputs: dict[str, Any] | None = None,
    ) -> RunState:
        """Resume a paused or failed workflow run.

        When ``inputs`` is provided, the values are merged over the run's
        persisted inputs and re-resolved through the same typed validation
        path used by :meth:`execute`, so the resumed step sees updated
        workflow inputs. Keys not supplied keep their persisted values; an
        empty/``None`` ``inputs`` leaves the run's inputs unchanged.
        """
        self._execution_state.set(None)
        self._load_integrations()
        state = RunState.load(run_id, self.project_root)
        self._execution_state.set(state)
        if state.status not in (RunStatus.PAUSED, RunStatus.FAILED):
            msg = f"Cannot resume run {run_id!r} with status {state.status.value!r}."
            raise ValueError(msg)

        # Load the workflow definition — try the persisted copy in the
        # run directory first so resume works even if the original
        # source (e.g. a local YAML path) is no longer available.
        try:
            definition = state.load_definition()
        except FileNotFoundError:
            definition = self.load_workflow(state.workflow_id)

        # RunState.load() rejects a non-int/negative current_step_index but
        # can't check the upper bound — the step count isn't known until the
        # workflow definition is loaded, above. An out-of-range positive
        # index (e.g. a hand-edited state.json) would otherwise slice
        # definition.steps[state.current_step_index:] into an empty list
        # below, silently completing the run without executing any step.
        if state.current_step_index >= len(definition.steps):
            msg = (
                "Invalid run state: 'current_step_index' "
                f"({state.current_step_index}) is out of range for "
                f"workflow {state.workflow_id!r} with {len(definition.steps)} "
                "step(s)."
            )
            raise ValueError(msg)

        if state.execution is not None:
            from ._execution import validate_execution

            validate_execution(
                state.execution,
                workflow_steps=definition.steps,
                current_step_index=state.current_step_index,
            )

        dispatch_default_errors = _dispatch_default_errors(definition)
        if dispatch_default_errors:
            raise ValueError(" ".join(dispatch_default_errors))

        # Merge any newly-supplied inputs over the persisted ones and
        # re-validate through the same typing path as the initial run.
        if inputs:
            state.inputs = self._merge_inputs(definition, state.inputs, inputs)

        # Restore context
        context = StepContext(
            inputs=state.inputs,
            steps=state.step_results,
            default_integration=definition.default_integration,
            default_model=definition.default_model,
            default_options=definition.default_options,
            project_root=str(self.project_root),
            run_id=state.run_id,
            is_resume=True,
            workflow_dir=state.workflow_dir,
            default_reasoning_effort=definition.default_reasoning_effort,
            default_context_size=definition.default_context_size,
        )

        from . import STEP_REGISTRY

        state.error = None
        state.status = RunStatus.RUNNING
        state.save()

        # Resume from the current step — re-execute it so gates
        # can prompt interactively again.
        remaining_steps = definition.steps[state.current_step_index :]
        step_offset = state.current_step_index

        try:
            self._execute_steps(
                remaining_steps, context, state, STEP_REGISTRY,
                step_offset=step_offset,
                rebind=bool(inputs),
            )
        except KeyboardInterrupt:
            state.status = RunStatus.PAUSED
            state.save()
            state.append_log({"event": "workflow_interrupted"})
            return state
        except Exception as exc:
            if state._checkpoint_failed:
                raise
            state.status = RunStatus.FAILED
            state.error = str(exc)
            state._recorded_exception = exc
            state.save()
            state.append_log({"event": "resume_failed", "error": str(exc)})
            raise

        if state.status == RunStatus.RUNNING:
            state.status = RunStatus.COMPLETED
        state.save()
        state.append_log({"event": "workflow_finished", "status": state.status.value})
        return state

    def _execute_steps(
        self,
        steps: list[dict[str, Any]],
        context: StepContext,
        state: RunState,
        registry: dict[str, Any],
        *,
        step_offset: int = 0,
        rebind: bool = False,
    ) -> None:
        """Execute or resume the persisted tree (legacy indices adapt once)."""
        from ._execution import Execution, active_step, new_execution
        from copy import deepcopy

        if state.execution is None:
            state.execution = new_execution(steps, step_offset, context.steps)
            state.save()
        context.steps = deepcopy(state.execution.get("initial", {}))
        tree = state.execution["sequence"]
        executor = Execution(self, state, registry, rebind=rebind)
        try:
            outcome, error = executor.run(
                tree, context, (state.workflow_id,), root=True
            )
        finally:
            active = active_step(state.execution)
            if active is not None:
                state.current_step_id = active[2]
        state.status = RunStatus.RUNNING if outcome == "completed" else RunStatus(outcome)
        state.error = error

    def _resolve_inputs(
        self,
        definition: WorkflowDefinition,
        provided: dict[str, Any],
    ) -> dict[str, Any]:
        """Resolve workflow inputs against definitions and provided values."""
        resolved: dict[str, Any] = {}
        # execute()/resume() accept UNVALIDATED definitions (load_workflow does
        # not validate). A non-mapping ``inputs:`` block (bare ``inputs:`` ->
        # None, or ``inputs: []``) is stored raw, so iterating ``.items()`` here
        # would crash the run with AttributeError. Treat a non-mapping inputs
        # block as "no inputs"; validate_workflow reports the malformed shape
        # via its own isinstance check.
        if not isinstance(definition.inputs, dict):
            return {}
        for name, input_def in definition.inputs.items():
            if not isinstance(input_def, dict):
                continue
            if name in provided:
                # Resolve sentinels for explicitly-provided values too: a
                # caller passing ``{"integration": "auto"}`` (which the
                # workflow prompt advertises as a valid value) must be
                # treated identically to omitting the input and letting the
                # default flow through, so dispatch never sees the literal
                # sentinel.
                value = self._resolve_default(name, provided[name])
            elif "default" in input_def:
                value = self._resolve_default(name, input_def["default"])
            elif input_def.get("required", False):
                msg = f"Required input {name!r} not provided."
                raise ValueError(msg)
            else:
                continue

            # When the ``integration`` default could not be resolved against
            # project state and falls back to the literal ``"auto"``
            # sentinel, strip ``enum`` from the input definition before
            # coercion so a workflow that lists specific integrations in
            # ``enum`` does not crash at runtime on the sentinel value.
            # NOTE: only enum-membership is skipped; ``_coerce_input``
            # still enforces the declared ``type`` against the filtered
            # definition (``string`` rejects non-strings, ``number`` rejects
            # bools and uncoercible values, ``boolean`` rejects non-bools),
            # so ill-typed values still fail fast here.
            #
            # ``execute()`` accepts unvalidated definitions, so a malformed
            # (non-list) ``enum`` can reach here. Only strip a *list* ``enum``:
            # a scalar/string ``enum`` must stay in the definition so
            # ``_coerce_input`` raises the clean shape ``ValueError`` instead of
            # being silently exempted by the ``auto`` membership skip (which
            # would otherwise let ``enum: 5`` resolve successfully).
            coerce_input_def = input_def
            if (
                name == "integration"
                and value == "auto"
                and isinstance(input_def.get("enum"), list)
            ):
                coerce_input_def = {
                    key: val
                    for key, val in input_def.items()
                    if key != "enum"
                }
            resolved[name] = self._coerce_input(name, value, coerce_input_def)
        return resolved

    def _merge_inputs(
        self,
        definition: WorkflowDefinition,
        previous: dict[str, Any],
        updates: dict[str, Any],
    ) -> dict[str, Any]:
        """Resolve updates over an existing input snapshot."""
        return self._resolve_inputs(definition, {**previous, **updates})

    def _resolve_default(self, name: str, default: Any) -> Any:
        """Resolve special default sentinels against project state.

        For the ``integration`` input, ``"auto"`` resolves to the integration
        recorded in ``.specify/integration.json`` so workflows dispatch to the
        AI the project was actually initialized with, instead of a hardcoded
        value baked into the workflow YAML.
        """
        if name == "integration" and default == "auto":
            resolved = self._load_project_integration()
            if resolved is not None:
                return resolved
        return default

    def _load_project_integration(self) -> str | None:
        """Read the default integration key from ``.specify/integration.json``.

        Delegates parsing and schema validation to
        :func:`try_read_integration_json` — the same low-level helper used by
        the CLI — so the engine cannot drift from CLI behavior on the parse
        path. Returns ``None`` when the file is missing, malformed, or
        written by a newer CLI; callers fall back to the literal default.
        """
        state, error = try_read_integration_json(self.project_root)
        if state is None or error is not None:
            return None
        return default_integration_key(state)

    @staticmethod
    def _coerce_input(
        name: str, value: Any, input_def: dict[str, Any]
    ) -> Any:
        """Coerce a provided input value to the declared type."""
        input_type = input_def.get("type", "string")
        enum_values = input_def.get("enum")

        # ``enum`` must be a list. A scalar (``enum: 5``, ``enum: true``) makes
        # the ``value not in enum_values`` membership test below raise a raw
        # ``TypeError`` ("argument of type 'int' is not ... iterable"), which
        # escapes ``validate_workflow``'s ``except ValueError`` and breaks its
        # "return errors, never raise" contract — and crashes ``_resolve_inputs``
        # outright at run time. A bare string is just as wrong: ``value in "abc"``
        # is a silent substring/character test, not enum membership. Require a
        # list so both forms fail fast with a clear message. ``None`` means "no
        # enum" and is left alone.
        if enum_values is not None and not isinstance(enum_values, list):
            msg = (
                f"Input {name!r} has invalid 'enum': must be a list, got "
                f"{type(enum_values).__name__}."
            )
            raise ValueError(msg)

        if input_type == "number":
            # Reject bools explicitly: ``bool`` is a subclass of ``int`` so
            # ``float(True)`` succeeds and would silently coerce a YAML
            # authoring mistake like ``type: number`` + ``default: true``
            # into ``1``. Fail fast instead.
            if isinstance(value, bool):
                msg = f"Input {name!r} expected a number, got {value!r}."
                raise ValueError(msg)
            try:
                # Preserve integers (including CLI strings) before float can
                # round identifiers or timestamps above 2**53.
                if isinstance(value, (str, int)):
                    try:
                        value = int(value)
                    except ValueError:
                        value = float(value)
                else:
                    value = float(value)
                if value == int(value):
                    value = int(value)
            except (ValueError, TypeError, OverflowError):
                # OverflowError: `int(value)` raises it for an infinite float
                # (e.g. a `default: .inf` authoring mistake), which would
                # otherwise escape validate_workflow's `except ValueError` and
                # break its "return errors, never raise" contract. Surface it as
                # the same clean "expected a number" error as NaN does.
                msg = f"Input {name!r} expected a number, got {value!r}."
                raise ValueError(msg) from None
        elif input_type == "boolean":
            if isinstance(value, str):
                if value.lower() in ("true", "1", "yes"):
                    value = True
                elif value.lower() in ("false", "0", "no"):
                    value = False
                else:
                    msg = f"Input {name!r} expected a boolean, got {value!r}."
                    raise ValueError(msg)
            elif not isinstance(value, bool):
                msg = f"Input {name!r} expected a boolean, got {value!r}."
                raise ValueError(msg)
        elif input_type == "string":
            # Without this, ``type: string`` accepts any Python value
            # (numbers, lists, dicts) because nothing else rejects it —
            # YAML ``default: 5`` would slip through. Require an actual
            # string so authoring mistakes fail at resolve time.
            if not isinstance(value, str):
                msg = f"Input {name!r} expected a string, got {value!r}."
                raise ValueError(msg)

        if enum_values is not None and value not in enum_values:
            msg = (
                f"Input {name!r} value {value!r} not in allowed "
                f"values: {enum_values}."
            )
            raise ValueError(msg)

        return value

    def list_runs(self) -> list[dict[str, Any]]:
        """List all workflow runs in the project."""
        runs_dir = self.project_root / ".specify" / "workflows" / "runs"
        if not runs_dir.exists():
            return []

        runs: list[dict[str, Any]] = []
        for run_dir in sorted(runs_dir.iterdir()):
            if not run_dir.is_dir():
                continue
            state_path = run_dir / "state.json"
            if state_path.exists():
                try:
                    with open(state_path, encoding="utf-8") as f:
                        state_data = json.load(f)
                except (json.JSONDecodeError, OSError, UnicodeDecodeError):
                    continue
                if not isinstance(state_data, dict) or "run_id" not in state_data:
                    continue
                runs.append(state_data)
        return runs


class WorkflowAbortError(Exception):
    """Raised when a workflow is aborted (e.g., gate rejection)."""


===== ARQUIVO: src/specify_cli/workflows/mcp_list.py =====
"""Strict MCP projection of the shared installed-workflow list operation."""

from __future__ import annotations

import logging
from collections.abc import Callable
from dataclasses import asdict
from pathlib import Path
from typing import Annotated, Any, Literal

from mcp.server import MCPServer
from mcp.types import CallToolResult, TextContent, ToolAnnotations
from pydantic import BaseModel, ConfigDict, Field

from . import _operation_list as operation

logger = logging.getLogger(__name__)
_MAX_WIRE_RESPONSE_BYTES = 1024 * 1024
_WIRE_ENVELOPE_RESERVE_BYTES = 1024
WorkflowListLimit = Annotated[
    int, Field(strict=True, ge=1, le=operation.WORKFLOW_LIST_MAX_LIMIT)
]
WorkflowProjectDirectory = Annotated[str, Field(strict=True)]


class WorkflowListToolInput(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    project_directory: WorkflowProjectDirectory | None = None
    limit: WorkflowListLimit = 100


class WorkflowEntryResult(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    kind: Literal["workflow"]
    id: str
    name: str
    version: str
    description: str | None
    enabled: bool


class WorkflowWarningResult(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    kind: Literal["warning"]
    code: Literal["invalid_registry_entry"]
    workflow_id: str
    message: str


class WorkflowListToolResult(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    items: list[
        Annotated[
            WorkflowEntryResult | WorkflowWarningResult, Field(discriminator="kind")
        ]
    ] = Field(max_length=operation.WORKFLOW_LIST_MAX_LIMIT)
    truncated: bool


WorkflowListCallResult = Annotated[CallToolResult, WorkflowListToolResult]
WorkflowListTool = Callable[[str | None, int], CallToolResult]


class _InvalidOperationResult(Exception):
    """The shared outcome does not match the declared result contract."""


def _convert_result(
    result: operation.WorkflowListResult,
    *,
    requested_limit: int,
) -> WorkflowListToolResult:
    try:
        if not isinstance(result, operation.WorkflowListResult):
            raise TypeError("Expected WorkflowListResult")
        if len(result.items) > requested_limit:
            raise ValueError("Operation exceeded requested limit")
        if result.truncated and len(result.items) != requested_limit:
            raise ValueError("Truncated result must fill the requested limit")
        return WorkflowListToolResult.model_validate(
            {
                "items": [asdict(item) for item in result.items],
                "truncated": result.truncated,
            },
            strict=True,
        )
    except (TypeError, ValueError, AttributeError) as exc:
        raise _InvalidOperationResult from exc


def _tool_error(code: str, message: str, *, retryable: bool = False) -> CallToolResult:
    return CallToolResult(
        content=[TextContent(type="text", text=f"{code}: {message}")],
        structured_content={
            "error": {
                "code": code,
                "message": message,
                "details": {},
                "retryable": retryable,
            }
        },
        is_error=True,
    )


def _wire_response_size(result: CallToolResult) -> int:
    return (
        len(result.model_dump_json(by_alias=True, exclude_none=True).encode("utf-8"))
        + _WIRE_ENVELOPE_RESERVE_BYTES
    )


def _response_too_large() -> CallToolResult:
    return _tool_error(
        "response_too_large",
        "Workflow list response exceeds the byte limit; retry with a smaller limit.",
        retryable=True,
    )


def create_workflow_list_tool(
    *,
    launch_directory: Path,
    max_wire_response_bytes: int = _MAX_WIRE_RESPONSE_BYTES,
) -> WorkflowListTool:
    """Bind the default project once; never change process cwd for requests."""
    launch_directory = Path(launch_directory)
    if not launch_directory.is_absolute():
        raise ValueError("MCP server launch directory must be absolute")
    if _wire_response_size(_response_too_large()) > max_wire_response_bytes:
        raise ValueError(
            "MCP response-size limit cannot hold the bounded error response"
        )

    def specify_workflow_list(
        project_directory: WorkflowProjectDirectory | None = None,
        limit: WorkflowListLimit = 100,
    ) -> WorkflowListCallResult:
        """List installed workflows and skipped-entry warnings in registry order."""
        tool_input = WorkflowListToolInput.model_validate(
            {"project_directory": project_directory, "limit": limit}, strict=True
        )
        try:
            result = operation.list_workflows(
                operation.WorkflowListRequest(
                    project_directory=(
                        launch_directory
                        if tool_input.project_directory is None
                        else Path(tool_input.project_directory)
                    ),
                    limit=tool_input.limit,
                )
            )
            payload = _convert_result(result, requested_limit=tool_input.limit)
            response = CallToolResult(
                content=[
                    TextContent(type="text", text=payload.model_dump_json(indent=2))
                ],
                structured_content=payload.model_dump(mode="json"),
                is_error=False,
            )
        except operation.WorkflowListError as exc:
            # Registry/OS exception strings can contain paths or untrusted data.
            # CLI retains its established diagnostics; MCP never exposes them.
            messages = {
                "invalid_project_directory": "project_directory must be an absolute path.",
                "not_a_spec_kit_project": "The selected directory is not a Spec Kit project.",
                "unsafe_workflow_storage": "The selected workflow storage is unsafe or unreadable.",
                "workflow_registry_read_failed": "Unable to read the workflow registry.",
                "invalid_limit": "The workflow list limit is invalid.",
            }
            response = _tool_error(
                exc.code, messages.get(exc.code, "Unable to list workflows.")
            )
        except _InvalidOperationResult:
            response = _tool_error(
                "invalid_operation_result", "The workflow list result is invalid."
            )
        except Exception:
            logger.exception("Unexpected failure in the workflow list MCP adapter.")
            response = _tool_error(
                "internal_error", "Unable to list installed workflows."
            )
        if _wire_response_size(response) > max_wire_response_bytes:
            return _response_too_large()
        return response

    return specify_workflow_list


def _lookup_registered_tool(server: MCPServer, name: str) -> Any:
    try:
        return server._tool_manager.get_tool(name)
    except Exception as exc:
        raise RuntimeError(
            "MCP SDK compatibility error: registered tool lookup failed"
        ) from exc


def register(
    server: MCPServer,
    *,
    launch_directory: Path,
    tool_name: str = "specify_workflow_list",
) -> None:
    """Register once, closing SDK argument validation as well as discovery."""
    if _lookup_registered_tool(server, tool_name) is not None:
        raise ValueError(f"MCP tool name collision: {tool_name}")
    server.add_tool(
        create_workflow_list_tool(launch_directory=launch_directory),
        name=tool_name,
        description=(
            "List installed workflows and warnings without execution or network access. "
            "limit bounds registry entries, including warnings; truncated reports omitted entries."
        ),
        annotations=ToolAnnotations(
            read_only_hint=True, idempotent_hint=True, open_world_hint=False
        ),
        structured_output=True,
    )
    try:
        tool = _lookup_registered_tool(server, tool_name)
        argument_model = tool.fn_metadata.arg_model
        argument_model.model_config["extra"] = "forbid"
        argument_model.model_rebuild(force=True)
        tool.parameters = argument_model.model_json_schema(by_alias=True)
    except Exception as exc:
        raise RuntimeError(
            "MCP SDK compatibility error while closing workflow list arguments"
        ) from exc

