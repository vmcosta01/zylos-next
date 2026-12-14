# PACOTE: Nucleo do CLI: init, seguranca de download, auth, arquivos, mcp server, versao
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/__init__.py
src/specify_cli/_agent_config.py
src/specify_cli/_assets.py
src/specify_cli/_console.py
src/specify_cli/_download_security.py
src/specify_cli/_file_handles.py
src/specify_cli/_file_policy.py
src/specify_cli/_init_options.py
src/specify_cli/_install_ignore.py
src/specify_cli/_installed_info_json.py
src/specify_cli/_installed_list_json.py
src/specify_cli/_invocation_style.py
src/specify_cli/_operation_version.py
src/specify_cli/_project.py
src/specify_cli/_toml_string.py
src/specify_cli/_utils.py
src/specify_cli/_version.py
src/specify_cli/_windows_abi.py
src/specify_cli/bundler.py
src/specify_cli/catalogs.py
src/specify_cli/command_check.py
src/specify_cli/command_init.py
src/specify_cli/command_mcp.py
src/specify_cli/command_version.py
src/specify_cli/file_helper.py
src/specify_cli/integration_runtime.py
src/specify_cli/integration_state.py
src/specify_cli/integration_status.py
src/specify_cli/markdown_sections.py
src/specify_cli/mcp_version.py
src/specify_cli/shared_infra.py
src/specify_cli/authentication/__init__.py
src/specify_cli/authentication/azure_devops.py
src/specify_cli/authentication/base.py
src/specify_cli/authentication/bitbucket.py
src/specify_cli/authentication/config.py
src/specify_cli/authentication/github.py
src/specify_cli/authentication/github_http.py
src/specify_cli/authentication/http.py
src/specify_cli/mcp_server/__init__.py
src/specify_cli/mcp_server/_worker.py
src/specify_cli/mcp_server/catalog.py
src/specify_cli/mcp_server/executor.py
src/specify_cli/mcp_server/server.py
src/specify_cli/selfs/__init__.py
src/specify_cli/selfs/command_check.py
src/specify_cli/selfs/command_upgrade.py

===== ARQUIVO: src/specify_cli/__init__.py =====
#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = [
#     "typer",
#     "rich",
#     "readchar",
#     "json5",
#     "pyyaml",
#     "packaging",
#     "mcp>=2.2.0,<3.0.0",
#     "pydantic>=2.13.0,<3.0.0",
# ]
# ///
"""
Specify CLI - Setup tool for Specify projects

Usage:
    uvx specify-cli.py init <project-name>
    uvx specify-cli.py init .
    uvx specify-cli.py init --here

Or install globally:
    uv tool install --from specify-cli.py specify-cli
    specify init <project-name>
    specify init .
    specify init --here
"""

import os
import sys
from collections.abc import Iterable
from pathlib import Path

import typer
from rich.align import Align
from rich.markup import escape as _escape_markup
from .shared_infra import (
    install_shared_infra as _install_shared_infra_impl,
    refresh_shared_templates as _refresh_shared_templates_impl,
)

from ._console import (
    BANNER as BANNER,
    TAGLINE as TAGLINE,
    BannerGroup,
    StepTracker,
    console,
    err_console,
    get_key as get_key,
    select_with_arrows as select_with_arrows,
    show_banner,
)
from ._assets import (
    _locate_bundled_extension as _locate_bundled_extension,
    _locate_bundled_preset as _locate_bundled_preset,
    _locate_bundled_workflow as _locate_bundled_workflow,
    _locate_core_pack,
    _repo_root,
    get_speckit_version as get_speckit_version,
)
from ._utils import (
    CLAUDE_LOCAL_PATH as CLAUDE_LOCAL_PATH,
    CLAUDE_NPM_LOCAL_PATH as CLAUDE_NPM_LOCAL_PATH,
    _display_project_path,
    check_tool as check_tool,
    handle_vscode_settings as handle_vscode_settings,
    merge_json_files as merge_json_files,
    run_command as run_command,
)
from ._version import (
    GITHUB_API_LATEST as GITHUB_API_LATEST,
)
from .selfs import self_app as _self_app
from .selfs import self_check as self_check
from .selfs import self_upgrade as self_upgrade
from ._agent_config import (
    AGENT_CONFIG as AGENT_CONFIG,
    DEFAULT_INIT_INTEGRATION as DEFAULT_INIT_INTEGRATION,
    DEFAULT_INIT_INTEGRATION_ENV_VAR as DEFAULT_INIT_INTEGRATION_ENV_VAR,
    SCRIPT_TYPE_CHOICES as SCRIPT_TYPE_CHOICES,
    resolve_default_init_integration as resolve_default_init_integration,
)
from ._init_options import (
    INIT_OPTIONS_FILE as INIT_OPTIONS_FILE,
    is_ai_skills_enabled as _is_ai_skills_enabled,
    load_init_options as load_init_options,
    save_init_options as save_init_options,
)

app = typer.Typer(
    name="specify",
    help="Setup tool for Specify spec-driven development projects",
    add_completion=False,
    invoke_without_command=True,
    cls=BannerGroup,
)

def _version_callback(value: bool):
    if value:
        console.print(f"specify {get_speckit_version()}")
        raise typer.Exit()

@app.callback()
def callback(
    ctx: typer.Context,
    version: bool = typer.Option(False, "--version", "-V", callback=_version_callback, is_eager=True, help="Show version and exit."),
):
    """Show banner when no subcommand is provided."""
    if ctx.invoked_subcommand is None and "--help" not in sys.argv and "-h" not in sys.argv:
        show_banner()
        console.print(Align.center("[dim]Run 'specify --help' for usage information[/dim]"))
        console.print()

def _refresh_shared_templates(
    project_path: Path,
    *,
    invoke_separator: str,
    invoke_prefix: str = "/",
    force: bool = False,
) -> None:
    """Refresh default-sensitive shared templates without touching scripts."""
    _refresh_shared_templates_impl(
        project_path,
        version=get_speckit_version(),
        core_pack=_locate_core_pack(),
        repo_root=_repo_root(),
        console=console,
        invoke_separator=invoke_separator,
        invoke_prefix=invoke_prefix,
        force=force,
    )


def _install_shared_infra(
    project_path: Path,
    script_type: str,
    tracker: StepTracker | None = None,
    force: bool = False,
    invoke_separator: str = ".",
    invoke_prefix: str = "/",
    refresh_managed: bool = False,
    refresh_hint: str | None = None,
) -> bool:
    """Install shared infrastructure files into *project_path*.

    Copies ``.specify/scripts/<variant>/`` and ``.specify/templates/`` from
    the bundled core_pack or source checkout. ``sh`` installs Bash, ``ps``
    installs PowerShell, and ``py`` installs Python plus the platform shell
    fallback. Tracks all installed files in ``speckit.manifest.json``.

    Shared scripts and page templates are processed to resolve
    ``__SPECKIT_COMMAND_<NAME>__`` placeholders using *invoke_separator*
    (``"."`` for markdown agents, ``"-"`` for skills agents).

    Overwrite policy:

    * ``force=True``  — overwrite every existing file (still skips symlinks
      to avoid following links outside the project root).
    * ``refresh_managed=True`` — overwrite only files whose on-disk hash
      still matches the previously recorded manifest hash (i.e. unmodified
      files installed by spec-kit). Files with diverging hashes are
      treated as user customizations and preserved with a warning.
    * Default — only add missing files; existing ones are skipped.

    *refresh_hint* — caller-supplied rich-text fragment shown after the
    "Preserved customized files" warning to tell the user which flag/command
    they should re-run with to overwrite their customizations. Each caller
    passes the flag that's actually valid in its CLI surface (e.g.
    ``--refresh-shared-infra`` for ``integration switch``,
    ``--force`` for ``init``/``integration upgrade``). When ``None``, no
    remediation hint is printed for customizations.

    Returns ``True`` on success.
    """
    return _install_shared_infra_impl(
        project_path,
        script_type,
        version=get_speckit_version(),
        core_pack=_locate_core_pack(),
        repo_root=_repo_root(),
        console=console,
        force=force,
        invoke_separator=invoke_separator,
        invoke_prefix=invoke_prefix,
        refresh_managed=refresh_managed,
        refresh_hint=refresh_hint,
    )


def _install_shared_infra_or_exit(
    project_path: Path,
    script_type: str,
    tracker: StepTracker | None = None,
    force: bool = False,
    invoke_separator: str = ".",
    invoke_prefix: str = "/",
    refresh_managed: bool = False,
    refresh_hint: str | None = None,
) -> bool:
    try:
        return _install_shared_infra(
            project_path,
            script_type,
            tracker=tracker,
            force=force,
            invoke_separator=invoke_separator,
            invoke_prefix=invoke_prefix,
            refresh_managed=refresh_managed,
            refresh_hint=refresh_hint,
        )
    except (ValueError, OSError) as exc:
        console.print(f"[red]Error:[/red] Failed to install shared infrastructure: {exc}")
        raise typer.Exit(1)


def ensure_executable_scripts(
    project_path: Path, tracker: StepTracker | None = None, *, files: Iterable[Path] | None = None,
) -> None:
    """Set execute bits on shebang shell scripts, scanning .specify by default."""
    if os.name == "nt":
        return  # Windows: skip silently
    from .integrations._file_changes import changing_file
    from .integrations.installer import IntegrationInstallError

    if files is None:
        scan_roots = [
            project_path / ".specify" / "scripts",
            project_path / ".specify" / "extensions",
        ]
        files = (script for root in scan_roots if root.is_dir() for script in root.rglob("*.sh"))
    failures: list[str] = []
    updated = 0
    for script in files:
        try:
            if script.suffix != ".sh" or script.is_symlink() or not script.is_file():
                continue
            try:
                with script.open("rb") as f:
                    if f.read(2) != b"#!":
                        continue
            except Exception:
                continue
            st = script.stat()
            mode = st.st_mode
            if mode & 0o111:
                continue
            new_mode = mode
            if mode & 0o400:
                new_mode |= 0o100
            if mode & 0o040:
                new_mode |= 0o010
            if mode & 0o004:
                new_mode |= 0o001
            if not (new_mode & 0o100):
                new_mode |= 0o100
            # Journalled, so a rolled-back upgrade restores the old mode.
            with changing_file(script):
                os.chmod(script, new_mode)
            updated += 1
        except IntegrationInstallError:
            # The upgrade journal refused the change; fail the operation.
            raise
        except Exception as e:
            failures.append(f"{_display_project_path(project_path, script)}: {e}")
    if tracker:
        detail = f"{updated} updated" + (f", {len(failures)} failed" if failures else "")
        tracker.add("chmod", "Set script permissions recursively")
        (tracker.error if failures else tracker.complete)("chmod", detail)
    else:
        if updated:
            console.print(f"[cyan]Updated execute permissions on {updated} script(s) recursively[/cyan]")
        if failures:
            console.print("[yellow]Some scripts could not be updated:[/yellow]")
            for f in failures:
                console.print(f"  - {f}")

# ---------------------------------------------------------------------------
# Skills directory helpers
# ---------------------------------------------------------------------------

def _get_skills_dir(project_path: Path, selected_ai: str) -> Path:
    """Resolve the agent-specific skills directory.

    Returns ``project_path / <agent_folder> / "skills"``, falling back
    to ``project_path / ".agents/skills"`` for unknown agents.
    """
    if selected_ai == "generic":
        from .integrations.generic import registration_directory

        return project_path / registration_directory(project_path).relative_to(
            project_path.resolve()
        )
    from .integrations import get_integration

    integration = get_integration(selected_ai)
    agent_config = (integration.config or {}) if integration is not None else {}
    agent_folder = agent_config.get("folder", "")
    if agent_folder:
        return project_path / agent_folder.rstrip("/") / "skills"
    return project_path / ".agents" / "skills"


def resolve_active_skills_dir(project_root: Path) -> Path | None:
    """Return the active skills directory, creating it on demand when enabled.

    Reads ``.specify/init-options.json`` to determine whether skills are
    enabled and which agent was selected.  Only ``ai_skills`` set to boolean
    ``True`` creates the directory safely (symlink/containment checks); when
    ``ai_skills`` is not boolean ``True``, only Kimi's native-skills fallback
    is honoured, and the native skills directory must already exist.

    Returns:
        The skills directory ``Path``, or ``None`` if skills are not active.

    Raises:
        ValueError: If the resolved skills path escapes the project root,
            a parent component is a symlink, or a path component exists
            but is not a directory.
        OSError: If the directory cannot be created (e.g. permission denied).
    """
    from .shared_infra import _ensure_safe_shared_directory

    opts = load_init_options(project_root)
    if not isinstance(opts, dict):
        opts = {}

    agent = opts.get("ai")
    if not isinstance(agent, str) or not agent:
        return None

    ai_skills_enabled = _is_ai_skills_enabled(opts)
    if not ai_skills_enabled and agent != "kimi":
        return None

    skills_dir = _get_skills_dir(project_root, agent)

    if not ai_skills_enabled:
        # Kimi native-skills fallback when ai_skills is not boolean True:
        # use the native skills directory only if it already exists.
        if not skills_dir.is_dir():
            return None
        _ensure_safe_shared_directory(
            project_root, skills_dir,
            create=False, context="agent skills directory",
        )
        return skills_dir

    # ai_skills is boolean True: create the directory safely.
    _ensure_safe_shared_directory(
        project_root, skills_dir, context="agent skills directory",
    )
    return skills_dir


def _cli_error_detail(exc: BaseException) -> str:
    """Return a compact one-line exception detail for CLI output."""
    detail = str(exc).replace("\n", " ").strip()
    return detail or exc.__class__.__name__


def _cli_phase_label(phase: str, target_kind: str, target: str | None = None) -> str:
    """Format a stable operation label for user-visible diagnostics."""
    label = f"{phase} {target_kind}".strip()
    if target:
        label = f"{label} '{target}'"
    return label


def _print_cli_warning(
    phase: str,
    target_kind: str,
    target: str | None,
    exc: BaseException,
    *,
    continuing: str | None = None,
) -> None:
    """Print a warning that names the failed CLI phase and target."""
    label = _cli_phase_label(phase, target_kind, target)
    console.print(f"[yellow]Warning:[/yellow] Failed to {label}: {_cli_error_detail(exc)}")
    if continuing:
        console.print(f"[dim]{continuing}[/dim]")


# Constants kept for backward compatibility with presets and extensions.
DEFAULT_SKILLS_DIR = ".agents/skills"
SKILL_DESCRIPTIONS = {
    "specify": "Create or update feature specifications from natural language descriptions.",
    "plan": "Generate technical implementation plans from feature specifications.",
    "tasks": "Break down implementation plans into actionable task lists.",
    "implement": "Execute all tasks from the task breakdown to build the feature.",
    "converge": "Assess the codebase against spec.md, plan.md, and tasks.md and append remaining work as new tasks.",
    "analyze": "Perform cross-artifact consistency analysis across spec.md, plan.md, and tasks.md.",
    "clarify": "Structured clarification workflow for underspecified requirements.",
    "constitution": "Create or update project governing principles and development guidelines.",
    "checklist": "Generate custom quality checklists for validating requirements completeness and clarity.",
}


# ===== Root Commands =====

from . import command_check as _command_check  # noqa: E402
from . import command_init as _command_init  # noqa: E402
from . import command_mcp as _command_mcp  # noqa: E402
from . import command_version as _command_version  # noqa: E402

_command_init.register(app)
_command_check.register(app)
_command_version.register(app)
_command_mcp.register(app)

# Preserve root imports for handlers that were previously defined here.
check = _command_check.check
version = _command_version.version

app.add_typer(_self_app, name="self")


# ===== Extension Commands =====

# Moved to extensions/_commands.py — registered here to preserve CLI surface.
from .extensions._commands import register as _register_extension_cmds  # noqa: E402
_register_extension_cmds(app)


# ===== Integration Commands =====

# Moved to integrations/_commands.py — registered here to preserve CLI surface.
from .integrations._commands import register as _register_integration_cmds  # noqa: E402
_register_integration_cmds(app)


# ===== Event Commands =====
from .events import register as _register_event_cmds  # noqa: E402
_register_event_cmds(app)

# Re-export selected helpers to preserve the public import surface.
from .integrations._helpers import (  # noqa: E402
    _clear_init_options_for_integration as _clear_init_options_for_integration,
    _update_init_options_for_integration as _update_init_options_for_integration,
)
from ._project import _resolve_init_dir_override as _resolve_init_dir_override  # noqa: E402


def _require_specify_project(*, load_integrations: bool = False) -> Path:
    """Return the project root if it is a spec-kit project, else exit.

    Honors the ``SPECIFY_INIT_DIR`` override (same validation rules as the shell
    scripts) so a member project can be targeted from a monorepo root without
    ``cd``. This is the resolution chokepoint for *every* project-scoped
    subcommand — ``integration``, ``extension``, ``workflow``, ``preset``, and the
    rest that operate on an existing ``.specify/`` project — so the override
    applies to all of them uniformly. When the override is unset, the project is
    the current directory, as before.
    """
    override = _resolve_init_dir_override()
    project_root = override if override is not None else Path.cwd()
    from ._project import ProjectResolutionError, preflight_project_policy, render_project_error

    try:
        marker_present = preflight_project_policy(project_root)
    except ProjectResolutionError as exc:
        render_project_error(exc)
    if marker_present:
        if load_integrations:
            from .integrations.installer import IntegrationInstallError, load_installed_integrations

            try:
                load_installed_integrations(project_root)
            except (IntegrationInstallError, OSError) as exc:
                err_console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
                raise typer.Exit(1) from exc
        return project_root
    err_console.print("[red]Error:[/red] Not a Spec Kit project (no .specify/ directory)")
    err_console.print(
        "Run this command from a Spec Kit project root or set SPECIFY_INIT_DIR to one."
    )
    raise typer.Exit(1)


# ===== Preset Commands =====

# Moved to presets/_commands.py — registered here to preserve CLI surface.
from .presets._commands import register as _register_preset_cmds  # noqa: E402
_register_preset_cmds(app)


# ===== Artifact Commands =====

# Read-only introspection over the composed inventory (commands/templates/scripts).
from .artifacts._commands import register as _register_artifact_cmds  # noqa: E402
_register_artifact_cmds(app)


# ===== Bundle Commands =====

# Bundle subcommand group (specify bundle ...) — see bundles/_commands.py.
from .bundles._commands import register as _register_bundle_cmds  # noqa: E402
_register_bundle_cmds(app)


# ===== Workflow Commands =====

# Moved to workflows/_commands.py — registered here to preserve CLI surface.
from .workflows._commands import register as _register_workflow_cmds  # noqa: E402
_register_workflow_cmds(app)

# Re-exported at the package root because bundler primitives import these
# handlers via ``from specify_cli import workflow_*`` (and tests monkeypatch
# ``specify_cli.workflow_add``). Keep these names resolvable from the root.
from .workflows.command_add import workflow_add  # noqa: E402,F401
from .workflows.command_remove import workflow_remove  # noqa: E402,F401
from .workflows.step.command_add import workflow_step_add  # noqa: E402,F401
from .workflows.step.command_remove import workflow_step_remove  # noqa: E402,F401


def main():
    # On Windows the default stdout/stderr code page (e.g. cp1252) cannot encode
    # the Rich banner and box-drawing glyphs, so the CLI crashes with
    # UnicodeEncodeError whenever output is not a UTF-8 TTY (piped, redirected to
    # a file, or running under a legacy code page). Force UTF-8 with graceful
    # replacement so output degrades instead of aborting. No-op on POSIX.
    if sys.platform == "win32":
        for _stream in (sys.stdout, sys.stderr):
            try:
                _stream.reconfigure(encoding="utf-8", errors="replace")
            except (AttributeError, ValueError, OSError):
                pass
    app()

if __name__ == "__main__":
    main()


===== ARQUIVO: src/specify_cli/_agent_config.py =====
"""Agent configuration constants derived from the integration registry."""
from __future__ import annotations

import os
import sys
from typing import Any


def _build_agent_config() -> dict[str, dict[str, Any]]:
    from .integrations import INTEGRATION_REGISTRY
    config: dict[str, dict[str, Any]] = {}
    for key, integration in INTEGRATION_REGISTRY.items():
        if integration.config:
            config[key] = dict(integration.config)
    return config


AGENT_CONFIG: dict[str, dict[str, Any]] = _build_agent_config()

DEFAULT_INIT_INTEGRATION = "copilot"

#: Environment variable used to override the fallback integration that
#: ``specify init`` selects in non-interactive sessions.  Follows the existing
#: ``SPECKIT_INTEGRATION_*`` namespace (see ``SPECKIT_INTEGRATION_<KEY>_EXECUTABLE``
#: and ``SPECKIT_INTEGRATION_CATALOG_URL``).
DEFAULT_INIT_INTEGRATION_ENV_VAR = "SPECKIT_INTEGRATION_DEFAULT"


def resolve_default_init_integration() -> str:
    """Return the default init integration, honoring an env-var override.

    Reads :data:`DEFAULT_INIT_INTEGRATION_ENV_VAR`
    (``SPECKIT_INTEGRATION_DEFAULT``).  When it names a registered integration
    key, that key is returned; otherwise the hardcoded
    :data:`DEFAULT_INIT_INTEGRATION` (``"copilot"``) is used.  An invalid value
    emits a warning to stderr rather than silently falling back, so operators
    can tell a typo from an intentional default.
    """
    override = (os.environ.get(DEFAULT_INIT_INTEGRATION_ENV_VAR) or "").strip()
    if not override:
        return DEFAULT_INIT_INTEGRATION
    if override in AGENT_CONFIG:
        return override
    print(
        f"Warning: {DEFAULT_INIT_INTEGRATION_ENV_VAR}='{override}' is not a "
        f"recognized integration; falling back to '{DEFAULT_INIT_INTEGRATION}'. "
        f"Choose from: {', '.join(sorted(AGENT_CONFIG.keys()))}.",
        file=sys.stderr,
    )
    return DEFAULT_INIT_INTEGRATION

SCRIPT_TYPE_CHOICES: dict[str, str] = {
    "sh": "POSIX Shell (bash/zsh)",
    "ps": "PowerShell",
    "py": "Python",
}


===== ARQUIVO: src/specify_cli/_assets.py =====
"""Bundle path resolution and version lookup for specify_cli.

Stdlib-only; zero internal imports so it sits at the base of the dependency
graph without risk of circular imports.
"""
from __future__ import annotations

import importlib.metadata
import re
from pathlib import Path


def _locate_core_pack() -> Path | None:
    """Return the filesystem path to the bundled core_pack directory, or None.

    Only present in wheel installs: hatchling's force-include copies
    templates/, scripts/ etc. into specify_cli/core_pack/ at build time.

    Source-checkout and editable installs do NOT have this directory.
    Callers that need to work in both environments must check the repo-root
    trees (templates/, scripts/) as a fallback when this returns None.
    """
    # Wheel install: core_pack is a sibling directory of this file
    candidate = Path(__file__).parent / "core_pack"
    if candidate.is_dir():
        return candidate
    return None


def _repo_root() -> Path:
    """Return the source checkout root used for editable installs."""
    return Path(__file__).parent.parent.parent


def _locate_bundled_extension(extension_id: str) -> Path | None:
    """Return the path to a bundled extension, or None.

    Checks the wheel's core_pack first, then falls back to the
    source-checkout ``extensions/<id>/`` directory.
    """
    if not re.match(r'^[a-z0-9-]+$', extension_id):
        return None

    core = _locate_core_pack()
    if core is not None:
        candidate = core / "extensions" / extension_id
        if (candidate / "extension.yml").is_file():
            return candidate

    # Source-checkout / editable install: look relative to repo root
    candidate = _repo_root() / "extensions" / extension_id
    if (candidate / "extension.yml").is_file():
        return candidate

    return None


def _locate_bundled_workflow(workflow_id: str) -> Path | None:
    """Return the path to a bundled workflow directory, or None.

    Checks the wheel's core_pack first, then falls back to the
    source-checkout ``workflows/<id>/`` directory.
    """
    if not re.match(r'^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$', workflow_id):
        return None

    core = _locate_core_pack()
    if core is not None:
        candidate = core / "workflows" / workflow_id
        if (candidate / "workflow.yml").is_file():
            return candidate

    # Source-checkout / editable install: look relative to repo root
    candidate = _repo_root() / "workflows" / workflow_id
    if (candidate / "workflow.yml").is_file():
        return candidate

    return None


def _locate_bundled_preset(preset_id: str) -> Path | None:
    """Return the path to a bundled preset, or None.

    Checks the wheel's core_pack first, then falls back to the
    source-checkout ``presets/<id>/`` directory.
    """
    if not re.match(r'^[a-z0-9-]+$', preset_id):
        return None

    core = _locate_core_pack()
    if core is not None:
        candidate = core / "presets" / preset_id
        if (candidate / "preset.yml").is_file():
            return candidate

    # Source-checkout / editable install: look relative to repo root
    candidate = _repo_root() / "presets" / preset_id
    if (candidate / "preset.yml").is_file():
        return candidate

    return None


def get_speckit_version() -> str:
    """Get current spec-kit version."""
    # Mirror _version._get_installed_version(): a malformed installed
    # distribution raises InvalidMetadataError, which is not a
    # PackageNotFoundError and must not escape the fallback path.
    metadata_errors = [importlib.metadata.PackageNotFoundError]
    invalid_metadata_error = getattr(importlib.metadata, "InvalidMetadataError", None)
    if invalid_metadata_error is not None:
        metadata_errors.append(invalid_metadata_error)

    try:
        return importlib.metadata.version("specify-cli")
    except tuple(metadata_errors):
        # Fallback: try reading from pyproject.toml
        try:
            import tomllib
            pyproject_path = _repo_root() / "pyproject.toml"
            if pyproject_path.exists():
                with open(pyproject_path, "rb") as f:
                    data = tomllib.load(f)
                    return data.get("project", {}).get("version", "unknown")
        except (OSError, ValueError, KeyError):
            pass
    return "unknown"


===== ARQUIVO: src/specify_cli/_console.py =====
"""Base Rich/Typer console layer for the specify CLI.

This module is the single source of Rich ``Console`` instances and Typer UI
helpers used throughout ``specify_cli``.  Nothing in this file should import
from other ``specify_cli`` sub-modules; all dependencies must flow *into* this
layer, not out of it, to avoid circular imports.
"""
from __future__ import annotations

import logging
import sys
from collections.abc import Callable

import readchar
import typer
from rich.align import Align
from rich.console import Console
from rich.live import Live
from rich.panel import Panel
from rich.table import Table
from rich.text import Text
from rich.tree import Tree
from typer.core import TyperGroup

logger = logging.getLogger(__name__)

BANNER = """
███████╗██████╗ ███████╗ ██████╗██╗███████╗██╗   ██╗
██╔════╝██╔══██╗██╔════╝██╔════╝██║██╔════╝╚██╗ ██╔╝
███████╗██████╔╝█████╗  ██║     ██║█████╗   ╚████╔╝
╚════██║██╔═══╝ ██╔══╝  ██║     ██║██╔══╝    ╚██╔╝
███████║██║     ███████╗╚██████╗██║██║        ██║
╚══════╝╚═╝     ╚══════╝ ╚═════╝╚═╝╚═╝        ╚═╝
"""

TAGLINE = "GitHub Spec Kit - Spec-Driven Development Toolkit"

console = Console(highlight=False)

# Stderr-bound console for error/diagnostic output, so human-facing messages
# never contaminate stdout (which carries machine-readable ``--json`` payloads).
err_console = Console(stderr=True, highlight=False)


def show_powershell_support_notice() -> None:
    err_console.print()
    err_console.print(
        Panel(
            "Windows PowerShell 5.1 remains supported but is deprecated. "
            "Starting with the next minor release, PowerShell 7 or later will be "
            "required to run Spec Kit's PowerShell scripts.\n\n"
            "Installation guidance: https://github.github.io/spec-kit/installation.html",
            title="[yellow]PowerShell Support Notice[/yellow]",
            border_style="yellow",
            padding=(1, 2),
        )
    )


class StepTracker:
    """Track and render hierarchical steps without emojis, similar to Claude Code tree output.
    Supports live auto-refresh via an attached refresh callback.
    """
    def __init__(self, title: str):
        self.title = title
        self.steps = []  # list of dicts: {key, label, status, detail}
        self.status_order = {"pending": 0, "running": 1, "done": 2, "error": 3, "skipped": 4}
        self._refresh_cb: Callable[[], None] | None = None

    def attach_refresh(self, cb: Callable[[], None]) -> None:
        self._refresh_cb = cb

    def add(self, key: str, label: str):
        if key not in [s["key"] for s in self.steps]:
            self.steps.append({"key": key, "label": label, "status": "pending", "detail": ""})
            self._maybe_refresh()

    def start(self, key: str, detail: str = ""):
        self._update(key, status="running", detail=detail)

    def complete(self, key: str, detail: str = ""):
        self._update(key, status="done", detail=detail)

    def error(self, key: str, detail: str = ""):
        self._update(key, status="error", detail=detail)

    def skip(self, key: str, detail: str = ""):
        self._update(key, status="skipped", detail=detail)

    def _update(self, key: str, status: str, detail: str):
        for s in self.steps:
            if s["key"] == key:
                s["status"] = status
                if detail:
                    s["detail"] = detail
                self._maybe_refresh()
                return

        self.steps.append({"key": key, "label": key, "status": status, "detail": detail})
        self._maybe_refresh()

    def _maybe_refresh(self):
        if self._refresh_cb:
            try:
                self._refresh_cb()
            except Exception:
                logger.debug("Progress tracker refresh failed", exc_info=True)

    def render(self):
        tree = Tree(f"[cyan]{self.title}[/cyan]", guide_style="grey50")
        for step in self.steps:
            label = step["label"]
            detail_text = step["detail"].strip() if step["detail"] else ""

            status = step["status"]
            if status == "done":
                symbol = "[green]●[/green]"
            elif status == "pending":
                symbol = "[green dim]○[/green dim]"
            elif status == "running":
                symbol = "[cyan]○[/cyan]"
            elif status == "error":
                symbol = "[red]●[/red]"
            elif status == "skipped":
                symbol = "[yellow]○[/yellow]"
            else:
                symbol = " "

            if status == "pending":
                # Entire line light gray (pending)
                if detail_text:
                    line = f"{symbol} [bright_black]{label} ({detail_text})[/bright_black]"
                else:
                    line = f"{symbol} [bright_black]{label}[/bright_black]"
            else:
                # Label white, detail (if any) light gray in parentheses
                if detail_text:
                    line = f"{symbol} [white]{label}[/white] [bright_black]({detail_text})[/bright_black]"
                else:
                    line = f"{symbol} [white]{label}[/white]"

            tree.add(line)
        return tree


def get_key():
    """Get a single keypress in a cross-platform way using readchar."""
    key = readchar.readkey()

    if key == readchar.key.UP or key == readchar.key.CTRL_P:
        return 'up'
    if key == readchar.key.DOWN or key == readchar.key.CTRL_N:
        return 'down'

    if key == readchar.key.ENTER:
        return 'enter'

    if key == readchar.key.ESC:
        return 'escape'

    if key == readchar.key.CTRL_C:
        raise KeyboardInterrupt

    return key

def select_with_arrows(
    options: dict[str, str],
    prompt_text: str = "Select an option",
    default_key: str | None = None,
    *,
    flag_hint: str | None = None,
) -> str:
    """
    Interactive selection using arrow keys with Rich Live display.

    Args:
        options: Dict with keys as option keys and values as descriptions
        prompt_text: Text to show above the options
        default_key: Default option key to start with
        flag_hint: CLI flag the caller can pass instead of answering this prompt.
            Included in the error when stdin is not a TTY so the hang is replaced
            by an actionable message.

    Returns:
        Selected option key
    """
    if not options:
        raise ValueError("select_with_arrows() requires at least one option.")

    # readchar.readkey() blocks forever when stdin is not a TTY. Fail immediately
    # instead of hanging CI jobs and agent harnesses with no keyboard.
    if not sys.stdin.isatty():
        console.print(
            "[red]Error:[/red] Interactive selection requires a terminal "
            "(stdin is not a TTY). Waiting for arrow keys would hang indefinitely."
        )
        if flag_hint:
            console.print(
                f"Re-run with [bold]{flag_hint}[/bold] to supply this choice "
                "non-interactively."
            )
        raise typer.Exit(1)

    option_keys = list(options.keys())
    if default_key and default_key in option_keys:
        selected_index = option_keys.index(default_key)
    else:
        selected_index = 0

    selected_key = None

    def create_selection_panel():
        """Create the selection panel with current selection highlighted."""
        table = Table.grid(padding=(0, 2))
        table.add_column(style="cyan", justify="left", width=3)
        table.add_column(style="white", justify="left")

        for i, key in enumerate(option_keys):
            if i == selected_index:
                table.add_row("▶", f"[cyan]{key}[/cyan] [dim]({options[key]})[/dim]")
            else:
                table.add_row(" ", f"[cyan]{key}[/cyan] [dim]({options[key]})[/dim]")

        table.add_row("", "")
        table.add_row("", "[dim]Use ↑/↓ to navigate, Enter to select, Esc to cancel[/dim]")

        return Panel(
            table,
            title=f"[bold]{prompt_text}[/bold]",
            border_style="cyan",
            padding=(1, 2)
        )

    console.print()

    def run_selection_loop():
        nonlocal selected_key, selected_index
        _transient = sys.platform != "win32"
        with Live(create_selection_panel(), console=console, transient=_transient, auto_refresh=False) as live:
            while True:
                try:
                    key = get_key()
                    if key == 'up':
                        selected_index = (selected_index - 1) % len(option_keys)
                    elif key == 'down':
                        selected_index = (selected_index + 1) % len(option_keys)
                    elif key == 'enter':
                        selected_key = option_keys[selected_index]
                        break
                    elif key == 'escape':
                        console.print("\n[yellow]Selection cancelled[/yellow]")
                        raise typer.Exit(code=1)

                    live.update(create_selection_panel(), refresh=True)

                except KeyboardInterrupt:
                    console.print("\n[yellow]Selection cancelled[/yellow]")
                    raise typer.Exit(code=1)

    run_selection_loop()

    if selected_key is None:
        console.print("\n[red]Selection failed.[/red]")
        raise typer.Exit(code=1)

    return selected_key

class BannerGroup(TyperGroup):
    """Custom group that shows banner before help."""

    def format_help(self, ctx, formatter):
        # Show banner before help
        show_banner()
        super().format_help(ctx, formatter)


def show_banner():
    """Display the ASCII art banner."""
    banner_lines = BANNER.strip().split('\n')
    colors = ["bright_blue", "blue", "cyan", "bright_cyan", "white", "bright_white"]

    styled_banner = Text()
    for i, line in enumerate(banner_lines):
        color = colors[i % len(colors)]
        styled_banner.append(line + "\n", style=color)

    console.print(Align.center(styled_banner))
    console.print(Align.center(Text(TAGLINE, style="italic bright_yellow")))
    console.print()


===== ARQUIVO: src/specify_cli/_download_security.py =====
"""Helpers for bounded downloads and archive extraction."""

from __future__ import annotations

import io
import re
import socket
import stat
import struct
import tarfile
import unicodedata
import zipfile
import zlib
from collections.abc import Iterator
from contextlib import ExitStack, contextmanager
from ipaddress import IPv4Address, IPv6Address, ip_address
from itertools import pairwise
from pathlib import Path, PurePosixPath, PureWindowsPath
from typing import BinaryIO, Literal, NoReturn, TypeVar
from urllib.parse import ParseResult, urlparse


ErrorT = TypeVar("ErrorT", bound=Exception)
ArchiveFormat = Literal["zip", "tar.gz"]

MAX_DOWNLOAD_BYTES = 50 * 1024 * 1024
MAX_ZIP_ENTRIES = 512
MAX_ZIP_MEMBER_BYTES = 10 * 1024 * 1024
MAX_ZIP_TOTAL_BYTES = 50 * 1024 * 1024
MAX_ZIP_PATH_BYTES = 4096
MAX_ZIP_COMPONENT_BYTES = 255
# ``ZipFile`` reads this whole structure into memory. Four MiB leaves roughly
# 8 KiB of filename/extra/comment metadata for each of the 512 allowed entries.
MAX_ZIP_CENTRAL_DIRECTORY_BYTES = 4 * 1024 * 1024
READ_CHUNK_SIZE = 64 * 1024

# Tighter ceilings for responses that are read fully into memory and parsed as
# JSON. The 50 MiB MAX_DOWNLOAD_BYTES default is sized for archive/payload
# downloads; JSON responses are far smaller, so capping them close to their real
# size shrinks the memory-DoS surface and keeps the "too large" error reachable
# (rather than only triggering on tens of MiB). Pass the matching constant
# explicitly at each JSON call site so the intended bound is pinned there.
#   * METADATA - fixed-shape single-object responses (an OAuth token, one
#     release's metadata): a few KiB in practice, 1 MiB is already generous.
#   * CATALOG - listings that grow with the number of published items. The
#     largest bundled catalog is ~130 KiB today, so 8 MiB leaves ~60x headroom
#     for growth while staying well under the download ceiling.
MAX_JSON_METADATA_BYTES = 1 * 1024 * 1024
MAX_JSON_CATALOG_BYTES = 8 * 1024 * 1024

_WINDOWS_INVALID_FILENAME_CHARS = frozenset('<>:"|?*')
_WINDOWS_RESERVED_FILENAME = re.compile(
    r"^(?:con|prn|aux|nul|conin\$|conout\$|"
    r"com[1-9\u00b9\u00b2\u00b3]|lpt[1-9\u00b9\u00b2\u00b3])$",
    re.IGNORECASE,
)
_ZIP_EOCD = struct.Struct("<4s4H2LH")
_ZIP_EOCD_SIGNATURE = b"PK\x05\x06"
_ZIP64_LOCATOR_SIGNATURE = b"PK\x06\x07"
_ZIP_CENTRAL_HEADER_SIZE = 46
_ZIP_CENTRAL_SIGNATURE = b"PK\x01\x02"
_ZIP_LOCAL_HEADER_SIZE = 30
_ZIP_LOCAL_SIGNATURE = b"PK\x03\x04"
_ZIP_EXTRA_HEADER = struct.Struct("<HH")
_ZIP64_EXTRA_FIELD_ID = 0x0001
_ZIP64_MIN_EXTRACT_VERSION = 45
_ZIP_UINT16_MAX = (1 << 16) - 1
_ZIP_UINT32_MAX = (1 << 32) - 1
_ZIP_MAX_COMMENT_BYTES = (1 << 16) - 1
_BOUNDED_ZIP_COMPRESSION_METHODS = frozenset(
    (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED)
)
#: Decompression failures a truncated or corrupt gzip stream raises from
#: ``tarfile``. Most are wrapped in ``TarError``, but two escape raw, and
#: neither derives from ``TarError`` or ``OSError``, so both bypass a
#: ``(TarError, OSError)`` handler:
#:
#: * ``EOFError`` -- from the gzip layer when the stream ends before its
#:   end-of-stream marker, i.e. a truncated archive.
#: * ``zlib.error`` -- from a corrupt deflate block. ``tarfile`` converts this
#:   to ``ReadError`` while reading a member *header*, but the forward seek it
#:   performs to skip member *data* sits outside that conversion, so a corrupt
#:   region past the first header escapes raw.
_TAR_DECOMPRESSION_ERRORS = (tarfile.TarError, EOFError, zlib.error)

_ARCHIVE_CONTENT_TYPES: dict[str, ArchiveFormat] = {
    "application/gzip": "tar.gz",
    "application/x-gzip": "tar.gz",
    "application/x-tar+gzip": "tar.gz",
    "application/zip": "zip",
    "application/x-zip-compressed": "zip",
}


def archive_format_from_name(name: str) -> ArchiveFormat | None:
    """Return the supported archive format declared by a path or URL."""
    try:
        path = urlparse(name).path.lower()
    except (TypeError, ValueError):
        return None
    if path.endswith(".tar.gz") or path.endswith(".tgz"):
        return "tar.gz"
    if path.endswith(".zip"):
        return "zip"
    return None


def archive_format_from_content_type(content_type: str | None) -> ArchiveFormat | None:
    """Return the supported archive format declared by an HTTP Content-Type."""
    if not isinstance(content_type, str):
        return None
    media_type = content_type.partition(";")[0].strip().lower()
    return _ARCHIVE_CONTENT_TYPES.get(media_type)


def archive_suffix(archive_format: ArchiveFormat) -> str:
    """Return the canonical filename suffix for *archive_format*."""
    if archive_format == "zip":
        return ".zip"
    if archive_format == "tar.gz":
        return ".tar.gz"
    raise ValueError(f"Unsupported archive format: {archive_format!r}")


def detect_archive_format(
    archive_path: Path,
    *,
    archive_file: BinaryIO | None = None,
    source_name: str | None = None,
    content_type: str | None = None,
    error_type: type[ErrorT] = ValueError,
) -> ArchiveFormat:
    """Validate the declared archive format against the file contents.

    A recognized path/URL suffix is authoritative. For remote responses whose
    final URL has no archive suffix, a recognized Content-Type may declare the
    format instead. When both declarations are recognized they must agree, and
    the resulting declaration must match the archive bytes.
    """
    archive_path = Path(archive_path)
    name_format = archive_format_from_name(
        source_name if source_name is not None else str(archive_path)
    )
    content_format = archive_format_from_content_type(content_type)
    if (
        name_format is not None
        and content_format is not None
        and name_format != content_format
    ):
        _raise(
            error_type,
            f"Archive format mismatch: filename declares {name_format} but "
            f"Content-Type declares {content_format}",
        )
    declared_format = name_format or content_format

    with ExitStack() as stack:
        if archive_file is None:
            try:
                archive_file = stack.enter_context(archive_path.open("rb"))
            except OSError as exc:
                _raise_from(error_type, f"Invalid archive: {archive_path}", exc)
        try:
            archive_file.seek(0)
            is_zip = zipfile.is_zipfile(archive_file)
            archive_file.seek(0)
            signature = archive_file.read(4)
            # Let the bounded ZIP preflight report structural errors such as
            # impossible entry counts. ``is_zipfile`` rejects those before the
            # extractor can produce the established security diagnostic.
            is_zip = is_zip or signature in {
                b"PK\x03\x04",
                b"PK\x05\x06",
                b"PK\x07\x08",
            }
            is_gzip = signature[:2] == b"\x1f\x8b"
            archive_file.seek(0)
            is_tar_gz = False
            if is_gzip:
                try:
                    with tarfile.open(fileobj=archive_file, mode="r:gz"):
                        is_tar_gz = True
                except _TAR_DECOMPRESSION_ERRORS:
                    # A truncated gzip stream raises a bare EOFError here rather
                    # than a TarError, so catching only TarError let it escape
                    # this probe as a raw exception instead of leaving
                    # ``is_tar_gz`` False and reporting the format mismatch.
                    pass
            archive_file.seek(0)
        except OSError as exc:
            _raise_from(error_type, f"Invalid archive: {archive_path}", exc)

    actual_format: ArchiveFormat | None
    if is_zip and not is_tar_gz:
        actual_format = "zip"
    elif is_tar_gz and not is_zip:
        actual_format = "tar.gz"
    else:
        actual_format = None
    if declared_format is None:
        if actual_format is None:
            _raise(
                error_type,
                "Unsupported archive format; expected .zip, .tar.gz, or .tgz",
            )
        declared_format = actual_format
    if actual_format != declared_format:
        actual_label = actual_format or "invalid/unsupported data"
        _raise(
            error_type,
            f"Archive format mismatch: expected {declared_format}, got {actual_label}",
        )
    return declared_format


def _ip_address_without_scope(
    hostname: str,
) -> IPv4Address | IPv6Address | None:
    """Parse a canonical IP literal, validating an optional IPv6 zone ID."""
    if "%" in hostname:
        # Accept only the RFC 6874 ``%25<zone>`` spelling. Other escapes can
        # alter the IPv6 address when urllib unquotes the authority.
        address_text, separator, zone = hostname.partition("%25")
        if (
            not separator
            or ":" not in address_text
            or "%" in address_text
            or "%" in zone
        ):
            return None
        if not zone or any(
            not (character.isascii() and (character.isalnum() or character in "._~-"))
            for character in zone
        ):
            return None
    else:
        address_text = hostname
    try:
        address = ip_address(address_text)
    except ValueError:
        return None
    if "%" in hostname and not isinstance(address, IPv6Address):
        return None
    return address


def _is_ip_loopback(address: IPv4Address | IPv6Address | None) -> bool:
    if address is None:
        return False
    mapped = getattr(address, "ipv4_mapped", None)
    return address.is_loopback or bool(mapped and mapped.is_loopback)


def _is_ip_local_redirect_target(
    address: IPv4Address | IPv6Address | None,
) -> bool:
    """Treat loopback and unspecified listener aliases as local targets."""
    if address is None:
        return False
    mapped = getattr(address, "ipv4_mapped", None)
    return _is_ip_loopback(address) or address.is_unspecified or bool(
        mapped and mapped.is_unspecified
    )


def _parse_url(url: str) -> ParseResult | None:
    """Parse *url*, rejecting missing hosts and malformed ports."""
    try:
        parsed = urlparse(url)
        hostname = parsed.hostname
        # Accessing ``port`` performs urllib's range and syntax validation.
        parsed.port
    except (TypeError, ValueError):
        return None
    if not hostname:
        return None

    if "%" in hostname:
        # urllib unquotes reg-name/IPv4 authorities before connecting. Reject
        # them so encoded dots, characters, ports, or brackets cannot make the
        # validated hostname differ from the effective target. The only safe
        # percent form retained is a validated bracketed IPv6 zone ID.
        if _ip_address_without_scope(hostname) is None:
            return None
    elif ":" not in hostname:
        try:
            hostname.encode("idna")
        except UnicodeError:
            return None
    return parsed


def _is_definite_loopback_host(hostname: str) -> bool:
    """Recognize only unambiguous hosts that may safely authorize HTTP."""
    if not hostname.isascii():
        return False
    if hostname == "localhost":
        return True
    return _is_ip_loopback(_ip_address_without_scope(hostname))


def _is_potential_local_target_host(hostname: str) -> bool:
    """Conservatively classify aliases that could reach a local listener."""
    if ":" in hostname:
        return _is_ip_local_redirect_target(_ip_address_without_scope(hostname))
    try:
        host = hostname.encode("idna").decode("ascii").lower().removesuffix(".")
    except UnicodeError:
        return False
    if host == "localhost" or host.endswith(".localhost"):
        return True

    address = _ip_address_without_scope(host)
    if address is None:
        # Historical IPv4 spellings are resolver-dependent. They are never
        # trusted to authorize HTTP, but treating them as potentially local
        # prevents them from bypassing a remote-to-loopback redirect check.
        try:
            address = ip_address(socket.inet_aton(host))
        except OSError:
            return False
    return _is_ip_local_redirect_target(address)


def is_loopback_url(url: str) -> bool:
    """Return whether *url* has an unambiguous loopback host."""
    parsed = _parse_url(url)
    return parsed is not None and _is_definite_loopback_host(parsed.hostname)


def _is_potential_local_target_url(url: str) -> bool:
    parsed = _parse_url(url)
    return parsed is not None and _is_potential_local_target_host(parsed.hostname)


def is_https_or_localhost_http(url: str) -> bool:
    """Return True if *url* is HTTPS, or HTTP limited to loopback hosts.

    Shared scheme-safety predicate used by the auth HTTP redirect handler and
    direct URL validations in CLI download flows.

    A hostname is always required: a URL without one (e.g. ``https:///x``)
    has no real target and is rejected regardless of scheme.

    The HTTP exception is deliberately limited to unambiguous ``localhost``
    and canonical IPv4/IPv6 loopback literals. Ambiguous numeric, Unicode, and
    unspecified-address aliases are classified defensively for redirects but
    never authorize HTTP. No DNS lookup is performed; DNS and hosts-file
    aliases require connection-level rebinding protection outside this helper.
    """
    parsed = _parse_url(url)
    if parsed is None:
        return False
    return parsed.scheme == "https" or (
        parsed.scheme == "http" and _is_definite_loopback_host(parsed.hostname)
    )


def is_safe_download_redirect(old_url: str, new_url: str) -> bool:
    """Return whether a redirect preserves the shared download URL policy."""
    if not is_https_or_localhost_http(new_url):
        return False
    return not _is_potential_local_target_url(new_url) or is_loopback_url(old_url)


def _raise(error_type: type[ErrorT], message: str) -> NoReturn:
    raise error_type(message)


def _raise_from(error_type: type[ErrorT], message: str, exc: Exception) -> NoReturn:
    raise error_type(message) from exc


class _ReadLimitExceeded(Exception):
    """Internal signal used to keep domain-specific errors at call sites."""


def _validate_non_negative_int(value: int, name: str) -> None:
    if isinstance(value, bool) or not isinstance(value, int):
        raise TypeError(f"{name} must be an integer")
    if value < 0:
        raise ValueError(f"{name} must be non-negative")


def _validate_max_bytes(max_bytes: int) -> None:
    _validate_non_negative_int(max_bytes, "max_bytes")


def _read_limited(response, max_bytes: int) -> bytes:
    """Read a stream with bounded requests and without retaining fragments."""
    output = io.BytesIO()
    total = 0
    limit = max_bytes + 1
    while total < limit:
        chunk = response.read(min(READ_CHUNK_SIZE, limit - total))
        if not chunk:
            break
        total += len(chunk)
        if total > max_bytes:
            raise _ReadLimitExceeded
        output.write(chunk)
    return output.getvalue()


def read_response_limited(
    response,
    *,
    max_bytes: int = MAX_DOWNLOAD_BYTES,
    error_type: type[ErrorT] = ValueError,
    label: str = "download",
) -> bytes:
    """Read at most *max_bytes* from a response object.

    ``response.read(n)`` is only guaranteed to return *up to* ``n`` bytes and may
    return fewer even when more data is pending (e.g. chunked transfer encoding),
    so a single ``read(max_bytes + 1)`` cannot enforce the bound on its own. Read
    in a loop until EOF or until one byte past the limit has been accumulated.

    *max_bytes* is keyword-only. It defaults to the module-wide
    ``MAX_DOWNLOAD_BYTES`` (50 MiB) ceiling for archive/payload downloads;
    callers with a tighter budget (e.g. small JSON responses) should pass an
    explicit value so the intended bound is pinned at the call site rather than
    tracking changes to the shared default.
    """
    _validate_max_bytes(max_bytes)
    try:
        return _read_limited(response, max_bytes)
    except _ReadLimitExceeded:
        _raise(error_type, f"{label!r} exceeds maximum size of {max_bytes} bytes")


def build_safe_download_path(
    target_dir: Path,
    identifier: object,
    version: object,
    *,
    error_type: type[ErrorT] = ValueError,
    label: str = "archive",
    suffix: str = ".zip",
) -> Path:
    """Build a portable single-component archive path inside *target_dir*."""
    if not isinstance(identifier, str) or not isinstance(version, str):
        _raise(
            error_type,
            f"Unsafe {label} download filename derived from "
            f"{identifier!r} and {version!r}",
        )

    if suffix not in {".zip", ".tar.gz", ".tgz"}:
        _raise(error_type, f"Unsupported archive download suffix: {suffix!r}")
    filename = f"{identifier}-{version}{suffix}"
    try:
        filename_too_long = (
            len(filename.encode("utf-8")) > MAX_ZIP_COMPONENT_BYTES
        )
    except UnicodeEncodeError:
        filename_too_long = True
    posix_path = PurePosixPath(filename)
    windows_path = PureWindowsPath(filename)
    if (
        filename_too_long
        or posix_path.name != filename
        or windows_path.name != filename
        or any(unicodedata.category(character) == "Cc" for character in filename)
        or any(
            character in _WINDOWS_INVALID_FILENAME_CHARS
            for character in filename
        )
        or filename.endswith((" ", "."))
    ):
        _raise(
            error_type,
            f"Unsafe {label} download filename derived from "
            f"{identifier!r} and {version!r}",
        )
    return Path(target_dir) / filename


def read_zip_member_limited(
    zf: zipfile.ZipFile,
    name: str,
    *,
    max_bytes: int = MAX_ZIP_MEMBER_BYTES,
    error_type: type[ErrorT] = ValueError,
    label: str | None = None,
) -> bytes:
    """Read a single ZIP member into memory under a hard size cap.

    Reading a member with ``zf.open(name).read()`` is unbounded: a crafted
    archive can declare a tiny ``file_size`` yet decompress to many gigabytes (a
    "zip bomb"), exhausting memory before the caller ever inspects the data.
    This rejects members whose *declared* size already exceeds *max_bytes* and,
    to defend against headers that lie, also reads in bounded chunks and stops
    one byte past the limit.

    Use this for any inline manifest/metadata read that happens *before*
    :func:`safe_extract_zip` (which already enforces the same per-member bound
    during extraction); a raw ``zf.open(...).read()`` bypasses that protection.
    """
    _validate_max_bytes(max_bytes)
    member_label = label or name
    try:
        info = zf.getinfo(name)
    except KeyError as exc:
        _raise_from(error_type, f"ZIP member not found: {name!r}", exc)
    if info.file_size > max_bytes:
        _raise(
            error_type,
            f"ZIP member {member_label!r} exceeds maximum size of {max_bytes} bytes",
        )

    try:
        with zf.open(name, "r") as source:
            return _read_limited(source, max_bytes)
    except _ReadLimitExceeded:
        _raise(
            error_type,
            f"ZIP member {member_label!r} exceeds maximum size of {max_bytes} bytes",
        )
    except Exception as exc:
        _raise_from(
            error_type,
            f"Failed to read ZIP member {member_label!r}: {exc!r}",
            exc,
        )


def normalize_archive_member_name(
    name: str,
    *,
    archive_label: str = "archive",
    error_type: type[ErrorT] = ValueError,
) -> str:
    """Return a normalized, portable archive member name or raise if unsafe."""
    if "\x00" in name:
        _raise(error_type, f"Unsafe path in {archive_label} archive: {name!r}")

    normalized = name.replace("\\", "/")
    try:
        encoded_name = normalized.encode("utf-8")
    except UnicodeEncodeError:
        _raise(error_type, f"Unsafe path in {archive_label} archive: {name!r}")
    if len(encoded_name) > MAX_ZIP_PATH_BYTES:
        _raise(
            error_type,
            f"Unsafe path in {archive_label} archive: {name!r} "
            "(not portable across supported filesystems)",
        )
    path = PurePosixPath(normalized)
    raw_parts = normalized.split("/")
    # Strip a single trailing empty segment, i.e. the one-slash directory
    # marker that legitimate ZIPs use ("mydir/", "mydir/subdir/"). Anything
    # else that produces an empty segment - consecutive slashes ("a//b") or a
    # second trailing slash - is left in place and rejected below as malformed.
    if raw_parts and raw_parts[-1] == "":
        raw_parts = raw_parts[:-1]
    has_windows_drive = re.match(r"^[A-Za-z]:", normalized) is not None
    if (
        not raw_parts
        or path.is_absolute()
        or has_windows_drive
        or any(part in {"", ".", ".."} for part in raw_parts)
    ):
        _raise(
            error_type,
            f"Unsafe path in {archive_label} archive: {name!r} "
            "(potential path traversal)",
        )
    for part in raw_parts:
        reserved_stem = part.partition(".")[0].partition(":")[0].rstrip(" ")
        if (
            len(part.encode("utf-8")) > MAX_ZIP_COMPONENT_BYTES
            or any(
                unicodedata.category(character) == "Cc"
                for character in part
            )
            or any(character in _WINDOWS_INVALID_FILENAME_CHARS for character in part)
            or part.startswith(" ")
            or part.endswith((" ", "."))
            or _WINDOWS_RESERVED_FILENAME.fullmatch(reserved_stem)
        ):
            _raise(
                error_type,
                f"Unsafe path in {archive_label} archive: {name!r} "
                "(not portable across supported filesystems)",
            )
    return normalized


def normalize_zip_member_name(
    name: str,
    *,
    error_type: type[ErrorT] = ValueError,
) -> str:
    """Return a normalized, portable ZIP member name or raise if unsafe."""
    return normalize_archive_member_name(
        name,
        archive_label="ZIP",
        error_type=error_type,
    )


def portable_archive_path_key(name: str) -> tuple[str, ...]:
    """Return a comparison key for filesystems with case/Unicode folding."""
    normalized_name = name.replace("\\", "/")
    return tuple(
        unicodedata.normalize("NFC", part.casefold())
        for part in normalized_name.removesuffix("/").split("/")
    )


def portable_zip_path_key(name: str) -> tuple[str, ...]:
    """Backward-compatible ZIP-specific alias for portable archive keys."""
    return portable_archive_path_key(name)


def _raise_zip64(error_type: type[ErrorT]) -> NoReturn:
    _raise(
        error_type,
        "ZIP64 archives are not supported by the bounded extractor",
    )


def _preflight_zip_entry_features(
    extract_version: int,
    compression_method: int,
    *,
    error_type: type[ErrorT],
) -> None:
    """Enforce the formats whose output can be bounded by ``ZipExtFile``.

    Python's BZIP2 and LZMA ``ZipExtFile`` paths do not pass the requested
    output length to the decompressor; only STORED and DEFLATED preserve this
    module's hard memory bound. APPNOTE assigns extract version 4.5 to ZIP64
    size extensions. Because this field declares the minimum extractor feature
    level, reject 4.5 and every newer level for the supported methods,
    independently of the usual size sentinels and extra field.
    """
    if compression_method not in _BOUNDED_ZIP_COMPRESSION_METHODS:
        _raise(
            error_type,
            f"Unsupported ZIP compression method {compression_method}; "
            "the bounded extractor supports only STORED and DEFLATED",
        )
    if extract_version >= _ZIP64_MIN_EXTRACT_VERSION:
        _raise(
            error_type,
            "ZIP64 or newer ZIP features requiring extractor version 4.5 or "
            "newer are not supported by the bounded extractor",
        )


def _reject_zip64_extra_fields(
    extra: bytes,
    zip_path: Path,
    *,
    error_type: type[ErrorT],
) -> None:
    """Reject ZIP64 extra fields and malformed complete extra records."""
    offset = 0
    while offset + _ZIP_EXTRA_HEADER.size <= len(extra):
        field_id, field_size = _ZIP_EXTRA_HEADER.unpack_from(extra, offset)
        field_end = offset + _ZIP_EXTRA_HEADER.size + field_size
        if field_id == _ZIP64_EXTRA_FIELD_ID:
            _raise_zip64(error_type)
        if field_end > len(extra):
            _raise(error_type, f"Invalid ZIP archive: {zip_path}")
        offset = field_end


def _preflight_zip_local_header(
    archive_file,
    zip_path: Path,
    *,
    error_type: type[ErrorT],
    archive_prefix_size: int,
    central_directory_start: int,
    local_header_offset: int,
) -> None:
    """Reject local-entry ZIP64 indicators before ``ZipFile`` is constructed."""
    physical_offset = archive_prefix_size + local_header_offset
    if (
        physical_offset < archive_prefix_size
        or physical_offset + _ZIP_LOCAL_HEADER_SIZE > central_directory_start
    ):
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")

    archive_file.seek(physical_offset)
    header = archive_file.read(_ZIP_LOCAL_HEADER_SIZE)
    if (
        len(header) != _ZIP_LOCAL_HEADER_SIZE
        or header[:4] != _ZIP_LOCAL_SIGNATURE
    ):
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")

    extract_version = struct.unpack_from("<H", header, 4)[0]
    compression_method = struct.unpack_from("<H", header, 8)[0]
    _preflight_zip_entry_features(
        extract_version,
        compression_method,
        error_type=error_type,
    )

    compressed_size, uncompressed_size = struct.unpack_from("<LL", header, 18)
    if (
        compressed_size == _ZIP_UINT32_MAX
        or uncompressed_size == _ZIP_UINT32_MAX
    ):
        _raise_zip64(error_type)

    filename_size, extra_size = struct.unpack_from("<HH", header, 26)
    extra_offset = physical_offset + _ZIP_LOCAL_HEADER_SIZE + filename_size
    if extra_offset + extra_size > central_directory_start:
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")

    archive_file.seek(extra_offset)
    extra = archive_file.read(extra_size)
    if len(extra) != extra_size:
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")
    _reject_zip64_extra_fields(extra, zip_path, error_type=error_type)


def _preflight_zip_central_directory(
    archive_file,
    zip_path: Path,
    *,
    error_type: type[ErrorT],
    max_entries: int,
) -> None:
    """Bound and count the central directory before ``ZipFile`` materializes it."""
    archive_file.seek(0, 2)
    file_size = archive_file.tell()
    tail_size = min(file_size, _ZIP_EOCD.size + _ZIP_MAX_COMMENT_BYTES)
    archive_file.seek(file_size - tail_size)
    tail = archive_file.read(tail_size)

    # ZipFile selects the last EOCD signature in the search window. Inspect
    # exactly that record too: falling back to an earlier signature would let
    # the preflight validate one central directory while ZipFile materializes
    # another.
    eocd_index = tail.rfind(_ZIP_EOCD_SIGNATURE)
    if eocd_index < 0 or eocd_index + _ZIP_EOCD.size > len(tail):
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")
    eocd = _ZIP_EOCD.unpack_from(tail, eocd_index)
    comment_size = eocd[-1]
    if eocd_index + _ZIP_EOCD.size + comment_size != len(tail):
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")

    eocd_offset = file_size - len(tail) + eocd_index
    if eocd_offset >= 20:
        archive_file.seek(eocd_offset - 20)
        if archive_file.read(4) == _ZIP64_LOCATOR_SIGNATURE:
            _raise_zip64(error_type)

    (
        _signature,
        disk_number,
        central_directory_disk,
        entries_on_disk,
        declared_entries,
        central_directory_size,
        central_directory_offset,
        _comment_size,
    ) = eocd
    if (
        disk_number != 0
        or central_directory_disk != 0
        or entries_on_disk != declared_entries
    ):
        _raise(error_type, "Multi-disk ZIP archives are not supported")
    if (
        declared_entries == _ZIP_UINT16_MAX
        or central_directory_size == _ZIP_UINT32_MAX
        or central_directory_offset == _ZIP_UINT32_MAX
    ):
        _raise_zip64(error_type)
    if declared_entries > max_entries:
        _raise(
            error_type,
            f"ZIP archive contains too many entries "
            f"({declared_entries} > {max_entries})",
        )
    if central_directory_size > MAX_ZIP_CENTRAL_DIRECTORY_BYTES:
        _raise(
            error_type,
            f"ZIP central directory exceeds maximum size of "
            f"{MAX_ZIP_CENTRAL_DIRECTORY_BYTES} bytes",
        )

    central_directory_start = eocd_offset - central_directory_size
    if (
        central_directory_start < 0
        or central_directory_offset > central_directory_start
    ):
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")
    archive_prefix_size = central_directory_start - central_directory_offset

    consumed = 0
    actual_entries = 0
    local_header_offsets: list[int] = []
    while consumed < central_directory_size:
        archive_file.seek(central_directory_start + consumed)
        remaining = central_directory_size - consumed
        if remaining < _ZIP_CENTRAL_HEADER_SIZE:
            _raise(error_type, f"Invalid ZIP archive: {zip_path}")
        header = archive_file.read(_ZIP_CENTRAL_HEADER_SIZE)
        if (
            len(header) != _ZIP_CENTRAL_HEADER_SIZE
            or header[:4] != _ZIP_CENTRAL_SIGNATURE
        ):
            _raise(error_type, f"Invalid ZIP archive: {zip_path}")

        extract_version = struct.unpack_from("<H", header, 6)[0]
        compression_method = struct.unpack_from("<H", header, 10)[0]
        _preflight_zip_entry_features(
            extract_version,
            compression_method,
            error_type=error_type,
        )

        compressed_size, uncompressed_size = struct.unpack_from("<LL", header, 20)
        disk_number_start = struct.unpack_from("<H", header, 34)[0]
        local_header_offset = struct.unpack_from("<L", header, 42)[0]
        if (
            compressed_size == _ZIP_UINT32_MAX
            or uncompressed_size == _ZIP_UINT32_MAX
            or local_header_offset == _ZIP_UINT32_MAX
            or disk_number_start == _ZIP_UINT16_MAX
        ):
            _raise_zip64(error_type)
        if disk_number_start != 0:
            _raise(error_type, "Multi-disk ZIP archives are not supported")

        filename_size, extra_size, comment_size = struct.unpack_from(
            "<HHH", header, 28
        )
        variable_size = filename_size + extra_size + comment_size
        record_size = _ZIP_CENTRAL_HEADER_SIZE + variable_size
        if record_size > remaining:
            _raise(error_type, f"Invalid ZIP archive: {zip_path}")
        variable_data = archive_file.read(variable_size)
        if len(variable_data) != variable_size:
            _raise(error_type, f"Invalid ZIP archive: {zip_path}")
        extra = variable_data[filename_size : filename_size + extra_size]
        _reject_zip64_extra_fields(extra, zip_path, error_type=error_type)
        local_header_offsets.append(local_header_offset)

        consumed += record_size
        actual_entries += 1
        if actual_entries > max_entries:
            _raise(
                error_type,
                f"ZIP archive contains too many entries "
                f"({actual_entries} > {max_entries})",
            )

    if actual_entries != declared_entries:
        _raise(error_type, f"Invalid ZIP archive: {zip_path}")

    for local_header_offset in local_header_offsets:
        _preflight_zip_local_header(
            archive_file,
            zip_path,
            error_type=error_type,
            archive_prefix_size=archive_prefix_size,
            central_directory_start=central_directory_start,
            local_header_offset=local_header_offset,
        )


@contextmanager
def open_zip_bounded(
    zip_path: Path,
    *,
    archive_file: BinaryIO | None = None,
    error_type: type[ErrorT] = ValueError,
    max_entries: int = MAX_ZIP_ENTRIES,
) -> Iterator[zipfile.ZipFile]:
    """Open an untrusted ZIP after a bounded-memory header preflight."""
    _validate_non_negative_int(max_entries, "max_entries")
    zip_path = Path(zip_path)
    with ExitStack() as stack:
        if archive_file is None:
            try:
                archive_file = stack.enter_context(zip_path.open("rb"))
            except OSError as exc:
                _raise_from(error_type, f"Invalid ZIP archive: {zip_path}", exc)
        try:
            _preflight_zip_central_directory(
                archive_file,
                zip_path,
                error_type=error_type,
                max_entries=max_entries,
            )
        except OSError as exc:
            _raise_from(error_type, f"Invalid ZIP archive: {zip_path}", exc)
        try:
            archive_file.seek(0)
            zf = stack.enter_context(zipfile.ZipFile(archive_file, "r"))
        except Exception as exc:
            _raise_from(error_type, f"Invalid ZIP archive: {zip_path}", exc)
        yield zf


def safe_extract_zip(
    zip_path: Path,
    target_dir: Path,
    *,
    archive_file: BinaryIO | None = None,
    error_type: type[ErrorT] = ValueError,
    max_entries: int = MAX_ZIP_ENTRIES,
    max_member_bytes: int = MAX_ZIP_MEMBER_BYTES,
    max_total_bytes: int = MAX_ZIP_TOTAL_BYTES,
) -> None:
    """Extract a ZIP archive after path, symlink, and size validation."""
    _validate_non_negative_int(max_member_bytes, "max_member_bytes")
    _validate_non_negative_int(max_total_bytes, "max_total_bytes")
    try:
        target_root = target_dir.resolve()
    except OSError as exc:
        _raise_from(error_type, f"Invalid ZIP extraction target: {target_dir}", exc)

    with open_zip_bounded(
        zip_path,
        archive_file=archive_file,
        error_type=error_type,
        max_entries=max_entries,
    ) as zf:
        try:
            members = zf.infolist()
        except zipfile.BadZipFile as exc:
            _raise_from(error_type, f"Invalid ZIP archive: {zip_path}", exc)
        if len(members) > max_entries:
            _raise(
                error_type,
                f"ZIP archive contains too many entries ({len(members)} > {max_entries})",
            )

        normalized_members: list[tuple[zipfile.ZipInfo, str, bool]] = []
        validated_paths: dict[tuple[str, ...], tuple[str, bool]] = {}
        total_size = 0
        for member in members:
            normalized_name = normalize_zip_member_name(
                member.filename,
                error_type=error_type,
            )
            is_dir = member.is_dir() or normalized_name.endswith("/")
            path_key = portable_archive_path_key(normalized_name)

            existing = validated_paths.get(path_key)
            if existing is not None:
                _raise(
                    error_type,
                    f"Conflicting path in ZIP archive: {member.filename} conflicts "
                    f"with {existing[0]}",
                )
            validated_paths[path_key] = (member.filename, is_dir)

            mode = member.external_attr >> 16
            if stat.S_ISLNK(mode):
                _raise(error_type, f"Unsafe symlink in ZIP archive: {member.filename}")

            member_path = (target_dir / normalized_name).resolve()
            try:
                member_path.relative_to(target_root)
            except ValueError:
                _raise(
                    error_type,
                    f"Unsafe path in ZIP archive: {member.filename} "
                    "(potential path traversal)",
                )

            if not is_dir:
                if member.file_size > max_member_bytes:
                    _raise(
                        error_type,
                        f"ZIP member {member.filename} exceeds maximum size "
                        f"of {max_member_bytes} bytes",
                    )
                total_size += member.file_size
                if total_size > max_total_bytes:
                    _raise(
                        error_type,
                        f"ZIP archive exceeds maximum uncompressed size "
                        f"of {max_total_bytes} bytes",
                    )

            normalized_members.append((member, normalized_name, is_dir))

        # Tuple sorting places every path immediately before its descendants.
        # One adjacent comparison per entry detects file/directory conflicts
        # without repeatedly rebuilding every path prefix.
        for (
            (path_key, (original, is_dir)),
            (next_key, (next_original, _next_is_dir)),
        ) in pairwise(sorted(validated_paths.items())):
            if (
                not is_dir
                and len(next_key) > len(path_key)
                and next_key[: len(path_key)] == path_key
            ):
                _raise(
                    error_type,
                    f"Conflicting path in ZIP archive: {original} conflicts "
                    f"with {next_original}",
                )

        # The loop above bounds the *declared* total via member.file_size, but a
        # crafted archive can understate those headers. Mirror the per-member
        # guard below with a cumulative count of the bytes actually written so
        # the total-size bound holds even when the headers lie.
        total_written = 0
        for member, normalized_name, is_dir in normalized_members:
            member_path = target_dir / normalized_name
            if is_dir:
                try:
                    member_path.mkdir(parents=True, exist_ok=True)
                except OSError as exc:
                    _raise_from(
                        error_type,
                        f"Failed to create ZIP directory {member.filename}: {exc}",
                        exc,
                    )
                continue

            try:
                member_path.parent.mkdir(parents=True, exist_ok=True)
            except OSError as exc:
                _raise_from(
                    error_type,
                    f"Failed to create parent directory for ZIP member {member.filename}: {exc}",
                    exc,
                )
            written = 0
            # Raised outside the try below: if error_type subclasses OSError or
            # RuntimeError, raising inside would re-wrap the limit error as
            # "Failed to extract" and lose the size-bound message.
            limit_error: str | None = None
            try:
                with zf.open(member, "r") as source, member_path.open("wb") as dest:
                    while True:
                        chunk = source.read(READ_CHUNK_SIZE)
                        if not chunk:
                            break
                        written += len(chunk)
                        if written > max_member_bytes:
                            limit_error = (
                                f"ZIP member {member.filename} exceeds maximum size "
                                f"of {max_member_bytes} bytes"
                            )
                            break
                        total_written += len(chunk)
                        if total_written > max_total_bytes:
                            limit_error = (
                                f"ZIP archive exceeds maximum uncompressed size "
                                f"of {max_total_bytes} bytes"
                            )
                            break
                        dest.write(chunk)
            except Exception as exc:
                _raise_from(
                    error_type,
                    f"Failed to extract ZIP member {member.filename}: {exc}",
                    exc,
                )
            if limit_error is not None:
                _raise(error_type, limit_error)


def safe_extract_tar(
    archive_path: Path,
    target_dir: Path,
    *,
    archive_file: BinaryIO | None = None,
    error_type: type[ErrorT] = ValueError,
    max_entries: int = MAX_ZIP_ENTRIES,
    max_member_bytes: int = MAX_ZIP_MEMBER_BYTES,
    max_total_bytes: int = MAX_ZIP_TOTAL_BYTES,
) -> None:
    """Extract a gzip-compressed tar after ZIP-equivalent safety validation."""
    _validate_non_negative_int(max_entries, "max_entries")
    _validate_non_negative_int(max_member_bytes, "max_member_bytes")
    _validate_non_negative_int(max_total_bytes, "max_total_bytes")
    archive_path = Path(archive_path)
    try:
        target_root = target_dir.resolve()
    except OSError as exc:
        _raise_from(error_type, f"Invalid tar extraction target: {target_dir}", exc)

    try:
        if archive_file is not None:
            archive_file.seek(0)
        archive = tarfile.open(
            archive_path if archive_file is None else None,
            mode="r:gz",
            fileobj=archive_file,
        )
    except (*_TAR_DECOMPRESSION_ERRORS, OSError) as exc:
        _raise_from(error_type, f"Invalid tar.gz archive: {archive_path}", exc)

    with archive:
        validated: list[tuple[tarfile.TarInfo, str, bool]] = []
        validated_paths: dict[tuple[str, ...], tuple[str, bool]] = {}
        total_size = 0
        try:
            for index, member in enumerate(archive, start=1):
                if index > max_entries:
                    _raise(
                        error_type,
                        f"tar.gz archive contains too many entries "
                        f"({index} > {max_entries})",
                    )
                normalized_name = normalize_archive_member_name(
                    member.name,
                    archive_label="tar.gz",
                    error_type=error_type,
                )
                is_dir = member.isdir()
                if member.issym():
                    _raise(
                        error_type,
                        f"Unsafe symlink in tar.gz archive: {member.name}",
                    )
                if member.islnk():
                    _raise(
                        error_type,
                        f"Unsafe hard link in tar.gz archive: {member.name}",
                    )
                if not is_dir and not member.isreg():
                    _raise(
                        error_type,
                        f"Unsafe member type in tar.gz archive: {member.name}",
                    )

                path_key = portable_archive_path_key(normalized_name)
                existing = validated_paths.get(path_key)
                if existing is not None:
                    _raise(
                        error_type,
                        f"Conflicting path in tar.gz archive: {member.name} "
                        f"conflicts with {existing[0]}",
                    )
                validated_paths[path_key] = (member.name, is_dir)

                member_path = (target_dir / normalized_name).resolve()
                try:
                    member_path.relative_to(target_root)
                except ValueError:
                    _raise(
                        error_type,
                        f"Unsafe path in tar.gz archive: {member.name} "
                        "(potential path traversal)",
                    )

                if not is_dir:
                    if member.size > max_member_bytes:
                        _raise(
                            error_type,
                            f"tar.gz member {member.name} exceeds maximum size "
                            f"of {max_member_bytes} bytes",
                        )
                    total_size += member.size
                    if total_size > max_total_bytes:
                        _raise(
                            error_type,
                            f"tar.gz archive exceeds maximum uncompressed size "
                            f"of {max_total_bytes} bytes",
                        )
                validated.append((member, normalized_name, is_dir))
        except (*_TAR_DECOMPRESSION_ERRORS, OSError) as exc:
            _raise_from(
                error_type,
                f"Invalid tar.gz archive: {archive_path}",
                exc,
            )

        for (
            (path_key, (original, is_dir)),
            (next_key, (next_original, _next_is_dir)),
        ) in pairwise(sorted(validated_paths.items())):
            if (
                not is_dir
                and len(next_key) > len(path_key)
                and next_key[: len(path_key)] == path_key
            ):
                _raise(
                    error_type,
                    f"Conflicting path in tar.gz archive: {original} conflicts "
                    f"with {next_original}",
                )

        total_written = 0
        for member, normalized_name, is_dir in validated:
            member_path = target_dir / normalized_name
            if is_dir:
                try:
                    member_path.mkdir(parents=True, exist_ok=True)
                except OSError as exc:
                    _raise_from(
                        error_type,
                        f"Failed to create tar.gz directory {member.name}: {exc}",
                        exc,
                    )
                continue
            try:
                member_path.parent.mkdir(parents=True, exist_ok=True)
                source = archive.extractfile(member)
                if source is None:
                    _raise(
                        error_type,
                        f"Failed to read tar.gz member {member.name}",
                    )
                written = 0
                limit_error: str | None = None
                with source, member_path.open("wb") as dest:
                    while True:
                        chunk = source.read(READ_CHUNK_SIZE)
                        if not chunk:
                            break
                        written += len(chunk)
                        if written > max_member_bytes:
                            limit_error = (
                                f"tar.gz member {member.name} exceeds maximum size "
                                f"of {max_member_bytes} bytes"
                            )
                            break
                        total_written += len(chunk)
                        if total_written > max_total_bytes:
                            limit_error = (
                                f"tar.gz archive exceeds maximum uncompressed size "
                                f"of {max_total_bytes} bytes"
                            )
                            break
                        dest.write(chunk)
            except Exception as exc:
                _raise_from(
                    error_type,
                    f"Failed to extract tar.gz member {member.name}: {exc}",
                    exc,
                )
            if limit_error is not None:
                _raise(error_type, limit_error)


def safe_extract_archive(
    archive_path: Path,
    target_dir: Path,
    *,
    archive_file: BinaryIO | None = None,
    source_name: str | None = None,
    content_type: str | None = None,
    error_type: type[ErrorT] = ValueError,
    max_entries: int = MAX_ZIP_ENTRIES,
    max_member_bytes: int = MAX_ZIP_MEMBER_BYTES,
    max_total_bytes: int = MAX_ZIP_TOTAL_BYTES,
) -> ArchiveFormat:
    """Detect and securely extract a supported archive."""
    archive_format = detect_archive_format(
        archive_path,
        archive_file=archive_file,
        source_name=source_name,
        content_type=content_type,
        error_type=error_type,
    )
    extractor = safe_extract_zip if archive_format == "zip" else safe_extract_tar
    extractor(
        archive_path,
        target_dir,
        archive_file=archive_file,
        error_type=error_type,
        max_entries=max_entries,
        max_member_bytes=max_member_bytes,
        max_total_bytes=max_total_bytes,
    )
    return archive_format


===== ARQUIVO: src/specify_cli/_file_handles.py =====
"""Private platform primitives for confined filesystem operations."""

from collections.abc import Iterator
from contextlib import contextmanager
import errno
import os
import secrets
import stat
import struct
import sys
import tempfile
from pathlib import Path, PureWindowsPath
from typing import Literal, NamedTuple


_IdentityKind = Literal["fileid128", "legacy64"]


def rename_noreplace(source: Path, destination: Path) -> None:
    """Rename on the same filesystem without ever replacing the destination."""
    if os.name == "nt":
        os.rename(source, destination)  # Windows does not enable replacement for os.rename.
        return

    unsupported = "Atomic no-clobber rename is unavailable on this platform"
    if sys.platform not in {"darwin", "linux"}:
        raise OSError(errno.ENOTSUP, unsupported, source, None, destination)

    try:
        import ctypes

        libc = ctypes.CDLL(None, use_errno=True)
        if sys.platform == "darwin":
            rename = libc.renamex_np
            rename.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
            args = (os.fsencode(source), os.fsencode(destination), 0x4)  # RENAME_EXCL
        else:
            rename = libc.renameat2
            rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
            args = (-100, os.fsencode(source), -100, os.fsencode(destination), 1)  # AT_FDCWD, RENAME_NOREPLACE
    except (ImportError, AttributeError) as exc:
        raise OSError(errno.ENOTSUP, unsupported, source, None, destination) from exc

    rename.restype = ctypes.c_int
    if rename(*args) != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), source, None, destination)


class _WindowsFileIdentity(NamedTuple):
    kind: _IdentityKind
    volume: int
    file_id: bytes


def _open_windows_child(
    parent: int, name: str, *, directory: bool | None, access: int,
    sharing: int, allow_reparse: bool = False,
) -> int:
    """Open one component relative to an already validated directory handle."""
    if PureWindowsPath(name).parts != (name,) or PureWindowsPath(name).anchor or name == ".." or "\0" in name:
        raise ValueError(f"Expected a single relative Windows path component: {name!r}")
    encoded_length = len(name.encode("utf-16-le", errors="surrogatepass"))
    if encoded_length > 65532:
        raise OSError(errno.ENAMETOOLONG, "Windows path component is too long", name)

    import ctypes
    from ctypes import wintypes
    from . import _windows_abi as abi

    native = ctypes.WinDLL("ntdll")
    create = native.NtCreateFile
    create.argtypes = [
        ctypes.POINTER(wintypes.HANDLE), ctypes.c_uint32,
        abi._ObjectAttributesPointer, abi._IoStatusBlockPointer,
        wintypes.LPVOID, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_uint32,
        ctypes.c_uint32, wintypes.LPVOID, ctypes.c_uint32,
    ]
    create.restype = ctypes.c_int32
    dos_error = native.RtlNtStatusToDosError
    dos_error.argtypes = [ctypes.c_int32]
    dos_error.restype = ctypes.c_uint32
    buffer = ctypes.create_unicode_buffer(name)
    unicode_name = abi._UnicodeString(
        encoded_length, encoded_length + 2, ctypes.cast(buffer, wintypes.LPWSTR)
    )
    # OBJ_DONT_REPARSE and FILE_OPEN_REPARSE_POINT keep resolution on this handle.
    attributes = abi._ObjectAttributes(
        ctypes.sizeof(abi._ObjectAttributes), parent, ctypes.pointer(unicode_name),
        0x40 | (0 if allow_reparse else 0x1000), None, None,
    )
    handle = wintypes.HANDLE()
    status = abi._IoStatusBlock()
    options = 0x00200000 | 0x20  # FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT.
    if directory is not None:
        options |= 0x1 if directory else 0x40
    result = create(
        ctypes.byref(handle), access | 0x100000,  # SYNCHRONIZE is required for synchronous I/O.
        ctypes.byref(attributes), ctypes.byref(status), None, 0,
        sharing, 1, options, None, 0,
    )
    if result < 0:
        raise ctypes.WinError(dos_error(result))
    if not handle.value:
        raise OSError(errno.EBADF, "Native child open returned no handle", name)
    return handle.value


@contextmanager
def _windows_entry(parent: int, name: str, *, deleting: bool = False) -> Iterator[int]:
    """Open the leaf itself relative to its directory, including allowed links."""
    handle = _open_windows_child(
        parent, name, directory=None, access=0x80 | (0x10000 if deleting else 0),
        sharing=0x7, allow_reparse=True,
    )
    try:
        yield handle
    finally:
        _windows_api().CloseHandle(handle)


def _windows_mode(handle: int) -> int:
    import ctypes

    class Attributes(ctypes.Structure):
        _fields_ = [("attributes", ctypes.c_uint32), ("tag", ctypes.c_uint32)]

    info = Attributes()
    if not _windows_api().GetFileInformationByHandleEx(
        handle, 9, ctypes.byref(info), ctypes.sizeof(info)
    ):
        raise ctypes.WinError(ctypes.get_last_error())
    if info.attributes & 0x400:
        if info.tag != 0xA000000C:
            raise OSError(errno.ELOOP, "Unsupported Windows reparse point")
        return stat.S_IFLNK
    return stat.S_IFDIR if info.attributes & 0x10 else stat.S_IFREG


def _windows_readlink(handle: int) -> str:
    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    control = kernel.DeviceIoControl
    control.argtypes = [
        wintypes.HANDLE, wintypes.DWORD, wintypes.LPVOID, wintypes.DWORD,
        wintypes.LPVOID, wintypes.DWORD, wintypes.LPDWORD, wintypes.LPVOID,
    ]
    control.restype = wintypes.BOOL
    buffer = ctypes.create_string_buffer(16384)
    length = wintypes.DWORD()
    if not control(
        handle, 0x900A8, None, 0, buffer, len(buffer), ctypes.byref(length), None
    ):
        raise ctypes.WinError(ctypes.get_last_error())
    data = buffer.raw[:length.value]
    if len(data) < 20:
        raise OSError(errno.EIO, "Incomplete Windows symlink data")
    tag, size, _, offset, count, _, _, flags = struct.unpack_from("<IHHHHHHI", data)
    end = 20 + offset + count
    if (
        tag != 0xA000000C or offset % 2 or not count or count % 2 or flags & ~1
        or 8 + size > len(data) or end > 8 + size
    ):
        raise OSError(errno.EIO, "Invalid Windows symlink data")
    target = data[20 + offset:end].decode("utf-16-le", errors="surrogatepass")
    if "\0" in target:
        raise OSError(errno.EIO, "Invalid Windows symlink target")
    if not flags & 1 and target.startswith("\\??\\"):
        target = "\\\\?\\" + target[4:]
    return target


def _windows_directory_names(handle: int) -> list[str]:
    import ctypes

    buffer = ctypes.create_string_buffer(131072)
    names = []
    kind = 15  # FileFullDirectoryRestartInfo, then FileFullDirectoryInfo.
    while True:
        if not _windows_api().GetFileInformationByHandleEx(handle, kind, buffer, len(buffer)):
            error = ctypes.get_last_error()
            if error == 18:  # ERROR_NO_MORE_FILES.
                return names
            raise ctypes.WinError(error)
        kind = 14
        data = buffer.raw
        offset = 0
        while True:
            if offset + 68 > len(data):
                raise OSError(errno.EIO, "Incomplete Windows directory entry")
            next_entry = struct.unpack_from("<I", data, offset)[0]
            size = struct.unpack_from("<I", data, offset + 60)[0]
            end = offset + 68 + size
            if not size or size % 2 or end > len(data):
                raise OSError(errno.EIO, "Invalid Windows directory entry")
            name = data[offset + 68:end].decode("utf-16-le", errors="surrogatepass")
            if name not in (".", ".."):
                if PureWindowsPath(name).parts != (name,) or PureWindowsPath(name).anchor or "\0" in name:
                    raise OSError(errno.EIO, "Invalid Windows directory component")
                names.append(name)
            if not next_entry:
                break
            if next_entry % 8 or next_entry < 68 + size:
                raise OSError(errno.EIO, "Invalid Windows directory entry offset")
            offset += next_entry


def _windows_delete(handle: int) -> None:
    """Mark the opened object for removal, never reopen its pathname."""
    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    dispose = kernel.SetFileInformationByHandle
    dispose.argtypes = [wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD]
    dispose.restype = wintypes.BOOL
    delete = ctypes.c_int32(True)
    if not dispose(handle, 4, ctypes.byref(delete), ctypes.sizeof(delete)):
        raise ctypes.WinError(ctypes.get_last_error())


def _windows_api():
    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateFileW.argtypes = [
        wintypes.LPCWSTR,
        wintypes.DWORD,
        wintypes.DWORD,
        wintypes.LPVOID,
        wintypes.DWORD,
        wintypes.DWORD,
        wintypes.HANDLE,
    ]
    kernel.CreateFileW.restype = wintypes.HANDLE
    kernel.GetFileInformationByHandleEx.argtypes = [
        wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD
    ]
    kernel.GetFileInformationByHandleEx.restype = wintypes.BOOL
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.CloseHandle.restype = wintypes.BOOL
    return kernel


def _open_windows_handle(
    path: Path, *, directory: bool, overwrite: bool = False,
    create_attributes: int | None = None, parent: int | None = None, traverse: bool = False,
    pin: bool = True,
) -> int:
    if parent is not None and create_attributes is not None:
        raise ValueError("Relative Windows handle opens do not support creation")
    import ctypes
    from ctypes import wintypes

    class AttributeTagInfo(ctypes.Structure):
        _fields_ = [("attributes", wintypes.DWORD), ("tag", wintypes.DWORD)]

    kernel = _windows_api()
    access = (0x80 | (0x20 if traverse else 0x1)) if directory else 0x80000000
    if not pin:
        access = 0x80
    if overwrite:
        access = 0x40000000 | 0x80
    sharing = 0x3 if pin else 0x7
    if parent is None:
        # FILE_TRAVERSE participates in sharing checks without requiring enumeration.
        handle = kernel.CreateFileW(
            str(path), access, sharing, None,
            3 if create_attributes is None else 1,  # OPEN_EXISTING or CREATE_NEW.
            0x00200000 | 0x02000000 | (create_attributes or 0), None,
        )
        if handle == wintypes.HANDLE(-1).value:
            raise ctypes.WinError(ctypes.get_last_error())
    else:
        handle = _open_windows_child(
            parent, str(path), directory=directory, access=access, sharing=sharing
        )
    try:
        attributes = AttributeTagInfo()
        if not kernel.GetFileInformationByHandleEx(
            handle, 9, ctypes.byref(attributes), ctypes.sizeof(attributes)
        ):
            raise ctypes.WinError(ctypes.get_last_error())
        if attributes.attributes & 0x400:
            raise OSError(errno.ELOOP, "Refusing a reparse-point filesystem path", str(path))
        if bool(attributes.attributes & 0x10) != directory:
            raise OSError(errno.EINVAL, "Unexpected filesystem object type", str(path))
        return handle
    except BaseException:
        kernel.CloseHandle(handle)
        raise


@contextmanager
def _windows_handle(
    path: Path, *, directory: bool, parent: int | None = None, traverse: bool = False,
    pin: bool = True,
) -> Iterator[int]:
    """Open a non-reparse object, optionally relative to a retained parent."""
    if not pin:
        handle = _open_windows_handle(
            path, directory=directory, parent=parent, traverse=traverse, pin=False
        )
    elif parent is None and not traverse:
        handle = _open_windows_handle(path, directory=directory)
    else:
        handle = _open_windows_handle(path, directory=directory, parent=parent, traverse=traverse)
    try:
        yield handle
    finally:
        _windows_api().CloseHandle(handle)


def _windows_filesystem(handle: int) -> str:
    """Query the opened volume, including network filesystems, without a pathname."""
    import ctypes
    from ctypes import wintypes
    from . import _windows_abi as abi

    class FilesystemAttributes(ctypes.Structure):
        _fields_ = [
            ("attributes", ctypes.c_uint32),
            ("maximum_component", ctypes.c_int32),
            ("name_length", ctypes.c_uint32),
            ("name", ctypes.c_uint16 * 261),
        ]

    native = ctypes.WinDLL("ntdll")
    query = native.NtQueryVolumeInformationFile
    query.argtypes = [
        wintypes.HANDLE, abi._IoStatusBlockPointer, wintypes.LPVOID,
        ctypes.c_uint32, ctypes.c_int,
    ]
    query.restype = ctypes.c_int32
    dos_error = native.RtlNtStatusToDosError
    dos_error.argtypes = [ctypes.c_int32]
    dos_error.restype = ctypes.c_uint32
    attributes = FilesystemAttributes()
    status = abi._IoStatusBlock()
    result = query(
        handle, ctypes.byref(status), ctypes.byref(attributes),
        ctypes.sizeof(attributes), 5,  # FileFsAttributeInformation.
    )
    if result != 0:
        raise ctypes.WinError(dos_error(result))
    length = attributes.name_length
    if not length or length % 2 or length > ctypes.sizeof(attributes.name):
        raise OSError(errno.EINVAL, "Invalid filesystem name from volume query")
    return bytes(attributes.name)[:length].decode("utf-16-le")


def _windows_legacy_file_id(handle: int) -> _WindowsFileIdentity:
    """Query a live legacy identity only on filesystems with usable 64-bit IDs."""
    import ctypes
    from ctypes import wintypes

    filesystem = _windows_filesystem(handle).upper()
    # ReFS needs 128 bits; unknown drivers may report non-identifying indexes.
    if filesystem not in {"FAT", "FAT32", "EXFAT", "NTFS"}:
        raise OSError(errno.ENOTSUP, f"No reliable legacy file identity for {filesystem}")

    class FileInformation(ctypes.Structure):
        _fields_ = [
            ("attributes", ctypes.c_uint32),
            ("times", ctypes.c_uint32 * 6),
            ("volume", ctypes.c_uint32),
            ("size_high", ctypes.c_uint32),
            ("size_low", ctypes.c_uint32),
            ("links", ctypes.c_uint32),
            ("index_high", ctypes.c_uint32),
            ("index_low", ctypes.c_uint32),
        ]

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    query = kernel.GetFileInformationByHandle
    query.argtypes = [wintypes.HANDLE, wintypes.LPVOID]
    query.restype = wintypes.BOOL
    information = FileInformation()
    if not query(handle, ctypes.byref(information)):
        raise ctypes.WinError(ctypes.get_last_error())
    index = (information.index_high << 32) | information.index_low
    if not index:
        raise OSError(errno.ENOTSUP, "No usable legacy file identity")
    return _WindowsFileIdentity("legacy64", information.volume, index.to_bytes(8, "little"))


def _windows_file_id(
    handle: int, *, kind: _IdentityKind | None = None
) -> _WindowsFileIdentity:
    """Select a supported identity once, or query the already selected scheme."""
    if kind == "legacy64":
        return _windows_legacy_file_id(handle)
    import ctypes
    from ctypes import wintypes

    class FileIdInfo(ctypes.Structure):
        _fields_ = [
            ("volume", ctypes.c_ulonglong),
            ("file_id", ctypes.c_ubyte * 16),
        ]

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    info = kernel.GetFileInformationByHandleEx
    info.argtypes = [wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD]
    info.restype = wintypes.BOOL
    identity = FileIdInfo()
    if not info(handle, 18, ctypes.byref(identity), ctypes.sizeof(identity)):
        error = ctypes.get_last_error()
        if kind is None and error in (1, 50, 87):
            return _windows_legacy_file_id(handle)
        raise ctypes.WinError(error)
    value = bytes(identity.file_id)
    if not any(value):
        if kind is None:
            return _windows_legacy_file_id(handle)
        raise OSError(errno.ENOTSUP, "No usable extended file identity")
    return _WindowsFileIdentity("fileid128", identity.volume, value)


def _windows_stat(handle: int) -> os.stat_result:
    """Get Python's native metadata without taking ownership of a borrowed handle."""
    import _winapi
    import msvcrt

    process = _winapi.GetCurrentProcess()
    duplicate = _winapi.DuplicateHandle(
        process, handle, process, 0, False, _winapi.DUPLICATE_SAME_ACCESS
    )
    try:
        fd = msvcrt.open_osfhandle(duplicate, os.O_RDONLY | os.O_NOINHERIT)
    except BaseException:
        _winapi.CloseHandle(duplicate)
        raise
    try:
        return os.fstat(fd)
    finally:
        os.close(fd)


@contextmanager
def windows_read_fd(handle: int) -> Iterator[int]:
    """Read the validated object through an independently owned duplicate."""
    import _winapi
    import msvcrt

    process = _winapi.GetCurrentProcess()
    duplicate = _winapi.DuplicateHandle(
        process, handle, process, 0, False, _winapi.DUPLICATE_SAME_ACCESS
    )
    try:
        fd = msvcrt.open_osfhandle(duplicate, os.O_RDONLY | os.O_BINARY)
    except BaseException:
        _winapi.CloseHandle(duplicate)
        raise
    try:
        yield fd
    finally:
        os.close(fd)


@contextmanager
def _windows_overwrite_fd(
    path: Path, *, create: bool = True, parent: int | None = None,
) -> Iterator[int]:
    """Open/create without following a new leaf or changing the CRT mask."""
    if parent is not None and create:
        raise ValueError("Relative Windows handle opens do not support creation")
    try:
        handle = (
            _open_windows_handle(path, directory=False, overwrite=True)
            if parent is None else
            _open_windows_handle(path, directory=False, overwrite=True, parent=parent)
        )
    except FileNotFoundError:
        if not create:
            raise
        attributes = _windows_creation_attributes()
        handle = _open_windows_handle(
            path, directory=False, overwrite=True, create_attributes=attributes
        )
    try:
        import msvcrt

        fd = msvcrt.open_osfhandle(handle, os.O_WRONLY | os.O_BINARY)
    except BaseException:
        _windows_api().CloseHandle(handle)
        raise
    try:
        yield fd
    finally:
        os.close(fd)


def _windows_creation_attributes() -> int:
    """Capture CRT-masked permissions in independent runtime-owned storage."""
    with tempfile.TemporaryDirectory(prefix="specify-mode-") as directory:
        parent = Path(directory)
        with _windows_handle(parent, directory=True):
            probe = parent / f".specify-mode-{secrets.token_hex(16)}.tmp"
            fd = os.open(probe, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_BINARY, 0o666)
            try:
                readonly = not os.fstat(fd).st_mode & stat.S_IWRITE
            finally:
                try:
                    os.chmod(probe, 0o600)
                finally:
                    os.close(fd)
                    os.unlink(probe)
    return 0x1 if readonly else 0


===== ARQUIVO: src/specify_cli/_file_policy.py =====
"""Strict project configuration bootstrap and explicit FileHelper handoff."""

from __future__ import annotations

import json
import stat
from pathlib import Path
from typing import Any, NoReturn

from ._init_options import INIT_OPTIONS_FILE
from .file_helper import FileHelper, FileHelperError


class ProjectPolicyError(ValueError):
    """The project configuration cannot safely supply a filesystem policy."""


def _validate_options(options: Any) -> dict[str, Any]:
    if not isinstance(options, dict):
        raise ProjectPolicyError(f"{INIT_OPTIONS_FILE} must contain a JSON object")
    if "allow_symlinks" in options and type(options["allow_symlinks"]) is not bool:
        raise ProjectPolicyError(
            f"{INIT_OPTIONS_FILE}: allow_symlinks must be a JSON boolean (true or false)"
        )
    return options


def _reject_json_constant(value: str) -> NoReturn:
    raise ValueError(f"Non-JSON numeric constant: {value}")


def read_project_options(project_root: Path) -> dict[str, Any]:
    """Read without following configuration links; only absence defaults."""
    try:
        files = FileHelper(project_root)
    except (OSError, FileHelperError, RuntimeError) as exc:
        raise ProjectPolicyError(
            f"Cannot establish project root for {INIT_OPTIONS_FILE}: {exc}"
        ) from exc
    try:
        with files:
            text = files.read_text(INIT_OPTIONS_FILE)
    except FileNotFoundError:
        return {}
    except (OSError, UnicodeError, FileHelperError) as exc:
        raise ProjectPolicyError(
            f"Cannot read {INIT_OPTIONS_FILE}: {exc}. "
            "Ensure the configuration hierarchy is non-symlinked and readable."
        ) from exc
    try:
        options = json.loads(text, parse_constant=_reject_json_constant)
    except (ValueError, RecursionError) as exc:
        raise ProjectPolicyError(
            f"Invalid JSON in {INIT_OPTIONS_FILE}: {exc}. Repair the configuration."
        ) from exc
    return _validate_options(options)


def project_files(project_root: Path) -> FileHelper:
    """Resolve current policy afresh and return an immutable operation owner."""
    options = read_project_options(project_root)
    try:
        return FileHelper(project_root, allow_symlinks=options.get("allow_symlinks", False))
    except (OSError, FileHelperError, RuntimeError) as exc:
        raise ProjectPolicyError(f"Cannot establish project filesystem boundary: {exc}") from exc


def save_project_options(project_root: Path, options: dict[str, Any]) -> None:
    """Persist with deny-mode bootstrap and legacy metadata/text I/O behavior."""
    _validate_options(options)
    try:
        content = json.dumps(
            options, indent=2, sort_keys=True, ensure_ascii=False, allow_nan=False
        ) + "\n"
    except (TypeError, ValueError, RecursionError) as exc:
        raise ProjectPolicyError(f"Cannot encode {INIT_OPTIONS_FILE} as JSON: {exc}") from exc
    try:
        with FileHelper(project_root) as files:
            # Validate the entire destination before creating even .specify.
            try:
                files.read_text(INIT_OPTIONS_FILE)
            except FileNotFoundError:
                pass
            from .integrations._file_changes import after_file_change, before_file_change

            destination = project_root / INIT_OPTIONS_FILE
            before_file_change(destination)
            files.mkdir(".specify", exist_ok=True)
            files.overwrite_text(INIT_OPTIONS_FILE, content)
            after_file_change(destination)
    except (OSError, UnicodeError, FileHelperError, RuntimeError) as exc:
        raise ProjectPolicyError(
            f"Cannot write {INIT_OPTIONS_FILE}: {exc}. "
            "Ensure the configuration hierarchy is non-symlinked and writable."
        ) from exc


def _existing_init_parent(target: Path) -> Path:
    ancestor = target.parent
    while not ancestor.exists() and not ancestor.is_symlink():
        ancestor = ancestor.parent
    return ancestor


def _validate_init_traversal(target: Path) -> None:
    # Windows presence probes can fold missing/../existing before filesystem access.
    for index, part in enumerate(target.parts):
        if part != "..":
            continue
        prefix = Path(*target.parts[:index])
        try:
            is_directory = stat.S_ISDIR(prefix.stat().st_mode)
        except FileNotFoundError as exc:
            raise FileHelperError(
                f"Parent traversal requires an existing directory before '..': {prefix}"
            ) from exc
        if not is_directory:
            raise FileHelperError(
                f"Parent traversal requires an existing directory before '..': {prefix}"
            )


def preflight_init_root(target: Path) -> Path:
    """Validate original init spelling and policy before project preparation."""
    target = target.absolute()
    try:
        _validate_init_traversal(target)
        if target.exists() or target.is_symlink():
            read_project_options(target)
        else:
            with FileHelper(_existing_init_parent(target)) as files:
                try:
                    files.read_bytes(target)
                except FileNotFoundError:
                    pass
        return target.resolve()
    except (OSError, FileHelperError, RuntimeError) as exc:
        raise ProjectPolicyError(
            f"Cannot establish init project root {target}: {exc}"
        ) from exc


def prepare_init_root(target: Path) -> Path:
    """Create a missing init root beneath its nearest existing trusted parent.

    Existing explicit root aliases are trusted just like FileHelper roots.
    For new roots, deny traversal below the nearest existing directory.
    """
    target = target.absolute()
    _validate_init_traversal(target)
    if target.exists() or target.is_symlink():
        with FileHelper(target):
            pass
        return target
    with FileHelper(_existing_init_parent(target)) as files:
        files.mkdir(target, parents=True, exist_ok=True)
    return target


===== ARQUIVO: src/specify_cli/_init_options.py =====
"""Helpers for interpreting persisted init options."""

import json
from collections.abc import Mapping
from pathlib import Path
from typing import Any, Union


INIT_OPTIONS_FILE = ".specify/init-options.json"


class _MissingInitOptionsFile:
    """Sentinel: init-options.json does not exist at all (legacy layout)."""

    def __repr__(self) -> str:  # pragma: no cover - debug aid only
        return "MISSING_INIT_OPTIONS_FILE"


MISSING_INIT_OPTIONS_FILE = _MissingInitOptionsFile()


def save_init_options(project_path: Path, options: dict[str, Any]) -> None:
    """Persist the CLI options used during ``specify init``."""
    from ._file_policy import save_project_options

    save_project_options(project_path, options)


def load_init_options(project_path: Path) -> dict[str, Any]:
    """Load persisted init options, returning an empty dict when unavailable."""
    path = project_path / INIT_OPTIONS_FILE
    if not path.exists():
        return {}
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError, UnicodeError):
        return {}
    return payload if isinstance(payload, dict) else {}


def is_ai_skills_enabled(opts: Mapping[str, Any] | None) -> bool:
    """Return True only when init options explicitly enable AI skills."""
    return isinstance(opts, Mapping) and opts.get("ai_skills") is True


def resolve_active_agent_for_registration(
    project_path: Path,
) -> Union[str, None, _MissingInitOptionsFile]:
    """Resolve the active integration key for active-only registration (#2948).

    ``load_init_options`` collapses "no file", "unreadable/malformed file",
    and "valid file with no recorded active agent" into the same ``{}``
    result, which previously made corrupted-but-present init-options behave
    like a legacy pre-init-options project and fall back to registering
    every detected agent. This helper distinguishes those cases explicitly:

    - Returns :data:`MISSING_INIT_OPTIONS_FILE` when init-options.json does
      not exist at all (pre-init-options layout or direct library use).
      Callers should fall back to detection-based registration for all
      agents, matching the original pre-#2948 behavior for such projects.
    - Returns ``None`` when init-options.json exists but could not provide a
      valid non-empty string active agent (malformed/unreadable JSON,
      non-object payload, or a non-string/empty ``ai`` value). Callers must
      fail closed (register nothing) rather than treat this like "no file"
      or pass a non-string key into agent-config lookups.
    - Returns the active agent key (a non-empty string) otherwise.
    """
    path = project_path / INIT_OPTIONS_FILE
    # A dangling symlink's target doesn't exist, so Path.exists() (which
    # follows symlinks) returns False even though the path itself is
    # present as a broken/corrupted entry. Treat any symlink as "present"
    # so a dangling one fails closed via the invalid-file branch below
    # instead of being mistaken for "no file at all" (legacy fallback).
    if not path.is_symlink() and not path.exists():
        return MISSING_INIT_OPTIONS_FILE

    active_agent = load_init_options(project_path).get("ai")
    if isinstance(active_agent, str) and active_agent:
        return active_agent
    return None


===== ARQUIVO: src/specify_cli/_install_ignore.py =====
"""Shared source-directory installation filtering for extensions and presets."""

import re
from pathlib import Path
from typing import Callable, List, Optional, Set

import pathspec


def load_install_ignore(
    source_dir: Path,
    ignore_filename: str,
    validation_error: type[Exception],
) -> Optional[Callable[[str, List[str]], Set[str]]]:
    """Load a UTF-8 ignore file as a copytree callback, or return None if absent.

    Match the extension installer's Git-style patterns, including whitespace
    trimming and backslash normalization. Only the named root ignore file is
    read; there are no default exclusions except the ignore filename itself.
    A non-file path, invalid encoding, or invalid patterns raise the caller's
    domain validation error before copying.
    Excluded directories are pruned by copytree, so child negations cannot
    restore files inside them unless the parent directory is also re-included.
    """
    ignore_file = source_dir / ignore_filename
    if not ignore_file.exists():
        return None
    if not ignore_file.is_file():
        raise validation_error(f"{ignore_filename} is not a regular file: {ignore_file}")

    # Accept UTF-8 with or without the BOM emitted by Windows PowerShell 5.1.
    # Strip it after decoding so error offsets remain relative to the file.
    try:
        raw = ignore_file.read_text(encoding="utf-8").removeprefix("\ufeff")
    except UnicodeDecodeError as e:
        raise validation_error(
            f"{ignore_filename} is not valid UTF-8: {ignore_file} "
            f"({e.reason} at byte {e.start})"
        )
    lines: List[str] = raw.splitlines()

    # Normalise backslashes in patterns so Windows-authored files work
    normalised: List[str] = []
    for line in lines:
        stripped = line.strip()
        if stripped and not stripped.startswith("#"):
            normalised.append(stripped.replace("\\", "/"))
        else:
            # Preserve blanks/comments so pathspec line numbers stay stable
            normalised.append(line)

    # Always ignore the ignore file itself, even after a negation pattern.
    normalised.append(ignore_filename)

    try:
        spec = pathspec.GitIgnoreSpec.from_lines(normalised)
    except (ValueError, re.error) as e:
        # Locate the first malformed source rule only on failure. Valid files
        # compile once; the appended self-exclusion is not a source line.
        location = ""
        for line_number, pattern in enumerate(normalised[:len(lines)], start=1):
            try:
                pathspec.GitIgnoreSpec.from_lines([pattern])
            except (ValueError, re.error):
                location = f" at line {line_number}: {pattern!r}"
                break
        raise validation_error(
            f"Invalid patterns in {ignore_filename}: {ignore_file}{location} ({e})"
        ) from e

    def _ignore(directory: str, entries: List[str]) -> Set[str]:
        ignored: Set[str] = set()
        rel_dir = Path(directory).relative_to(source_dir)
        for entry in entries:
            rel_path = str(rel_dir / entry) if str(rel_dir) != "." else entry
            # Normalise to forward slashes for consistent matching
            rel_path_fwd = rel_path.replace("\\", "/")

            entry_full = Path(directory) / entry
            if entry_full.is_dir():
                # Append '/' so directory-only patterns (e.g. tests/) match
                if spec.match_file(rel_path_fwd + "/"):
                    ignored.add(entry)
            else:
                if spec.match_file(rel_path_fwd):
                    ignored.add(entry)
        return ignored

    return _ignore


===== ARQUIVO: src/specify_cli/_installed_info_json.py =====
"""Private JSON output helpers for installed preset and extension info.

``preset info --json`` and ``extension info --json`` describe one installed
pack. The top-level fields are the ``list --json`` item for that pack (see
``_installed_list_json``); its ``provides`` counts are replaced by one array
per contribution kind, so the detail view and the summary view never drift.
"""
from __future__ import annotations

from typing import Any

from ._installed_list_json import installed_list_item


def _find_installed(
    records: list[dict[str, Any]], key: str, kind: str, *, match_names: bool
) -> dict[str, Any]:
    """Return the installed record for an ID, or (optionally) a unique display name.

    The lookup mirrors the human-readable ``info`` commands: presets resolve by
    ID only, extensions also accept a case-insensitive display name.
    """
    for record in records:
        if record["id"] == key:
            return record
    by_name = []
    if match_names:
        by_name = [record for record in records if str(record["name"]).lower() == key.lower()]
    if len(by_name) == 1:
        return by_name[0]
    if by_name:
        raise ValueError(
            f"{kind.capitalize()} name '{key}' is ambiguous; use one of the IDs: "
            + ", ".join(sorted(str(record["id"]) for record in by_name))
        )
    raise ValueError(f"{kind.capitalize()} '{key}' is not installed")


def _contribution(entry: dict[str, Any], source: dict[str, str]) -> dict[str, Any]:
    """Return one command, template or script entry of an installed pack.

    ``source`` is the entry's provenance, the layer and the pack that provide
    it (#4213); where the pack was installed from is the top-level ``source``.
    """
    description = entry.get("description")
    return {
        "name": entry["name"],
        # ``description:`` with no value reads as None, and the preset manifest
        # does not check contribution descriptions
        "description": description if isinstance(description, str) else "",
        "source": dict(source),
        "sourcePath": entry["file"],
    }


def preset_info_item(records: list[dict[str, Any]], manager: Any, key: str) -> dict[str, Any]:
    """Return the JSON object for one installed preset."""
    record = _find_installed(records, key, "preset", match_names=False)
    manifest = manager.get_pack(record["id"])
    if manifest is None:
        raise ValueError(f"Preset '{record['id']}' has an unreadable manifest")

    item = installed_list_item(record, include_hooks=False)
    del item["provides"]
    groups: dict[str, list[dict[str, Any]]] = {"commands": [], "templates": [], "scripts": []}
    provenance = {"layer": "preset", "presetId": record["id"]}
    for template in manifest.templates:
        entry = _contribution(template, provenance)
        entry["strategy"] = template.get("strategy", "replace")
        groups[f"{template['type']}s"].append(entry)
    return {**item, **groups}


def extension_info_item(records: list[dict[str, Any]], manager: Any, key: str) -> dict[str, Any]:
    """Return the JSON object for one installed extension."""
    from .extensions import DEFAULT_HOOK_PRIORITY, coerce_hook_entries, normalize_priority

    record = _find_installed(records, key, "extension", match_names=True)
    manifest = manager.get_extension(record["id"])
    if manifest is None:
        raise ValueError(f"Extension '{record['id']}' has an unreadable manifest")

    item = installed_list_item(record, include_hooks=True)
    del item["provides"]
    provenance = {"layer": "extension", "extensionId": record["id"]}
    scripts = []
    for script in manifest.scripts:
        entry = _contribution(script, provenance)
        if "runtimes" in script:
            entry["runtimes"] = list(script["runtimes"])
        scripts.append(entry)

    # Read hooks the way hook registration does: per event, a later
    # declaration for the same command replaces the earlier one, and the
    # priority/optional defaults are the ones the hook executor applies.
    hooks = []
    for event_name, hook_config in manifest.hooks.items():
        by_command: dict[str, dict[str, Any]] = {}
        for entry in coerce_hook_entries(hook_config):
            if isinstance(entry, dict) and entry.get("command"):
                by_command.pop(entry["command"], None)
                by_command[entry["command"]] = entry
        for command, entry in by_command.items():
            hooks.append(
                {
                    "trigger": event_name,
                    "targetCommand": command,
                    "optional": bool(entry.get("optional", True)),
                    "priority": normalize_priority(entry.get("priority"), DEFAULT_HOOK_PRIORITY),
                }
            )

    return {
        **item,
        "commands": [_contribution(command, provenance) for command in manifest.commands],
        "templates": [_contribution(template, provenance) for template in manifest.templates],
        "scripts": scripts,
        "hooks": hooks,
    }


===== ARQUIVO: src/specify_cli/_installed_list_json.py =====
"""Private strict-JSON output helpers for installed-resource commands.

Installed preset and extension lists use the item helpers below. The shared
error renderer and Typer command class also keep `info` and workflow-definition
commands on the strict JSON contract.
"""
from __future__ import annotations

import json
from typing import Any, NoReturn

import typer
from typer.core import TyperCommand

try:
    from typer._click.exceptions import UsageError as _UsageError
except ModuleNotFoundError as error:
    if error.name != "typer._click":
        raise
    from click import UsageError as _UsageError


class InstalledListJSONCommand(TyperCommand):
    """Keep `--json` parse failures on the JSON error contract."""

    def make_context(self, info_name, args, parent=None, **extra):
        json_output = "--json" in args
        try:
            return super().make_context(info_name, args, parent=parent, **extra)
        except _UsageError as error:
            if json_output:
                emit_json_error(error, exit_code=error.exit_code)
            raise


def _normalized_source(source: Any) -> dict[str, str]:
    """Return the stable public source shape for an installed record."""
    if not isinstance(source, dict):
        return {"kind": "local"}

    kind = source.get("kind")
    if kind == "local":
        return {"kind": "local"}
    if kind == "catalog":
        catalog = source.get("catalog")
        if isinstance(catalog, str) and catalog.strip():
            return {"kind": "catalog", "catalog": catalog}

    return {"kind": "local"}


def installed_list_item(record: dict[str, Any], *, include_hooks: bool) -> dict[str, Any]:
    """Return the canonical public JSON object for one installed record."""
    provides = record["_json_provides"]
    if not include_hooks:
        provides = {
            "commands": provides["commands"],
            "templates": provides["templates"],
            "scripts": provides["scripts"],
        }

    return {
        "id": record["id"],
        "name": record["name"],
        "description": record["description"],
        "version": record["version"],
        "author": record["_json_author"],
        "priority": record["priority"],
        "enabled": record["enabled"],
        "source": _normalized_source(record["_json_source"]),
        "provides": provides,
    }


def emit_json(value: Any) -> None:
    """Write one JSON value to stdout without Rich rendering."""
    typer.echo(json.dumps(value, ensure_ascii=False))


def emit_json_error(error: Exception, exit_code: int = 1) -> NoReturn:
    """Write the strict JSON error contract and terminate unsuccessfully."""
    message = str(error).strip() or error.__class__.__name__
    typer.echo(json.dumps({"error": message}, ensure_ascii=False), err=True)
    raise typer.Exit(code=exit_code)


===== ARQUIVO: src/specify_cli/_invocation_style.py =====
"""Agent invocation-style constants and helpers.

Agents that scaffold skills (``speckit-<name>/SKILL.md``) use different
slash-command invocation formats depending on the agent.  This module
centralises the mapping so that ``HookExecutor._render_hook_invocation``
and ``specify init``'s next-steps output stay consistent.
"""

from __future__ import annotations

# Agents that render $speckit-<name> (chat invocation) when in skills mode.
DOLLAR_SKILLS_AGENTS: frozenset[str] = frozenset({"codex", "zcode", "command-code"})

# Agents that always render /speckit-<name>, regardless of ai_skills.
ALWAYS_SLASH_AGENTS: frozenset[str] = frozenset(
    {
        "devin",
        "docker-agent",
        "droid",
        "dsh",
        "grok",
        "mcode",
        "muse",
        "qodercli",
        "trae",
        "zed",
    }
)

# Agents that render /speckit-<name> only when ai_skills is enabled.
CONDITIONAL_SLASH_AGENTS: frozenset[str] = frozenset(
    {
        "agy",
        "alquimia",
        "bob",
        "claude",
        "copilot",
        "cursor-agent",
        "generic",
        "hermes",
        "lingma",
        "rovodev",
        "vibe",
    }
)

# Agents that render /skill:<name> (skill-colon invocation) when in skills mode.
SKILL_COLON_AGENTS: frozenset[str] = frozenset({"kimi"})


def is_dollar_skills_agent(selected_ai: str | None, ai_skills_enabled: bool) -> bool:
    """Return ``True`` if *selected_ai* uses ``$speckit-<name>`` invocations.

    Agents in `DOLLAR_SKILLS_AGENTS` (e.g. ``codex``, ``zcode``) render
    ``$speckit-<name>`` chat invocations when installed in skills mode.
    """
    if not isinstance(selected_ai, str):
        return False
    return selected_ai in DOLLAR_SKILLS_AGENTS and ai_skills_enabled


def get_invocation_prefix(selected_ai: str | None, ai_skills_enabled: bool) -> str:
    """Return the native invocation prefix for *selected_ai* in skills mode.

    Returns ``"$"`` for dollar-skills agents (Codex, ZCode),
    ``"/skill:"`` for skill-colon agents (Kimi), and ``"/"`` for all others.
    """
    if not isinstance(selected_ai, str):
        return "/"
    if selected_ai in DOLLAR_SKILLS_AGENTS and ai_skills_enabled:
        return "$"
    if selected_ai in SKILL_COLON_AGENTS and ai_skills_enabled:
        return "/skill:"
    return "/"


def is_slash_skills_agent(selected_ai: str | None, ai_skills_enabled: bool) -> bool:
    """Return ``True`` if *selected_ai* uses ``/speckit-<name>`` invocations.

    The decision is based on the agent sets defined in this module:

    *   Agents in `ALWAYS_SLASH_AGENTS` always use slash invocations.
    *   Agents in `CONDITIONAL_SLASH_AGENTS` only use them when
        *ai_skills_enabled* is ``True``.
    *   All other agents return ``False``.
    """
    if selected_ai is None:
        return False
    if not isinstance(selected_ai, str):
        return False
    return selected_ai in ALWAYS_SLASH_AGENTS or (
        selected_ai in CONDITIONAL_SLASH_AGENTS and ai_skills_enabled
    )


===== ARQUIVO: src/specify_cli/_operation_version.py =====
"""Shared application operation for version information collection."""

from __future__ import annotations

import platform
from collections.abc import Callable
from dataclasses import dataclass
from typing import Literal

from ._assets import get_speckit_version


@dataclass(frozen=True)
class VersionRuntime:
    """Runtime versions reported by the version operation."""

    python: str
    openssl: str | None


@dataclass(frozen=True)
class VersionSystem:
    """Host system information reported by the version operation."""

    platform: str
    architecture: str
    os_version: str


@dataclass(frozen=True)
class VersionResult:
    """Transport-neutral result of the version operation."""

    cli_version: str
    runtime: VersionRuntime | None
    system: VersionSystem | None
    features: dict[str, bool]


@dataclass(frozen=True)
class VersionOperationDescriptor:
    """Stable metadata shared by delivery adapters for ``version``."""

    operation_id: Literal["version"]
    contract_version: Literal["1"]
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


VERSION_OPERATION = VersionOperationDescriptor(
    operation_id="version",
    contract_version="1",
    capabilities=frozenset({"local-read"}),
    network_access="none",
)


def _feature_capabilities() -> dict[str, bool]:
    """Return stable local CLI capability flags for humans and agents."""
    return {
        "controlled_multi_install_integrations": True,
        "integration_use_command": True,
        "multi_install_safe_registry_metadata": True,
        "integration_upgrade_command": True,
        "self_check_command": True,
        "workflow_catalog": True,
        "bundled_templates": True,
    }


def _openssl_version() -> str | None:
    """Return the loaded OpenSSL version, or None when unavailable."""
    try:
        import ssl
    except ImportError:
        return None

    value = getattr(ssl, "OPENSSL_VERSION", None)
    return value if isinstance(value, str) and value else None


def collect_version_result(
    *,
    include_environment: bool = True,
    cli_version_getter: Callable[[], str] | None = None,
    openssl_version_getter: Callable[[], str | None] | None = None,
    feature_capabilities_getter: Callable[[], dict[str, bool]] | None = None,
) -> VersionResult:
    """Collect semantic version information for any delivery adapter."""
    get_cli_version = cli_version_getter or get_speckit_version
    get_openssl_version = openssl_version_getter or _openssl_version
    get_feature_capabilities = feature_capabilities_getter or _feature_capabilities

    cli_version = get_cli_version()
    features = get_feature_capabilities()
    if not include_environment:
        return VersionResult(
            cli_version=cli_version,
            runtime=None,
            system=None,
            features=features,
        )

    return VersionResult(
        cli_version=cli_version,
        runtime=VersionRuntime(
            python=platform.python_version(),
            openssl=get_openssl_version(),
        ),
        system=VersionSystem(
            platform=platform.system(),
            architecture=platform.machine(),
            os_version=platform.version(),
        ),
        features=features,
    )


===== ARQUIVO: src/specify_cli/_project.py =====
"""Shared project-resolution helpers for the Specify CLI."""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import NoReturn

import typer
from rich.markup import escape

from ._console import err_console
from ._file_policy import ProjectPolicyError, project_files
from .file_helper import FileHelper, FileHelperError, SymlinkDeniedError

try:
    from typer._click.globals import get_current_context
except ModuleNotFoundError as error:
    if error.name != "typer._click":
        raise
    from click import get_current_context


class ProjectResolutionError(RuntimeError):
    """A project-root error that callers can render for their own surface."""


def _resolve_init_dir_override_unrendered() -> Path | None:
    """Resolve ``SPECIFY_INIT_DIR`` without emitting user-facing output."""
    raw = os.environ.get("SPECIFY_INIT_DIR", "")
    if not raw:
        return None
    try:
        init_root = (Path.cwd() / raw).resolve()
    except (OSError, RuntimeError) as exc:
        raise ProjectResolutionError(
            f"Cannot resolve SPECIFY_INIT_DIR '{raw}': {exc}"
        ) from exc
    try:
        with FileHelper(init_root):
            pass
    except (FileNotFoundError, NotADirectoryError) as exc:
        raise ProjectResolutionError(
            f"SPECIFY_INIT_DIR does not point to an existing directory: {raw}"
        ) from exc
    except (OSError, FileHelperError, RuntimeError) as exc:
        raise ProjectResolutionError(f"Cannot resolve SPECIFY_INIT_DIR '{raw}': {exc}") from exc
    if not preflight_project_policy(init_root):
        raise ProjectResolutionError(
            "SPECIFY_INIT_DIR is not a Spec Kit project "
            f"(no .specify/ directory): {init_root}"
        )
    return init_root


def preflight_project_policy(project_root: Path) -> bool:
    """Validate policy and report marker presence without printing or caching."""
    try:
        with project_files(project_root):
            pass
    except ProjectPolicyError as exc:
        marker = project_root / ".specify"
        try:
            with FileHelper(project_root) as files:
                files.directory_exists(".specify")
        except SymlinkDeniedError:
            raise ProjectResolutionError(
                f"Refusing to use symlinked .specify path: {marker}. {exc}"
            ) from exc
        except NotADirectoryError:
            raise ProjectResolutionError(
                f"Not a Spec Kit project: .specify path exists but is not a directory: {marker}"
            ) from exc
        except (OSError, FileHelperError, RuntimeError):
            pass  # Keep the original policy failure when the marker cannot be classified.
        raise ProjectResolutionError(str(exc)) from exc
    try:
        with FileHelper(project_root) as files:
            return files.directory_exists(".specify")
    except (OSError, FileHelperError, RuntimeError) as exc:
        raise ProjectResolutionError(str(exc)) from exc


def _resolve_init_dir_override() -> Path | None:
    """Resolve the ``SPECIFY_INIT_DIR`` project override for the Python CLI.

    Applies the same validation rules as the shell resolver
    (``resolve_specify_init_dir`` in ``scripts/bash/common.sh``): the value names
    the project root — the directory *containing* ``.specify/`` — and is strict.
    Relative paths resolve against the current directory; the path must exist and
    contain ``.specify/``, otherwise this hard-errors with no fallback to cwd
    (which would silently operate on the wrong project's files). The error
    messages mirror the shell resolver's wording (rendered here as a Rich
    ``Error:`` line, plain ``ERROR:`` in the shell) so the two surfaces read
    consistently.

    Returns the validated absolute project root, or ``None`` when the variable is
    unset/empty, in which case callers keep their existing cwd-based behavior.

    Note: this canonicalizes symlinks via :meth:`Path.resolve` (physical path),
    whereas the shell ``cd -- "$X" && pwd`` keeps the logical path. The two agree
    for non-symlinked paths; a symlinked ``SPECIFY_INIT_DIR`` can resolve to
    different strings across the surfaces. The canonical form is the safer choice
    here (a stable project identity), so this is a deliberate, documented variance,
    not a parity guarantee on the resolved string.
    """
    try:
        return _resolve_init_dir_override_unrendered()
    except ProjectResolutionError as error:
        render_project_error(error)


def resolve_specify_project_root() -> Path:
    """Return the active project root without rendering errors.

    This is deliberately separate from ``_require_specify_project`` so the
    installed-list JSON contract can send structured failures to stderr without
    changing the Rich diagnostics used by every other project-scoped command.
    """
    override = _resolve_init_dir_override_unrendered()
    if override is not None:
        return override
    project_root = Path.cwd()
    if not preflight_project_policy(project_root):
        raise ProjectResolutionError("Not a Spec Kit project (no .specify/ directory)")
    return project_root


def render_project_error(error: ProjectResolutionError) -> NoReturn:
    """Render a project failure on the current command's error surface."""
    context = get_current_context(silent=True)
    if context is not None and (
        context.params.get("json_output") is True or context.params.get("as_json") is True
    ):
        typer.echo(json.dumps({"error": str(error)}, ensure_ascii=False), err=True)
    else:
        err_console.print(f"[red]Error:[/red] {escape(str(error))}")
    raise typer.Exit(1) from error


def resolve_specify_project_files() -> FileHelper:
    """Resolve the active project and hand its current policy to domain consumers."""
    return project_files(resolve_specify_project_root())


===== ARQUIVO: src/specify_cli/_toml_string.py =====
"""Shared TOML string-escaping helpers.

Both TOML command renderers — ``TomlIntegration`` (gemini, tabnine) in
``specify_cli.integrations.base`` and ``CommandRegistrar.render_toml_command``
(extension/preset commands) in ``specify_cli.agents`` — need the same rules for
detecting characters TOML forbids literally and for emitting a fully-escaped
basic string. Keeping one implementation here avoids the two drifting apart if
the escaping rules change again.
"""
from __future__ import annotations


def has_illegal_toml_control(value: str) -> bool:
    """True when *value* contains a character TOML forbids literally.

    TOML basic/literal strings (single- or multi-line) allow tab and, in the
    multiline forms, newlines — but every other control character
    (``U+0000``–``U+001F`` and ``U+007F``) must be ``\\u``-escaped, which only a
    basic string can do. A bare carriage return counts too: a multiline basic
    string treats ``\\r`` as a newline only when paired into ``\\r\\n``; a lone
    ``\\r`` is an illegal control character.
    """
    length = len(value)
    for i, ch in enumerate(value):
        code = ord(ch)
        if ch == "\r":
            # Only a CR that is part of a CRLF newline is allowed literally.
            if i + 1 < length and value[i + 1] == "\n":
                continue
            return True
        if (code < 0x20 and ch not in ("\t", "\n")) or code == 0x7F:
            return True
    return False


def escape_toml_basic(value: str) -> str:
    """Render *value* as a single-line basic string, escaping everything.

    Always valid TOML: backslash/quote are escaped, the common control chars
    use their short escapes, and any remaining control character is emitted as
    a ``\\uXXXX`` sequence.
    """
    out: list[str] = []
    for ch in value:
        code = ord(ch)
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif code < 0x20 or code == 0x7F:
            out.append(f"\\u{code:04x}")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


===== ARQUIVO: src/specify_cli/_utils.py =====
"""System utilities: subprocess, tool detection, file operations."""
from __future__ import annotations

import json
import json5
import os
import shutil
import stat
import subprocess
import tempfile
import yaml
from pathlib import Path, PurePosixPath, PureWindowsPath
from typing import Any
from ._console import console
from ._download_security import normalize_zip_member_name

CLAUDE_LOCAL_PATH = Path.home() / ".claude" / "local" / "claude"
CLAUDE_NPM_LOCAL_PATH = Path.home() / ".claude" / "local" / "node_modules" / ".bin" / "claude"
DOCKER_AGENT_CHECK_TIMEOUT = 5


def docker_agent_command(executable: str | None = None) -> list[str] | None:
    """Return a runnable Docker Agent command, or ``None`` if unavailable.

    Docker Agent is distributed either as the standalone ``docker-agent``
    executable or as the ``docker agent`` Docker CLI plugin. The plugin form
    is verified with a bounded, read-only version probe so a plain Docker CLI
    is not mistaken for an installed Docker Agent.
    """
    resolved_from_path = executable is None
    if executable is None:
        if shutil.which("docker-agent"):
            return ["docker-agent", "run"]
        executable = shutil.which("docker")
        if executable is None:
            return None

    executable_name = Path(executable).name.lower()
    if executable_name in {"docker", "docker.exe"}:
        command = [executable, "agent", "version"]
        run_command = [executable, "agent", "run"]
    else:
        # An explicit non-Docker executable is an operator override. Preserve
        # the existing override contract without probing a custom binary.
        return [executable, "run"]
    try:
        result = subprocess.run(
            command,
            capture_output=True,
            check=False,
            timeout=DOCKER_AGENT_CHECK_TIMEOUT,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if result.returncode != 0:
        return None
    return ["docker", "agent", "run"] if resolved_from_path else run_command


def relative_extension_path_violation(value: Any) -> str | None:
    """Return why ``value`` is unsafe as an extension-relative ``file`` path.

    Single source of truth for the path-safety policy shared by
    ``ExtensionManifest._validate()`` (manifest-load validation) and
    ``CommandRegistrar.register_commands()`` (runtime guard), so the two cannot
    drift. Returns a human-readable reason string when ``value`` is unsafe, or
    ``None`` when it is an acceptable relative path within the extension
    directory.

    Policy: the value must be a non-empty, portable file path with no
    leading/trailing whitespace, absolute/anchored form, ``..`` traversal,
    platform-reserved component, or directory-only suffix. The value is
    evaluated under both POSIX and Windows path semantics because a native
    ``Path`` is OS-dependent (a ``PurePosixPath`` on POSIX does not interpret
    Windows drive/UNC forms, and ``C:foo`` is anchored but not
    ``is_absolute()`` yet resolves against the CWD on its drive). Rejecting any
    non-empty anchor covers POSIX-absolute (``/abs``), Windows drive-relative
    (``C:foo``), Windows absolute (``C:\\foo``), and UNC/rooted forms.
    """
    if not isinstance(value, str) or not value:
        return "must be a non-empty string"
    if value.strip() != value:
        return "must not have leading or trailing whitespace"
    if "\\" in value:
        return "must use forward slashes as path separators"
    posix_path = PurePosixPath(value)
    win_path = PureWindowsPath(value)
    if (
        posix_path.anchor
        or win_path.anchor
        or ".." in posix_path.parts
        or ".." in win_path.parts
    ):
        return (
            "must be a relative path within the extension directory "
            "(no absolute paths, drive letters, or '..' segments)"
        )
    if value.endswith(("/", "\\")):
        return "must name a file or command, not a directory"
    try:
        normalize_zip_member_name(value)
    except ValueError:
        return (
            "must use portable path components "
            "(no reserved names or platform-invalid characters)"
        )
    return None


def dump_frontmatter(data: dict[str, Any]) -> str:
    """Serialize skill/command frontmatter to a YAML string.

    Centralizes the dump options used for SKILL.md frontmatter: ``allow_unicode``
    preserves Unicode descriptions and ``sort_keys=False`` keeps key order, so no
    call site can silently drop either.
    """
    return yaml.safe_dump(data, sort_keys=False, allow_unicode=True).strip()


def run_command(
    cmd: list[str],
    check_return: bool = True,
    capture: bool = False,
) -> str | None:
    """Run a command without invoking a shell and optionally capture output.

    Commands are always executed with ``shell=False`` and must be passed as an
    argv ``list[str]``. There is deliberately no ``shell`` parameter: the
    argv-list contract makes shell interpolation impossible by construction, so
    the shell-injection surface cannot be re-enabled at a call site.
    """
    try:
        if capture:
            result = subprocess.run(cmd, check=check_return, capture_output=True, text=True)
            return result.stdout.strip()
        else:
            subprocess.run(cmd, check=check_return)
            return None
    except subprocess.CalledProcessError as e:
        if check_return:
            console.print(f"[red]Error running command:[/red] {' '.join(cmd)}")
            console.print(f"[red]Exit code:[/red] {e.returncode}")
            if hasattr(e, 'stderr') and e.stderr:
                console.print(f"[red]Error output:[/red] {e.stderr}")
            raise
        return None


def check_tool(tool: str, tracker=None) -> bool:
    """Check if a tool is installed. Optionally update tracker.

    Args:
        tool: Name of the tool to check
        tracker: StepTracker | None to update with results

    Returns:
        True if tool is found, False otherwise
    """
    # Special handling for Claude CLI local installs
    # See: https://github.com/github/spec-kit/issues/123
    # See: https://github.com/github/spec-kit/issues/550
    # Claude Code can be installed in two local paths:
    #   1. ~/.claude/local/claude          (after `claude migrate-installer`)
    #   2. ~/.claude/local/node_modules/.bin/claude  (npm-local install, e.g. via nvm)
    # Neither path may be on the system PATH, so we check them explicitly.
    if tool == "claude":
        if CLAUDE_LOCAL_PATH.is_file() or CLAUDE_NPM_LOCAL_PATH.is_file():
            if tracker:
                tracker.complete(tool, "available")
            return True

    # Per-integration executable resolution.
    if tool == "kiro-cli":
        # Kiro currently supports both executable names. Prefer kiro-cli and
        # accept kiro as a compatibility fallback.
        found = shutil.which("kiro-cli") is not None or shutil.which("kiro") is not None
    elif tool == "rovodev":
        found = shutil.which("acli") is not None
    elif tool == "docker-agent":
        found = docker_agent_command() is not None
    else:
        found = shutil.which(tool) is not None

    if tracker:
        if found:
            tracker.complete(tool, "available")
        else:
            tracker.error(tool, "not found")

    return found



def handle_vscode_settings(sub_item, dest_file, rel_path, verbose=False, tracker=None) -> None:
    """Handle merging or copying of .vscode/settings.json files.

    Note: when merge produces changes, rewritten output is normalized JSON and
    existing JSONC comments/trailing commas are not preserved.
    """
    def log(message, color="green"):
        if verbose and not tracker:
            console.print(f"[{color}]{message}[/] {rel_path}")

    def atomic_write_json(target_file: Path, payload: dict[str, Any]) -> None:
        """Atomically write JSON while preserving existing mode bits when possible."""
        temp_path: Path | None = None
        try:
            with tempfile.NamedTemporaryFile(
                mode='w',
                encoding='utf-8',
                dir=target_file.parent,
                prefix=f"{target_file.name}.",
                suffix=".tmp",
                delete=False,
            ) as f:
                temp_path = Path(f.name)
                json.dump(payload, f, indent=4)
                f.write('\n')

            if target_file.exists():
                try:
                    existing_stat = target_file.stat()
                    os.chmod(temp_path, stat.S_IMODE(existing_stat.st_mode))
                    if hasattr(os, "chown"):
                        try:
                            os.chown(temp_path, existing_stat.st_uid, existing_stat.st_gid)
                        except PermissionError:
                            # Best-effort owner/group preservation without requiring elevated privileges.
                            pass
                except OSError:
                    # Best-effort metadata preservation; data safety is prioritized.
                    pass

            os.replace(temp_path, target_file)
        except Exception:
            if temp_path:
                temp_path.unlink(missing_ok=True)
            raise

    try:
        with open(sub_item, 'r', encoding='utf-8') as f:
            # json5 natively supports comments and trailing commas (JSONC)
            new_settings = json5.load(f)

        if dest_file.exists():
            merged = merge_json_files(dest_file, new_settings, verbose=verbose and not tracker)
            if merged is not None:
                atomic_write_json(dest_file, merged)
                log("Merged:", "green")
                log("Note: comments/trailing commas are normalized when rewritten", "yellow")
            else:
                log("Skipped merge (preserved existing settings)", "yellow")
        else:
            shutil.copy2(sub_item, dest_file)
            log("Copied (no existing settings.json):", "blue")

    except (OSError, ValueError, KeyError) as e:
        log(f"Warning: Could not merge settings: {e}", "yellow")
        if not dest_file.exists():
            shutil.copy2(sub_item, dest_file)


def merge_json_files(existing_path: Path, new_content: Any, verbose: bool = False) -> dict[str, Any] | None:
    """Merge new JSON content into existing JSON file.

    Performs a polite deep merge where:
    - New keys are added
    - Existing keys are preserved (not overwritten) unless both values are dictionaries
    - Nested dictionaries are merged recursively only when both sides are dictionaries
    - Lists and other values are preserved from base if they exist

    Args:
        existing_path: Path to existing JSON file
        new_content: New JSON content to merge in
        verbose: Whether to print merge details

    Returns:
        Merged JSON content as dict, or None if the existing file should be left untouched.
    """
    # Load existing content first to have a safe fallback
    existing_content = None
    exists = existing_path.exists()

    if exists:
        try:
            with open(existing_path, 'r', encoding='utf-8') as f:
                # Handle comments (JSONC) natively with json5
                # Note: json5 handles BOM automatically
                existing_content = json5.load(f)
        except FileNotFoundError:
            # Handle race condition where file is deleted after exists() check
            exists = False
        except (OSError, ValueError) as e:
            if verbose:
                console.print(f"[yellow]Warning: Could not read or parse existing JSON in {existing_path.name} ({e}).[/yellow]")
            # Skip merge to preserve existing file if unparseable or inaccessible (e.g. PermissionError)
            return None

    # Validate template content
    if not isinstance(new_content, dict):
        if verbose:
            console.print(f"[yellow]Warning: Template content for {existing_path.name} is not a dictionary. Preserving existing settings.[/yellow]")
        return None

    if not exists:
        return new_content

    # If existing content parsed but is not a dict, skip merge to avoid data loss
    if not isinstance(existing_content, dict):
        if verbose:
            console.print(f"[yellow]Warning: Existing JSON in {existing_path.name} is not an object. Skipping merge to avoid data loss.[/yellow]")
        return None

    def deep_merge_polite(base: dict[str, Any], update: dict[str, Any]) -> dict[str, Any]:
        """Recursively merge update dict into base dict, preserving base values."""
        result = base.copy()
        for key, value in update.items():
            if key not in result:
                # Add new key
                result[key] = value
            elif isinstance(result[key], dict) and isinstance(value, dict):
                # Recursively merge nested dictionaries
                result[key] = deep_merge_polite(result[key], value)
            else:
                # Key already exists and values are not both dicts; preserve existing value.
                # This ensures user settings aren't overwritten by template defaults.
                pass
        return result

    merged = deep_merge_polite(existing_content, new_content)

    # Detect if anything actually changed. If not, return None so the caller
    # can skip rewriting the file (preserving user's comments/formatting).
    if merged == existing_content:
        return None

    if verbose:
        console.print(f"[cyan]Merged JSON file:[/cyan] {existing_path.name}")

    return merged


def _display_project_path(project_root: Path, path: str | Path) -> str:
    """Return a stable POSIX-style display path for paths under a project."""
    path_obj = Path(path)
    try:
        rel_path = path_obj.relative_to(project_root) if path_obj.is_absolute() else path_obj
    except ValueError:
        try:
            rel_path = path_obj.resolve().relative_to(project_root.resolve())
        except (OSError, ValueError):
            return path_obj.as_posix()
    return rel_path.as_posix()


def version_satisfies(current: str, required: str) -> bool:
    """Check if current version satisfies required version specifier.

    Evaluates the version against the specifier using the project's
    prerelease policy (prereleases are allowed).

    Args:
        current: Current version (e.g., "0.1.5")
        required: Required version specifier (e.g., ">=0.1.0,<2.0.0")

    Returns:
        True if version satisfies requirement
    """
    from packaging import version as pkg_version
    from packaging.specifiers import InvalidSpecifier, SpecifierSet

    try:
        current_ver = pkg_version.Version(current)
        specifier = SpecifierSet(required)
        return specifier.contains(current_ver, prereleases=True)
    except (pkg_version.InvalidVersion, InvalidSpecifier):
        return False


===== ARQUIVO: src/specify_cli/_version.py =====
"""Version checking and self-update domain for specify_cli.

Pure helpers for comparing PEP 440 versions and fetching the latest GitHub
release tag. This module preserves the established ``specify_cli._version``
import and monkeypatch surface while ``specify_cli.selfs`` owns the
``specify self`` command adapters.

Dependencies: stdlib + packaging + ._console + ._download_security only
(keeping this layer thin and circular-import-safe).
"""
from __future__ import annotations

import errno
import json
import math
import os
import re
import shlex
import shutil
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from enum import Enum
from pathlib import Path
from typing import Literal, overload

import typer
from packaging.version import InvalidVersion, Version
from ._download_security import MAX_JSON_METADATA_BYTES, read_response_limited
from ._console import console

GITHUB_API_LATEST = "https://api.github.com/repos/github/spec-kit/releases/latest"
_RESOLUTION_FAILURE_OFFLINE = "offline or timeout"
_RESOLUTION_FAILURE_RATE_LIMITED = (
    "rate limited (configure ~/.specify/auth.json with a GitHub token)"
)
_RESOLUTION_FAILURE_HTTP_PREFIX = "HTTP "
_RESOLUTION_FAILURE_AUTH_PREFIX = "authentication error: "
_FAILURE_INSTALLER_MISSING = "installer-missing"
_FAILURE_INSTALLER_INVALID = "installer-invalid"
_FAILURE_TARGET_TAG_UNPARSEABLE = "target-tag-unparseable"
_FAILURE_INSTALLER_TIMEOUT = "installer-timeout"
_FAILURE_INSTALLER_FAILED = "installer-failed"
_FAILURE_VERIFICATION_MISMATCH = "verification-mismatch"
_PRERELEASE_TAG_PATTERN = re.compile(
    r"^([0-9]+\.[0-9]+\.[0-9]+)[-.]?(alpha|beta|a|b|rc)[-.]?([0-9]+)(.*)$",
    flags=re.IGNORECASE,
)
_TIER3_REGISTRY_TIMEOUT_SECS = 5
_VERIFY_TIMEOUT_SECS = 10


def _get_installed_version() -> str:
    """Return the installed specify-cli distribution version or 'unknown'.

    Uses importlib.metadata so the value reflects what was actually installed
    by pip/uv/pipx — not a value read from pyproject.toml. This is
    intentional for `specify self check`, which should reason about the
    installed distribution rather than a source-tree fallback. Callers must
    treat the sentinel string 'unknown' as an indeterminate value (see FR-020).
    """
    import importlib.metadata

    metadata_errors = [importlib.metadata.PackageNotFoundError]
    invalid_metadata_error = getattr(importlib.metadata, "InvalidMetadataError", None)
    if invalid_metadata_error is not None:
        metadata_errors.append(invalid_metadata_error)

    try:
        return importlib.metadata.version("specify-cli")
    except tuple(metadata_errors):
        return "unknown"


def _normalize_tag(tag: str) -> str:
    """Normalize common git release-tag spellings into PEP 440 text.

    Any trailing text after a recognized prerelease marker is preserved; callers
    still validate the returned value with `packaging.version.Version`.
    """
    normalized = tag[1:] if tag.startswith("v") else tag
    prerelease_match = _PRERELEASE_TAG_PATTERN.match(normalized)
    if prerelease_match is None:
        return normalized

    base, label, number, rest = prerelease_match.groups()
    pep440_label = {"alpha": "a", "beta": "b"}.get(label.lower(), label.lower())
    return f"{base}{pep440_label}{number}{rest}"


def _is_newer(latest: str, current: str) -> bool:
    """Return True iff `latest` is strictly greater than `current` under PEP 440.

    Returns False whenever either side is 'unknown' or fails to parse; this
    keeps the comparison indeterminate (rather than crashing or falsely
    recommending a downgrade) on edge inputs.
    """
    if latest == "unknown" or current == "unknown":
        return False
    try:
        return Version(latest) > Version(current)
    except InvalidVersion:
        return False


def _fetch_latest_release_tag() -> tuple[str | None, str | None]:
    """Return (tag, failure_category). Exactly one outbound call, 5 s timeout.

    On success: (tag_name, None).
    On a documented authentication/network/HTTP failure: (None, category).
    On anything else — including a malformed response body — the exception
    propagates; there is no catch-all (research D-006).
    """
    from .authentication.http import open_url
    from .authentication.github import GitHubCliAuthError

    try:
        with open_url(
            GITHUB_API_LATEST,
            timeout=5,
            extra_headers={"Accept": "application/vnd.github+json"},
        ) as resp:
            payload = json.loads(
                read_response_limited(
                    resp,
                    max_bytes=MAX_JSON_METADATA_BYTES,
                    label="GitHub latest release",
                ).decode("utf-8")
            )
            tag = payload.get("tag_name")
            if not isinstance(tag, str) or not tag:
                raise ValueError("GitHub API response missing valid tag_name")
            return tag, None
    except GitHubCliAuthError as exc:
        return None, f"{_RESOLUTION_FAILURE_AUTH_PREFIX}{exc.reason}"
    except urllib.error.HTTPError as e:
        # Order matters: HTTPError is a subclass of URLError.
        # 403 (primary rate limit / abuse detection) and 429 (Too Many Requests /
        # secondary rate limit) both get the actionable "configure a token" hint;
        # every other status is surfaced verbatim as "HTTP {code}".
        if e.code in (403, 429):
            return None, _RESOLUTION_FAILURE_RATE_LIMITED
        return None, f"{_RESOLUTION_FAILURE_HTTP_PREFIX}{e.code}"
    except (urllib.error.URLError, OSError):
        return None, _RESOLUTION_FAILURE_OFFLINE


def _parse_version_text(value: str) -> Version | None:
    """Parse version-like text after tag normalization, or return None."""
    normalized = _normalize_tag(value)
    try:
        return Version(normalized)
    except InvalidVersion:
        return None


def _canonicalize_version_text(value: str) -> str:
    """Normalize version-like text for equality checks when parseable."""
    parsed = _parse_version_text(value)
    return str(parsed) if parsed is not None else _normalize_tag(value)


def _stable_release_tag_for_version(version_text: str) -> str | None:
    """Return `vX.Y.Z` only for exact stable release versions."""
    parsed = _parse_version_text(version_text)
    if parsed is None:
        return None
    # `post` and `dev` are ints, so `.post0`/`.dev0` are 0 and falsy: compare
    # against None instead of relying on truthiness.
    if (
        parsed.pre is not None
        or parsed.post is not None
        or parsed.dev is not None
        or parsed.local is not None
    ):
        return None
    release = parsed.release
    if len(release) != 3:
        return None
    return f"v{release[0]}.{release[1]}.{release[2]}"


def _render_argv(argv: list[str]) -> str:
    """Render argv as POSIX shell text, or cmd.exe-style text on Windows."""
    return subprocess.list2cmdline(argv) if os.name == "nt" else shlex.join(argv)


_INSTALLER_PATH_PREFIXES: dict[str, list[str]] = {
    "uv-tool": [
        "${UV_TOOL_DIR}/specify-cli/",
        "${XDG_DATA_HOME}/uv/tools/specify-cli/",
        "~/.local/share/uv/tools/specify-cli/",
        "${APPDATA}/uv/tools/specify-cli/",
        "${APPDATA}/uv/data/tools/specify-cli/",
        "~/Library/Application Support/uv/tools/specify-cli/",
        "%LOCALAPPDATA%\\uv\\tools\\specify-cli\\",
    ],
    "pipx": [
        "${PIPX_HOME}/venvs/specify-cli/",
        "${XDG_DATA_HOME}/pipx/venvs/specify-cli/",
        "~/.local/share/pipx/venvs/specify-cli/",
        "~/Library/Application Support/pipx/venvs/specify-cli/",
        "${LOCALAPPDATA}/pipx/pipx/venvs/specify-cli/",
        "~/.local/pipx/venvs/specify-cli/",
        "~/pipx/venvs/specify-cli/",
        "%LOCALAPPDATA%\\pipx\\venvs\\specify-cli\\",
    ],
    "uvx-ephemeral": [
        "${UV_CACHE_DIR}/archive-v0/",
        "~/.cache/uv/archive-v0/",
        "%LOCALAPPDATA%\\uv\\cache\\archive-v0\\",
    ],
}

_RESOLUTION_FAILURE_CATEGORIES: frozenset[str] = frozenset(
    {
        _RESOLUTION_FAILURE_OFFLINE,
        _RESOLUTION_FAILURE_RATE_LIMITED,
    }
)


class _InstallMethod(str, Enum):
    """Install-method classification for `specify self upgrade`."""

    UV_TOOL = "uv-tool"
    PIPX = "pipx"
    UVX_EPHEMERAL = "uvx-ephemeral"
    SOURCE_CHECKOUT = "source-checkout"
    UNSUPPORTED = "unsupported"


class _InstallerResultKind(str, Enum):
    """Installer subprocess outcome, separated from real process exit codes."""

    EXITED = "exited"
    MISSING = "missing"
    INVALID = "invalid"
    TIMEOUT = "timeout"


@dataclass(frozen=True)
class _InstallerResult:
    """Normalized installer result returned by _run_installer()."""

    kind: _InstallerResultKind
    returncode: int | None = None


class _InstallerRejected(ValueError):
    """Installer lookup succeeded but its path could not be trusted."""


@dataclass(frozen=True)
class _UpgradePlan:
    """Resolved upgrade decision shared by preview and apply paths."""

    method: _InstallMethod
    current_version: str
    target_tag: str | None
    installer_argv: list[str] | None
    preview_summary: str
    pre_upgrade_snapshot: str
    installer_rejections: tuple[str, ...] = ()
    installer_rejected: bool = False


@dataclass(frozen=True)
class _DetectionSignals:
    """Diagnostic record of which detection tier fired."""

    sys_argv0: str
    matched_tier: int | None
    matched_prefix: str | None
    editable_marker_seen: bool
    installer_registries_consulted: tuple[str, ...]
    resolved_method: _InstallMethod
    installer_rejections: tuple[str, ...] = ()


_GITHUB_CREDENTIAL_SUFFIXES = (
    "_TOKEN",
    "_SECRET",
    "_KEY",
    "_PAT",
    "_PASSWORD",
    "_CREDENTIALS",
)
_UNRESOLVED_ENV_VAR_RE = re.compile(r"\$\w+|\$\{\w+\}|%[^%]+%")


def _is_github_credential_env_key(key: str) -> bool:
    """Return whether an env key should be scrubbed as a GitHub credential.

    Matching contract (case-insensitive):

    - Any key with a ``GH_`` or ``GITHUB_`` prefix is scrubbed unconditionally.
      This is deliberately broad: it catches credential-adjacent names that lack
      a recognized suffix (e.g. ``GH_TOKEN_FILE``, ``GITHUB_TOKEN_PATH``) at the
      cost of also dropping benign context vars (``GH_HOST``,
      ``GITHUB_REPOSITORY``) the installer subprocess does not consume.
    - Otherwise the key is scrubbed only when it contains an underscore-delimited
      ``_GITHUB_`` segment *and* ends with a credential suffix
      (``_TOKEN``/``_SECRET``/``_KEY``/``_PAT``/``_PASSWORD``/``_CREDENTIALS``) —
      e.g. ``HOMEBREW_GITHUB_API_TOKEN``. Un-delimited variants such as a
      hypothetical ``GITHUBTOKEN`` are not matched by this branch; no real tool
      sets such a name. Only these recognized shapes are scrubbed — this is not
      blanket coverage of every conceivable secret name.
    """
    upper = key.upper()
    if upper.startswith(("GH_", "GITHUB_")):
        return True
    return "_GITHUB_" in upper and upper.endswith(_GITHUB_CREDENTIAL_SUFFIXES)


def _scrubbed_env() -> dict[str, str]:
    """Return a copy of `os.environ` without known GitHub credential keys."""

    return {
        k: v
        for k, v in os.environ.items()
        if not _is_github_credential_env_key(k)
    }


# vMAJOR.MINOR.PATCH, then an optional dev/prerelease segment, then an
# optional build-metadata segment. The two trailing segments are independent
# so they can compose (e.g. v1.0.0-rc1+build.42) — matching PEP 440 /semver,
# which the Version() check below then enforces canonically.
_TAG_REGEX = re.compile(
    r"^v[0-9]+\.[0-9]+\.[0-9]+"
    r"(?:(?:\.?dev[0-9]+)|(?:[-.]?(?:a|b|rc|alpha|beta)[-.]?[0-9]+))?"
    r"(?:\+[A-Za-z0-9]+(?:\.[A-Za-z0-9]+)*)?$"
)
_INVALID_TAG_MESSAGE = "Invalid --tag: expected vMAJOR.MINOR.PATCH[suffix]"


def _validate_tag(tag: str) -> str:
    """Validate a user-supplied --tag value.

    Accepts vX.Y.Z plus an optional dev or alpha/beta/rc suffix and/or an
    optional build-metadata suffix, which may combine (for example:
    v1.0.0-rc1, v0.8.0.dev0, v0.8.0+build.42, v1.0.0-rc1+build.42). An
    uppercase ``V`` prefix is accepted and folded to the canonical lowercase
    ``v``. Rejects everything else, including bare 'latest', hash refs, branch
    names, and numeric versions without the 'v' prefix.
    """
    tag = tag.strip()
    if not tag:
        raise typer.BadParameter(_INVALID_TAG_MESSAGE)
    # Fold a leading uppercase `V` (a common paste) to the canonical lowercase
    # `v`. The remainder stays case-sensitive on purpose: the validated tag is
    # used verbatim as a git ref, which is case-sensitive on GitHub, so we must
    # not rewrite label/build-metadata casing into a ref that may not exist.
    if tag[:1] == "V":
        tag = "v" + tag[1:]
    if not _TAG_REGEX.match(tag):
        raise typer.BadParameter(_INVALID_TAG_MESSAGE)
    try:
        Version(_normalize_tag(tag))
    except InvalidVersion as exc:
        raise typer.BadParameter(_INVALID_TAG_MESSAGE) from exc

    return tag


def _expand_prefix(prefix: str) -> Path | None:
    """Expand `~` or `%LOCALAPPDATA%`-style tokens in a path prefix."""

    # An unset or empty directory override must not become a root-level prefix.
    for token in _UNRESOLVED_ENV_VAR_RE.findall(prefix):
        if not os.environ.get(token.strip("${}%")):
            return None
    expanded = prefix
    if "%LOCALAPPDATA%" in expanded:
        local_app_data = os.environ.get("LOCALAPPDATA")
        if not local_app_data:
            return None
        expanded = expanded.replace("%LOCALAPPDATA%", local_app_data)
    expanded = os.path.expandvars(os.path.expanduser(expanded))
    # pipx expands a tilde in its override; uv treats it literally and XDG requires absolute paths.
    if prefix.startswith("${PIPX_HOME}/"):
        expanded = os.path.expanduser(expanded)
    if _UNRESOLVED_ENV_VAR_RE.search(expanded):
        return None
    try:
        expanded_path = Path(expanded)
        # uv and pipx resolve their relative directory overrides against the working directory.
        if expanded_path.is_absolute() or prefix.startswith(("${UV_TOOL_DIR}/", "${UV_CACHE_DIR}/", "${PIPX_HOME}/")):
            return expanded_path.resolve()
        return expanded_path
    except OSError:
        return None


def _path_is_within_prefix(path: Path, prefix: Path) -> bool:
    """Return whether absolute `path` is under absolute `prefix`."""
    if not path.is_absolute() or not prefix.is_absolute():
        return False
    try:
        common = os.path.commonpath(
            [os.path.normcase(str(path)), os.path.normcase(str(prefix))]
        )
    except ValueError:
        return False
    return common == os.path.normcase(str(prefix))


def _resolve_path_or_original(path: Path) -> Path:
    try:
        return path.resolve()
    except OSError:
        return path


def _resolved_argv0_path(argv0: str | None = None) -> Path:
    """Resolve the running entrypoint path, consulting PATH for bare commands."""
    raw = argv0 or sys.argv[0]
    candidate = Path(raw)
    if candidate.is_absolute():
        return _resolve_path_or_original(candidate)
    if candidate.exists():
        return _resolve_path_or_original(candidate)

    lookup_names = [raw]
    if len(candidate.parts) > 1:
        lookup_names.append(candidate.name)
    if "specify" not in lookup_names:
        lookup_names.append("specify")

    for lookup_name in lookup_names:
        resolved = shutil.which(lookup_name)
        if resolved:
            return _resolve_path_or_original(Path(resolved))
    return candidate


def _looks_like_specify_entrypoint(path: Path) -> bool:
    """Return whether a path looks like the `specify` CLI entrypoint."""
    return path.name.lower() in {"specify", "specify.exe", "specify-cli", "specify-cli.exe"}


def _tier3_registry_lookup_allowed(argv0_path: Path) -> bool:
    """Return whether tier-3 registry reconciliation is safe for this entrypoint."""
    return argv0_path.is_absolute() and not argv0_path.exists()


def _uv_tool_list_contains_specify_cli(stdout: str) -> bool:
    """Return whether `uv tool list` output includes an exact `specify-cli` entry."""
    for raw_line in stdout.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        first_token = line.split(None, 1)[0]
        if first_token == "specify-cli":
            return True
    return False


def _git_ancestor(path: Path) -> Path | None:
    """Return the closest ancestor that looks like a git worktree root."""
    for ancestor in [path, *path.parents]:
        if (ancestor / ".git").exists():
            return ancestor
    return None


def _editable_direct_url_path() -> Path | None:
    """Return the editable checkout root recorded in direct_url.json, if any."""
    import importlib.metadata as _md

    metadata_errors = [_md.PackageNotFoundError]
    invalid_metadata_error = getattr(_md, "InvalidMetadataError", None)
    if invalid_metadata_error is not None:
        metadata_errors.append(invalid_metadata_error)

    try:
        dist = _md.distribution("specify-cli")
    except tuple(metadata_errors):
        return None

    payload = dist.read_text("direct_url.json")
    if not payload:
        return None

    try:
        data = json.loads(payload)
    except (TypeError, ValueError):
        return None

    if not data.get("dir_info", {}).get("editable"):
        return None

    url = data.get("url")
    if not isinstance(url, str):
        return None

    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != "file":
        return None

    url_path = urllib.request.url2pathname(urllib.parse.unquote(parsed.path))
    if parsed.netloc and parsed.netloc not in {"", "localhost"}:
        url_path = f"//{parsed.netloc}{url_path}"

    try:
        return Path(url_path).resolve()
    except OSError:
        return None


def _editable_marker_seen() -> bool:
    """Return whether the installed distribution is explicitly marked editable."""
    editable_root = _editable_direct_url_path()
    return editable_root is not None and _git_ancestor(editable_root) is not None


def _find_installer(name: str) -> str | None:
    """Resolve an installer without trusting working-directory executables."""
    try:
        resolved = shutil.which(name)
        if resolved is None:
            return None
        installer = Path(resolved)
        # Windows lookup may prepend cwd even when PATH is absolute. Check
        # both the lookup entry and symlink target using filesystem identity.
        if not installer.is_absolute():
            raise _InstallerRejected(
                f"Installer {name} rejected: lookup returned a relative path {resolved!r}. "
                "Use an absolute PATH entry for the installed tool. "
                "Run from a directory without a matching installer executable "
                "to avoid implicit current-directory matches on Windows, and retry."
            )
        cwd = Path.cwd()
        if (
            installer.parent.samefile(cwd)
            or installer.resolve(strict=True).parent.samefile(cwd)
        ):
            raise _InstallerRejected(
                f"Installer {name} rejected: lookup or target is in the current "
                f"working directory ({resolved!r}). Run from another directory "
                "and ensure PATH points to the installed tool."
            )
    except (OSError, RuntimeError) as exc:
        raise _InstallerRejected(
            f"Installer {name} rejected: could not validate its path ({exc}). "
            "Run from an existing, accessible working directory and check PATH."
        ) from exc
    return resolved


@overload
def _detect_install_method(
    argv0: str | None = None,
    include_signals: Literal[False] = False,
) -> _InstallMethod: ...


@overload
def _detect_install_method(
    argv0: str | None = None,
    *,
    include_signals: Literal[True],
) -> tuple[_InstallMethod, _DetectionSignals]: ...


@overload
def _detect_install_method(
    argv0: str | None = None,
    include_signals: bool = False,
) -> _InstallMethod | tuple[_InstallMethod, _DetectionSignals]: ...


def _detect_install_method(
    argv0: str | None = None,
    include_signals: bool = False,
) -> "_InstallMethod | tuple[_InstallMethod, _DetectionSignals]":
    """Classify the current runtime into exactly one _InstallMethod.

    Detection order:
      1. `sys.argv[0]` path prefix match against `_INSTALLER_PATH_PREFIXES`
      2. editable-install marker
      3. installer registry reconciliation (`uv tool list` / `pipx list`)

    When `include_signals=True`, also return `_DetectionSignals`.
    """
    argv0_path = _resolved_argv0_path(argv0)
    argv0_resolved = str(argv0_path)

    # --- Tier 1: path prefix match ---
    for method_str, prefixes in _INSTALLER_PATH_PREFIXES.items():
        # uv consults XDG_CACHE_HOME only on Unix and only without an explicit cache.
        if method_str == "uvx-ephemeral" and sys.platform != "win32" and not os.environ.get("UV_CACHE_DIR"):
            prefixes = ["${XDG_CACHE_HOME}/uv/archive-v0/", *prefixes]
        for prefix in prefixes:
            expanded = _expand_prefix(prefix)
            if expanded is None:
                continue
            if _path_is_within_prefix(argv0_path, expanded):
                method = _InstallMethod(method_str)
                if include_signals:
                    return method, _DetectionSignals(
                        sys_argv0=argv0_resolved,
                        matched_tier=1,
                        matched_prefix=prefix,
                        editable_marker_seen=False,
                        installer_registries_consulted=(),
                        resolved_method=method,
                    )
                return method

    # --- Tier 2: editable install marker ---
    if _editable_marker_seen():
        method = _InstallMethod.SOURCE_CHECKOUT
        if include_signals:
            return method, _DetectionSignals(
                sys_argv0=argv0_resolved,
                matched_tier=2,
                matched_prefix=None,
                editable_marker_seen=True,
                installer_registries_consulted=(),
                resolved_method=method,
            )
        return method

    # --- Tier 3: PATH + registry reconciliation ---
    consulted: list[str] = []
    rejections: list[str] = []
    if _tier3_registry_lookup_allowed(argv0_path):
        uv_tool_match = False
        try:
            uv_bin = _find_installer("uv")
        except _InstallerRejected as exc:
            rejections.append(str(exc))
            uv_bin = None
        if uv_bin is not None:
            consulted.append("uv tool list")
            try:
                result = subprocess.run(
                    [uv_bin, "tool", "list"],
                    capture_output=True,
                    text=True,
                    encoding="utf-8",
                    errors="replace",
                    timeout=_TIER3_REGISTRY_TIMEOUT_SECS,
                    env=_scrubbed_env(),
                    check=False,
                )
                if result.returncode == 0 and _uv_tool_list_contains_specify_cli(
                    result.stdout or ""
                ):
                    uv_tool_match = True
            except (subprocess.TimeoutExpired, OSError, ValueError):
                pass

        pipx_match = False
        try:
            pipx_bin = _find_installer("pipx")
        except _InstallerRejected as exc:
            rejections.append(str(exc))
            pipx_bin = None
        if pipx_bin is not None:
            consulted.append("pipx list --json")
            try:
                result = subprocess.run(
                    [pipx_bin, "list", "--json"],
                    capture_output=True,
                    text=True,
                    encoding="utf-8",
                    errors="replace",
                    timeout=_TIER3_REGISTRY_TIMEOUT_SECS,
                    env=_scrubbed_env(),
                    check=False,
                )
                if result.returncode == 0:
                    payload = json.loads(result.stdout or "")
                    venvs = payload.get("venvs") if isinstance(payload, dict) else None
                    if isinstance(venvs, dict) and "specify-cli" in venvs:
                        pipx_match = True
            except (subprocess.TimeoutExpired, OSError, ValueError):
                pass

        # Both matches or a rejected probe leave ownership ambiguous.
        # Never guess and risk upgrading the wrong installation.
        exactly_one_match = uv_tool_match != pipx_match
        if exactly_one_match and not rejections:
            method = _InstallMethod.UV_TOOL if uv_tool_match else _InstallMethod.PIPX
            if include_signals:
                return method, _DetectionSignals(
                    sys_argv0=argv0_resolved,
                    matched_tier=3,
                    matched_prefix=None,
                    editable_marker_seen=False,
                    installer_registries_consulted=tuple(consulted),
                    resolved_method=method,
                    installer_rejections=tuple(rejections),
                )
            return method

    # Fallthrough
    method = _InstallMethod.UNSUPPORTED
    if include_signals:
        return method, _DetectionSignals(
            sys_argv0=argv0_resolved,
            matched_tier=None,
            matched_prefix=None,
            editable_marker_seen=False,
            installer_registries_consulted=tuple(consulted),
            resolved_method=method,
            installer_rejections=tuple(rejections),
        )
    return method


_GITHUB_SOURCE_URL = "git+https://github.com/github/spec-kit.git"
_MANUAL_TAG_PLACEHOLDER = "vX.Y.Z"


def _source_spec(target_tag: str | None) -> str:
    """Build a git source spec, optionally pinned to a release tag."""
    return f"{_GITHUB_SOURCE_URL}@{target_tag}" if target_tag else _GITHUB_SOURCE_URL


def _manual_source_spec(target_tag: str | None) -> str:
    """Build a stable-release-oriented source spec for manual guidance."""
    return f"{_GITHUB_SOURCE_URL}@{target_tag or _MANUAL_TAG_PLACEHOLDER}"


def _manual_tag_or_placeholder(tag: str | None) -> str | None:
    """Return a validated release tag for copy/paste guidance, or None."""
    if tag is None:
        return None
    try:
        return _validate_tag(tag)
    except typer.BadParameter:
        return None


def _assemble_installer_argv(
    method: _InstallMethod, target_tag: str | None
) -> list[str] | None:
    """Build the installer argv for an upgradable install method."""
    source_spec = _source_spec(target_tag)

    if method == _InstallMethod.UV_TOOL:
        uv_bin = _find_installer("uv")
        if uv_bin is None:
            return None
        return [
            uv_bin,
            "tool",
            "install",
            "specify-cli",
            "--force",
            "--from",
            source_spec,
        ]

    if method == _InstallMethod.PIPX:
        # pipx 1.5+ removed `--spec`; PACKAGE_SPEC is now positional and the
        # package name is auto-detected from the source's pyproject.toml.
        pipx_bin = _find_installer("pipx")
        if pipx_bin is None:
            return None
        return [
            pipx_bin,
            "install",
            "--force",
            source_spec,
        ]

    return None


def _installer_binary_name(method: _InstallMethod) -> str | None:
    """Return the installer executable name for upgradable methods."""
    if method == _InstallMethod.UV_TOOL:
        return "uv"
    if method == _InstallMethod.PIPX:
        return "pipx"
    return None


def _runs_from_uv_tool_env_on_windows() -> bool:
    """Return whether this process runs from a uv tool environment on Windows."""
    return os.name == "nt" and os.path.isfile(
        os.path.join(sys.prefix, "uv-receipt.toml")
    )


# Another process from the same tool environment, such as an editor's
# `specify mcp` server, keeps python.exe locked after this command exits.
_UV_TOOL_MANUAL_INTRO = (
    "Stop any other specify process (such as `specify mcp`), then run this "
    "once this command exits:"
)


def _uv_tool_manual_command(target_tag: str | None) -> str:
    """Return the uv command a Windows uv-tool user runs after specify exits."""
    return f"uv tool install specify-cli --force --from {_source_spec(target_tag)}"


def _is_path_like_command(value: str) -> bool:
    """Return whether an argv[0] names a path rather than a bare command."""
    return Path(value).parent != Path(".") or "/" in value or "\\" in value


def _method_label(method: _InstallMethod) -> str:
    """Render the user-facing label for an install method."""
    return {
        _InstallMethod.UV_TOOL: "uv tool",
        _InstallMethod.PIPX: "pipx",
        _InstallMethod.UVX_EPHEMERAL: "uvx (ephemeral)",
        _InstallMethod.SOURCE_CHECKOUT: "source checkout",
        _InstallMethod.UNSUPPORTED: "unsupported",
    }[method]


def _build_upgrade_plan(
    target_tag_override: str | None,
) -> tuple[_UpgradePlan | None, str | None]:
    """Return a resolved upgrade plan or `(None, failure_reason)`.

    A valid `target_tag_override` skips network resolution entirely.
    A fetched target tag is validated before installer argv construction.
    """
    method, signals = _detect_install_method(include_signals=True)
    rejections = list(signals.installer_rejections)

    if target_tag_override is not None:
        target_tag = target_tag_override
    elif method in (_InstallMethod.UV_TOOL, _InstallMethod.PIPX):
        tag, failure_reason = _fetch_latest_release_tag()
        if tag is None:
            return None, failure_reason  # surfaces as exit 1 in the orchestrator
        try:
            target_tag = _validate_tag(tag)
        except typer.BadParameter:
            current = _get_installed_version()
            return (
                _UpgradePlan(
                    method=method,
                    current_version=current,
                    target_tag=tag,
                    installer_argv=None,
                    preview_summary="",
                    pre_upgrade_snapshot=current,
                ),
                _FAILURE_TARGET_TAG_UNPARSEABLE,
            )
    else:
        target_tag = None

    current = _get_installed_version()
    installer_rejected = False
    try:
        argv = _assemble_installer_argv(method, target_tag)
    except _InstallerRejected as exc:
        rejections.append(str(exc))
        installer_rejected = True
        argv = None
    if argv is None and method in (_InstallMethod.UV_TOOL, _InstallMethod.PIPX):
        command_preview = (
            "(installer rejected)"
            if installer_rejected
            else f"(installer {_installer_binary_name(method)} not found on PATH)"
        )
    elif method == _InstallMethod.UV_TOOL and _runs_from_uv_tool_env_on_windows():
        # self_upgrade prints the uv command instead of running it.
        command_preview = (
            "(none — on Windows, uv cannot replace the tool environment specify "
            "is running from)"
        )
    else:
        command_preview = (
            _render_argv(argv) if argv is not None else "(none — non-upgradable path)"
        )

    preview = (
        f"Detected install method: {_method_label(method)}\n"
        f"Current version: {current}\n"
        f"Target version: {target_tag or '(not resolved for this install method)'}\n"
        f"Command that would be executed: {command_preview}"
    )

    plan = _UpgradePlan(
        method=method,
        current_version=current,
        target_tag=target_tag,
        installer_argv=argv,
        preview_summary=preview,
        pre_upgrade_snapshot=current,
        installer_rejections=tuple(rejections),
        installer_rejected=installer_rejected,
    )
    return plan, None


def _warn_invalid_upgrade_timeout(timeout_raw: str) -> None:
    """Warn that SPECIFY_UPGRADE_TIMEOUT_SECS could not be applied."""
    console.print(
        f"Ignoring invalid SPECIFY_UPGRADE_TIMEOUT_SECS={timeout_raw!r}; "
        "running without a timeout.",
        soft_wrap=True,
    )


def _installer_exited_result(
    completed: subprocess.CompletedProcess,
) -> _InstallerResult:
    """Return the normalized result for a real installer process exit."""
    return _InstallerResult(_InstallerResultKind.EXITED, completed.returncode)


def _run_installer(plan: _UpgradePlan) -> _InstallerResult:
    """Invoke the installer subprocess.

    Returns a normalized `_InstallerResult` so internal states (missing,
    invalid, timeout) cannot be confused with real installer exit codes.

    stdout/stderr are inherited (not captured) so the user sees installer
    progress in real time. The child environment has GitHub credential-shaped
    variables removed.

    Timeout: by default the subprocess runs with no timeout — installer
    operations (dependency resolution, large wheel downloads) can legitimately
    take many minutes. Set the env var SPECIFY_UPGRADE_TIMEOUT_SECS to an
    integer/float to enforce a hard cap. On timeout, the orchestrator maps
    `_InstallerResultKind.TIMEOUT` to user-facing exit code `124`. A real
    installer process that exits 124 is returned as EXITED with returncode 124.
    An unparseable, non-positive, or non-finite timeout value emits a warning
    and runs without a timeout.
    """
    if plan.installer_argv is None:
        # Internal routing error: the orchestrator must route non-upgradable
        # methods to _emit_guidance and never reach this function. Use a real
        # raise (not assert) so the guard survives `python -O`.
        raise RuntimeError(
            "internal routing error: _run_installer received a plan without an "
            "installer_argv (non-upgradable methods must route to _emit_guidance)"
        )

    # Use the argv assembled at plan-build time verbatim. The pre-execution
    # notice and the actual subprocess argv must be byte-for-byte identical;
    # any re-resolution here would risk diverging from what the user just
    # saw printed. A lightweight pre-flight via `shutil.which` short-circuits
    # the obvious "binary disappeared" case before spawning, and the
    # try/except below catches the residual race window.
    installer_name = plan.installer_argv[0]
    installer_cmd = Path(installer_name)
    if installer_cmd.is_absolute():
        if not installer_cmd.exists():
            return _InstallerResult(_InstallerResultKind.MISSING)
        elif not installer_cmd.is_file() or not os.access(installer_cmd, os.X_OK):
            return _InstallerResult(_InstallerResultKind.INVALID)
    elif _is_path_like_command(installer_name):
        if not installer_cmd.exists():
            return _InstallerResult(_InstallerResultKind.MISSING)
        if not installer_cmd.is_file() or not os.access(installer_cmd, os.X_OK):
            return _InstallerResult(_InstallerResultKind.INVALID)
    elif shutil.which(installer_name) is None:
        return _InstallerResult(_InstallerResultKind.MISSING)

    timeout_raw = os.environ.get("SPECIFY_UPGRADE_TIMEOUT_SECS")
    timeout: float | None = None
    if timeout_raw is not None:
        try:
            timeout = float(timeout_raw)
            if timeout <= 0 or not math.isfinite(timeout):
                _warn_invalid_upgrade_timeout(timeout_raw)
                timeout = None
        except ValueError:
            _warn_invalid_upgrade_timeout(timeout_raw)
            timeout = None

    try:
        completed = subprocess.run(
            plan.installer_argv,
            shell=False,
            check=False,
            env=_scrubbed_env(),
            timeout=timeout,
        )
        return _installer_exited_result(completed)
    except subprocess.TimeoutExpired:
        return _InstallerResult(_InstallerResultKind.TIMEOUT)
    except FileNotFoundError:
        return _InstallerResult(_InstallerResultKind.MISSING)
    except (PermissionError, IsADirectoryError):
        return _InstallerResult(_InstallerResultKind.INVALID)
    except OSError as exc:
        if exc.errno in {errno.EACCES, errno.ENOEXEC, errno.EISDIR}:
            return _InstallerResult(_InstallerResultKind.INVALID)
        raise


_VERIFY_VERSION_LINE_RE = re.compile(
    r"^\s*(?:specify|specify-cli)\b(?P<rest>.*)$",
    flags=re.IGNORECASE,
)


def _parse_verify_version_output(output: str) -> str | None:
    """Return the first parseable version token from `specify --version` output."""
    for line in output.splitlines():
        match = _VERIFY_VERSION_LINE_RE.match(line)
        if not match:
            continue
        for token in match.group("rest").split():
            if _parse_version_text(token) is not None:
                return token
    return None


def _verify_upgrade(plan: _UpgradePlan) -> str | None:
    """Spawn a child `specify --version` and parse its output.

    Returns the version string on success, None on parse failure, timeout,
    or missing binary. Caller compares the returned version to plan.target_tag
    and raises verification-mismatch if they differ.

    Uses a child process (not in-process importlib.metadata) because Python
    cannot hot-swap the running module after the installer has replaced it —
    only a fresh process picks up the new binary.
    """
    argv0 = _resolved_argv0_path()
    specify_bin = (
        str(argv0)
        if (
            argv0.exists()
            and argv0.is_file()
            and os.access(argv0, os.X_OK)
            and _looks_like_specify_entrypoint(argv0)
        )
        else shutil.which("specify")
    )
    if specify_bin is None:
        return None
    try:
        result = subprocess.run(
            [specify_bin, "--version"],
            shell=False,
            check=False,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=_VERIFY_TIMEOUT_SECS,
            env=_scrubbed_env(),
        )
    except (subprocess.TimeoutExpired, OSError):
        return None
    if result.returncode != 0:
        return None
    return _parse_verify_version_output(result.stdout or "")


def _source_checkout_path() -> Path | None:
    """Return the working-tree root for an editable install when discoverable."""
    import importlib.metadata as _md

    editable_root = _editable_direct_url_path()
    if editable_root is not None:
        git_root = _git_ancestor(editable_root)
        if git_root is not None:
            return git_root

    metadata_errors = [_md.PackageNotFoundError]
    invalid_metadata_error = getattr(_md, "InvalidMetadataError", None)
    if invalid_metadata_error is not None:
        metadata_errors.append(invalid_metadata_error)

    try:
        dist = _md.distribution("specify-cli")
    except tuple(metadata_errors):
        return None
    files = dist.files or []
    for f in files:
        try:
            abs_path = Path(dist.locate_file(f)).resolve()
        except (OSError, RuntimeError, TypeError, ValueError):
            continue
        git_root = _git_ancestor(abs_path)
        if git_root is not None:
            return git_root
    return None


def _emit_guidance(method: _InstallMethod, target_tag: str | None) -> None:
    """Print path-specific guidance for non-upgradable install methods."""
    if method == _InstallMethod.UVX_EPHEMERAL:
        console.print(
            "Running via uvx (ephemeral); the next uvx invocation already "
            "resolves to latest — no upgrade action needed.",
            soft_wrap=True,
        )
        return

    if method == _InstallMethod.SOURCE_CHECKOUT:
        tree = _source_checkout_path()
        if tree is None:
            console.print(
                "Running from a source checkout, but the checkout path could not "
                "be detected; upgrade by running the following commands from your "
                "checkout directory:",
                soft_wrap=True,
            )
        else:
            console.print(
                f"Running from a source checkout at {tree}; "
                "upgrade by running the following commands from that directory:",
                soft_wrap=True,
            )
        console.print("  git pull")
        console.print("  pip install -e .")
        return

    if method == _InstallMethod.UNSUPPORTED:
        console.print(
            "Could not identify your install method automatically; "
            "run one of the following manually:",
            soft_wrap=True,
        )
        console.print(
            f"  uv tool install specify-cli --force --from "
            f"{_manual_source_spec(target_tag)}",
            soft_wrap=True,
        )
        console.print(
            f"  pipx install --force {_manual_source_spec(target_tag)}",
            soft_wrap=True,
        )
        return

    raise RuntimeError(
        f"internal routing error: _emit_guidance called on upgradable method: {method}"
    )


def _rollback_hint(plan: _UpgradePlan) -> str:
    """Build a manual rollback suggestion from the pre-upgrade version."""
    if plan.pre_upgrade_snapshot == "unknown":
        return (
            "Could not determine the previous version; "
            "reinstall manually from: https://github.com/github/spec-kit/releases"
        )
    rollback_tag = _stable_release_tag_for_version(plan.pre_upgrade_snapshot)
    if rollback_tag is None:
        return (
            "Previous version was not an exact stable release tag; "
            "reinstall manually from: https://github.com/github/spec-kit/releases"
        )
    if plan.method == _InstallMethod.PIPX:
        return (
            f"To pin back to the previous version: pipx install --force "
            f"git+https://github.com/github/spec-kit.git@{rollback_tag}"
        )
    return (
        f"To pin back to the previous version: uv tool install specify-cli --force "
        f"--from git+https://github.com/github/spec-kit.git@{rollback_tag}"
    )


def _emit_failure(
    category: str,
    plan: _UpgradePlan | None = None,
    installer_exit: int | None = None,
    installer_name: str | None = None,
    verified_version: str | None = None,
) -> None:
    """Render user-facing output for resolver, installer, or verification failures."""
    if (
        category in _RESOLUTION_FAILURE_CATEGORIES
        or category.startswith((
            _RESOLUTION_FAILURE_HTTP_PREFIX,
            _RESOLUTION_FAILURE_AUTH_PREFIX,
        ))
    ):
        console.print(f"Upgrade aborted: {category}", soft_wrap=True)
        return

    if category == _FAILURE_INSTALLER_MISSING:
        if installer_name and (
            os.path.isabs(installer_name) or _is_path_like_command(installer_name)
        ):
            console.print(
                f"Installer path {installer_name} no longer exists; reinstall it and retry.",
                soft_wrap=True,
            )
        else:
            name = installer_name or "(unknown)"
            console.print(
                f"Installer {name} not found on PATH; reinstall it and retry.",
                soft_wrap=True,
            )
        return

    if category == _FAILURE_INSTALLER_INVALID:
        name = installer_name or "(unknown)"
        if installer_name and (
            os.path.isabs(installer_name) or _is_path_like_command(installer_name)
        ):
            message = (
                f"Installer path {name} is not an executable file; "
                "fix the path or reinstall it and retry."
            )
        else:
            message = (
                f"Installer {name} is not executable; "
                "fix the command or reinstall it and retry."
            )
        console.print(message, soft_wrap=True)
        return

    if category == _FAILURE_TARGET_TAG_UNPARSEABLE:
        if plan is None:
            raise RuntimeError(
                "internal routing error: target-tag-unparseable requires plan to be set"
            )
        console.print(
            "Upgrade aborted: resolved release tag is not a comparable version.",
            soft_wrap=True,
        )
        console.print(
            "Try again later or pin a stable release with --tag vX.Y.Z.",
            soft_wrap=True,
        )
        return

    if category == _FAILURE_INSTALLER_TIMEOUT:
        if plan is None:
            raise RuntimeError(
                "internal routing error: installer-timeout requires plan to be set"
            )
        argv_str = _render_argv(plan.installer_argv) if plan.installer_argv else ""
        timeout_value = os.environ.get("SPECIFY_UPGRADE_TIMEOUT_SECS", "(unknown)")
        console.print(
            "Upgrade timed out while waiting for the installer subprocess.",
            soft_wrap=True,
        )
        console.print(
            f"Configured timeout: SPECIFY_UPGRADE_TIMEOUT_SECS={timeout_value}",
            soft_wrap=True,
        )
        console.print(
            f"Try again or run the command manually: {argv_str}",
            soft_wrap=True,
        )
        console.print(_rollback_hint(plan), soft_wrap=True)
        return

    if category == _FAILURE_INSTALLER_FAILED:
        if plan is None or installer_exit is None:
            raise RuntimeError(
                "internal routing error: installer-failed requires both "
                "plan and installer_exit to be set"
            )
        argv_str = _render_argv(plan.installer_argv) if plan.installer_argv else ""
        console.print(
            f"Upgrade failed. Installer exit code: {installer_exit}.",
            soft_wrap=True,
        )
        console.print(
            f"Try again or run the command manually: {argv_str}",
            soft_wrap=True,
        )
        console.print(_rollback_hint(plan), soft_wrap=True)
        return

    if category == _FAILURE_VERIFICATION_MISMATCH:
        if plan is None:
            raise RuntimeError(
                "internal routing error: verification-mismatch requires plan to be set"
            )
        verified_str = verified_version or "(unknown)"
        console.print(
            f"Verification failed: installer reported success but "
            f"'specify --version' resolves to {verified_str} "
            f"(expected {plan.target_tag}).",
            soft_wrap=True,
        )
        console.print(
            "The new version may take effect on your next invocation.",
            soft_wrap=True,
        )
        return

    raise RuntimeError(f"Unknown failure category: {category!r}")


def _command_exports():
    """Load the nested self command group after the domain API is defined."""
    from .selfs import self_app, self_check, self_upgrade

    return self_app, self_check, self_upgrade


self_app, self_check, self_upgrade = _command_exports()
del _command_exports


===== ARQUIVO: src/specify_cli/_windows_abi.py =====
"""Windows ABI metadata, initialized once through lazy module imports."""

import ctypes
from ctypes import wintypes


# Older Python versions retain POINTER types globally; reuse these ABI classes.
class _UnicodeString(ctypes.Structure):
    _fields_ = [
        ("Length", ctypes.c_uint16),
        ("MaximumLength", ctypes.c_uint16),
        ("Buffer", wintypes.LPWSTR),
    ]


_UnicodeStringPointer = ctypes.POINTER(_UnicodeString)


class _ObjectAttributes(ctypes.Structure):
    _fields_ = [
        ("Length", ctypes.c_uint32),
        ("RootDirectory", wintypes.HANDLE),
        ("ObjectName", _UnicodeStringPointer),
        ("Attributes", ctypes.c_uint32),
        ("SecurityDescriptor", wintypes.LPVOID),
        ("SecurityQualityOfService", wintypes.LPVOID),
    ]


_ObjectAttributesPointer = ctypes.POINTER(_ObjectAttributes)


class _StatusValue(ctypes.Union):
    _fields_ = [("Status", ctypes.c_int32), ("Pointer", wintypes.LPVOID)]


class _IoStatusBlock(ctypes.Structure):
    _fields_ = [("Value", _StatusValue), ("Information", ctypes.c_size_t)]


_IoStatusBlockPointer = ctypes.POINTER(_IoStatusBlock)


===== ARQUIVO: src/specify_cli/bundler.py =====
"""Compatibility import for the renamed :mod:`specify_cli.bundles` package."""

from .bundles import BundlerError

__all__ = ["BundlerError"]


===== ARQUIVO: src/specify_cli/catalogs.py =====
"""Shared catalog stack config primitives.

Catalog-backed features use the same local config shape and URL validation
rules. This module keeps those narrow primitives in one place while individual
catalog types keep their active source resolution, fetch, cache, and
domain-specific validation behavior.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import ClassVar

import yaml


@dataclass
class CatalogEntry:
    """Represents a single catalog source in a catalog stack."""

    url: str
    name: str
    priority: int
    install_allowed: bool
    description: str = ""


class CatalogStackBase:
    """Base class for ordered catalog-source resolution.

    Subclasses provide catalog-specific metadata and exception classes. Fetching
    and schema validation stay in each concrete catalog because those formats
    differ across integrations, extensions, presets, and workflows.
    """

    ENTRY_CLASS: ClassVar[type[CatalogEntry]] = CatalogEntry
    ERROR_TYPE: ClassVar[type[Exception]] = ValueError
    VALIDATION_ERROR_TYPE: ClassVar[type[Exception]] = ValueError

    CONFIG_FILENAME: ClassVar[str]

    @classmethod
    def _error(cls, message: str) -> Exception:
        return cls.ERROR_TYPE(message)

    @classmethod
    def _validation_error(cls, message: str) -> Exception:
        return cls.VALIDATION_ERROR_TYPE(message)

    @classmethod
    def _entry(
        cls,
        *,
        url: str,
        name: str,
        priority: int,
        install_allowed: bool,
        description: str = "",
    ) -> CatalogEntry:
        return cls.ENTRY_CLASS(
            url=url,
            name=name,
            priority=priority,
            install_allowed=install_allowed,
            description=description,
        )

    @classmethod
    def _validate_catalog_url(cls, url: str) -> None:
        """Validate that a catalog URL uses HTTPS, including local hosts."""
        from urllib.parse import urlparse

        try:
            parsed = urlparse(url)
            hostname = parsed.hostname
            # Accessing ``port`` performs urllib's syntax/range validation;
            # ``hostname`` alone does not, so a non-numeric or out-of-range
            # port would otherwise pass validation here and only fail later,
            # at fetch time, as an error this module does not translate --
            # a raw http.client.InvalidURL for a non-numeric port, and a
            # socket-layer failure for one that is merely out of range.
            _ = parsed.port
        except ValueError:
            raise cls._error(f"Catalog URL is malformed: {url}") from None
        if parsed.scheme != "https":
            # A scheme-less value (``example.com/catalog.json``) would otherwise read
            # "got ://". The value itself is not echoed: callers render errors as Rich markup.
            got = f"{parsed.scheme}://" if parsed.scheme else "a URL with no scheme"
            raise cls._error(
                f"Catalog URL must use HTTPS (got {got})."
            )
        # Check hostname, not netloc: netloc is truthy for host-less URLs like
        # "https://:8080" or "https://user@", so the host guarantee this error
        # promises would not actually hold. hostname is None in those cases (#3209).
        if not hostname:
            raise cls._error("Catalog URL must be a valid URL with a host.")

    def _load_catalog_config(self, config_path: Path) -> list[CatalogEntry] | None:
        """Load catalog stack configuration from a YAML file.

        Returns ``None`` when the file does not exist. Existing files fail
        closed when they are malformed, empty, or contain no usable URLs.
        """
        if not config_path.exists():
            return None
        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError) as exc:
            raise self._validation_error(
                f"Failed to read catalog config {config_path}: {exc}"
            ) from exc
        if data is None:
            data = {}
        if not isinstance(data, dict):
            raise self._validation_error(
                f"Invalid catalog config {config_path}: expected a YAML mapping at the root"
            )

        catalogs_data = data.get("catalogs", [])
        if not isinstance(catalogs_data, list):
            raise self._validation_error(
                f"Invalid catalog config {config_path}: 'catalogs' must be a list, "
                f"got {type(catalogs_data).__name__}"
            )
        if not catalogs_data:
            raise self._validation_error(
                f"Catalog config {config_path} exists but contains no 'catalogs' entries. "
                f"Remove the file to use built-in defaults, or add valid catalog entries."
            )

        entries: list[CatalogEntry] = []
        skipped: list[int] = []
        for idx, item in enumerate(catalogs_data):
            if not isinstance(item, dict):
                raise self._validation_error(
                    f"Invalid catalog config {config_path}: catalog entry at index {idx}: "
                    f"expected a mapping, got {type(item).__name__}"
                )
            url = str(item.get("url", "")).strip()
            if not url:
                skipped.append(idx)
                continue
            try:
                self._validate_catalog_url(url)
            except self.ERROR_TYPE as exc:
                raise self._validation_error(
                    f"Invalid catalog URL in {config_path} at index {idx}: {exc}"
                ) from exc

            raw_priority = item.get("priority", idx + 1)
            if isinstance(raw_priority, bool):
                raise self._validation_error(
                    f"Invalid catalog config {config_path}: "
                    f"Invalid priority for catalog '{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            try:
                priority = int(raw_priority)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — a YAML ``priority: .inf``
                # would otherwise escape as an uncaught traceback instead of the
                # clean validation error.
                raise self._validation_error(
                    f"Invalid catalog config {config_path}: "
                    f"Invalid priority for catalog '{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )

            raw_install = item.get("install_allowed", False)
            if isinstance(raw_install, str):
                install_allowed = raw_install.strip().lower() in ("true", "yes", "1")
            else:
                install_allowed = bool(raw_install)

            raw_name = item.get("name")
            name = str(raw_name).strip() if raw_name is not None else ""
            if not name:
                name = f"catalog-{len(entries) + 1}"

            entries.append(
                self._entry(
                    url=url,
                    name=name,
                    priority=priority,
                    install_allowed=install_allowed,
                    description=str(item.get("description", "")),
                )
            )

        entries.sort(key=lambda e: e.priority)
        if not entries:
            raise self._validation_error(
                f"Catalog config {config_path} contains {len(catalogs_data)} "
                f"entries but none have valid URLs (entries at indices {skipped} "
                f"were skipped). Each catalog entry must have a 'url' field."
            )
        return entries


===== ARQUIVO: src/specify_cli/command_check.py =====
"""CLI adapter for ``specify check``."""

from __future__ import annotations

import shutil
from pathlib import Path
from typing import Any

import typer
from rich.markup import escape

from ._agent_config import AGENT_CONFIG
from ._console import StepTracker, console, show_banner


def _check_external_tools(
    project_root: Path, key: str, record: dict[str, Any], requires_cli: bool, tracker: StepTracker,
) -> bool:
    from .integrations import get_integration
    from .integrations.installer import IntegrationInstallError

    integration = get_integration(key)
    if integration is None:
        raise IntegrationInstallError(f"Installed integration '{key}' is not registered")
    tools = [
        tool["name"] for tool in record["requires"].get("tools", [])
        if tool.get("required", True)
    ]
    if not tools and requires_cli:
        args = integration.build_exec_args("test", project_root=project_root)
        tools = [args[0] if args else integration._resolve_executable()]
    if not tools:
        tracker.skip(key, "no CLI required")
        return False
    tools = list(dict.fromkeys(tools))
    missing = [tool for tool in tools if shutil.which(tool) is None]
    if missing:
        tracker.error(key, "not found: " + escape(", ".join(missing)))
        return False
    tracker.complete(key, "available: " + escape(", ".join(tools)))
    return True


def check() -> None:
    """Check that all required tools are installed."""
    from . import check_tool
    from ._project import (
        ProjectResolutionError, _resolve_init_dir_override,
        preflight_project_policy, render_project_error,
    )
    from .integrations.installer import IntegrationInstallError, load_installed_integrations, read_records

    try:
        project_root = _resolve_init_dir_override()
        if project_root is None:
            project_root = Path.cwd()
            preflight_project_policy(project_root)
        load_installed_integrations(project_root)
        records = read_records(project_root)
    except ProjectResolutionError as exc:
        render_project_error(exc)
    except (IntegrationInstallError, OSError) as exc:
        console.print(f"[red]Error:[/red] {escape(str(exc))}")
        raise typer.Exit(1) from exc

    show_banner()
    console.print("[bold]Checking for installed tools...[/bold]\n")

    tracker = StepTracker("Check Available Tools")

    agent_results = {}
    for agent_key, agent_config in AGENT_CONFIG.items():
        if agent_key == "generic":
            continue
        agent_name = agent_config["name"]
        requires_cli = agent_config["requires_cli"]

        tracker.add(agent_key, escape(agent_name))

        if agent_key in records:
            try:
                agent_results[agent_key] = _check_external_tools(
                    project_root, agent_key, records[agent_key], requires_cli, tracker,
                )
            except (ValueError, OSError, NotImplementedError) as exc:
                console.print(
                    f"[red]Error:[/red] Cannot check integration '{escape(agent_key)}': {escape(str(exc))}"
                )
                raise typer.Exit(1) from exc
        elif requires_cli:
            agent_results[agent_key] = check_tool(agent_key, tracker=tracker)
        else:
            tracker.skip(agent_key, "no CLI required")
            agent_results[agent_key] = False

    tracker.add("code", "Visual Studio Code")
    check_tool("code", tracker=tracker)

    tracker.add("code-insiders", "Visual Studio Code Insiders")
    check_tool("code-insiders", tracker=tracker)

    console.print(tracker.render())

    console.print("\n[bold green]Specify CLI is ready to use![/bold green]")

    if not any(agent_results.values()):
        console.print("[dim]Tip: Install a coding agent for the best experience[/dim]")

    console.print(
        "[dim]Tip: Run 'specify self check' to verify you have the latest CLI version[/dim]"
    )


def register(app: typer.Typer) -> None:
    """Register ``specify check`` on the root application."""
    app.command()(check)


===== ARQUIVO: src/specify_cli/command_init.py =====
"""CLI adapter for ``specify init``."""

from __future__ import annotations

import os
import shlex
import shutil
import subprocess
import sys
from contextlib import nullcontext
from pathlib import Path
from typing import Any

import typer
from rich.live import Live
from rich.markup import escape as _escape_markup
from rich.panel import Panel

from ._agent_config import (
    AGENT_CONFIG,
    SCRIPT_TYPE_CHOICES,
    resolve_default_init_integration,
)
from ._assets import (
    _locate_bundled_preset,
    _locate_bundled_workflow,
    get_speckit_version,
)
from ._console import (
    StepTracker,
    console,
    select_with_arrows,
    show_banner,
    show_powershell_support_notice,
)
from ._utils import check_tool


def _stdin_is_interactive() -> bool:
    return sys.stdin.isatty()


def _prompts_allowed(non_interactive: bool) -> bool:
    """Return True when interactive pickers and confirmations may be shown.

    ``--non-interactive`` suppresses prompts even when stdin is a TTY. Agent
    harnesses often allocate a PTY (so ``isatty()`` is True) but cannot send
    arrow-key input, which previously hung in ``select_with_arrows``.
    """
    return not non_interactive and _stdin_is_interactive()


def _ext_spec_is_url(ext_spec: str) -> bool:
    """Return True when *ext_spec* is an http(s) URL rather than a name/path."""
    from urllib.parse import urlparse

    try:
        return urlparse(ext_spec).scheme in ("http", "https")
    except ValueError:
        return False


def _confirm_extension_url_trust(
    url_specs: list[str],
    *,
    trust_override: bool,
    allow_prompt: bool | None = None,
) -> dict[str, bool]:
    """Resolve trust for each URL-based extension before the Live display.

    URL installs pull an arbitrary external extension, so they get the same
    default-deny confirmation as ``extension add --from``. Returns a mapping of
    ``url_spec -> approved``. With *trust_override* every URL is pre-approved.
    In a non-interactive session without the override, every URL is denied
    (the prompt cannot be answered), mirroring the default-deny posture.
    """
    from rich.markup import escape as _escape_markup
    from rich.panel import Panel

    approvals: dict[str, bool] = {}
    interactive = _stdin_is_interactive() if allow_prompt is None else allow_prompt
    for spec in url_specs:
        if trust_override:
            approvals[spec] = True
            continue
        if not interactive:
            approvals[spec] = False
            continue
        console.print()
        console.print(
            Panel(
                "[bold]You are installing an extension from an external URL that is not\n"
                "listed in any of your configured extension catalogs.[/bold]\n\n"
                f"URL: {_escape_markup(spec)}\n\n"
                "Only install extensions from sources you trust.",
                title="[bold yellow]⚠ Untrusted Source[/bold yellow]",
                border_style="yellow",
                padding=(1, 2),
            )
        )
        console.print()
        approvals[spec] = typer.confirm(
            f"Install extension from {spec}?", default=False
        )
    return approvals


def _install_extension_during_init(project_path: Path, ext_spec: str, speckit_version: str) -> str:
    """Install a single extension during ``specify init``.

    Handles bundled extension names, local directory paths, and HTTPS URLs.
    Returns a short status message on success.
    Raises ``ValueError`` on failure so the caller can convert it to a
    tracker error without aborting the entire init.
    """
    from urllib.parse import urlparse

    from ._assets import _locate_bundled_extension
    from .extensions import ExtensionCatalog, ExtensionError, ExtensionManager
    from .extensions._commands import (
        _resolve_catalog_extension,
        install_extension_from_url,
    )

    manager = ExtensionManager(project_path)

    # --- URL ---
    parsed = urlparse(ext_spec)
    if parsed.scheme in ("http", "https"):
        try:
            manifest = install_extension_from_url(
                manager, project_path, ext_spec, speckit_version
            )
        except ExtensionError as exc:
            raise ValueError(str(exc)) from exc
        return f"{manifest.name} v{manifest.version} installed"

    # --- Local path ---
    if ext_spec.startswith(("./", "../", "/", "~/", ".\\", "..\\")) or Path(ext_spec).is_absolute():
        source_path = Path(ext_spec).expanduser().resolve()
        if not source_path.exists():
            raise ValueError(f"Directory not found: {source_path}")
        if not (source_path / "extension.yml").exists():
            raise ValueError(f"No extension.yml found in {source_path}")
        manifest = manager.install_from_directory(source_path, speckit_version)
        return f"{manifest.name} v{manifest.version} installed"

    # --- Bundled extension name or catalog ID ---
    bundled_path = _locate_bundled_extension(ext_spec)
    if bundled_path is not None:
        if manager.registry.is_installed(ext_spec):
            return "already installed"
        manifest = manager.install_from_directory(bundled_path, speckit_version)
        return f"{manifest.name} v{manifest.version} installed"

    # Fall back to catalog
    catalog = ExtensionCatalog(project_path)
    ext_info, catalog_error = _resolve_catalog_extension(ext_spec, catalog, "add")
    if catalog_error:
        raise ValueError(f"Could not query extension catalog: {catalog_error}")
    if not ext_info:
        raise ValueError(f"Extension '{ext_spec}' not found in bundled extensions or catalog")

    resolved_id = ext_info["id"]
    if resolved_id != ext_spec:
        bundled_path = _locate_bundled_extension(resolved_id)
        if bundled_path is not None:
            if manager.registry.is_installed(resolved_id):
                return "already installed"
            manifest = manager.install_from_directory(bundled_path, speckit_version)
            return f"{manifest.name} v{manifest.version} installed"

    if ext_info.get("bundled") and not ext_info.get("download_url"):
        from .extensions import REINSTALL_COMMAND

        raise ValueError(
            f"Extension '{resolved_id}' is bundled with spec-kit but not found in the installed package. "
            f"Try reinstalling spec-kit: {REINSTALL_COMMAND}"
        )

    if not ext_info.get("_install_allowed", True):
        catalog_name = ext_info.get("_catalog_name", "community")
        raise ValueError(
            f"Extension '{ext_spec}' is in the '{catalog_name}' catalog but installation is not allowed from that catalog"
        )

    zip_path = catalog.download_extension(resolved_id)
    try:
        manifest = manager.install_from_zip(
            zip_path,
            speckit_version,
            catalog_name=ext_info.get("_catalog_name"),
        )
    finally:
        zip_path.unlink(missing_ok=True)
    return f"{manifest.name} v{manifest.version} installed"


def _shell_quote_arg(value: str) -> str:
    """Quote *value* as one argument for the shells of the host OS.

    The Next Steps ``cd`` line is copy-pasted into whichever shell ran
    ``specify init``, so it is quoted for the host the same way
    ``_version._render_argv`` renders its copy-pasteable installer command:
    ``list2cmdline`` on Windows, ``shlex.quote`` elsewhere. The Windows branch
    must emit double quotes -- ``cd 'my project'`` is a path-not-found in
    cmd.exe, while ``cd "my project"`` is accepted by cmd.exe, PowerShell and
    Git Bash alike. A value needing no quoting is returned unchanged.

    Whitespace only. PowerShell also glob-expands ``[``/``]`` and expands
    ``$``/backtick inside double quotes, so such a name still needs
    ``Set-Location -LiteralPath`` there -- syntax invalid in cmd.exe and sh, so
    this shell-neutral line cannot cover it.
    """
    return subprocess.list2cmdline([value]) if os.name == "nt" else shlex.quote(value)


def ensure_constitution_from_template(
    project_path: Path, tracker: StepTracker | None = None
) -> None:
    """Materialize the resolved constitution template to memory if missing.

    Resolution walks the full priority stack (project overrides → installed
    presets → extensions → core) via :class:`PresetResolver`, so a preset that
    ships a ``constitution-template`` (e.g. ``strategy: replace`` with a ratified
    constitution) can seed the memory file. When nothing overrides it, the
    resolver falls through to the core template.
    """
    from .presets import _materialize_constitution_template

    memory_constitution = project_path / ".specify" / "memory" / "constitution.md"

    if memory_constitution.exists():
        if tracker:
            tracker.add("constitution", "Constitution setup")
            tracker.skip("constitution", "existing file preserved")
        return

    try:
        from .integrations._file_changes import after_file_change, before_file_change

        before_file_change(memory_constitution)
        materialization = _materialize_constitution_template(
            project_path, memory_constitution
        )
        if memory_constitution.is_file():
            after_file_change(memory_constitution)
        if materialization is None:
            if tracker:
                tracker.add("constitution", "Constitution setup")
                tracker.error("constitution", "template not found")
            return
        if tracker:
            tracker.add("constitution", "Constitution setup")
            if materialization == "copied":
                tracker.complete("constitution", "copied from template")
            else:
                tracker.complete("constitution", "composed from template")
        else:
            console.print("[cyan]Initialized constitution from template[/cyan]")
    except Exception as e:
        if tracker:
            tracker.add("constitution", "Constitution setup")
            tracker.error("constitution", str(e))
        else:
            console.print(
                f"[yellow]Warning: Could not initialize constitution: {e}[/yellow]"
            )


def register(app: typer.Typer) -> None:
    from .integrations._lifecycle import builtin_journal, external_lifecycle, initial_directory_state, lifecycle_owns_rollback, lifecycle_success

    @app.command()
    @external_lifecycle("init")
    def init(
        project_name: str = typer.Argument(
            None,
            help="Name for your new project directory (optional if using --here, or use '.' for current directory)",
        ),
        script_type: str = typer.Option(
            None, "--script", help="Script type to use: sh, ps, or py"
        ),
        ignore_agent_tools: bool = typer.Option(
            False,
            "--ignore-agent-tools",
            help="Skip checks for coding agent tools like Claude Code",
        ),
        here: bool = typer.Option(
            False,
            "--here",
            help="Initialize project in the current directory instead of creating a new one",
        ),
        force: bool = typer.Option(
            False,
            "--force",
            help="Force merge/overwrite when using --here (skip confirmation)",
        ),
        allow_symlinks: bool = typer.Option(
            False, "--allow-symlinks",
            help="Persist permission for contained symlinks in migrated FileHelper operations (default: deny).",
        ),
        non_interactive: bool = typer.Option(
            False,
            "--non-interactive",
            help=(
                "Never prompt. Use documented defaults for unspecified "
                "selections and fail instead of hanging when a choice has no "
                "safe default. Required for agent harnesses that allocate a "
                "PTY but cannot send arrow-key input."
            ),
        ),
        skip_tls: bool = typer.Option(
            False,
            "--skip-tls",
            help="Deprecated (no-op). Previously: skip SSL/TLS verification.",
            hidden=True,
        ),
        debug: bool = typer.Option(
            False,
            "--debug",
            help="Deprecated. Previously: show verbose diagnostic output; currently only prints additional diagnostic details on failure.",
            hidden=True,
        ),
        github_token: str = typer.Option(
            None,
            "--github-token",
            help="Deprecated (no-op). Previously: GitHub token for API requests.",
            hidden=True,
        ),
        offline: bool = typer.Option(
            False,
            "--offline",
            help="Deprecated (no-op). All scaffolding now uses bundled assets.",
            hidden=True,
        ),
        preset: str = typer.Option(
            None,
            "--preset",
            help="Install a preset during initialization (by preset ID)",
        ),
        integration: str = typer.Option(
            None,
            "--integration",
            help="AI coding agent integration to use (e.g. --integration copilot). See 'specify check' for available integrations.",
        ),
        integration_options: str = typer.Option(
            None,
            "--integration-options",
            help='Options for the integration (e.g. --integration-options="--commands-dir .myagent/cmds")',
        ),
        extensions: list[str] | None = typer.Option(
            None,
            "--extension",
            help="Install an extension during initialization (bundled name, local path, or HTTPS URL). Repeatable.",
        ),
        trust_extension_urls: bool = typer.Option(
            False,
            "--trust-extension-urls",
            help="Pre-authorize installing extensions from external URLs without the interactive trust prompt (required for non-interactive URL installs).",
        ),
        trust_integration: bool = typer.Option(
            False, "--trust-integration",
            help="Authorize executing a reviewed external integration package without prompting.",
        ),
    ):
        """
        Initialize a new Specify project.

        Project files are scaffolded from assets bundled inside the specify-cli
        package, so initialization does not need network access and templates
        match the installed CLI version.

        This command will:
        1. Check that required tools are installed
        2. Let you choose your coding agent integration, or default to Copilot
           in non-interactive sessions (no TTY, or --non-interactive)
        3. Install bundled Spec Kit templates, scripts, workflow, and shared
           project infrastructure
        4. Set up coding agent integration commands and optional presets

        Examples:
            specify init my-project
            specify init my-project --integration claude
            specify init --ignore-agent-tools my-project
            specify init . --integration claude         # Initialize in current directory
            specify init .                     # Initialize in current directory (interactive integration selection)
            specify init --here --integration claude    # Alternative syntax for current directory
            specify init --here --integration codex --integration-options="--skills"
            specify init --here --integration codebuddy
            specify init --here --integration vibe      # Initialize with Mistral Vibe support
            specify init --here
            specify init --here --force  # Skip confirmation when current directory not empty
            specify init my-project --non-interactive  # CI/agent: defaults, no prompts
            specify init --here --force --non-interactive --integration claude  # Scripted init, no hang
            specify init my-project --integration claude   # Claude installs skills by default
            specify init --here --integration gemini
            specify init my-project --integration generic --integration-options="--commands-dir .myagent/commands/"  # Bring your own agent; requires --commands-dir
            specify init my-project --integration claude --preset healthcare-compliance  # With preset
            specify init my-project --integration copilot --extension git  # With bundled extension
            specify init my-project --extension git --extension selftest  # Multiple extensions
            specify init my-project --extension ./my-extensions/custom-ext  # Local path extension
            specify init my-project --extension https://example.com/extensions/my-ext.zip --trust-extension-urls  # URL extension (non-interactive)
        """
        # Lazy imports to avoid circular dependency — __init__.py imports this module
        from . import (
            _install_shared_infra_or_exit,
            _print_cli_warning,
            ensure_executable_scripts,
            save_init_options,
        )
        from .integration_runtime import (
            invoke_prefix_for_integration as _invoke_prefix_for_integration,
            with_integration_setting as _with_integration_setting,
        )
        from .integration_state import (
            installed_integration_keys,
            integration_settings as _stored_integration_settings,
            try_read_integration_json,
        )
        from .integrations._commands import (
            _parse_integration_options,
            _write_integration_json,
        )

        show_banner()

        from .integrations import INTEGRATION_REGISTRY, get_integration

        if integration:
            resolved_integration = get_integration(integration)
            if not resolved_integration:
                console.print(
                    f"[red]Error:[/red] Unknown integration: "
                    f"'{_escape_markup(str(integration))}'"
                )
                available = ", ".join(sorted(INTEGRATION_REGISTRY))
                console.print(f"[yellow]Available integrations:[/yellow] {available}")
                raise typer.Exit(1)

        if project_name == ".":
            here = True
            project_name = None

        if here and project_name:
            console.print(
                "[red]Error:[/red] Cannot specify both project name and --here flag"
            )
            raise typer.Exit(1)

        if not here and not project_name:
            console.print(
                "[red]Error:[/red] Must specify either a project name, use '.' for current directory, or use --here flag"
            )
            raise typer.Exit(1)

        dir_existed_before = False
        if here:
            project_name = Path.cwd().name
            project_path = Path.cwd()
            dir_existed_before = True

            original_directory = initial_directory_state(project_path)
            existing_items = original_directory[1] if original_directory else list(project_path.iterdir())
            if existing_items:
                console.print(
                    f"[yellow]Warning:[/yellow] Current directory is not empty ({len(existing_items)} items)"
                )
                if force:
                    # Proceeding: the merge/overwrite warning is accurate here.
                    console.print(
                        "[yellow]Template files will be merged with existing content and may overwrite existing files[/yellow]"
                    )
                    console.print(
                        "[cyan]--force supplied: skipping confirmation and proceeding with merge[/cyan]"
                    )
                elif non_interactive:
                    console.print(
                        "[red]Error:[/red] Current directory is not empty and "
                        "--non-interactive was set. Re-run with "
                        "[bold]--force[/bold] to merge into it."
                    )
                    raise typer.Exit(1)
                else:
                    # Fold the merge risk into the confirmation prompt rather than
                    # printing it unconditionally first: on the EOF/no-input path
                    # below the command exits without changing anything, so a
                    # standalone "will be merged" line would mislead. Interactive
                    # users still see the risk as part of the question.
                    #
                    # Call typer.confirm normally so piped y/n is honored — e.g.
                    # `echo y | specify init --here` keeps reaching the
                    # non-destructive preserve-merge path.
                    try:
                        proceed = typer.confirm(
                            "Template files will be merged with existing content "
                            "and may overwrite existing files. Do you want to continue?"
                        )
                    except (typer.Abort, EOFError):
                        # typer.confirm raises Abort for BOTH an interactive Ctrl+C
                        # and an EOF on closed/empty stdin. Distinguish them: a real
                        # TTY cancellation is a normal exit (0, "cancelled"), while a
                        # missing-input EOF (non-interactive) becomes an actionable
                        # error pointing at --force.
                        if _stdin_is_interactive():
                            console.print("[yellow]Operation cancelled[/yellow]")
                            raise typer.Exit(0) from None
                        console.print(
                            "[red]Error:[/red] Current directory is not empty and no "
                            "confirmation input is available. Re-run with "
                            "[bold]--force[/bold] to merge into it."
                        )
                        raise typer.Exit(1) from None
                    if not proceed:
                        console.print("[yellow]Operation cancelled[/yellow]")
                        raise typer.Exit(0)
        else:
            project_path = Path(project_name).absolute()
            original_directory = initial_directory_state(project_path)
            dir_existed_before = original_directory[0] if original_directory else project_path.exists()
            if dir_existed_before:
                safe_name = _escape_markup(str(project_name))
                if not project_path.is_dir():
                    console.print(
                        f"[red]Error:[/red] '{safe_name}' exists but is not a directory."
                    )
                    raise typer.Exit(1)
                existing_items = original_directory[1] if original_directory else list(project_path.iterdir())
                if force:
                    if existing_items:
                        console.print(
                            f"[yellow]Warning:[/yellow] Directory '{safe_name}' is not empty ({len(existing_items)} items)"
                        )
                        console.print(
                            "[yellow]Template files will be merged with existing content and may overwrite existing files[/yellow]"
                        )
                    console.print(
                        f"[cyan]--force supplied: merging into existing directory '[cyan]{safe_name}[/cyan]'[/cyan]"
                    )
                else:
                    error_panel = Panel(
                        f"Directory already exists: '[cyan]{safe_name}[/cyan]'\n"
                        "Please choose a different project name or remove the existing directory.\n"
                        "Use [bold]--force[/bold] to merge into the existing directory.",
                        title="[red]Directory Conflict[/red]",
                        border_style="red",
                        padding=(1, 2),
                    )
                    console.print()
                    console.print(error_panel)
                    raise typer.Exit(1)

        from ._file_policy import (
            ProjectPolicyError, prepare_init_root, read_project_options,
        )
        from .file_helper import FileHelper, FileHelperError

        try:
            # Existing targets are checked before any integration or scaffold mutation.
            previous_init_options = (
                read_project_options(project_path) if dir_existed_before else {}
            )
        except ProjectPolicyError as exc:
            console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
            raise typer.Exit(1) from exc

        if integration:
            if integration not in AGENT_CONFIG:
                console.print(
                    f"[red]Error:[/red] Invalid integration '{_escape_markup(str(integration))}'. Choose from: {', '.join(AGENT_CONFIG.keys())}"
                )
                raise typer.Exit(1)
            selected_ai = integration
        elif not _prompts_allowed(non_interactive):
            default_integration = resolve_default_init_integration()
            console.print(
                f"[dim]Non-interactive session detected: defaulting to '{default_integration}'. "
                "Use --integration to choose a different agent.[/dim]"
            )
            selected_ai = default_integration
        else:
            ai_choices = {key: config["name"] for key, config in AGENT_CONFIG.items()}
            selected_ai = select_with_arrows(
                ai_choices,
                "Choose your coding agent integration:",
                resolve_default_init_integration(),
                flag_hint="--integration <agent>",
            )

        if not integration:
            resolved_integration = get_integration(selected_ai)
            if not resolved_integration:
                console.print(f"[red]Error:[/red] Unknown agent '{selected_ai}'")
                raise typer.Exit(1)

        if selected_ai == "generic" and not integration_options:
            console.print(
                "[red]Error:[/red] --integration generic requires --integration-options with --commands-dir"
            )
            console.print(
                '[dim]Example: specify init my-project --integration generic --integration-options="--commands-dir .myagent/commands/"[/dim]'
            )
            raise typer.Exit(1)

        current_dir = Path.cwd()

        setup_lines = [
            "[cyan]Specify Project Setup[/cyan]",
            "",
            f"{'Project':<15} [green]{_escape_markup(project_path.name)}[/green]",
            f"{'Working Path':<15} [dim]{_escape_markup(str(current_dir))}[/dim]",
        ]

        if not here:
            setup_lines.append(
                f"{'Target Path':<15} [dim]{_escape_markup(str(project_path))}[/dim]"
            )

        console.print(
            Panel("\n".join(setup_lines), border_style="cyan", padding=(1, 2))
        )

        if not ignore_agent_tools:
            agent_config = AGENT_CONFIG.get(selected_ai)
            if agent_config and agent_config["requires_cli"]:
                install_url = agent_config["install_url"]
                if not check_tool(selected_ai):
                    error_panel = Panel(
                        f"[cyan]{selected_ai}[/cyan] not found\n"
                        f"Install from: [cyan]{install_url}[/cyan]\n"
                        f"{agent_config['name']} is required to continue with this project type.\n\n"
                        "Tip: Use [cyan]--ignore-agent-tools[/cyan] to skip this check",
                        title="[red]Agent Detection Error[/red]",
                        border_style="red",
                        padding=(1, 2),
                    )
                    console.print()
                    console.print(error_panel)
                    raise typer.Exit(1)

        if script_type:
            if script_type not in SCRIPT_TYPE_CHOICES:
                console.print(
                    f"[red]Error:[/red] Invalid script type '{_escape_markup(str(script_type))}'. Choose from: {', '.join(SCRIPT_TYPE_CHOICES.keys())}"
                )
                raise typer.Exit(1)
            selected_script = script_type
        else:
            default_script = "ps" if os.name == "nt" else "sh"

            if _prompts_allowed(non_interactive):
                selected_script = select_with_arrows(
                    SCRIPT_TYPE_CHOICES,
                    "Choose script type (or press Enter)",
                    default_script,
                    flag_hint="--script sh|ps|py",
                )
            else:
                selected_script = default_script

        console.print(f"[cyan]Selected coding agent integration:[/cyan] {selected_ai}")
        console.print(f"[cyan]Selected script type:[/cyan] {selected_script}")

        tracker = StepTracker("Initialize Specify Project")

        tracker.add("precheck", "Check required tools")
        tracker.complete("precheck", "ok")
        tracker.add("ai-select", "Select coding agent integration")
        tracker.complete("ai-select", f"{selected_ai}")
        tracker.add("script-select", "Select script type")
        tracker.complete("script-select", selected_script)

        tracker.add("integration", "Install integration")
        tracker.add("shared-infra", "Install shared infrastructure")

        for key, label in [
            ("chmod", "Ensure scripts executable"),
            ("constitution", "Constitution setup"),
            ("workflow", "Install bundled workflow"),
        ]:
            tracker.add(key, label)

        if extensions:
            for i, ext_spec in enumerate(extensions):
                tracker.add(
                    f"extension-{i}", f"Install extension: {_escape_markup(ext_spec)}"
                )

        tracker.add("final", "Finalize")

        # Resolve trust for URL-based extensions BEFORE entering the Live
        # display: the confirmation prompt cannot be shown/answered underneath
        # the Rich Live spinner. URL installs are default-deny unless the user
        # confirms interactively or passes --trust-extension-urls.
        extension_url_approvals: dict[str, bool] = {}
        if extensions:
            url_specs = [e for e in extensions if _ext_spec_is_url(e)]
            if url_specs:
                extension_url_approvals = _confirm_extension_url_trust(
                    url_specs,
                    trust_override=trust_extension_urls,
                    allow_prompt=_prompts_allowed(non_interactive),
                )

        # Disable transient mode on Windows: PowerShell 5.1's legacy console
        # hangs when Rich tries to restore cursor state via VT escape sequences.
        _transient = sys.platform != "win32"

        try:
            project_path = prepare_init_root(project_path).resolve()
        except (OSError, FileHelperError, RuntimeError) as exc:
            console.print(f"[red]Error:[/red] Cannot create project root: {_escape_markup(str(exc))}")
            raise typer.Exit(1) from exc

        with Live(
            tracker.render(), console=console, refresh_per_second=8, transient=_transient
        ) as live:
            tracker.attach_refresh(lambda: live.update(tracker.render()))
            try:
                from .integrations.manifest import IntegrationManifest

                tracker.start("integration")
                # Re-init keeps the other installed integrations and their
                # settings; the selected one stores only the options passed here.
                current, _state_error = try_read_integration_json(project_path)
                current = current or {}
                installed_keys = installed_integration_keys(current)
                other_settings = {
                    key: setting
                    for key, setting in _stored_integration_settings(current).items()
                    if key != resolved_integration.key
                }
                if resolved_integration.key not in installed_keys:
                    installed_keys.append(resolved_integration.key)
                manifest = IntegrationManifest(
                    resolved_integration.key,
                    project_path,
                    version=get_speckit_version(),
                )

                integration_parsed_options: dict[str, Any] = {}
                if integration_options:
                    extra = _parse_integration_options(
                        resolved_integration, integration_options
                    )
                    if extra:
                        integration_parsed_options.update(extra)

                from .events import resolve_events
                events_map = resolve_events(
                    resolved_integration.key,
                    resolved_integration.config,
                    project_path,
                    integration_parsed_options or None,
                )
                # Into an existing directory, journal every write up to the
                # manifest and state commit, so a failure restores it instead
                # of leaving files no manifest describes. A new directory is
                # removed on failure instead.
                journal = nullcontext()
                if dir_existed_before and not lifecycle_owns_rollback():
                    from .integrations._helpers import _MANIFEST_READ_ERRORS

                    try:
                        recorded = IntegrationManifest.load(
                            resolved_integration.key, project_path
                        ).files
                    except _MANIFEST_READ_ERRORS:
                        # Unreadable or absent: the journal still covers the
                        # integration's folder and observed writes.
                        recorded = {}
                    journal = builtin_journal(
                        project_path, resolved_integration.key, recorded,
                        lambda: resolved_integration.upgrade_output_folders(
                            project_path, integration_parsed_options or None, integration_options
                        ),
                    )
                with journal:
                    resolved_integration.setup(
                        project_path,
                        manifest,
                        parsed_options=integration_parsed_options or None,
                        script_type=selected_script,
                        raw_options=integration_options,
                        events=events_map,
                    )
                    manifest.save()
                    integration_settings = _with_integration_setting(
                        {"integration_settings": other_settings},
                        resolved_integration.key,
                        resolved_integration,
                        script_type=selected_script,
                        raw_options=integration_options,
                        parsed_options=integration_parsed_options or None,
                        project_root=project_path,
                    )
                    _write_integration_json(
                        project_path,
                        resolved_integration.key,
                        installed_keys,
                        integration_settings,
                    )

                # Re-registration is best effort, so it runs after the commit.
                if force:
                    from .integrations._helpers import (
                        _register_extensions_for_agent,
                        _register_presets_for_agent,
                        _resync_manifest_after_registration,
                    )

                    _register_extensions_for_agent(
                        project_path,
                        resolved_integration.key,
                        force=True,
                        continuing=(
                            "The project was re-initialized, but installed extensions"
                            " may need re-registration."
                        ),
                    )
                    _register_presets_for_agent(
                        project_path,
                        resolved_integration.key,
                        continuing=(
                            "The project was re-initialized, but installed presets"
                            " may need re-registration."
                        ),
                    )

                    # The manifest was saved right before registration, so every
                    # tracked file is unmodified; passing them all keeps recovered
                    # markers on files registration didn't change (#5078).
                    _resync_manifest_after_registration(
                        manifest,
                        resolved_integration.key,
                        unmodified_files=set(manifest.files),
                        continuing="The project was re-initialized, but its manifest hashes may be stale.",
                    )

                tracker.complete(
                    "integration",
                    resolved_integration.config.get("name", resolved_integration.key),
                )

                tracker.start("shared-infra")
                _install_shared_infra_or_exit(
                    project_path,
                    selected_script,
                    tracker=tracker,
                    force=force,
                    invoke_separator=resolved_integration.effective_invoke_separator(
                        integration_parsed_options, project_root=project_path
                    ),
                    invoke_prefix=_invoke_prefix_for_integration(
                        resolved_integration,
                        resolved_integration.key,
                        integration_parsed_options,
                        project_path,
                    ),
                )
                tracker.complete(
                    "shared-infra", f"scripts ({selected_script}) + templates"
                )

                try:
                    bundled_wf = _locate_bundled_workflow("speckit")
                    if bundled_wf:
                        from .workflows.catalog import WorkflowRegistry
                        from .workflows.engine import WorkflowDefinition

                        wf_registry = WorkflowRegistry(project_path)
                        if wf_registry.is_installed("speckit"):
                            tracker.complete("workflow", "already installed")
                        else:
                            import shutil as _shutil

                            dest_wf = (
                                project_path / ".specify" / "workflows" / "speckit"
                            )
                            dest_wf.mkdir(parents=True, exist_ok=True)
                            from .integrations._file_changes import after_file_change, before_file_change

                            before_file_change(dest_wf / "workflow.yml")
                            _shutil.copy2(
                                bundled_wf / "workflow.yml",
                                dest_wf / "workflow.yml",
                            )
                            after_file_change(dest_wf / "workflow.yml")
                            definition = WorkflowDefinition.from_yaml(
                                dest_wf / "workflow.yml"
                            )
                            wf_registry.add(
                                "speckit",
                                {
                                    "name": definition.name,
                                    "version": definition.version,
                                    "description": definition.description,
                                    "source": "bundled",
                                },
                            )
                            tracker.complete("workflow", "speckit installed")
                    else:
                        tracker.skip("workflow", "bundled workflow not found")
                except Exception as wf_err:
                    sanitized_wf = str(wf_err).replace("\n", " ").strip()
                    tracker.error("workflow", f"install failed: {sanitized_wf[:120]}")

                init_opts = {
                    **previous_init_options,
                    "ai": selected_ai,
                    "integration": resolved_integration.key,
                    "here": here,
                    "script": selected_script,
                    "feature_numbering": previous_init_options.get("feature_numbering", "sequential"),
                    "speckit_version": get_speckit_version(),
                    "allow_symlinks": allow_symlinks,
                }
                if resolved_integration.is_skills_mode(
                    integration_parsed_options or None, project_root=project_path
                ):
                    init_opts["ai_skills"] = True
                else:
                    init_opts.pop("ai_skills", None)
                save_init_options(project_path, init_opts)

                ensure_executable_scripts(project_path, tracker=tracker)

                if preset:
                    try:
                        from .presets import PresetCatalog, PresetError, PresetManager

                        preset_manager = PresetManager(project_path)
                        speckit_ver = get_speckit_version()

                        local_path = Path(preset).resolve()
                        if local_path.is_dir() and (local_path / "preset.yml").exists():
                            preset_manager.install_from_directory(
                                local_path, speckit_ver
                            )
                        else:
                            bundled_path = _locate_bundled_preset(preset)
                            if bundled_path:
                                preset_manager.install_from_directory(
                                    bundled_path, speckit_ver
                                )
                            else:
                                preset_catalog = PresetCatalog(project_path)
                                pack_info = preset_catalog.get_pack_info(preset)
                                if not pack_info:
                                    console.print(
                                        f"[yellow]Warning:[/yellow] Preset '{preset}' not found in catalog. Skipping."
                                    )
                                elif pack_info.get("bundled") and not pack_info.get(
                                    "download_url"
                                ):
                                    from .extensions import REINSTALL_COMMAND

                                    console.print(
                                        f"[yellow]Warning:[/yellow] Preset '{preset}' is bundled with spec-kit "
                                        f"but could not be found in the installed package."
                                    )
                                    console.print(
                                        "This usually means the spec-kit installation is incomplete or corrupted."
                                    )
                                    console.print(
                                        f"Try reinstalling: {REINSTALL_COMMAND}"
                                    )
                                else:
                                    zip_path = None
                                    try:
                                        zip_path = preset_catalog.download_pack(preset)
                                        preset_manager.install_from_zip(
                                            zip_path,
                                            speckit_ver,
                                            catalog_name=pack_info.get("_catalog_name"),
                                        )
                                    except PresetError as preset_err:
                                        if lifecycle_owns_rollback():
                                            raise
                                        _print_cli_warning(
                                            "install",
                                            "preset",
                                            preset,
                                            preset_err,
                                            continuing="Continuing without the optional preset.",
                                        )
                                    finally:
                                        if zip_path is not None:
                                            try:
                                                zip_path.unlink(missing_ok=True)
                                            except OSError:
                                                pass
                    except Exception as preset_err:
                        if lifecycle_owns_rollback():
                            raise
                        _print_cli_warning(
                            "install",
                            "preset",
                            preset,
                            preset_err,
                            continuing="Continuing without the optional preset.",
                        )

                # Install extensions specified via --extension
                if extensions:
                    from .extensions._commands import _refresh_events_and_warn

                    speckit_ver = get_speckit_version()
                    any_extension_installed = False
                    for i, ext_spec in enumerate(extensions):
                        tracker.start(f"extension-{i}")
                        # Skip URL extensions the user did not confirm as trusted
                        # (default-deny; resolved before the Live display).
                        if _ext_spec_is_url(ext_spec) and not extension_url_approvals.get(
                            ext_spec, False
                        ):
                            tracker.error(
                                f"extension-{i}",
                                "skipped: untrusted URL not confirmed "
                                "(use --trust-extension-urls)",
                            )
                            continue
                        try:
                            status_msg = _install_extension_during_init(
                                project_path, ext_spec, speckit_ver
                            )
                            tracker.complete(f"extension-{i}", status_msg)
                            any_extension_installed = True
                        except Exception as ext_err:
                            if lifecycle_owns_rollback():
                                raise
                            sanitized_ext = str(ext_err).replace("\n", " ").strip()
                            tracker.error(
                                f"extension-{i}",
                                f"failed: {_escape_markup(sanitized_ext[:120])}",
                            )

                    # Refresh native event configuration once after the batch so
                    # that an extension declaring ``events:`` has its hooks
                    # activated, mirroring the ``extension add`` path.
                    if any_extension_installed:
                        _refresh_events_and_warn(project_path)

                # Seed the constitution AFTER preset installation so that a
                # preset-provided constitution-template (resolved via the
                # priority stack) wins over the core template.
                ensure_constitution_from_template(project_path, tracker=tracker)

                tracker.complete("final", "project ready")
            except (typer.Exit, SystemExit) as exc:
                # A failing step that already reported its own error exits
                # here (e.g. a shared-infrastructure OSError becomes
                # typer.Exit(1)); remove a directory this run created, as the
                # generic failure path below does.
                exit_code = getattr(exc, "exit_code", getattr(exc, "code", 1))
                if (
                    exit_code not in (0, None)
                    and not here and not dir_existed_before
                    and initial_directory_state(project_path) is None
                    and not lifecycle_owns_rollback()
                ):
                    # Deny-mode, handle-based removal beneath the trusted
                    # parent; best effort, so the step's own error stands
                    # (an already-missing target raises FileNotFoundError).
                    try:
                        with FileHelper(project_path.parent) as files:
                            files.delete(project_path.name, recursive=True)
                    except (OSError, FileHelperError):
                        pass
                raise
            except Exception as e:
                tracker.error("final", str(e))
                console.print(
                    Panel(
                        f"Initialization failed: {e}",
                        title="Failure",
                        border_style="red",
                    )
                )
                if debug:
                    _env_pairs = [
                        ("Python", sys.version.split()[0]),
                        ("Platform", sys.platform),
                        ("CWD", str(Path.cwd())),
                    ]
                    _label_width = max(len(k) for k, _ in _env_pairs)
                    env_lines = [
                        f"{k.ljust(_label_width)} → [bright_black]{v}[/bright_black]"
                        for k, v in _env_pairs
                    ]
                    console.print(
                        Panel(
                            "\n".join(env_lines),
                            title="Debug Environment",
                            border_style="magenta",
                        )
                    )
                if (
                    not here and project_path.exists() and not dir_existed_before
                    and initial_directory_state(project_path) is None
                ):
                    shutil.rmtree(project_path)
                raise typer.Exit(1)
            finally:
                pass

        if _transient:
            console.print(tracker.render())
        lifecycle_success("\n[bold green]Project ready.[/bold green]")

        show_powershell_support_notice()

        agent_config = AGENT_CONFIG.get(selected_ai)
        if agent_config:
            agent_folder = agent_config["folder"] or integration_parsed_options.get(
                "commands_dir"
            )
            if agent_folder:
                security_notice = Panel(
                    f"Some agents may store credentials, auth tokens, or other identifying and private artifacts in the agent folder within your project.\n"
                    f"Consider adding [cyan]{_escape_markup(str(agent_folder))}[/cyan] (or parts of it) to [cyan].gitignore[/cyan] to prevent accidental credential leakage.",
                    title="[yellow]Agent Folder Security[/yellow]",
                    border_style="yellow",
                    padding=(1, 2),
                )
                console.print()
                console.print(security_notice)

        steps_lines = []
        if not here:
            steps_lines.append(
                f"1. Go to the project folder: [cyan]cd {_escape_markup(_shell_quote_arg(str(project_name)))}[/cyan]"
            )
            step_num = 2
        else:
            steps_lines.append("1. You're already in the project directory!")
            step_num = 2

        if not resolved_integration.list_command_templates():
            steps_lines.append(
                f"{step_num}. Choose an integration: [cyan]specify integration list[/cyan]"
            )
            steps_lines.append(
                f"{step_num + 1}. Switch this project to it: [cyan]specify integration switch <key>[/cyan]"
            )
            console.print()
            console.print(
                Panel(
                    "\n".join(steps_lines),
                    title="Next Steps",
                    border_style="cyan",
                    padding=(1, 2),
                )
            )
            return

        _is_skills_integration = resolved_integration.is_skills_mode(
            integration_parsed_options or None, project_root=project_path
        )

        codex_skill_mode = selected_ai == "codex" and _is_skills_integration
        zcode_skill_mode = selected_ai == "zcode" and _is_skills_integration
        claude_skill_mode = selected_ai == "claude" and _is_skills_integration
        kimi_skill_mode = selected_ai == "kimi"
        mcode_skill_mode = selected_ai == "mcode" and _is_skills_integration
        agy_skill_mode = selected_ai == "agy" and _is_skills_integration
        trae_skill_mode = selected_ai == "trae"
        cursor_agent_skill_mode = (
            selected_ai == "cursor-agent" and _is_skills_integration
        )
        copilot_skill_mode = selected_ai == "copilot" and _is_skills_integration
        devin_skill_mode = selected_ai == "devin"
        zed_skill_mode = selected_ai == "zed" and _is_skills_integration
        muse_skill_mode = selected_ai == "muse" and _is_skills_integration
        grok_skill_mode = selected_ai == "grok" and _is_skills_integration
        dsh_skill_mode = selected_ai == "dsh" and _is_skills_integration
        bob_skill_mode = selected_ai == "bob" and _is_skills_integration
        native_skill_mode = (
            codex_skill_mode
            or zcode_skill_mode
            or claude_skill_mode
            or kimi_skill_mode
            or mcode_skill_mode
            or agy_skill_mode
            or trae_skill_mode
            or cursor_agent_skill_mode
            or copilot_skill_mode
            or devin_skill_mode
            or zed_skill_mode
            or muse_skill_mode
            or grok_skill_mode
            or dsh_skill_mode
            or bob_skill_mode
        )

        if codex_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Codex in this project directory; spec-kit skills were installed to [cyan].agents/skills[/cyan]"
            )
            step_num += 1
        if zcode_skill_mode:
            steps_lines.append(
                f"{step_num}. Start ZCode in this project directory; spec-kit skills were installed to [cyan].zcode/skills[/cyan]"
            )
            step_num += 1
        if claude_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Claude in this project directory; spec-kit skills were installed to [cyan].claude/skills[/cyan]"
            )
            step_num += 1
        if cursor_agent_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Cursor Agent in this project directory; spec-kit skills were installed to [cyan].cursor/skills[/cyan]"
            )
            step_num += 1
        if devin_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Devin in this project directory; spec-kit skills were installed to [cyan].devin/skills[/cyan]"
            )
            step_num += 1
        if zed_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Zed in this project directory; spec-kit skills were installed to [cyan].agents/skills[/cyan]"
            )
            step_num += 1
        if muse_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Muse Code in this project directory; spec-kit skills were installed to [cyan].agents/skills[/cyan]"
            )
            step_num += 1
        if grok_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Grok Build in this project directory; spec-kit skills were installed to [cyan].grok/skills[/cyan]"
            )
            step_num += 1
        if dsh_skill_mode:
            steps_lines.append(
                f"{step_num}. Start DSH ([cyan]dsh web[/cyan]) in this project directory; spec-kit skills were installed to [cyan].dsh/skills[/cyan]"
            )
            step_num += 1
        if bob_skill_mode:
            steps_lines.append(
                f"{step_num}. Start Bob in this project directory; spec-kit skills were installed to [cyan].bob/skills[/cyan]"
            )
            step_num += 1
        if mcode_skill_mode:
            steps_lines.append(
                f"{step_num}. Start MiniMax Code in this project directory; spec-kit skills were installed to [cyan].minimax/skills[/cyan]"
            )
            step_num += 1
        usage_label = "skills" if native_skill_mode else "slash commands"

        invoke_prefix = _invoke_prefix_for_integration(
            resolved_integration,
            resolved_integration.key,
            integration_parsed_options or None,
            project_path,
        )
        invoke_separator = resolved_integration.effective_invoke_separator(
            integration_parsed_options or None, project_root=project_path
        )

        def _display_cmd(name: str) -> str:
            return f"{invoke_prefix}speckit{invoke_separator}{name}"

        steps_lines.append(
            f"{step_num}. Start using {usage_label} with your coding agent:"
        )

        steps_lines.append(
            f"   {step_num}.1 [cyan]{_display_cmd('constitution')}[/] - Establish project principles"
        )
        steps_lines.append(
            f"   {step_num}.2 [cyan]{_display_cmd('specify')}[/] - Create baseline specification"
        )
        steps_lines.append(
            f"   {step_num}.3 [cyan]{_display_cmd('plan')}[/] - Create implementation plan"
        )
        steps_lines.append(
            f"   {step_num}.4 [cyan]{_display_cmd('tasks')}[/] - Generate actionable tasks"
        )
        steps_lines.append(
            f"   {step_num}.5 [cyan]{_display_cmd('implement')}[/] - Execute implementation"
        )
        steps_lines.append(
            f"   {step_num}.6 [cyan]{_display_cmd('converge')}[/] - Assess the codebase and append remaining work as tasks"
        )

        steps_panel = Panel(
            "\n".join(steps_lines),
            title="Next Steps",
            border_style="cyan",
            padding=(1, 2),
        )
        console.print()
        console.print(steps_panel)

        enhancement_intro = (
            "Optional skills that you can use for your specs [bright_black](improve quality & confidence)[/bright_black]"
            if native_skill_mode
            else "Optional commands that you can use for your specs [bright_black](improve quality & confidence)[/bright_black]"
        )
        enhancement_lines = [
            enhancement_intro,
            "",
            f"○ [cyan]{_display_cmd('clarify')}[/] [bright_black](optional)[/bright_black] - Ask structured questions to de-risk ambiguous areas before planning (run before [cyan]{_display_cmd('plan')}[/] if used)",
            f"○ [cyan]{_display_cmd('analyze')}[/] [bright_black](optional)[/bright_black] - Cross-artifact consistency & alignment report (after [cyan]{_display_cmd('tasks')}[/], before [cyan]{_display_cmd('implement')}[/])",
            f"○ [cyan]{_display_cmd('checklist')}[/] [bright_black](optional)[/bright_black] - Generate quality checklists to validate requirements completeness, clarity, and consistency (after [cyan]{_display_cmd('plan')}[/])",
        ]
        enhancements_title = (
            "Enhancement Skills" if native_skill_mode else "Enhancement Commands"
        )
        enhancements_panel = Panel(
            "\n".join(enhancement_lines),
            title=enhancements_title,
            border_style="cyan",
            padding=(1, 2),
        )
        console.print()
        console.print(enhancements_panel)


===== ARQUIVO: src/specify_cli/command_mcp.py =====
"""CLI adapter for the experimental ``specify mcp`` stdio server."""

from __future__ import annotations

import typer


def mcp() -> None:
    """Run the experimental MCP server over stdio."""
    from .mcp_server import run_stdio_server

    run_stdio_server()


def register(app: typer.Typer) -> None:
    """Register ``specify mcp`` on the root application."""
    app.command()(mcp)


===== ARQUIVO: src/specify_cli/command_version.py =====
"""CLI adapter for ``specify version``."""

from __future__ import annotations

import json

import typer
from rich.panel import Panel
from rich.table import Table

from . import _operation_version
from ._console import console, show_banner
from ._operation_version import (
    VersionResult,
    _feature_capabilities,
    _openssl_version,
    collect_version_result,
)

platform = _operation_version.platform

_INTERNAL_ERROR_MESSAGE = "Unable to collect version information."


def _json_result(cli_version: str) -> dict[str, object]:
    """Collect the complete machine-readable version result."""
    result = collect_version_result(
        cli_version_getter=lambda: cli_version,
        openssl_version_getter=_openssl_version,
        feature_capabilities_getter=_feature_capabilities,
    )
    return _result_payload(result)


def _result_payload(result: VersionResult) -> dict[str, object]:
    """Map a complete operation result to the established CLI JSON shape."""
    if result.runtime is None or result.system is None:
        raise ValueError("Complete version information is required.")

    return {
        "cli_version": result.cli_version,
        "runtime": {
            "python": result.runtime.python,
            "openssl": result.runtime.openssl,
        },
        "system": {
            "platform": result.system.platform,
            "architecture": result.system.architecture,
            "os_version": result.system.os_version,
        },
        "features": result.features,
    }


def _serialize_json(payload: dict[str, object]) -> str:
    """Serialize one JSON envelope without terminal formatting."""
    return json.dumps(payload, indent=2)


def version(
    features: bool = typer.Option(
        False,
        "--features",
        help="Show local CLI feature capabilities.",
    ),
    json_output: bool = typer.Option(
        False,
        "--json",
        help="Emit complete version information as JSON.",
    ),
) -> None:
    """Display version and system information."""
    from . import get_speckit_version

    if json_output:
        try:
            result = collect_version_result(
                cli_version_getter=get_speckit_version,
                openssl_version_getter=_openssl_version,
                feature_capabilities_getter=_feature_capabilities,
            )
            payload = _result_payload(result)
            rendered = _serialize_json(payload)
        except Exception:  # noqa: BLE001
            # JSON mode must normalize every unexpected command failure.
            failure = {
                "error": {
                    "code": "internal_error",
                    "message": _INTERNAL_ERROR_MESSAGE,
                    "details": {},
                }
            }
            typer.echo(_serialize_json(failure), err=True)
            raise typer.Exit(1)

        typer.echo(rendered)
        return

    if features:
        result = collect_version_result(
            include_environment=False,
            cli_version_getter=get_speckit_version,
            feature_capabilities_getter=_feature_capabilities,
        )
        console.print(f"Spec Kit CLI: {result.cli_version}")
        console.print()
        console.print("Features:")
        for key, enabled in result.features.items():
            label = key.replace("_", " ")
            console.print(f"- {label}: {'yes' if enabled else 'no'}")
        return

    result = collect_version_result(
        cli_version_getter=get_speckit_version,
        openssl_version_getter=_openssl_version,
        feature_capabilities_getter=_feature_capabilities,
    )
    if result.runtime is None or result.system is None:
        raise RuntimeError("Complete version information is required.")

    show_banner()

    info_table = Table(show_header=False, box=None, padding=(0, 2))
    info_table.add_column("Key", style="cyan", justify="right")
    info_table.add_column("Value", style="white")

    info_table.add_row("CLI Version", result.cli_version)
    info_table.add_row("", "")
    info_table.add_row("Python", result.runtime.python)
    info_table.add_row("Platform", result.system.platform)
    info_table.add_row("Architecture", result.system.architecture)
    info_table.add_row("OS Version", result.system.os_version)
    # The OpenSSL runtime the interpreter actually loaded. HTTPS failure
    # reports (#4433) hinge on which OpenSSL is in play, and on Windows it is
    # not obvious from the outside, so surface it here. An interpreter built
    # without the ssl extension skips the row rather than failing the command.
    openssl_version = result.runtime.openssl
    if openssl_version:
        info_table.add_row("OpenSSL", openssl_version)

    panel = Panel(
        info_table,
        title="[bold cyan]Specify CLI Information[/bold cyan]",
        border_style="cyan",
        padding=(1, 2),
    )

    console.print(panel)
    console.print()


def register(app: typer.Typer) -> None:
    """Register ``specify version`` on the root application."""
    app.command()(version)


===== ARQUIVO: src/specify_cli/file_helper.py =====
"""Scoped filesystem operations; see design/file-helper.md for the contract."""

import codecs
import errno
import os
import secrets
import stat
import sys
import tempfile
from collections import OrderedDict
from collections.abc import Callable, Iterator
from contextlib import ExitStack, contextmanager
from copy import copy
from dataclasses import dataclass, field
from pathlib import Path, PurePath, PureWindowsPath
from typing import TypeVar
from weakref import finalize

from specify_cli._file_handles import (
    _WindowsFileIdentity, _windows_delete, _windows_directory_names, _windows_entry,
    _windows_file_id, _windows_handle, _windows_mode, _windows_overwrite_fd,
    _windows_readlink, _windows_stat, rename_noreplace, windows_read_fd,
)


_PathType = TypeVar("_PathType", bound=PurePath)
_DELETE_DIR_FD_SUPPORTED = (
    {os.open, os.stat, os.readlink, os.unlink, os.rmdir} <= os.supports_dir_fd
    and os.stat in os.supports_follow_symlinks
    and os.scandir in os.supports_fd
)
_DELETE_DIRECTORY_CACHE_SIZE = 8
# Wrapping os.open must not change the underlying platform capability.
_POSIX_OPEN = os.open


def _full_fsync(fd: int) -> None:
    """Flush to stable storage; macOS ``fsync`` alone leaves data in the drive cache."""
    os.fsync(fd)
    if sys.platform == "darwin":
        import fcntl

        try:
            fcntl.fcntl(fd, fcntl.F_FULLFSYNC)
        except OSError as error:
            # Not every filesystem supports it, and fsync has already run.
            if error.errno not in (errno.ENOTSUP, errno.EOPNOTSUPP, errno.EINVAL, errno.ENOTTY):
                raise


def _write_all(fd: int, content: bytes) -> None:
    view = memoryview(content)
    while view:
        count = os.write(fd, view)
        if count == 0:
            raise OSError(errno.EIO, "Write made no progress")
        view = view[count:]


def _strip_extended_length_prefix(path: _PathType) -> _PathType:
    """Normalize Windows extended drive/UNC spellings for comparison only."""
    raw = str(path)
    if raw.lower().startswith("\\\\?\\unc\\"):
        return type(path)("\\\\" + raw[len("\\\\?\\UNC\\"):])
    if raw.startswith("\\\\?\\"):
        return type(path)(raw[len("\\\\?\\"):])
    return path


def _windows_extended_path(path: _PathType) -> _PathType:
    raw = str(path)
    if raw.startswith("\\\\?\\"):
        return path
    if raw.startswith("\\\\"):
        return type(path)("\\\\?\\UNC\\" + raw[2:])
    return type(path)("\\\\?\\" + raw)


class FileHelperError(ValueError):
    """An operation violates the scoped filesystem contract."""


class SymlinkDeniedError(FileHelperError):
    """An accessed symlink requires explicit traversal permission."""


class PathEscapeError(FileHelperError):
    """An accessed path is outside the established root."""


class UnsupportedPathError(FileHelperError):
    """An accessed object cannot be used by the requested operation."""


class _SpecialFileError(UnsupportedPathError):
    """An entry is neither a directory, regular file, nor symlink."""


@dataclass(frozen=True)
class _WindowsDirectory:
    path: Path
    handle: int


@dataclass
class _WalkDirectories:
    root: Path
    root_handle: int | _WindowsDirectory
    flags: int
    resources: ExitStack
    opened: dict[Path, _WindowsDirectory] = field(default_factory=dict)
    current: tuple[Path, int] | None = field(default=None, init=False)

    def __post_init__(self) -> None:
        if isinstance(self.root_handle, int):
            self.resources.callback(self._release_current)

    def _release_current(self) -> None:
        current, self.current = self.current, None
        if current is not None:
            os.close(current[1])

    def _posix_directory(self, path: Path, root_fd: int) -> int:
        current_path, parent = self.current or (self.root, root_fd)
        if path == current_path:
            return parent
        if path.parent != current_path:
            # Re-anchor jumps, including "..", rather than following a moved
            # directory's physical parent outside the retained root.
            self._release_current()
            current_path, parent = self.root, root_fd
        for part in path.relative_to(current_path).parts:
            child = os.open(part, self.flags, dir_fd=parent)
            previous = self.current
            current_path = current_path / part
            self.current = (current_path, child)
            if previous is not None:
                os.close(previous[1])
            parent = child
        return parent

    def directory(self, path: Path) -> int | _WindowsDirectory:
        path.relative_to(self.root)
        if isinstance(self.root_handle, int):
            return self._posix_directory(path, self.root_handle)
        if path == self.root:
            return self.root_handle
        if path not in self.opened:
            parent = self.directory(path.parent)
            if not isinstance(parent, _WindowsDirectory):
                raise FileHelperError("Expected a native Windows directory")
            try:
                handle = self.resources.enter_context(_windows_handle(
                    Path(path.name), directory=True, parent=parent.handle
                ))
            except OSError as exc:
                if exc.errno == errno.EINVAL and getattr(exc, "winerror", None) is None:
                    raise NotADirectoryError(
                        errno.ENOTDIR, "Expected a directory", str(path)
                    ) from exc
                raise
            self.opened[path] = _WindowsDirectory(path, handle)
        return self.opened[path]


@dataclass(frozen=True)
class _DeletionEntry:
    path: Path
    directory: bool
    children: tuple["_DeletionEntry", ...] = ()


@dataclass
class _DeletionDirectories:
    root: Path
    root_fd: int
    flags: int
    resources: ExitStack
    opened: OrderedDict[Path, int] = field(default_factory=OrderedDict)

    def __post_init__(self) -> None:
        self.resources.callback(self.close)

    def close(self) -> None:
        while self.opened:
            _, fd = self.opened.popitem()
            os.close(fd)

    def discard(self, path: Path) -> None:
        fd = self.opened.pop(path, None)
        if fd is not None:
            os.close(fd)

    def directory(self, path: Path) -> int:
        path.relative_to(self.root)
        ancestor = path
        suffix = []
        while ancestor != self.root and ancestor not in self.opened:
            suffix.append(ancestor.name)
            ancestor = ancestor.parent
        parent = self.root_fd if ancestor == self.root else self.opened[ancestor]
        if ancestor in self.opened:
            self.opened.move_to_end(ancestor)
        for name in reversed(suffix):
            child = os.open(name, self.flags, dir_fd=parent)
            ancestor = ancestor / name
            self.opened[ancestor] = child
            if len(self.opened) > _DELETE_DIRECTORY_CACHE_SIZE:
                _, oldest = self.opened.popitem(last=False)
                os.close(oldest)
            parent = child
        return parent


@dataclass(frozen=True)
class FileHelper:
    """Own operations beneath one trusted root with an immutable link policy.

    Relative operation paths are relative to ``root``, not the process cwd.
    The root itself is a trusted alias boundary, resolved once on construction.
    """

    root: Path
    allow_symlinks: bool = False
    _canonical_root: Path = field(init=False, repr=False)
    _root_stat: os.stat_result = field(init=False, repr=False, compare=False)
    _root_anchor: int | Path | None = field(init=False, repr=False, compare=False)
    _root_anchor_error: OSError | None = field(init=False, repr=False, compare=False)
    _windows_root_id: _WindowsFileIdentity | None = field(init=False, repr=False, compare=False)
    _windows_root_handle: int | None = field(init=False, repr=False, compare=False)
    _root_cleanup: finalize = field(init=False, repr=False, compare=False)

    def __post_init__(self) -> None:
        root = Path(self.root).absolute()
        canonical = root.resolve(strict=True)
        root_stat = canonical.stat()
        if not stat.S_ISDIR(root_stat.st_mode):
            raise NotADirectoryError(root)
        object.__setattr__(self, "root", root)
        object.__setattr__(self, "_canonical_root", canonical)
        object.__setattr__(self, "_root_stat", root_stat)
        with ExitStack() as resources:
            anchor: int | Path | None = None
            anchor_error: OSError | None = None
            windows_root_id: _WindowsFileIdentity | None = None
            windows_root_handle: int | None = None
            if os.name == "nt":
                with ExitStack() as reference:
                    try:
                        handle = reference.enter_context(
                            _windows_handle(canonical, directory=True, pin=False)
                        )
                        self._check_deletion_root(_windows_stat(handle))
                        windows_root_id = _windows_file_id(handle)
                    except OSError as exc:
                        # Other operations do not require deletion's handle capability.
                        exc.__traceback__ = None
                        anchor_error = exc
                    else:
                        self._check_deletion_root(canonical.stat())
                        resources.enter_context(reference.pop_all())
                        anchor = canonical
                        windows_root_handle = handle
            elif (
                _DELETE_DIR_FD_SUPPORTED
                and getattr(os, "O_NOFOLLOW", 0)
                and getattr(os, "O_DIRECTORY", 0)
            ):
                anchor = os.open(canonical, self._directory_flags())
                resources.callback(os.close, anchor)
                self._check_deletion_root(os.fstat(anchor))
            object.__setattr__(self, "_root_anchor", anchor)
            object.__setattr__(self, "_root_anchor_error", anchor_error)
            object.__setattr__(self, "_windows_root_id", windows_root_id)
            object.__setattr__(self, "_windows_root_handle", windows_root_handle)
            object.__setattr__(self, "_root_cleanup", finalize(self, resources.pop_all().close))

    def close(self) -> None:
        """Release retained root handles; closing more than once is harmless."""
        self._root_cleanup()

    def _require_open(self) -> None:
        if not self._root_cleanup.alive:
            raise FileHelperError("FileHelper is closed")

    def __enter__(self) -> "FileHelper":
        self._require_open()
        return self

    def __exit__(self, *args: object) -> None:
        self.close()

    def _parts(self, path: PurePath) -> tuple[str, ...]:
        original = path
        if isinstance(path, PureWindowsPath):
            path = _strip_extended_length_prefix(path)
        if not path.is_absolute():
            if original.anchor or path.anchor:
                raise PathEscapeError(f"Rooted-relative, drive-relative, or device path is not permitted: {original}")
            return path.parts
        for root in (self.root, self._canonical_root):
            if isinstance(root, PureWindowsPath):
                root = _strip_extended_length_prefix(root)
            try:
                return path.relative_to(root).parts
            except ValueError:
                continue
        raise PathEscapeError(f"Path is outside root {self.root}: {original}")

    @staticmethod
    def _entry_mode(path: Path, *, dir_fd: int | None = None) -> int:
        entry = (
            path.lstat() if dir_fd is None
            else os.stat(path.name, dir_fd=dir_fd, follow_symlinks=False)
        )
        if (
            getattr(entry, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
            and not stat.S_ISLNK(entry.st_mode)
        ):
            raise UnsupportedPathError(
                f"Unsupported Windows reparse point (including directory junctions): {path}"
            )
        return entry.st_mode

    def _walk(
        self,
        parts: tuple[str, ...],
        *,
        allow_missing: bool = False,
        follow_leaf: bool = True,
        links: tuple[Path, ...] = (),
        directories: _WalkDirectories | None = None,
    ) -> Path:
        current = self._canonical_root
        for index, part in enumerate(parts):
            directory = directories.directory(current) if directories is not None else None
            directory_fd = directory if isinstance(directory, int) else None
            if directories is None and not current.is_dir():
                if not (allow_missing and not current.exists()):
                    raise NotADirectoryError(current)
            if part == "..":
                if current == self._canonical_root:
                    raise PathEscapeError(f"Symlink target escapes root {self.root}")
                current = current.parent
                continue
            candidate = current / part
            try:
                mode = self._deletion_entry_mode(candidate, parent=directory) if (
                    isinstance(directory, _WindowsDirectory)
                ) else self._entry_mode(candidate, dir_fd=directory_fd)
            except FileNotFoundError:
                if not allow_missing:
                    raise
                current = candidate
                continue
            if stat.S_ISLNK(mode):
                if not self.allow_symlinks:
                    raise SymlinkDeniedError(
                        f"Refusing symlink {candidate}; explicitly allow symlinks "
                        "on this FileHelper to use supported contained targets"
                    )
                if not follow_leaf and index == len(parts) - 1:
                    return candidate
                if candidate in links or len(links) >= 40:
                    raise UnsupportedPathError(f"Symlink cycle or excessive chain: {candidate}")
                if isinstance(directory, _WindowsDirectory):
                    with _windows_entry(directory.handle, part) as handle:
                        target = Path(_windows_readlink(handle))
                elif directory_fd is None:
                    target = Path(os.readlink(candidate))
                else:
                    target = Path(os.readlink(part, dir_fd=directory_fd))
                target_parts = self._parts(target)
                if not target.is_absolute():
                    target_parts = current.relative_to(self._canonical_root).parts + target_parts
                # Resolve the link target strictly, even when creating a new child.
                current = self._walk(
                    target_parts, links=links + (candidate,), directories=directories
                )
            elif stat.S_ISDIR(mode) or stat.S_ISREG(mode):
                current = candidate
            else:
                raise _SpecialFileError(f"Unsupported filesystem object: {candidate}")
        return current

    def _path(
        self, path: Path | str, *, allow_missing: bool = False, follow_leaf: bool = True,
        root_handle: int | _WindowsDirectory | None = None,
    ) -> Path:
        self._require_open()
        original = Path(path)
        parts = self._parts(original)
        if ".." in parts:
            raise PathEscapeError(f"Parent traversal is not an operation path: {original}")
        with ExitStack() as resources:
            directories = (
                _WalkDirectories(
                    self._canonical_root, root_handle,
                    0 if isinstance(root_handle, _WindowsDirectory) else self._directory_flags(), resources,
                )
                if root_handle is not None else None
            )
            return self._walk(
                parts, allow_missing=allow_missing, follow_leaf=follow_leaf, directories=directories
            )

    @staticmethod
    def _require_file(path: Path) -> None:
        if not stat.S_ISREG(path.stat().st_mode):
            raise UnsupportedPathError(f"Expected a regular file: {path}")

    @staticmethod
    def _require_directory(path: Path) -> None:
        if not stat.S_ISDIR(path.stat().st_mode):
            raise NotADirectoryError(path)

    def _windows_parent(self, stack: ExitStack, directory: Path) -> int:
        """Pin each resolved directory from the root using parent-relative handles."""
        parent = stack.enter_context(_windows_handle(
            self._canonical_root, directory=True, traverse=True,
        ))
        for part in directory.relative_to(self._canonical_root).parts:
            parent = stack.enter_context(_windows_handle(
                Path(part), directory=True, parent=parent, traverse=True,
            ))
        return parent

    def stat(self, path: Path | str) -> os.stat_result:
        """Return the metadata of an existing entry, resolving only allowed links.

        The leaf is queried relative to its parent directory once that directory
        is opened through the anchored hierarchy (``dir_fd`` on POSIX, parent
        handle on Windows), so a parent swapped after that open cannot redirect
        the lookup.
        """
        destination = self._path(path)
        if destination == self._canonical_root:
            return os.stat(destination, follow_symlinks=False)
        if os.name == "nt":
            with ExitStack() as stack:
                parent = self._windows_parent(stack, destination.parent)
                with _windows_entry(parent, destination.name) as handle:
                    self._windows_entry_mode(handle, destination)
                    return _windows_stat(handle)
        unsupported = "Anchored stat is unsupported on this platform"
        if os.stat not in os.supports_dir_fd or os.stat not in os.supports_follow_symlinks:
            raise OSError(errno.ENOTSUP, unsupported)
        with self._posix_directory(destination.parent, unsupported_message=unsupported) as directory:
            return os.stat(destination.name, dir_fd=directory, follow_symlinks=False)

    def directory_exists(self, path: Path | str) -> bool:
        """Return False for absence only; reject wrong types and forbidden paths."""
        try:
            directory = self._path(path)
        except FileNotFoundError:
            return False
        except _SpecialFileError as exc:
            raise NotADirectoryError(str(exc)) from exc
        self._require_directory(directory)
        return True

    def mkdir(
        self, path: Path | str, *, parents: bool = False, exist_ok: bool = False
    ) -> None:
        """Create a directory, preflighting the entire requested hierarchy."""
        destination = self._path(path, allow_missing=True)
        destination.mkdir(parents=parents, exist_ok=exist_ok)

    def iterdir(
        self, path: Path | str, *, select: Callable[[str], bool] | None = None,
    ) -> tuple[Path, ...]:
        """Enumerate immediate entries, validating only names selected by the caller."""
        requested = Path(path)
        destination = self._path(requested)
        self._require_directory(destination)
        returned_parent = requested if requested.is_absolute() else self.root / requested
        entries = []
        with os.scandir(destination) as iterator:
            names = sorted(entry.name for entry in iterator)
        for name in names:
            if select is not None and not select(name):
                continue
            candidate = destination / name
            mode = self._entry_mode(candidate)
            if stat.S_ISLNK(mode):
                if not self.allow_symlinks:
                    raise SymlinkDeniedError(f"Refusing to enumerate symlink: {candidate}")
                self._path(candidate)
            elif not (stat.S_ISDIR(mode) or stat.S_ISREG(mode)):
                raise UnsupportedPathError(f"Unsupported filesystem object: {candidate}")
            entries.append(returned_parent / name)
        return tuple(entries)

    def move_noreplace(self, source: Path | str, destination: Path | str) -> None:
        """Atomically move a staged file or directory without clobbering a destination."""
        source_path = self._path(source, follow_leaf=False)
        source_mode = self._entry_mode(source_path)
        if not (stat.S_ISREG(source_mode) or stat.S_ISDIR(source_mode)):
            raise UnsupportedPathError(
                f"Unsupported filesystem object: {source_path}"
            )

        destination_path = self._path(
            destination, allow_missing=True, follow_leaf=False
        )
        try:
            self._entry_mode(destination_path)
        except FileNotFoundError:
            pass
        else:
            raise FileExistsError(
                errno.EEXIST, os.strerror(errno.EEXIST), str(destination_path)
            )
        rename_noreplace(source_path, destination_path)

    @contextmanager
    def temporary_directory(
        self, parent: Path | str, *, prefix: str = "speckit-"
    ) -> Iterator[Path]:
        """Create and clean up a staging directory beneath an existing in-root parent."""
        if any(character in prefix for character in "/\\:\0"):
            raise PathEscapeError(f"Temporary directory prefix must be a name prefix: {prefix!r}")
        requested = Path(parent)
        parent_path = self._path(requested)
        self._require_directory(parent_path)
        staging = Path(tempfile.mkdtemp(prefix=prefix, dir=parent_path))
        returned_parent = requested if requested.is_absolute() else self.root / requested

        def cleanup() -> None:
            try:
                self._entry_mode(staging)
            except FileNotFoundError:
                return
            self.delete(staging, recursive=True)

        try:
            yield returned_parent / staging.name
        except BaseException as body_error:
            try:
                cleanup()
            except BaseException as cleanup_error:
                body_error.add_note(f"Could not clean up staging directory {staging}: {cleanup_error}")
            raise
        else:
            cleanup()

    def read_bytes(self, path: Path | str) -> bytes:
        destination = self._path(path)
        self._require_file(destination)
        with ExitStack() as stack:
            if os.name == "nt":
                parent = self._windows_parent(stack, destination.parent)
                handle = stack.enter_context(_windows_handle(
                    Path(destination.name), directory=False, parent=parent,
                ))
                fd = stack.enter_context(windows_read_fd(handle))
            else:
                unsupported = "Safe scoped reads are unsupported on this platform"
                if not getattr(os, "O_NONBLOCK", 0):
                    raise OSError(errno.ENOTSUP, unsupported)
                with self._posix_directory(destination.parent, unsupported_message=unsupported) as parent:
                    fd = os.open(
                        destination.name,
                        os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | getattr(os, "O_CLOEXEC", 0),
                        dir_fd=parent,
                    )
                    stack.callback(os.close, fd)
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise UnsupportedPathError(f"Expected a regular file: {destination}")
            with os.fdopen(fd, "rb", closefd=False) as stream:
                return stream.read()

    def read_text(self, path: Path | str, *, encoding: str = "utf-8") -> str:
        return self.read_bytes(path).decode(encoding)

    @contextmanager
    def _posix_directory(self, directory: Path, *, unsupported_message: str) -> Iterator[int]:
        """Walk an already policy-resolved parent with bounded descriptor ownership."""
        parts = directory.relative_to(self._canonical_root).parts
        if not (
            getattr(os, "O_NOFOLLOW", 0)
            and getattr(os, "O_DIRECTORY", 0)
            and _POSIX_OPEN in os.supports_dir_fd
        ):
            raise OSError(errno.ENOTSUP, unsupported_message)
        flags = self._directory_flags()
        parent = os.open(self._canonical_root, flags)
        try:
            for part in parts:
                child = os.open(part, flags, dir_fd=parent)
                os.close(parent)
                parent = child
            yield parent
        finally:
            os.close(parent)

    @contextmanager
    def _creation_directory(self, directory: Path) -> Iterator[int | Path]:
        """Anchor an already policy-resolved parent without following new links."""
        if os.name == "nt":
            parts = directory.relative_to(self._canonical_root).parts
            with ExitStack() as stack:
                current = self._canonical_root
                stack.enter_context(_windows_handle(current, directory=True))
                for part in parts:
                    current = current / part
                    stack.enter_context(_windows_handle(current, directory=True))
                yield current
            return

        with self._posix_directory(
            directory, unsupported_message="Anchored file creation is unsupported on this platform",
        ) as parent:
            yield parent

    def create_bytes(self, path: Path | str, content: bytes, *, mode: int = 0o644) -> None:
        """Exclusively create a file; never overwrite an existing entry."""
        destination = self._path(path, allow_missing=True, follow_leaf=False)
        try:
            self._entry_mode(destination)
        except FileNotFoundError:
            pass
        else:
            raise FileExistsError(errno.EEXIST, os.strerror(errno.EEXIST), str(destination))
        flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
        flags |= getattr(os, "O_NOFOLLOW", 0)
        with self._creation_directory(destination.parent) as directory:
            if isinstance(directory, Path):
                fd = os.open(directory / destination.name, flags, mode)
            else:
                fd = os.open(destination.name, flags, mode, dir_fd=directory)
            try:
                stream = os.fdopen(fd, "wb")
            except BaseException:
                os.close(fd)
                raise
            with stream:
                stream.write(content)

    def create_text(
        self, path: Path | str, content: str, *, encoding: str = "utf-8", mode: int = 0o644
    ) -> None:
        self.create_bytes(path, content.encode(encoding), mode=mode)

    def write_bytes(self, path: Path | str, content: bytes, *, mode: int = 0o644) -> None:
        """Atomically create/replace a file, preserving any allowed leaf link."""
        destination = self._path(path, allow_missing=True)
        if destination.exists():
            self._require_file(destination)
        flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
        flags |= getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0)
        with ExitStack() as staging:
            fd, stage, parent_fd = self._open_atomic_stage(destination, flags, mode, staging)
            published = False
            try:
                try:
                    with os.fdopen(fd, "wb", closefd=False) as stream:
                        stream.write(content)
                    if parent_fd is not None:
                        os.fchmod(fd, mode)
                finally:
                    os.close(fd)
                if parent_fd is None:
                    stage.chmod(mode)
                if self._path(path, allow_missing=True) != destination:
                    raise FileHelperError(f"Destination changed during write: {path}")
                if parent_fd is None:
                    os.replace(stage, destination)
                else:
                    os.replace(stage, destination, src_dir_fd=parent_fd)
                published = True
            finally:
                if not published:
                    self._unlink_atomic_stage(stage, parent_fd)

    def _open_atomic_stage(
        self, destination: Path, flags: int, mode: int, staging: ExitStack,
    ) -> tuple[int, Path, int | None]:
        mode &= 0o600
        extended_parent = None
        for _ in range(10):
            name = f".{secrets.token_hex(8)}.tmp"
            if name == destination.name.rstrip(" .").casefold():
                continue
            stage = (extended_parent or destination.parent) / name
            try:
                return os.open(stage, flags, mode), stage, None
            except FileExistsError:
                continue
            except OSError as exc:
                # The Windows CRT can report an overlong path as ENOENT.
                length_error = exc.errno == errno.ENAMETOOLONG or (
                    os.name == "nt" and exc.errno == errno.ENOENT
                )
                if not length_error or len(name) <= len(destination.name):
                    raise
                if os.name == "nt":
                    if extended_parent is not None or not destination.parent.is_dir():
                        raise
                    parent_info = destination.parent.stat()
                    # Keep file-only ACL inheritance and avoid requiring directory creation rights.
                    extended_parent = _windows_extended_path(destination.parent)
                    # The extended spelling bypasses Win32 name normalization.
                    if not os.path.samestat(parent_info, extended_parent.stat()):
                        raise FileHelperError(
                            f"Extended staging path does not match destination parent: {destination.parent}"
                        )
                    continue
                if not {os.rename, os.unlink} <= os.supports_dir_fd:
                    raise
            break
        else:
            raise FileExistsError(errno.EEXIST, "Could not allocate a staging file", str(destination))

        # A parent-relative sibling keeps direct inheritance and avoids the
        # absolute path limit without shrinking the name to the leaf budget.
        parent = staging.enter_context(self._posix_directory(
            destination.parent, unsupported_message="Directory-relative staging is unsupported",
        ))
        for _ in range(10):
            name = "." + secrets.token_hex(7)[:13]  # POSIX minimum NAME_MAX is 14.
            if name == destination.name.rstrip(" .").casefold():
                continue
            stage = Path(name)
            try:
                return os.open(stage, flags, mode, dir_fd=parent), stage, parent
            except FileExistsError:
                continue
        raise FileExistsError(errno.EEXIST, "Could not allocate a staging file", str(destination))

    @staticmethod
    def _unlink_atomic_stage(stage: Path, parent: int | None) -> None:
        if parent is not None:
            try:
                os.unlink(stage, dir_fd=parent)
            except FileNotFoundError:
                pass
            return
        try:
            stage.unlink(missing_ok=True)
        except PermissionError:
            if os.name != "nt":
                raise
            mode = stat.S_IMODE(stage.stat().st_mode)
            if mode & stat.S_IWRITE:
                raise
            stage.chmod(mode | stat.S_IWRITE)
            try:
                stage.unlink(missing_ok=True)
            except OSError as exc:
                try:
                    stage.chmod(mode)
                except OSError as restore_error:
                    exc.add_note(f"Could not restore atomic stage permissions: {restore_error}")
                raise

    def write_text(
        self, path: Path | str, content: str, *, encoding: str = "utf-8", mode: int = 0o644
    ) -> None:
        self.write_bytes(path, content.encode(encoding), mode=mode)

    def overwrite_text(
        self, path: Path | str, content: str, *, encoding: str = "utf-8"
    ) -> None:
        """Non-atomic text upsert preserving existing inode and native text I/O."""
        destination = self._path(path, allow_missing=True)
        if destination.exists():
            self._require_file(destination)
        codecs.lookup(encoding)
        with self._overwrite_descriptor(destination) as fd:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise UnsupportedPathError(f"Expected a regular file: {destination}")
            os.ftruncate(fd, 0)
            with os.fdopen(fd, "w", encoding=encoding, closefd=False) as stream:
                stream.write(content)

    @contextmanager
    def open_rewrite(self, path: Path | str) -> Iterator[int]:
        """Yield a blocking binary write descriptor on an existing regular file, untruncated.

        The descriptor starts at offset 0 and the helper closes it on exit, so the
        caller must not close it (wrap it with ``os.fdopen(fd, "wb", closefd=False)``).
        The caller owns writing, truncating and flushing; owner, permission bits
        and links are unchanged. On POSIX, the caller's write or truncate may clear
        the set-user-ID and set-group-ID bits, as any unprivileged write does; the
        helper keeps that behaviour and does not restore them.
        """
        destination = self._path(path)
        self._require_file(destination)
        with self._overwrite_descriptor(destination, create=False) as fd:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise UnsupportedPathError(f"Expected a regular file: {destination}")
            if os.name != "nt":
                # Opened non-blocking only so a FIFO swapped in cannot hang the open.
                os.set_blocking(fd, True)
            yield fd

    @staticmethod
    def rewrite_descriptor(fd: int, content: bytes) -> None:
        """Replace everything in the open file ``fd`` with ``content``, flushed to disk.

        Intended only for a descriptor from ``open_rewrite``; where ``fd``
        came from is not checked. It writes from offset 0 whatever the current
        offset, truncates after writing (so the old bytes' space is reused
        rather than freed first), then ``fsync``s, adding
        ``F_FULLFSYNC`` on macOS where the filesystem supports it. On POSIX
        only, an append-mode descriptor is refused before anything is written,
        since its writes ignore the seek and the truncate would then cut them
        off; Windows has no such check. On POSIX the write may clear the
        set-user-ID and set-group-ID bits; they are not restored. A failure
        can leave partial content; restoring it is the caller's job.
        """
        if os.name != "nt":
            import fcntl

            if fcntl.fcntl(fd, fcntl.F_GETFL) & os.O_APPEND:
                raise OSError(errno.EINVAL, "Refusing to rewrite through an append-mode descriptor")
        os.lseek(fd, 0, os.SEEK_SET)
        _write_all(fd, content)
        os.ftruncate(fd, len(content))
        _full_fsync(fd)

    @contextmanager
    def _overwrite_descriptor(self, destination: Path, *, create: bool = True) -> Iterator[int]:
        """Anchor the resolved hierarchy before opening a non-truncating leaf."""
        with ExitStack() as stack:
            if os.name == "nt":
                if not create:
                    if destination == self._canonical_root:
                        raise UnsupportedPathError(f"Expected a regular file: {destination}")
                    parent = self._windows_parent(stack, destination.parent)
                    yield stack.enter_context(
                        _windows_overwrite_fd(Path(destination.name), create=False, parent=parent)
                    )
                    return
                parts = destination.relative_to(self._canonical_root).parts
                current = self._canonical_root
                stack.enter_context(_windows_handle(current, directory=True))
                for part in parts[:-1]:
                    current = current / part
                    stack.enter_context(_windows_handle(current, directory=True))
                yield stack.enter_context(_windows_overwrite_fd(destination, create=create))
                return

            unsupported = "Scoped text overwrite is unsupported on this platform"
            if not getattr(os, "O_NONBLOCK", 0):
                raise OSError(errno.ENOTSUP, unsupported)
            with self._posix_directory(destination.parent, unsupported_message=unsupported) as parent:
                flags = (
                    os.O_WRONLY | os.O_NOFOLLOW | os.O_NONBLOCK | getattr(os, "O_CLOEXEC", 0)
                    | (os.O_CREAT if create else 0)
                )
                fd = os.open(destination.name, flags, 0o666, dir_fd=parent)
                try:
                    yield fd
                finally:
                    os.close(fd)

    def symlink(self, target: Path | str, path: Path | str) -> None:
        """Create a link to an existing contained regular file or directory.

        Relative targets use the link's parent, matching ``Path.symlink_to``.
        """
        if not self.allow_symlinks:
            raise SymlinkDeniedError("Symlink creation requires explicit allow_symlinks=True")
        destination = self._path(path, allow_missing=True, follow_leaf=False)
        target = Path(target)
        target_parts = self._parts(target)
        if not target.is_absolute():
            target_parts = destination.parent.relative_to(self._canonical_root).parts + target_parts
        resolved = self._walk(target_parts)
        destination.symlink_to(target, target_is_directory=resolved.is_dir())

    @staticmethod
    def _directory_flags() -> int:
        access = getattr(os, "O_PATH", 0) or getattr(os, "O_SEARCH", 0)
        if not access:
            # Some older Python builds omit Darwin's native search-only flag.
            access = (0x40000000 | os.O_DIRECTORY) if sys.platform == "darwin" else os.O_RDONLY
        return access | os.O_DIRECTORY | os.O_NOFOLLOW | getattr(os, "O_CLOEXEC", 0)

    def _check_deletion_root(self, current: os.stat_result) -> None:
        if not os.path.samestat(self._root_stat, current):
            raise FileHelperError(f"Established root changed during deletion: {self.root}")

    @contextmanager
    def _deletion_root(self) -> Iterator[int | _WindowsDirectory]:
        """Borrow the root pinned when this helper was established."""
        self._require_open()
        if self._root_anchor is None:
            if self._root_anchor_error is not None:
                error = copy(self._root_anchor_error)
                # OSError's copy protocol omits its native Windows error slot.
                if hasattr(self._root_anchor_error, "winerror"):
                    error.winerror = self._root_anchor_error.winerror
                raise error
            raise OSError(errno.ENOTSUP, "Handle-based deletion is unsupported on this platform")
        if isinstance(self._root_anchor, Path):
            reference = self._windows_root_handle
            identity = self._windows_root_id
            if reference is None or identity is None:
                raise FileHelperError("Missing retained Windows root identity")
            with ExitStack() as resources:
                for ancestor in reversed(self._root_anchor.parents):
                    resources.enter_context(_windows_handle(ancestor, directory=True))
                handle = resources.enter_context(
                    _windows_handle(self._root_anchor, directory=True)
                )
                selected = _windows_file_id(handle, kind=identity.kind)
                retained = _windows_file_id(reference, kind=identity.kind)
                if selected != retained:
                    raise FileHelperError(f"Established root changed during deletion: {self.root}")
                yield _WindowsDirectory(self._canonical_root, handle)
        else:
            self._check_deletion_root(self._canonical_root.stat())
            yield self._root_anchor

    @contextmanager
    def _child_deletion_directory(
        self, parent: int | _WindowsDirectory, name: str, *, readable: bool = False
    ) -> Iterator[int | _WindowsDirectory]:
        if isinstance(parent, _WindowsDirectory):
            with _windows_handle(
                Path(name), directory=True, parent=parent.handle
            ) as handle:
                yield _WindowsDirectory(parent.path / name, handle)
            return
        flags = (
            os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | getattr(os, "O_CLOEXEC", 0)
            if readable else self._directory_flags()
        )
        child = os.open(name, flags, dir_fd=parent)
        try:
            yield child
        finally:
            os.close(child)

    @contextmanager
    def _deletion_directory(
        self, path: Path, *, root: int | _WindowsDirectory
    ) -> Iterator[int | _WindowsDirectory]:
        parts = path.relative_to(self._canonical_root).parts
        if isinstance(root, int):
            with ExitStack() as resources:
                directories = _WalkDirectories(
                    self._canonical_root, root, self._directory_flags(), resources
                )
                yield directories.directory(path)
            return
        with ExitStack() as resources:
            parent = root
            for part in parts:
                parent = resources.enter_context(self._child_deletion_directory(parent, part))
            yield parent

    @staticmethod
    def _windows_entry_mode(handle: int, path: Path) -> int:
        try:
            return _windows_mode(handle)
        except OSError as exc:
            if exc.errno == errno.ELOOP and getattr(exc, "winerror", None) is None:
                raise UnsupportedPathError(f"Unsupported Windows reparse point: {path}") from exc
            raise

    def _deletion_entry_mode(self, path: Path, *, parent: int | _WindowsDirectory) -> int:
        if isinstance(parent, _WindowsDirectory):
            with _windows_entry(parent.handle, path.name) as handle:
                return self._windows_entry_mode(handle, path)
        return self._entry_mode(path, dir_fd=parent)

    def _deletion_kind(self, path: Path, mode: int) -> bool:
        if stat.S_ISLNK(mode):
            if not self.allow_symlinks:
                raise SymlinkDeniedError(f"Refusing to delete symlink: {path}")
            return False
        if stat.S_ISREG(mode):
            return False
        if not stat.S_ISDIR(mode):
            raise UnsupportedPathError(f"Unsupported filesystem object: {path}")
        return True

    def _deletion_plan(
        self, path: Path, *, recursive: bool, parent: int | _WindowsDirectory
    ) -> _DeletionEntry:
        if isinstance(parent, int):
            return self._posix_deletion_plan(path, recursive=recursive, parent=parent)
        directory = self._deletion_kind(path, self._deletion_entry_mode(path, parent=parent))
        children: tuple[_DeletionEntry, ...] = ()
        if directory and recursive:
            with self._child_deletion_directory(parent, path.name, readable=True) as child_directory:
                if not isinstance(child_directory, _WindowsDirectory):
                    raise FileHelperError("Expected a native Windows directory")
                names = sorted(_windows_directory_names(child_directory.handle))
                child_plans = []
                for name in names:
                    child_plans.append(
                        self._deletion_plan(path / name, recursive=True, parent=child_directory)
                    )
                children = tuple(child_plans)
        return _DeletionEntry(path, directory, children)

    def _posix_deletion_plan(
        self, path: Path, *, recursive: bool, parent: int
    ) -> _DeletionEntry:
        pending: list[tuple[Path, list[str] | None]] = [(path, None)]
        completed: dict[Path, _DeletionEntry] = {}
        with ExitStack() as resources:
            directories = _DeletionDirectories(
                path.parent, parent, self._directory_flags(), resources
            )
            while pending:
                entry, children = pending.pop()
                if children is not None:
                    completed[entry] = _DeletionEntry(
                        entry, True, tuple(completed.pop(entry / name) for name in children)
                    )
                    continue
                entry_parent = directories.directory(entry.parent)
                directory = self._deletion_kind(
                    entry, self._deletion_entry_mode(entry, parent=entry_parent)
                )
                if not (directory and recursive):
                    completed[entry] = _DeletionEntry(entry, directory)
                    continue
                with self._child_deletion_directory(
                    entry_parent, entry.name, readable=True
                ) as readable:
                    with os.scandir(readable) as entries:
                        names = sorted(child.name for child in entries)
                pending.append((entry, names))
                for name in reversed(names):
                    pending.append((entry / name, None))
        return completed[path]

    def _delete_plan(self, entry: _DeletionEntry, *, parent: int | _WindowsDirectory) -> None:
        if isinstance(parent, int):
            self._posix_delete_plan(entry, parent=parent)
            return
        with _windows_entry(parent.handle, entry.path.name, deleting=True) as handle:
            directory = self._deletion_kind(
                entry.path, self._windows_entry_mode(handle, entry.path)
            )
            if directory != entry.directory:
                raise FileHelperError(f"Destination changed during deletion: {entry.path}")
            if directory and entry.children:
                child_directory = _WindowsDirectory(entry.path, handle)
                for child in entry.children:
                    self._delete_plan(child, parent=child_directory)
            _windows_delete(handle)

    def _posix_delete_plan(self, entry: _DeletionEntry, *, parent: int) -> None:
        pending = [(entry, False)]
        with ExitStack() as resources:
            # Do not reuse preflight handles: parent replacements must be checked
            # afresh before any removal.
            directories = _DeletionDirectories(
                entry.path.parent, parent, self._directory_flags(), resources
            )
            while pending:
                selected, ready = pending.pop()
                selected_parent = directories.directory(selected.path.parent)
                directory = self._deletion_kind(
                    selected.path,
                    self._deletion_entry_mode(selected.path, parent=selected_parent),
                )
                if directory != selected.directory:
                    raise FileHelperError(f"Destination changed during deletion: {selected.path}")
                if directory and selected.children and not ready:
                    pending.append((selected, True))
                    for child in reversed(selected.children):
                        pending.append((child, False))
                    continue
                if directory:
                    os.rmdir(selected.path.name, dir_fd=selected_parent)
                    directories.discard(selected.path)
                else:
                    os.unlink(selected.path.name, dir_fd=selected_parent)

    def delete(self, path: Path | str, *, recursive: bool = False) -> None:
        """Delete an entry; recursive deletion never follows descendant links."""
        with self._deletion_root() as root:
            destination = self._path(path, follow_leaf=False, root_handle=root)
            if destination == self._canonical_root:
                raise FileHelperError(f"Refusing to delete the established root: {self.root}")
            with self._deletion_directory(destination.parent, root=root) as parent:
                plan = self._deletion_plan(destination, recursive=recursive, parent=parent)
                self._delete_plan(plan, parent=parent)


===== ARQUIVO: src/specify_cli/integration_runtime.py =====
"""Runtime helpers for integration commands."""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

from ._invocation_style import get_invocation_prefix
from .integration_state import integration_setting, integration_settings


ParseOptions = Callable[[Any, str], dict[str, Any] | None]


def resolve_integration_options(
    integration: Any,
    state: dict[str, Any],
    key: str,
    raw_options: str | None,
    *,
    parse_options: ParseOptions,
) -> tuple[str | None, dict[str, Any] | None]:
    """Resolve raw and parsed options for an integration operation."""
    if raw_options is not None:
        return raw_options, parse_options(integration, raw_options)

    setting = integration_setting(state, key)
    stored_raw = setting.get("raw_options")
    if not isinstance(stored_raw, str):
        stored_raw = None

    stored_parsed = setting.get("parsed_options")
    if isinstance(stored_parsed, dict):
        return stored_raw, stored_parsed or None

    if stored_raw:
        return stored_raw, parse_options(integration, stored_raw)

    return None, None


def with_integration_setting(
    state: dict[str, Any],
    key: str,
    integration: Any,
    *,
    script_type: str | None = None,
    raw_options: str | None = None,
    parsed_options: dict[str, Any] | None = None,
    project_root: Any = None,
) -> dict[str, dict[str, Any]]:
    """Return integration settings with *key* updated."""
    settings = integration_settings(state)
    current = dict(settings.get(key, {}))

    if script_type:
        current["script"] = script_type
    if raw_options is not None:
        current["raw_options"] = raw_options
    elif "raw_options" in current and not current.get("raw_options"):
        current.pop("raw_options", None)

    if parsed_options is not None:
        current["parsed_options"] = parsed_options
    elif raw_options is not None:
        current.pop("parsed_options", None)

    # Recompute the separator from the options actually STORED on ``current``
    # after the update, not the raw ``parsed_options`` argument. When only
    # ``script_type`` changes (``parsed_options`` and ``raw_options`` both
    # None), the previously-stored ``parsed_options`` are retained above, so
    # deriving the separator from the argument (None) would drop an
    # options-dependent separator (e.g. Copilot ``--commands`` -> ".") back to
    # the default "-".
    current["invoke_separator"] = integration.effective_invoke_separator(
        current.get("parsed_options"), project_root
    )
    settings[key] = current
    return settings


def invoke_separator_for_integration(
    integration: Any,
    state: dict[str, Any],
    key: str,
    parsed_options: dict[str, Any] | None = None,
    project_root: Any = None,
) -> str:
    """Resolve the invocation separator for stored/default integration state."""
    if parsed_options is not None:
        return integration.effective_invoke_separator(parsed_options, project_root)

    setting = integration_setting(state, key)
    stored_separator = setting.get("invoke_separator")
    if isinstance(stored_separator, str) and stored_separator:
        return stored_separator

    stored_parsed = setting.get("parsed_options")
    if isinstance(stored_parsed, dict):
        return integration.effective_invoke_separator(stored_parsed, project_root)

    return integration.effective_invoke_separator(None, project_root)


def invoke_prefix_for_integration(
    integration: Any,
    key: str,
    parsed_options: dict[str, Any] | None = None,
    project_root: Any = None,
) -> str:
    """Resolve the native invocation prefix for an integration's output mode."""
    skills_mode = integration.is_skills_mode(parsed_options, project_root)
    return get_invocation_prefix(key, skills_mode)


===== ARQUIVO: src/specify_cli/integration_state.py =====
"""State helpers for installed AI agent integrations."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .file_helper import FileHelper, FileHelperError, SymlinkDeniedError


INTEGRATION_JSON = ".specify/integration.json"
INTEGRATION_STATE_SCHEMA = 1
_SYMLINK_STATE_ERROR = (
    f"Refusing symlinked integration state at {INTEGRATION_JSON}. "
    "Replace linked entries in this path with a real directory or regular file; "
    "allow_symlinks does not apply to integration state."
)


@dataclass(frozen=True)
class IntegrationReadError:
    """Structured failure from :func:`try_read_integration_json`.

    Callers map ``kind`` to whatever surface they need (loud CLI error,
    silent fallback, etc.) without re-implementing the parse/validation logic.
    """

    kind: str  # "decode", "os", "not_object", "schema_too_new"
    detail: str = ""
    schema: int | None = None


def _read_integration_json_data(
    project_root: Path,
) -> tuple[dict[str, Any] | None, IntegrationReadError | None]:
    """Read raw integration state without normalizing or raising.

    Returns ``(data, None)`` when the JSON object is readable and supported,
    ``(None, None)`` when the file is absent, and ``(None, error)`` for parse,
    schema, encoding, or filesystem failures.
    """
    path = project_root / INTEGRATION_JSON
    try:
        files = FileHelper(project_root)
    except FileNotFoundError:
        return None, None
    except (OSError, FileHelperError, RuntimeError) as exc:
        return None, IntegrationReadError(
            kind="os", detail=f"Cannot establish project root for {INTEGRATION_JSON}: {exc}"
        )
    # Avoid Path.exists() / Path.is_file() as a pre-check: both return False
    # on some OSErrors (e.g. permission errors during stat), which would
    # silently treat an unreadable-but-present file as missing. Attempt the
    # read directly and distinguish FileNotFoundError (genuinely absent) from
    # other OSErrors (which become loud errors via the IntegrationReadError
    # path).
    try:
        with files:
            raw = files.read_text(INTEGRATION_JSON, encoding="utf-8")
    except FileNotFoundError:
        return None, None
    except IsADirectoryError as exc:
        return None, IntegrationReadError(
            kind="os",
            detail=f"{path} exists but is not a regular file: {exc}",
        )
    except UnicodeDecodeError as exc:
        return None, IntegrationReadError(kind="decode", detail=str(exc))
    except SymlinkDeniedError:
        return None, IntegrationReadError(kind="os", detail=_SYMLINK_STATE_ERROR)
    except (OSError, FileHelperError) as exc:
        return None, IntegrationReadError(kind="os", detail=str(exc))
    try:
        # Ignore one leading UTF-8 BOM (for example files saved on Windows).
        data = json.loads(raw.removeprefix("\ufeff"))
    except json.JSONDecodeError as exc:
        return None, IntegrationReadError(kind="decode", detail=str(exc))
    if not isinstance(data, dict):
        return None, IntegrationReadError(kind="not_object", detail=type(data).__name__)
    schema = data.get("integration_state_schema")
    if (
        isinstance(schema, int)
        and not isinstance(schema, bool)
        and schema > INTEGRATION_STATE_SCHEMA
    ):
        return None, IntegrationReadError(kind="schema_too_new", schema=schema)
    return data, None


def try_read_integration_json(
    project_root: Path,
) -> tuple[dict[str, Any] | None, IntegrationReadError | None]:
    """Parse ``.specify/integration.json`` without raising.

    Returns ``(normalized_state, None)`` on success, ``(None, None)`` when the
    file does not exist, or ``(None, error)`` for any parse / validation
    failure. This helper delegates file I/O and raw JSON validation to
    ``_read_integration_json_data`` so callers that need raw state can share
    the same low-level reader instead of duplicating parse logic.
    """
    data, error = _read_integration_json_data(project_root)
    if data is None:
        return None, error
    return normalize_integration_state(data), None


def try_read_integration_json_with_raw(
    project_root: Path,
) -> tuple[dict[str, Any] | None, dict[str, Any] | None, IntegrationReadError | None]:
    """Parse ``integration.json`` and return normalized plus raw state.

    Returns ``(normalized_state, raw_state, None)`` when the file is readable,
    ``(None, None, None)`` when it is absent, and ``(None, None, error)`` for
    parse, schema, encoding, or filesystem failures.
    """
    data, error = _read_integration_json_data(project_root)
    if data is None:
        return None, None, error
    return normalize_integration_state(data), data, None


def clean_integration_key(key: Any) -> str | None:
    """Return a stripped integration key, or None for empty/non-string values."""
    if not isinstance(key, str) or not key.strip():
        return None
    return key.strip()


def dedupe_integration_keys(keys: list[Any]) -> list[str]:
    """Return a de-duplicated list of non-empty integration keys."""
    seen: set[str] = set()
    deduped: list[str] = []
    for key in keys:
        clean = clean_integration_key(key)
        if clean is None:
            continue
        if clean in seen:
            continue
        seen.add(clean)
        deduped.append(clean)
    return deduped


def normalize_integration_settings(settings: Any) -> dict[str, dict[str, Any]]:
    """Return JSON-safe per-integration runtime settings."""
    if not isinstance(settings, dict):
        return {}

    normalized: dict[str, dict[str, Any]] = {}
    for key, value in settings.items():
        if not isinstance(key, str) or not key.strip() or not isinstance(value, dict):
            continue

        clean: dict[str, Any] = {}
        script = value.get("script")
        if isinstance(script, str) and script.strip():
            clean["script"] = script.strip()

        raw_options = value.get("raw_options")
        if isinstance(raw_options, str):
            clean["raw_options"] = raw_options

        parsed_options = value.get("parsed_options")
        if isinstance(parsed_options, dict):
            clean["parsed_options"] = parsed_options

        invoke_separator = value.get("invoke_separator")
        if isinstance(invoke_separator, str) and invoke_separator.strip():
            clean["invoke_separator"] = invoke_separator.strip()

        if clean:
            normalized[key.strip()] = clean

    return normalized


def _normalized_integration_state_schema(value: Any) -> int:
    if isinstance(value, int) and not isinstance(value, bool) and value > INTEGRATION_STATE_SCHEMA:
        return value
    return INTEGRATION_STATE_SCHEMA


def normalize_integration_state(data: dict[str, Any]) -> dict[str, Any]:
    """Normalize legacy and multi-install integration metadata."""
    legacy_key = clean_integration_key(data.get("integration"))
    default_key = clean_integration_key(data.get("default_integration")) or legacy_key

    installed = data.get("installed_integrations")
    installed_keys = dedupe_integration_keys(installed if isinstance(installed, list) else [])
    if not default_key and installed_keys:
        default_key = installed_keys[0]
    if default_key and default_key not in installed_keys:
        installed_keys.insert(0, default_key)

    settings = normalize_integration_settings(data.get("integration_settings"))

    normalized = dict(data)
    normalized["integration_state_schema"] = _normalized_integration_state_schema(
        data.get("integration_state_schema")
    )
    if default_key:
        normalized["integration"] = default_key
        normalized["default_integration"] = default_key
    else:
        normalized.pop("integration", None)
        normalized.pop("default_integration", None)
    normalized["installed_integrations"] = installed_keys
    normalized["integration_settings"] = {
        key: settings[key] for key in installed_keys if key in settings
    }
    return normalized


def default_integration_key(state: dict[str, Any]) -> str | None:
    """Return the default integration key from normalized state."""
    key = state.get("default_integration") or state.get("integration")
    return clean_integration_key(key)


def installed_integration_keys(state: dict[str, Any]) -> list[str]:
    """Return installed integration keys from normalized state."""
    return dedupe_integration_keys(state.get("installed_integrations", []))


def integration_settings(state: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """Return normalized per-integration settings from state."""
    return normalize_integration_settings(state.get("integration_settings"))


def integration_setting(state: dict[str, Any], key: str) -> dict[str, Any]:
    """Return stored runtime settings for *key*."""
    return dict(integration_settings(state).get(key, {}))


def write_integration_json(
    project_root: Path,
    *,
    version: str,
    integration_key: str | None,
    installed_integrations: list[str] | None = None,
    settings: dict[str, dict[str, Any]] | None = None,
) -> None:
    """Write legacy-compatible state beneath the trusted, existing project root.

    State reads and writes deny links below that root, independently of any
    lifecycle transaction or operational symlink opt-in.
    """
    with FileHelper(project_root) as files:
        # Reject the full destination before an observer can snapshot its target.
        try:
            files.read_bytes(INTEGRATION_JSON)
        except FileNotFoundError:
            pass
        except SymlinkDeniedError as exc:
            raise SymlinkDeniedError(_SYMLINK_STATE_ERROR) from exc
        dest = project_root / INTEGRATION_JSON

        integration_key = clean_integration_key(integration_key)
        installed = dedupe_integration_keys(installed_integrations or [])
        if integration_key and integration_key not in installed:
            installed.insert(0, integration_key)
        if not integration_key and installed:
            integration_key = installed[0]

        normalized_settings = normalize_integration_settings(settings or {})
        normalized_settings = {
            key: normalized_settings[key] for key in installed if key in normalized_settings
        }

        data: dict[str, Any] = {
            "version": version,
            "integration_state_schema": INTEGRATION_STATE_SCHEMA,
            "installed_integrations": installed,
            "integration_settings": normalized_settings,
        }
        if integration_key:
            data["integration"] = integration_key
            data["default_integration"] = integration_key

        from .integrations._file_changes import after_file_change, before_file_change

        try:
            before_file_change(dest)
            files.mkdir(".specify", exist_ok=True)
            files.overwrite_text(INTEGRATION_JSON, json.dumps(data, indent=2) + "\n", encoding="utf-8")
            after_file_change(dest)
        except SymlinkDeniedError as exc:
            raise SymlinkDeniedError(_SYMLINK_STATE_ERROR) from exc


===== ARQUIVO: src/specify_cli/integration_status.py =====
"""Read-only status reporting for project integration state."""

from __future__ import annotations

import hashlib
import re
import stat
from pathlib import Path
from typing import Any

from .file_helper import _strip_extended_length_prefix
from .integration_state import (
    INTEGRATION_JSON,
    INTEGRATION_STATE_SCHEMA,
    IntegrationReadError,
    default_integration_key,
    installed_integration_keys,
    try_read_integration_json_with_raw,
)
from .integrations import INTEGRATION_REGISTRY
from .integrations.manifest import IntegrationManifest

_MANIFEST_READ_ERRORS = (ValueError, OSError)
_MANIFEST_KEY_RE = re.compile(r"^[A-Za-z0-9._-]+$")
_WINDOWS_RESERVED_MANIFEST_BASENAMES = {
    "CON",
    "PRN",
    "AUX",
    "NUL",
    *(f"COM{i}" for i in range(1, 10)),
    *(f"LPT{i}" for i in range(1, 10)),
}
_SHARED_MANIFEST_KEY = "speckit"


def _finding(
    severity: str,
    code: str,
    message: str,
    *,
    integration: str | None = None,
    path: str | None = None,
    suggestion: str | None = None,
) -> dict[str, str]:
    item = {
        "severity": severity,
        "code": code,
        "message": message,
    }
    if integration:
        item["integration"] = integration
    if path:
        item["path"] = path
    if suggestion:
        item["suggestion"] = suggestion
    return item


def _status(findings: list[dict[str, str]]) -> str:
    if any(item["severity"] == "error" for item in findings):
        return "error"
    if findings:
        return "warning"
    return "ok"


def _with_error_detail(message: str, error: IntegrationReadError) -> str:
    if error.detail:
        return f"{message} Detail: {error.detail}"
    return message


def _integration_state_error_message(error: IntegrationReadError) -> str:
    if error.kind == "decode":
        return _with_error_detail(
            f"{INTEGRATION_JSON} contains invalid JSON or is not valid UTF-8.",
            error,
        )
    if error.kind == "os":
        return _with_error_detail(f"Could not read {INTEGRATION_JSON}.", error)
    if error.kind == "not_object":
        return f"{INTEGRATION_JSON} must contain a JSON object, got {error.detail}."
    if error.kind == "schema_too_new":
        return (
            f"{INTEGRATION_JSON} uses integration state schema {error.schema}, "
            f"which is newer than this CLI supports; supported schema: {INTEGRATION_STATE_SCHEMA}."
        )
    return f"Could not inspect {INTEGRATION_JSON}."


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(8192), b""):
            h.update(chunk)
    return h.hexdigest()


def _is_within_project(project_root_resolved: Path, candidate: Path) -> bool:
    """Return ``True`` when *candidate* stays within *project_root_resolved*.

    Both paths are stripped of any Windows extended-length prefix first so that
    a target produced by ``os.readlink`` (which may be ``\\\\?\\``-prefixed) is
    still recognised as living inside an unprefixed project root.
    """
    try:
        _strip_extended_length_prefix(candidate).relative_to(
            _strip_extended_length_prefix(project_root_resolved)
        )
    except ValueError:
        return False
    return True


def _safe_manifest_file(
    project_root: Path,
    project_root_resolved: Path,
    rel: str,
    *,
    project_root_is_resolved: bool = True,
) -> Path | None:
    rel_path = Path(rel)
    if rel_path.is_absolute() or ".." in rel_path.parts:
        return None
    candidate = project_root / rel_path
    if not project_root_is_resolved:
        walk = project_root
        for part in rel_path.parts[:-1]:
            walk = walk / part
            try:
                if walk.is_symlink():
                    return None
            except OSError:
                return None
    try:
        candidate_parent = (
            candidate.parent.resolve(strict=False)
            if project_root_is_resolved
            else candidate.parent.absolute()
        )
    except (OSError, RuntimeError):
        return None
    if not _is_within_project(project_root_resolved, candidate_parent):
        return None
    return candidate


def _tracked_symlink_manifest_status(
    path: Path,
    project_root_resolved: Path,
    *,
    project_root_is_resolved: bool = True,
) -> str:
    """Classify a tracked symlink without following it outside the project.

    Manifests store content hashes for regular files, so an existing in-project
    symlink is still reported as modified. Escaping targets are invalid, and
    dangling in-project targets are missing.
    """
    try:
        target = path.readlink()
    except OSError:
        return "modified"

    target_path = target if target.is_absolute() else path.parent / target
    try:
        contained_parent = (
            target_path.parent.resolve(strict=False)
            if project_root_is_resolved
            else target_path.parent.absolute()
        )
    except (OSError, RuntimeError):
        return "invalid"
    if not _is_within_project(project_root_resolved, contained_parent):
        return "invalid"

    try:
        target_path.lstat()
    except FileNotFoundError:
        return "missing"
    except OSError:
        return "modified"
    return "modified"


def _resolve_project_root_for_status(
    project_root: Path,
    findings: list[dict[str, str]],
) -> tuple[Path, bool]:
    try:
        return project_root.resolve(), True
    except (OSError, RuntimeError) as exc:
        findings.append(
            _finding(
                "warning",
                "project-root-unresolved",
                f"Could not fully resolve project root: {exc}",
                suggestion="Check project path permissions and symlinks before relying on manifest path checks.",
            )
        )
        return project_root.absolute(), False


def _is_safe_manifest_key(key: str) -> bool:
    if key in {"", ".", ".."}:
        return False
    if key.endswith("."):
        return False
    if _MANIFEST_KEY_RE.fullmatch(key) is None:
        return False
    if key.split(".", 1)[0].upper() in _WINDOWS_RESERVED_MANIFEST_BASENAMES:
        return False
    if "/" in key or "\\" in key:
        return False
    key_path = Path(key)
    return not key_path.is_absolute() and key_path.name == key


def _manifest_file_status(
    manifest: IntegrationManifest,
    project_root_resolved: Path,
    *,
    project_root_is_resolved: bool = True,
) -> tuple[list[str], list[str], list[str], list[str]]:
    missing: list[str] = []
    modified: list[str] = []
    invalid: list[str] = []
    valid: list[str] = []

    for rel, expected_hash in manifest.files.items():
        path = _safe_manifest_file(
            manifest.project_root,
            project_root_resolved,
            rel,
            project_root_is_resolved=project_root_is_resolved,
        )
        if path is None:
            invalid.append(rel)
            continue
        try:
            path_stat = path.lstat()
        except FileNotFoundError:
            valid.append(rel)
            missing.append(rel)
            continue
        except OSError:
            valid.append(rel)
            modified.append(rel)
            continue
        is_symlink = stat.S_ISLNK(path_stat.st_mode)
        if not is_symlink:
            try:
                is_symlink = path.is_symlink()
            except OSError:
                is_symlink = False
        if is_symlink:
            symlink_status = _tracked_symlink_manifest_status(
                path,
                project_root_resolved,
                project_root_is_resolved=project_root_is_resolved,
            )
            if symlink_status == "invalid":
                invalid.append(rel)
                continue
            valid.append(rel)
            if symlink_status == "missing":
                missing.append(rel)
                continue
            modified.append(rel)
            continue
        valid.append(rel)
        if not stat.S_ISREG(path_stat.st_mode):
            modified.append(rel)
            continue
        try:
            if _sha256_file(path) != expected_hash:
                modified.append(rel)
        except OSError:
            modified.append(rel)

    return missing, modified, invalid, valid


def _default_not_installed_from_raw_state(raw_state: dict[str, Any]) -> str | None:
    if not isinstance(raw_state.get("installed_integrations"), list):
        return None

    raw_default = default_integration_key(raw_state)
    raw_installed = installed_integration_keys(raw_state)
    if raw_default and raw_default not in raw_installed:
        return raw_default
    return None


def _manifest_summary(
    manifest_path: Path,
    project_root: Path,
    *,
    readable: bool,
    tracked_files: int = 0,
    missing_files: list[str] | None = None,
    modified_files: list[str] | None = None,
    invalid_files: list[str] | None = None,
) -> dict[str, Any]:
    return {
        "manifest": manifest_path.relative_to(project_root).as_posix(),
        "readable": readable,
        "tracked_files": tracked_files,
        "missing_files": missing_files or [],
        "modified_files": modified_files or [],
        "invalid_files": invalid_files or [],
    }


def _manifest_owner(key: str) -> str:
    if key == _SHARED_MANIFEST_KEY:
        return "shared Spec Kit infrastructure"
    return f"integration '{key}'"


def _manifest_suggestion(key: str, default_key: str | None) -> str:
    if key == _SHARED_MANIFEST_KEY:
        if default_key and default_key in INTEGRATION_REGISTRY:
            return f"Run `specify integration upgrade {default_key}` to regenerate shared managed files."
        return (
            "Run `specify init --here --force --integration <key>` to regenerate "
            "shared managed files."
        )
    if key not in INTEGRATION_REGISTRY:
        return (
            "Upgrade Spec Kit, reinstall with a supported CLI version, "
            f"or remove the stale integration entry from {INTEGRATION_JSON}."
        )
    return f"Run `specify integration upgrade {key}` or reinstall the integration."


def build_integration_status_report(project_root: Path) -> dict[str, Any]:
    """Return a machine-readable integration status report for *project_root*."""
    findings: list[dict[str, str]] = []
    project_root_resolved, project_root_is_resolved = _resolve_project_root_for_status(
        project_root,
        findings,
    )
    from .integrations.installer import (
        IntegrationInstallError, load_installed_integrations, read_records, unload_installed_integrations,
    )

    try:
        if project_root_is_resolved:
            load_installed_integrations(project_root_resolved)
        else:
            unload_installed_integrations()
            if read_records(project_root):
                raise IntegrationInstallError("Cannot safely load adapters from an unresolved project root")
    except (IntegrationInstallError, OSError) as exc:
        findings.append(
            _finding("error", "integration-package-invalid", str(exc),
                     suggestion="Restore the installed adapter package and its registry from a trusted backup.")
        )
        return _build_report(None, [], findings, {}, None)
    state, raw_state, error = try_read_integration_json_with_raw(project_root)
    if error is not None:
        findings.append(
            _finding(
                "error",
                "integration-state-unreadable",
                _integration_state_error_message(error),
                path=INTEGRATION_JSON,
                suggestion=f"Fix or delete {INTEGRATION_JSON}, then retry.",
            )
        )
        return _build_report(None, [], findings, {}, None)

    if state is None:
        findings.append(
            _finding(
                "error",
                "integration-state-missing",
                f"{INTEGRATION_JSON} is missing.",
                path=INTEGRATION_JSON,
                suggestion="Run `specify integration install <key>` to install an integration.",
            )
        )
        return _build_report(None, [], findings, {}, None)

    assert raw_state is not None
    raw_default_key = default_integration_key(raw_state)
    raw_installed_value = raw_state.get("installed_integrations")
    raw_installed_is_list = isinstance(raw_installed_value, list)
    raw_installed_keys = (
        installed_integration_keys(raw_state)
        if raw_installed_is_list
        else []
    )
    default_key = raw_default_key or default_integration_key(state)
    installed_keys = installed_integration_keys(state)
    raw_default_not_installed = _default_not_installed_from_raw_state(raw_state)
    if raw_installed_is_list and raw_default_not_installed and raw_installed_keys:
        check_installed_keys = raw_installed_keys
    else:
        check_installed_keys = installed_keys
    recorded_installed_keys = raw_installed_keys
    if "installed_integrations" in raw_state and not raw_installed_is_list:
        findings.append(
            _finding(
                "warning",
                "installed-integrations-invalid",
                (
                    "installed_integrations must be a list, "
                    f"got {type(raw_installed_value).__name__}."
                ),
                path=INTEGRATION_JSON,
                suggestion=f"Fix {INTEGRATION_JSON}, then retry.",
            )
        )
    if not installed_keys:
        findings.append(
            _finding(
                "warning",
                "no-installed-integrations",
                "No installed integrations are recorded.",
                suggestion="Run `specify integration install <key>` to install one.",
            )
        )

    if raw_installed_keys and raw_default_key is None:
        default_key = None
        findings.append(
            _finding(
                "error",
                "default-integration-missing",
                "No default integration is recorded.",
                suggestion="Run `specify integration use <key>` after choosing an installed integration.",
            )
        )

    if raw_default_not_installed:
        findings.append(
            _finding(
                "error",
                "default-integration-not-installed",
                (
                    f"Default integration '{raw_default_not_installed}' is not listed "
                    "in installed_integrations."
                ),
                integration=raw_default_not_installed,
                suggestion="Run `specify integration use <key>` for an installed integration, or reinstall the default integration.",
            )
        )

    known_installed = [key for key in check_installed_keys if key in INTEGRATION_REGISTRY]
    unknown_installed: list[str] = []
    for key in check_installed_keys:
        if key not in INTEGRATION_REGISTRY:
            unknown_installed.append(key)
            findings.append(
                _finding(
                    "error",
                    "unknown-integration",
                    f"Integration '{key}' is installed but is not known to this CLI.",
                    integration=key,
                    suggestion=(
                        "Upgrade Spec Kit, reinstall with a supported CLI version, "
                        f"or remove the stale integration entry from {INTEGRATION_JSON}."
                    ),
                )
            )

    unsafe = [
        key for key in known_installed
        if not getattr(INTEGRATION_REGISTRY[key], "multi_install_safe", False)
    ]
    if len(check_installed_keys) > 1:
        unsafe.extend(unknown_installed)

    if len(check_installed_keys) > 1 and unsafe:
        findings.append(
            _finding(
                "error",
                "unsafe-multi-install",
                (
                    "Installed integrations are not all declared multi-install safe: "
                    + ", ".join(sorted(unsafe))
                ),
                suggestion=(
                    "Use `specify integration use <key>` to change defaults, "
                    "or `specify integration switch <key>` only when replacing integrations."
                ),
            )
        )

    manifest_files_by_path: dict[str, list[str]] = {}
    manifest_summaries: dict[str, dict[str, Any]] = {}
    attempted_manifest_keys: list[str] = []
    manifest_keys = list(check_installed_keys)
    if _SHARED_MANIFEST_KEY not in manifest_keys:
        manifest_keys.append(_SHARED_MANIFEST_KEY)

    for key in manifest_keys:
        owner = _manifest_owner(key)
        if not _is_safe_manifest_key(key):
            findings.append(
                _finding(
                    "error",
                    "integration-key-invalid",
                    f"Integration key {key!r} cannot be used as a manifest filename.",
                    integration=key,
                    path=INTEGRATION_JSON,
                    suggestion=f"Fix {INTEGRATION_JSON}, then reinstall the integration.",
                )
            )
            continue

        attempted_manifest_keys.append(key)
        manifest_path = project_root / ".specify" / "integrations" / f"{key}.manifest.json"
        try:
            manifest = IntegrationManifest.load(
                key,
                project_root_resolved,
                resolve_project_root=False,
            )
        except FileNotFoundError:
            findings.append(
                _finding(
                    "error",
                    "manifest-missing",
                    f"Manifest for {owner} is missing.",
                    integration=key,
                    path=manifest_path.relative_to(project_root).as_posix(),
                    suggestion=_manifest_suggestion(key, default_key),
                )
            )
            manifest_summaries[key] = _manifest_summary(
                manifest_path,
                project_root,
                readable=False,
            )
            continue
        except _MANIFEST_READ_ERRORS as exc:
            manifest_summaries[key] = _manifest_summary(
                manifest_path,
                project_root,
                readable=False,
            )
            findings.append(
                _finding(
                    "error",
                    "manifest-unreadable",
                    f"Manifest for {owner} is unreadable: {exc}",
                    integration=key,
                    path=manifest_path.relative_to(project_root).as_posix(),
                    suggestion=_manifest_suggestion(key, default_key),
                )
            )
            continue

        missing, modified, invalid, valid_files = _manifest_file_status(
            manifest,
            project_root_resolved,
            project_root_is_resolved=project_root_is_resolved,
        )
        manifest_summaries[key] = _manifest_summary(
            manifest_path,
            project_root,
            readable=True,
            tracked_files=len(manifest.files),
            missing_files=missing,
            modified_files=modified,
            invalid_files=invalid,
        )

        for rel in valid_files:
            manifest_files_by_path.setdefault(rel, []).append(key)
        if invalid:
            findings.append(
                _finding(
                    "error",
                    "manifest-paths-invalid",
                    f"{len(invalid)} unsafe manifest path(s) are recorded for {owner}.",
                    integration=key,
                    path=manifest_path.relative_to(project_root).as_posix(),
                    suggestion=_manifest_suggestion(key, default_key),
                )
            )
        if missing:
            findings.append(
                _finding(
                    "error",
                    "managed-files-missing",
                    f"{len(missing)} managed file(s) are missing for {owner}.",
                    integration=key,
                    suggestion=_manifest_suggestion(key, default_key),
                )
            )
        if modified:
            findings.append(
                _finding(
                    "warning",
                    "managed-files-modified",
                    f"{len(modified)} managed file(s) were modified for {owner}.",
                    integration=key,
                    suggestion="Review the changes before running `specify integration upgrade --force`.",
                )
            )

    for rel, keys in sorted(manifest_files_by_path.items()):
        if len(keys) > 1:
            findings.append(
                _finding(
                    "warning",
                    "managed-file-collision",
                    f"Managed file '{rel}' is tracked by multiple integrations: {', '.join(sorted(keys))}.",
                    path=rel,
                    suggestion="Review the manifests before uninstalling or upgrading these integrations.",
                )
            )

    if not raw_installed_is_list or not raw_installed_keys:
        multi_install_safe = None
    else:
        multi_install_safe = not (len(check_installed_keys) > 1 and unsafe)
    return _build_report(
        default_key,
        installed_keys,
        findings,
        manifest_summaries,
        multi_install_safe,
        manifest_checked_keys=attempted_manifest_keys,
        recorded_installed_keys=recorded_installed_keys,
    )


def _build_report(
    default_key: str | None,
    installed_keys: list[str],
    findings: list[dict[str, str]],
    manifests: dict[str, dict[str, Any]],
    multi_install_safe: bool | None,
    *,
    manifest_checked_keys: list[str] | None = None,
    recorded_installed_keys: list[str] | None = None,
) -> dict[str, Any]:
    missing_count = sum(len(item.get("missing_files", [])) for item in manifests.values())
    modified_count = sum(len(item.get("modified_files", [])) for item in manifests.values())
    invalid_count = sum(len(item.get("invalid_files", [])) for item in manifests.values())
    unchecked_count = sum(1 for item in manifests.values() if not item.get("readable", True))
    return {
        "status": _status(findings),
        "default_integration": default_key,
        "installed_integrations": installed_keys,
        "recorded_installed_integrations": (
            installed_keys if recorded_installed_keys is None else recorded_installed_keys
        ),
        "manifest_checked_integrations": (
            installed_keys if manifest_checked_keys is None else manifest_checked_keys
        ),
        "multi_install_safe": multi_install_safe,
        "shared_templates_target_alignment": default_key,
        "missing_managed_files": missing_count,
        "modified_managed_files": modified_count,
        "invalid_manifest_paths": invalid_count,
        "unchecked_manifests": unchecked_count,
        "manifests": manifests,
        "findings": findings,
    }


===== ARQUIVO: src/specify_cli/markdown_sections.py =====
"""Bounded Markdown section replacement, also shipped with standalone helpers."""

from __future__ import annotations

import base64
import json
import re
import unicodedata
from pathlib import Path
from typing import TypedDict


class SectionCandidate(TypedDict):
    heading: str
    line: int


class SectionDiagnostic(TypedDict):
    code: str
    preset: str
    contribution: str
    artifact: str
    selector: str
    match_count: int
    candidates: list[SectionCandidate]
    remediation: str


class SectionReplacementError(ValueError):
    """A section selector did not identify exactly one eligible heading."""

    def __init__(self, details: SectionDiagnostic):
        self.details = details
        super().__init__(json.dumps(details, ensure_ascii=True))


def validate_section_selector(strategy: str, selector: object, *, present: bool) -> None:
    """Validate opt-in selector metadata without silently changing strategies."""
    if strategy != "replace-section":
        if present:
            raise ValueError("selector is only valid with strategy 'replace-section'")
        return
    if (
        not isinstance(selector, str)
        or not selector
        or selector != selector.lower()
        or any(
            char not in "-_" and unicodedata.category(char)[0] not in "LN"
            for char in selector
        )
    ):
        raise ValueError(
            "replace-section selector must be a non-empty lowercase anchor "
            "(letters, numbers, hyphens, underscores; no leading #)"
        )


_CODE_SPAN = re.compile(r"(?<!`)(`+)(?!`)(.*?)(?<!`)\1(?!`)")
_INLINE_LINK = re.compile(r"\[([^\]]*)\]\(")


def _link_labels(text: str) -> str:
    parts: list[str] = []
    cursor = 0
    while cursor < len(text):
        code = _CODE_SPAN.match(text, cursor)
        if code:
            parts.append(code[0])
            cursor = code.end()
            continue
        link = _INLINE_LINK.match(text, cursor)
        if link:
            depth = 1
            end = link.end()
            while end < len(text) and depth:
                if text[end] == "\\":
                    end += 2
                    continue
                if text[end] == "(":
                    depth += 1
                elif text[end] == ")":
                    depth -= 1
                end += 1
            if depth == 0:
                parts.append(link[1])
                cursor = end
                continue
        parts.append(text[cursor])
        cursor += 1
    return "".join(parts)


def _anchor(text: str) -> str:
    text = _link_labels(text)
    # Stripping markup cannot create a token with more NULs than the input contains.
    prefix = "\0" * (text.count("\0") + 1)
    code_contents: list[str] = []

    def protect_code(match: re.Match[str]) -> str:
        code_contents.append(match[2])
        return f"{prefix}{len(code_contents) - 1}Z"

    text = _CODE_SPAN.sub(protect_code, text)
    text = re.sub(r"(\*{1,2}|~~)(.*?)\1", r"\2", text)
    while True:
        normalized = re.sub(r"(?<!\w)(_+)(?!_)(.*?)(?<!_)\1(?!\w)", r"\2", text)
        if normalized == text:
            break
        text = normalized
    text = re.sub(
        re.escape(prefix) + r"(\d+)Z",
        lambda match: code_contents[int(match[1])],
        text,
    )
    return "".join(
        "-" if char == " " else char
        for char in text.lower()
        if char in " -_" or unicodedata.category(char)[0] in "LN"
    )


def replace_section(
    content: str,
    replacement: str,
    selector: str,
    *,
    preset: str,
    contribution: str,
    artifact: str,
) -> str:
    """Replace one ATX section body without rewriting any surrounding text."""
    validate_section_selector("replace-section", selector, present=True)
    headings: list[tuple[int, str, int, int, int]] = []
    fence_marker = ""
    fence_length = 0
    in_html_comment = False
    # Scan past a UTF-8 BOM while keeping offsets in the original content.
    offset = 1 if content.startswith("\ufeff") else 0
    metadata = re.match(r"---[ \t]*(?:\r\n|\r|\n)", content[offset:]) is not None
    for number, line in enumerate(
        re.findall(r"[^\r\n]*(?:\r\n|\r|\n)|[^\r\n]+", content[offset:]), 1
    ):
        start = offset
        offset += len(line)
        text = line.rstrip("\r\n")
        if metadata:
            if number > 1 and re.fullmatch(r"---[ \t]*", text):
                metadata = False
            continue
        if fence_marker:
            closing = re.fullmatch(r" {0,3}(`+|~+)[ \t]*", text)
            if closing and closing[1][0] == fence_marker and len(closing[1]) >= fence_length:
                fence_marker = ""
            continue
        if in_html_comment or re.match(r" {0,3}<!--", text):
            in_html_comment = "-->" not in text
            continue
        opening = re.match(r" {0,3}(`{3,}|~{3,})(.*)$", text)
        if opening and not (opening[1][0] == "`" and "`" in opening[2]):
            fence_marker, fence_length = opening[1][0], len(opening[1])
            continue
        heading = re.fullmatch(r" {0,3}(#{1,6})(?:[ \t]+(.*?)|)[ \t]*", text)
        if heading:
            title = re.sub(r"[ \t]+#+[ \t]*$", "", heading[2] or "").strip(" \t")
            headings.append((len(heading[1]), title, number, start, offset))

    matches = [index for index, heading in enumerate(headings) if _anchor(heading[1]) == selector]
    if len(matches) != 1:
        raise SectionReplacementError({
            "code": "SECTION_NOT_FOUND" if not matches else "SECTION_AMBIGUOUS",
            "preset": preset,
            "contribution": contribution,
            "artifact": artifact,
            "selector": selector,
            "match_count": len(matches),
            "candidates": [
                {"heading": headings[index][1], "line": headings[index][2]}
                for index in matches
            ],
            "remediation": (
                "Check the selector and current target headings."
                if not matches else "Make the target heading anchors unique."
            ),
        })

    index = matches[0]
    level, _, _, _, body_start = headings[index]
    body_end = next(
        (heading[3] for heading in headings[index + 1:] if heading[0] <= level),
        len(content),
    )
    if (
        replacement
        and body_start == len(content)
        and not content.endswith(("\n", "\r"))
        and not replacement.startswith(("\n", "\r"))
    ):
        last_newline = content.rfind("\n")
        separator = "\r\n" if last_newline > 0 and content[last_newline - 1] == "\r" else "\n"
        replacement = separator + replacement
    if (
        replacement
        and body_end < len(content)
        and not replacement.endswith(("\n", "\r"))
    ):
        # Keep the following heading on its own line, using the line ending
        # that already precedes it in the target.
        replacement += "\r\n" if content.endswith("\r\n", 0, body_end) else content[body_end - 1]
    return content[:body_start] + replacement + content[body_end:]


def _main() -> int:
    import argparse
    import sys

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("selector")
    parser.add_argument("replacement", type=Path)
    parser.add_argument("--preset", required=True)
    parser.add_argument("--artifact", required=True)
    parser.add_argument("--input", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--selector-base64", action="store_true")
    args = parser.parse_args()
    try:
        content = args.input.read_bytes() if args.input else sys.stdin.buffer.read()
        result = replace_section(
            content.decode("utf-8"), args.replacement.read_bytes().decode("utf-8"),
            base64.b64decode(args.selector, validate=True).decode("utf-8")
            if args.selector_base64 else args.selector,
            preset=args.preset, contribution=str(args.replacement),
            artifact=args.artifact,
        ).encode("utf-8")
        if args.output:
            args.output.write_bytes(result)
        else:
            sys.stdout.buffer.write(result)
    except (OSError, UnicodeError, ValueError) as exc:
        print(str(exc), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(_main())


===== ARQUIVO: src/specify_cli/mcp_version.py =====
"""MCP adapter for the shared ``version`` operation."""

from __future__ import annotations

import logging
from dataclasses import dataclass
from typing import Literal

from mcp.server import MCPServer
from mcp.types import CallToolResult, TextContent, ToolAnnotations
from pydantic import BaseModel, ConfigDict, ValidationError

from ._operation_version import VERSION_OPERATION, VersionResult, collect_version_result

logger = logging.getLogger(__name__)
_INVALID_RESULT_MESSAGE = "The version operation returned an invalid result."
_INTERNAL_ERROR_MESSAGE = "Unable to collect version information."
_TOOL_DESCRIPTION = (
    "Return the installed Spec Kit CLI version, runtime, system, and "
    "feature capabilities."
)


@dataclass(frozen=True)
class VersionToolInventory:
    """Authoritative MCP inventory record for the version operation."""

    operation_id: Literal["version"]
    cli_path: Literal["specify version"]
    mcp_tool_name: Literal["specify_version"]
    contract_version: Literal["1"]
    disposition: Literal["available"]
    disposition_reason: None
    capabilities: frozenset[Literal["local-read"]]
    network_access: Literal["none"]


VERSION_TOOL = VersionToolInventory(
    operation_id=VERSION_OPERATION.operation_id,
    cli_path="specify version",
    mcp_tool_name="specify_version",
    contract_version=VERSION_OPERATION.contract_version,
    disposition="available",
    disposition_reason=None,
    capabilities=VERSION_OPERATION.capabilities,
    network_access=VERSION_OPERATION.network_access,
)


class VersionRuntimeResult(BaseModel):
    """Runtime portion of the MCP version result."""

    model_config = ConfigDict(extra="forbid")

    python: str
    openssl: str | None


class VersionSystemResult(BaseModel):
    """System portion of the MCP version result."""

    model_config = ConfigDict(extra="forbid")

    platform: str
    architecture: str
    os_version: str


class VersionToolResult(BaseModel):
    """Typed structured result returned by ``specify_version``."""

    model_config = ConfigDict(extra="forbid")

    cli_version: str
    runtime: VersionRuntimeResult
    system: VersionSystemResult
    features: dict[str, bool]


class _InvalidOperationResult(Exception):
    """The shared operation returned an incomplete or invalid typed result."""


def _tool_error(code: str, message: str) -> CallToolResult:
    payload = {
        "error": {
            "code": code,
            "message": message,
            "details": {},
        }
    }
    return CallToolResult(
        content=[TextContent(type="text", text=f"{code}: {message}")],
        structuredContent=payload,
        isError=True,
    )


def _convert_result(result: VersionResult) -> VersionToolResult:
    if result.runtime is None or result.system is None:
        raise _InvalidOperationResult

    try:
        return VersionToolResult.model_validate(
            {
                "cli_version": result.cli_version,
                "runtime": {
                    "python": result.runtime.python,
                    "openssl": result.runtime.openssl,
                },
                "system": {
                    "platform": result.system.platform,
                    "architecture": result.system.architecture,
                    "os_version": result.system.os_version,
                },
                "features": result.features,
            },
            strict=True,
        )
    except ValidationError as exc:
        raise _InvalidOperationResult from exc


def specify_version() -> VersionToolResult:
    """Return installed CLI, runtime, system, and feature information."""
    try:
        return _convert_result(collect_version_result())
    except _InvalidOperationResult:
        return _tool_error("invalid_operation_result", _INVALID_RESULT_MESSAGE)
    except Exception:
        logger.exception("Unexpected failure in the version MCP adapter.")
        return _tool_error("internal_error", _INTERNAL_ERROR_MESSAGE)


def _forbid_unexpected_arguments(server: MCPServer) -> None:
    tool = server._tool_manager.get_tool(VERSION_TOOL.mcp_tool_name)
    if tool is None:  # pragma: no cover - registration immediately precedes this
        raise RuntimeError(f"Tool registration failed: {VERSION_TOOL.mcp_tool_name}")

    # MCP SDK argument models ignore extras by default, despite publishing an
    # empty schema for a no-argument callable.
    argument_model = tool.fn_metadata.arg_model
    argument_model.model_config["extra"] = "forbid"
    argument_model.model_rebuild(force=True)
    tool.parameters = argument_model.model_json_schema(by_alias=True)


def register(server: MCPServer) -> None:
    """Register the first-class ``specify_version`` MCP tool exactly once."""
    if server._tool_manager.get_tool(VERSION_TOOL.mcp_tool_name) is not None:
        raise ValueError(f"MCP tool name collision: {VERSION_TOOL.mcp_tool_name}")

    server.add_tool(
        specify_version,
        name=VERSION_TOOL.mcp_tool_name,
        description=_TOOL_DESCRIPTION,
        annotations=ToolAnnotations(
            readOnlyHint=True,
            idempotentHint=True,
            openWorldHint=False,
        ),
        structured_output=True,
    )
    _forbid_unexpected_arguments(server)


===== ARQUIVO: src/specify_cli/shared_infra.py =====
"""Shared Spec Kit infrastructure installation helpers."""

from __future__ import annotations

import contextlib
import hashlib
import hmac
import logging
import os
import re
from pathlib import Path
from typing import Any

from .file_helper import FileHelper, SymlinkDeniedError
from .integrations.base import IntegrationBase
from .integrations.manifest import IntegrationManifest

logger = logging.getLogger(__name__)

# Managed ``.specify/.gitignore``. Keeps machine-local Spec Kit state out of
# version control while leaving shareable project files (specs, constitution,
# templates, scripts, extension config) tracked. Patterns are relative to the
# ``.specify/`` directory the file lives in.
SPECIFY_GITIGNORE_CONTENT = """\
# Machine-local Spec Kit state — not meant to be shared.
# Managed by the Specify CLI; safe to edit (your changes are preserved on refresh).

# Local pointer to the current feature directory. Rewritten every time you
# switch features, so it is per-checkout state rather than something to share.
feature.json

# Per-machine extension config overrides.
extensions/*/local-config.yml

# Executable adapter packages and their per-checkout provenance registry.
# Execution consent is stored separately in the user's local trust registry.
integrations/packages/
integrations/packages.json
"""

# Matches a SHA-256 digest in its normalized form: exactly 64 hexadecimal
# characters. Callers lowercase the declared value before matching (see
# ``expected_hex = raw.lower()`` below), so an uppercase digest is accepted and
# normalized rather than rejected.
_SHA256_HEX_RE = re.compile(r"^[0-9a-f]{64}$")


def verify_archive_sha256(
    data: bytes,
    expected: str | None,
    name: str,
    error_cls: type[Exception],
) -> None:
    """Verify downloaded archive bytes against a catalog-declared SHA-256.

    Catalog entries may pin the expected digest of their release archive in a
    ``sha256`` field (optionally prefixed with ``"sha256:"``). When present, the
    downloaded bytes must match before they are written to disk and installed,
    so a corrupted or tampered archive is rejected even though the transport was
    HTTPS. Entries without a declared digest are accepted unchanged, keeping the
    check backwards compatible.

    Args:
        data: The raw downloaded archive bytes.
        expected: The catalog-declared SHA-256 hex digest, or ``None``.
        name: The extension/preset id, used in the error message.
        error_cls: Exception type to raise on mismatch (e.g. ``ExtensionError``).

    Raises:
        error_cls: If ``expected`` is provided and is not a well-formed
            SHA-256 hex digest, or does not match ``data``.
    """
    # Skip only when no digest is declared at all (``None``). A declared but
    # empty/blank value (e.g. ``sha256: ""``) is an authoring error, not an
    # opt-out: let it fall through to the format check below so it is rejected
    # rather than silently disabling verification.
    if expected is None:
        logger.debug(
            "No sha256 declared for %r; archive integrity was not verified.",
            name,
        )
        return
    # Strip *only* a literal ``sha256:`` algorithm prefix (case-insensitive).
    # Any other prefix is part of the value and must not be silently dropped,
    # otherwise a malformed or wrong-algorithm digest (e.g. ``md5:...``) would
    # be quietly accepted as if it were a valid SHA-256.
    raw = str(expected).strip()
    if raw[:7].lower() == "sha256:":
        raw = raw[7:].strip()
    expected_hex = raw.lower()
    if not _SHA256_HEX_RE.match(expected_hex):
        raise error_cls(
            f"Invalid sha256 declared for {name!r}: expected 64 hexadecimal "
            f"characters (optionally prefixed with 'sha256:'), got "
            f"{expected!r}."
        )
    actual_hex = hashlib.sha256(data).hexdigest()
    # Constant-time comparison: both sides are fixed-length hex digests, so use
    # ``hmac.compare_digest`` to avoid leaking information through timing.
    if not hmac.compare_digest(actual_hex, expected_hex):
        raise error_cls(
            f"Integrity check failed for {name!r}: the catalog declares "
            f"sha256 {expected_hex}, but the downloaded archive is "
            f"{actual_hex}. The archive may be corrupted or tampered with."
        )


class SymlinkedSharedPathError(ValueError):
    """Raised when a shared infrastructure path or ancestor is a symlink.

    Distinct from other unsafe-path errors so callers can preserve symlinked
    destinations as customizations while still letting genuine safety errors
    (e.g. path escape, not-a-directory) propagate and abort the operation.
    """


def load_speckit_manifest(
    project_path: Path,
    *,
    version: str,
    console: Any | None = None,
) -> IntegrationManifest:
    """Load the shared infrastructure manifest, preserving existing entries."""
    manifest_path = project_path / ".specify" / "integrations" / "speckit.manifest.json"
    if manifest_path.exists():
        try:
            manifest = IntegrationManifest.load("speckit", project_path)
            manifest.version = version
            return manifest
        except (ValueError, FileNotFoundError, OSError, UnicodeDecodeError) as exc:
            if console is not None:
                console.print(
                    f"[yellow]Warning:[/yellow] Could not read shared infrastructure "
                    f"manifest at {manifest_path}: {exc}"
                )
                console.print(
                    "A new shared manifest will be created; previously tracked "
                    "shared files may be treated as untracked."
                )
    return IntegrationManifest("speckit", project_path, version=version)


def shared_templates_source(
    *,
    core_pack: Path | None,
    repo_root: Path,
) -> Path:
    """Return the bundled/source shared templates directory."""
    if core_pack and (core_pack / "templates").is_dir():
        return core_pack / "templates"
    return repo_root / "templates"


def shared_scripts_source(
    *,
    core_pack: Path | None,
    repo_root: Path,
) -> Path:
    """Return the bundled/source shared scripts directory."""
    if core_pack and (core_pack / "scripts").is_dir():
        return core_pack / "scripts"
    return repo_root / "scripts"


def _shared_destination_label(project_path: Path, dest: Path) -> str:
    try:
        return dest.relative_to(project_path).as_posix()
    except ValueError:
        return str(dest)


def _shared_relative_path(project_path: Path, dest: Path) -> Path:
    try:
        rel = dest.relative_to(project_path)
    except ValueError:
        label = _shared_destination_label(project_path, dest)
        raise ValueError(f"Shared infrastructure path escapes project root: {label}") from None

    if rel.is_absolute() or ".." in rel.parts:
        label = _shared_destination_label(project_path, dest)
        raise ValueError(f"Shared infrastructure path escapes project root: {label}")
    return rel


def _ensure_safe_shared_directory(
    project_path: Path,
    directory: Path,
    *,
    create: bool = True,
    context: str = "shared infrastructure directory",
) -> None:
    """Create a shared infra directory without following symlinked parents."""
    from .integrations._file_changes import directory_created

    root = project_path.resolve()
    rel = _shared_relative_path(project_path, directory)
    current = project_path

    for part in rel.parts:
        current = current / part
        label = _shared_destination_label(project_path, current)
        if current.is_symlink():
            raise SymlinkedSharedPathError(f"Refusing to use symlinked {context}: {label}")
        if current.exists():
            if not current.is_dir():
                raise ValueError(f"{context.capitalize()} path is not a directory: {label}")
            try:
                current.resolve().relative_to(root)
            except (OSError, ValueError):
                raise ValueError(f"{context.capitalize()} escapes project root: {label}") from None
            continue
        if not create:
            raise ValueError(f"{context.capitalize()} does not exist: {label}")
        current.mkdir()
        directory_created(current)
        if current.is_symlink():
            raise SymlinkedSharedPathError(f"Refusing to use symlinked {context}: {label}")
        try:
            current.resolve().relative_to(root)
        except (OSError, ValueError):
            raise ValueError(f"{context.capitalize()} escapes project root: {label}") from None


def _validate_safe_shared_directory(project_path: Path, directory: Path) -> None:
    """Validate existing directory parents while allowing missing directories."""
    root = project_path.resolve()
    rel = _shared_relative_path(project_path, directory)
    current = project_path

    for part in rel.parts:
        current = current / part
        label = _shared_destination_label(project_path, current)
        if current.is_symlink():
            raise SymlinkedSharedPathError(f"Refusing to use symlinked shared infrastructure directory: {label}")
        if not current.exists():
            continue
        if not current.is_dir():
            raise ValueError(f"Shared infrastructure directory path is not a directory: {label}")
        try:
            current.resolve().relative_to(root)
        except (OSError, ValueError):
            raise ValueError(f"Shared infrastructure directory escapes project root: {label}") from None


@contextlib.contextmanager
def _exclusive_project_lock(project_root: Path, lock_name: str, *, context: str):
    """Hold an exclusive inter-process lock on ``.specify/<lock_name>``.

    Callers use one lock file per mutable project resource so that its
    directory and registry changes are serialized across processes. Every
    failure to acquire the lock is raised as ``OSError``.
    """
    project_root = Path(project_root)
    lock_dir = project_root / ".specify"
    try:
        _ensure_safe_shared_directory(
            project_root, lock_dir, context=f"{context} lock directory"
        )
    except ValueError as exc:
        raise OSError(str(exc)) from exc
    lock_file = lock_dir / lock_name
    if lock_file.is_symlink():
        raise OSError(f"Refusing to use symlinked {context} lock: {lock_file}")

    flags = os.O_RDWR | os.O_CREAT
    flags |= getattr(os, "O_NOFOLLOW", 0)
    flags |= getattr(os, "O_CLOEXEC", 0)
    fd = os.open(lock_file, flags, 0o600)
    try:
        if lock_file.is_symlink():
            raise OSError(f"Refusing to use symlinked {context} lock: {lock_file}")
        # Call the lock primitives through their modules so tests can observe
        # contention by patching ``msvcrt.locking`` / ``fcntl.flock``.
        if os.name == "nt":
            import errno
            import msvcrt
            import time

            if os.fstat(fd).st_size == 0:
                os.write(fd, b"\0")
            while True:
                os.lseek(fd, 0, os.SEEK_SET)
                try:
                    msvcrt.locking(fd, msvcrt.LK_NBLCK, 1)
                    break
                except OSError as exc:
                    if exc.errno not in (errno.EACCES, errno.EDEADLK):
                        raise
                    time.sleep(0.05)
        else:
            import fcntl

            fcntl.flock(fd, fcntl.LOCK_EX)
        yield
    finally:
        os.close(fd)


def _ensure_safe_shared_destination(
    project_path: Path,
    dest: Path,
    *,
    parent_must_exist: bool = True,
) -> None:
    """Refuse shared infra writes that would escape or follow symlinks."""
    root = project_path.resolve()
    _shared_relative_path(project_path, dest)
    if parent_must_exist:
        _ensure_safe_shared_directory(project_path, dest.parent, create=False)
    else:
        _validate_safe_shared_directory(project_path, dest.parent)
    label = _shared_destination_label(project_path, dest)
    if dest.is_symlink():
        raise SymlinkedSharedPathError(f"Refusing to overwrite symlinked shared infrastructure path: {label}")

    if dest.exists():
        try:
            dest.resolve().relative_to(root)
        except (OSError, ValueError):
            raise ValueError(f"Shared infrastructure destination escapes project root: {label}") from None


def _shared_script_mode(src_path: Path, content: bytes) -> int:
    """Return the mode a shared script is written with.

    Packaged scripts are 0644. A POSIX shell script that starts with a shebang
    and no execute bit yet gets one for each class that can read it (always for
    the owner), the rule ``ensure_executable_scripts`` applies, so a refresh that
    rewrites it leaves it runnable without a separate chmod pass. A script that
    already has an execute bit keeps its mode.
    """
    mode = src_path.stat().st_mode & 0o777
    if (
        os.name != "nt"
        and src_path.suffix == ".sh"
        and content.startswith(b"#!")
        and not mode & 0o111
    ):
        mode |= ((mode & 0o444) >> 2) | 0o100
    return mode


def _write_shared_text(project_path: Path, dest: Path, content: str) -> None:
    _write_shared_bytes(project_path, dest, content.encode("utf-8"))


def _write_shared_bytes(
    project_path: Path,
    dest: Path,
    content: bytes,
    *,
    mode: int = 0o644,
) -> None:
    _ensure_safe_shared_destination(project_path, dest)
    from .integrations._file_changes import changing_file

    # Shared infrastructure refuses links even in projects that opt in elsewhere.
    with FileHelper(project_path) as files, changing_file(dest):
        try:
            files.write_bytes(_shared_relative_path(project_path, dest), content, mode=mode)
        except SymlinkDeniedError as exc:
            raise SymlinkedSharedPathError(str(exc)) from exc


_BASH_FORMAT_COMMAND_RE = re.compile(
    r"\$\(\s*format_speckit_command\s+(['\"]?)([A-Za-z0-9_.-]+)\1(?:\s+[^)]*)?\)"
)
_POWERSHELL_FORMAT_COMMAND_RE = re.compile(
    r"Format-SpecKitCommand\s+-CommandName\s+(['\"])([A-Za-z0-9_.-]+)\1(?:\s+-RepoRoot\s+[^\r\n]+)?"
)
_PYTHON_FORMAT_COMMAND_RETURN_RE = re.compile(
    r'return f"/speckit\{separator\}\{name\}"'
)
_BASH_FORMATTER_RETURN_RE = re.compile(
    r'''printf '/speckit%s%s\\n' "\$separator" "\$command_name"'''
)
_POWERSHELL_FORMATTER_RETURN_RE = re.compile(
    r'return "/speckit\$separator\$name"'
)


def _format_speckit_command(
    command_name: str, separator: str, prefix: str = "/"
) -> str:
    name = command_name.strip().lstrip("/")
    if name.startswith("speckit."):
        name = name[len("speckit.") :]
    elif name.startswith("speckit-"):
        name = name[len("speckit-") :]
    name = name.replace(".", separator)
    return f"{prefix}speckit{separator}{name}"


def _resolve_dynamic_command_refs(
    content: str, separator: str, prefix: str = "/"
) -> str:
    """Render script runtime command helpers for managed shared infra copies."""

    bash_prefix = r"\$" if prefix == "$" else prefix
    content = _BASH_FORMAT_COMMAND_RE.sub(
        lambda match: _format_speckit_command(
            match.group(2), separator, bash_prefix
        ),
        content,
    )
    content = _POWERSHELL_FORMAT_COMMAND_RE.sub(
        lambda match: f"'{_format_speckit_command(match.group(2), separator, prefix)}'",
        content,
    )
    content = _BASH_FORMATTER_RETURN_RE.sub(
        f'''printf '{prefix}speckit%s%s\\\\n' "$separator" "$command_name"''',
        content,
    )
    powershell_prefix = "`$" if prefix == "$" else prefix
    content = _POWERSHELL_FORMATTER_RETURN_RE.sub(
        f'return "{powershell_prefix}speckit$separator$name"',
        content,
    )
    return _PYTHON_FORMAT_COMMAND_RETURN_RE.sub(
        f'return f"{prefix}speckit{{separator}}{{name}}"',
        content,
    )


def refresh_shared_templates(
    project_path: Path,
    *,
    version: str,
    core_pack: Path | None,
    repo_root: Path,
    console: Any,
    invoke_separator: str,
    invoke_prefix: str = "/",
    force: bool = False,
) -> None:
    """Refresh default-sensitive shared templates without touching scripts."""
    templates_src = shared_templates_source(core_pack=core_pack, repo_root=repo_root)
    if not templates_src.is_dir():
        return

    manifest = load_speckit_manifest(project_path, version=version, console=console)
    tracked_files = manifest.files
    modified = set(manifest.check_modified())
    skipped_files: list[str] = []
    planned_updates: list[tuple[Path, str, str]] = []

    dest_templates = project_path / ".specify" / "templates"
    _ensure_safe_shared_directory(project_path, dest_templates)
    for src in templates_src.iterdir():
        if not src.is_file() or src.name == "vscode-settings.json" or src.name.startswith("."):
            continue

        dst = dest_templates / src.name
        _ensure_safe_shared_destination(project_path, dst)
        rel = dst.relative_to(project_path).as_posix()
        if dst.exists() and not force:
            if rel not in tracked_files or rel in modified or manifest.is_recovered(rel):
                # Never overwrite a recovered (pre-existing user) file without
                # --force, matching install_shared_infra's is_recovered gate
                # (#2918). Without this, refresh clobbers user content.
                skipped_files.append(rel)
                continue

        content = src.read_text(encoding="utf-8")
        content = IntegrationBase.resolve_command_refs(
            content, invoke_separator, invoke_prefix
        )
        planned_updates.append((dst, rel, content))

    for dst, rel, content in planned_updates:
        _write_shared_text(project_path, dst, content)
        manifest.record_existing(rel)

    manifest.save()

    if skipped_files:
        console.print(
            f"[yellow]⚠[/yellow]  {len(skipped_files)} modified, untracked, or preserved (recovered) shared template file(s) were not updated:"
        )
        for rel in skipped_files:
            console.print(f"    {rel}")


def script_variant_dirs(script_type: str) -> tuple[str, ...]:
    """Return the ``scripts/`` variant directories installed for *script_type*."""
    if script_type == "py":
        return ("python", "powershell" if os.name == "nt" else "bash")
    return ("bash" if script_type == "sh" else "powershell",)


def install_shared_infra(
    project_path: Path,
    script_type: str,
    *,
    version: str,
    core_pack: Path | None,
    repo_root: Path,
    console: Any,
    force: bool = False,
    invoke_separator: str = ".",
    invoke_prefix: str = "/",
    refresh_managed: bool = False,
    refresh_hint: str | None = None,
) -> bool:
    """Install shared scripts and templates into *project_path*.

    When ``refresh_managed`` is True, files whose on-disk hash still matches
    the previously recorded manifest hash are overwritten with the bundled
    version. Files whose hash diverges are treated as user customizations and
    preserved with a warning. ``force=True`` overwrites every regular file
    (symlinks and symlinked-parent destinations are always preserved with a
    warning — the safe-destination check refuses to follow them so writes
    cannot escape the project root). ``refresh_hint`` is shown after the
    customization warning to tell the user which flag would overwrite their
    customizations.
    """
    from .integrations.manifest import _sha256, _validate_rel_path

    manifest = load_speckit_manifest(project_path, version=version, console=console)
    prior_hashes = dict(manifest.files)

    def _is_managed(rel: str, dst: Path) -> bool:
        expected = prior_hashes.get(rel)
        if not expected or not dst.is_file() or dst.is_symlink():
            return False
        if manifest.is_recovered(rel):
            return False
        try:
            return _sha256(dst) == expected
        except OSError:
            return False

    skipped_files: list[str] = []
    preserved_user_files: list[str] = []
    symlinked_files: list[str] = []
    planned_copies: list[tuple[Path, str, bytes, int]] = []
    planned_templates: list[tuple[Path, str, str]] = []
    # Track every shared path the current bundle produces so we can detect
    # manifest entries the core no longer ships (stale-script cleanup, #3076).
    seen_rels: set[str] = set()
    scanned_variant_dirs: set[str] = set()
    variant_dirs = script_variant_dirs(script_type)

    def _decide_overwrite(rel: str, dst: Path) -> tuple[bool, str | None]:
        """Return (write, bucket) where bucket is 'skip', 'preserved', or None."""
        if not dst.exists():
            return True, None
        if force:
            return True, None
        if refresh_managed:
            if _is_managed(rel, dst):
                return True, None
            if rel in prior_hashes:
                return False, "preserved"
            return False, "skip"
        return False, "skip"

    def _safe_dest_or_bucket(dst: Path, rel: str, *, parent_must_exist: bool = True) -> bool:
        """Run the safe-destination check and bucket symlinked paths.

        Returns True when the destination is safe to consider (write or skip).
        Returns False (and records *rel* under ``symlinked_files``) when the
        destination or any of its ancestors is a symlink — those paths can't
        be written to safely, but they shouldn't abort the whole switch
        either. They're surfaced as a separate "symlinked" warning bucket.

        Other unsafe-path errors (e.g. path escape, parent-not-a-directory)
        are NOT caught here: they re-raise so the operation aborts, since
        treating them as "symlinked" would mask security-relevant failures.
        """
        try:
            _ensure_safe_shared_destination(project_path, dst, parent_must_exist=parent_must_exist)
        except SymlinkedSharedPathError:
            symlinked_files.append(rel)
            return False
        return True

    def _ensure_or_bucket_dir(directory: Path) -> bool:
        """Create *directory* unless an ancestor is symlinked.

        Returns True when the directory is safe to use. Returns False (and
        records the path under ``symlinked_files``) when a symlink ancestor
        forces us to skip the whole subtree. Other unsafe-path errors
        (escape, not-a-directory) re-raise so the operation aborts.
        """
        try:
            _ensure_safe_shared_directory(project_path, directory)
        except SymlinkedSharedPathError:
            symlinked_files.append(directory.relative_to(project_path).as_posix())
            return False
        return True

    scripts_src = shared_scripts_source(core_pack=core_pack, repo_root=repo_root)
    if scripts_src.is_dir():
        dest_scripts = project_path / ".specify" / "scripts"
        if _ensure_or_bucket_dir(dest_scripts):
            for variant_dir in variant_dirs:
                variant_src = scripts_src / variant_dir
                if not variant_src.is_dir():
                    continue
                dest_variant = dest_scripts / variant_dir
                if not _ensure_or_bucket_dir(dest_variant):
                    continue
                section_engine = Path(__file__).with_name("markdown_sections.py")
                sources = list(variant_src.rglob("*"))
                if any(path.name in ("common.sh", "common.ps1", "common.py") for path in sources):
                    sources.append(section_engine)
                for src_path in sources:
                    if not src_path.is_file():
                        continue
                    # Python bytecode caches are local artifacts, not
                    # workflow scripts — never install them.
                    if "__pycache__" in src_path.parts:
                        continue
                    # Mark scanned only once a real source file is seen. An
                    # empty (or symlink-skipped) variant stays untracked, so
                    # stale-cleanup cannot treat its managed scripts as obsolete.
                    scanned_variant_dirs.add(variant_dir)

                    rel_path = (
                        Path(src_path.name) if src_path == section_engine
                        else src_path.relative_to(variant_src)
                    )
                    dst_path = dest_variant / rel_path
                    rel = dst_path.relative_to(project_path).as_posix()
                    seen_rels.add(rel)
                    if not _safe_dest_or_bucket(dst_path, rel, parent_must_exist=False):
                        continue
                    write, bucket = _decide_overwrite(rel, dst_path)
                    if not write:
                        if bucket == "preserved":
                            preserved_user_files.append(rel)
                        else:
                            skipped_files.append(rel)
                            # Record the existing-on-disk file in the manifest so a
                            # fresh manifest run against an already-populated
                            # ``.specify/`` tree does not silently drop it (#2107).
                            # ``prior_hashes`` is the function-scope snapshot taken
                            # at entry, so this membership check is O(1) and avoids
                            # the repeated ``dict(self._files)`` copy that
                            # ``manifest.files`` performs on every access.
                            if dst_path.is_file() and rel not in prior_hashes:
                                try:
                                    manifest.record_existing(rel, recovered=True)
                                except (OSError, ValueError) as exc:
                                    # Tolerate races / permission issues / non-file
                                    # collisions so one weird path does not abort
                                    # the whole install.
                                    console.print(
                                        f"[yellow]⚠[/yellow]  could not record {rel} in manifest: {exc}"
                                    )
                        continue

                    if not _ensure_or_bucket_dir(dst_path.parent):
                        continue
                    content = src_path.read_text(encoding="utf-8")
                    content = IntegrationBase.resolve_command_refs(
                        content, invoke_separator, invoke_prefix
                    )
                    content = _resolve_dynamic_command_refs(
                        content, invoke_separator, invoke_prefix
                    )
                    data = content.encode("utf-8")
                    planned_copies.append(
                        (dst_path, rel, data, _shared_script_mode(src_path, data))
                    )

    templates_src = shared_templates_source(core_pack=core_pack, repo_root=repo_root)
    if templates_src.is_dir():
        dest_templates = project_path / ".specify" / "templates"
        if _ensure_or_bucket_dir(dest_templates):
            for src in templates_src.iterdir():
                if not src.is_file() or src.name == "vscode-settings.json" or src.name.startswith("."):
                    continue

                dst = dest_templates / src.name
                rel = dst.relative_to(project_path).as_posix()
                seen_rels.add(rel)
                if not _safe_dest_or_bucket(dst, rel):
                    continue
                write, bucket = _decide_overwrite(rel, dst)
                if not write:
                    if bucket == "preserved":
                        preserved_user_files.append(rel)
                    else:
                        skipped_files.append(rel)
                        # Record the existing-on-disk template in the manifest so a
                        # fresh manifest run against an already-populated
                        # ``.specify/`` tree does not silently drop it (#2107).
                        # ``prior_hashes`` is the function-scope snapshot taken at
                        # entry, so this membership check is O(1) and avoids the
                        # repeated ``dict(self._files)`` copy that ``manifest.files``
                        # performs on every access.
                        if dst.is_file() and rel not in prior_hashes:
                            try:
                                manifest.record_existing(rel, recovered=True)
                            except (OSError, ValueError) as exc:
                                # Tolerate races / permission issues / non-file
                                # collisions so one weird path does not abort
                                # the whole install.
                                console.print(
                                    f"[yellow]⚠[/yellow]  could not record {rel} in manifest: {exc}"
                                )
                    continue

                content = src.read_text(encoding="utf-8")
                content = IntegrationBase.resolve_command_refs(
                    content, invoke_separator, invoke_prefix
                )
                planned_templates.append((dst, rel, content))

    # Managed ``.specify/.gitignore`` — keeps machine-local state (the
    # ``feature.json`` pointer and per-machine ``local-config.yml`` overrides)
    # out of git while leaving everything else shareable. Routed through the
    # same overwrite/skip/preserve policy as templates so ``--force`` refreshes
    # it and user edits are preserved. Like every other shared-infra file it is
    # tracked in ``speckit.manifest.json`` (not the per-integration manifest) and
    # is therefore intentionally left in place by ``integration uninstall``.
    specify_dir = project_path / ".specify"
    if _ensure_or_bucket_dir(specify_dir):
        gitignore_dst = specify_dir / ".gitignore"
        gitignore_rel = gitignore_dst.relative_to(project_path).as_posix()
        seen_rels.add(gitignore_rel)
        if _safe_dest_or_bucket(gitignore_dst, gitignore_rel):
            write, bucket = _decide_overwrite(gitignore_rel, gitignore_dst)
            if write:
                planned_templates.append(
                    (gitignore_dst, gitignore_rel, SPECIFY_GITIGNORE_CONTENT)
                )
            elif bucket == "preserved":
                preserved_user_files.append(gitignore_rel)
            else:
                skipped_files.append(gitignore_rel)
                if gitignore_dst.is_file() and gitignore_rel not in prior_hashes:
                    try:
                        manifest.record_existing(gitignore_rel, recovered=True)
                    except (OSError, ValueError) as exc:
                        console.print(
                            f"[yellow]⚠[/yellow]  could not record {gitignore_rel} in manifest: {exc}"
                        )

    for dst_path, rel, content, mode in planned_copies:
        if not _ensure_or_bucket_dir(dst_path.parent):
            continue
        _write_shared_bytes(project_path, dst_path, content, mode=mode)
        manifest.record_existing(rel)

    for dst, rel, content in planned_templates:
        _write_shared_text(project_path, dst, content)
        manifest.record_existing(rel)

    if skipped_files:
        console.print(
            f"[yellow]⚠[/yellow]  {len(skipped_files)} shared infrastructure path(s) already exist and were not updated:"
        )
        for path in skipped_files:
            console.print(f"    {path}")
        if refresh_managed and refresh_hint:
            console.print(refresh_hint)
        else:
            console.print(
                "To refresh shared infrastructure, run "
                "[cyan]specify init --here --force[/cyan] or "
                "[cyan]specify integration upgrade --force[/cyan]."
            )

    if symlinked_files:
        console.print(
            f"[yellow]⚠[/yellow]  Skipped {len(symlinked_files)} symlinked shared "
            "infrastructure path(s) — symlinks are never overwritten because they "
            "may resolve outside the project root:"
        )
        for path in symlinked_files:
            console.print(f"    {path}")
        console.print(
            "To restore the bundled version, remove or replace the symlink manually, "
            "then re-run the command."
        )

    if preserved_user_files:
        console.print(
            f"[yellow]⚠[/yellow]  Preserved {len(preserved_user_files)} customized shared "
            "infrastructure file(s) (hash differs from previous install):"
        )
        for path in preserved_user_files:
            console.print(f"    {path}")
        if refresh_hint:
            console.print(refresh_hint)

    # Remove stale managed scripts: paths a previous install recorded that the
    # current core no longer ships — e.g. the legacy
    # ``scripts/<variant>/update-agent-context.sh`` superseded by the bundled
    # agent-context extension. Left behind, such an orphan can crash when it
    # sources a refreshed ``common.sh`` (#3076). Only run when the script source
    # was actually scanned (so a missing/empty source never triggers mass
    # deletion), scoped to the selected variants, and only for *managed* copies —
    # a user-customized file (hash diverges), a symlink, or a recovered entry is
    # preserved by ``_is_managed``.
    if scanned_variant_dirs:
        stale_removed: list[str] = []
        script_prefixes = tuple(
            f".specify/scripts/{variant_dir}/" for variant_dir in scanned_variant_dirs
        )
        for rel in list(prior_hashes):
            if rel in seen_rels or not rel.startswith(script_prefixes):
                continue
            # Guard corrupted/hand-edited manifest keys BEFORE any filesystem
            # access: absolute, ``..``, or (on Windows) drive-relative keys such
            # as ``C:tmp`` are not ``is_absolute()`` yet discard the project root
            # when joined. The lexical check is a fast reject; ``_validate_rel_path``
            # resolves the join and confirms containment, catching the rest. A key
            # that still escapes is *skipped*, never turned into an install-time
            # hard failure. Mirrors IntegrationManifest.is_recovered / remove.
            rel_path = Path(rel)
            if rel_path.is_absolute() or ".." in rel_path.parts:
                continue
            try:
                _validate_rel_path(rel_path, project_path)
            except ValueError:
                continue
            dst = project_path / rel_path
            # Already gone from disk but still tracked: drop the orphaned manifest
            # entry so the manifest stays consistent (nothing to unlink).
            if not dst.exists() and not dst.is_symlink():
                manifest.remove(rel)
                continue
            if not _is_managed(rel, dst):
                continue  # user-modified / symlink / recovered → preserve
            # Never unlink through a symlinked ancestor (writes/deletes could
            # escape the project root). The safe-destination check buckets such
            # paths under ``symlinked_files`` and we leave them in place.
            if not _safe_dest_or_bucket(dst, rel):
                continue
            try:
                from .integrations._file_changes import after_file_change, before_file_change

                before_file_change(dst, removal=True)
                dst.unlink()
                after_file_change(dst)
            except OSError as exc:
                console.print(f"[yellow]⚠[/yellow]  could not remove stale {rel}: {exc}")
                continue
            manifest.remove(rel)
            stale_removed.append(rel)

        if stale_removed:
            console.print(
                f"[yellow]⚠[/yellow]  Removed {len(stale_removed)} obsolete shared "
                "script(s) left by a previous install:"
            )
            for path in stale_removed:
                console.print(f"    {path}")

    manifest.save()
    return True


===== ARQUIVO: src/specify_cli/authentication/__init__.py =====
"""Authentication provider registry for multi-platform support.

Credentials are **opt-in only**.  No authentication headers are sent unless
the user creates ``~/.specify/auth.json`` mapping hosts to providers.
Provider classes define *how* to authenticate (Bearer, Basic-PAT, etc.)
while the config file defines *where* and *with what credentials*.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .base import AuthProvider

# Maps provider key → AuthProvider class instance.
AUTH_REGISTRY: dict[str, AuthProvider] = {}


def _register(provider: AuthProvider) -> None:
    """Register a provider instance in the global registry.

    Raises ``ValueError`` for falsy keys and ``KeyError`` for duplicates.
    """
    key = provider.key
    if not key:
        raise ValueError("Cannot register provider with an empty key.")
    if key in AUTH_REGISTRY:
        raise KeyError(f"Provider with key {key!r} is already registered.")
    AUTH_REGISTRY[key] = provider


def get_provider(key: str) -> AuthProvider | None:
    """Return the provider for *key*, or ``None`` if not registered."""
    return AUTH_REGISTRY.get(key)


# -- Register built-in providers -----------------------------------------


def _register_builtins() -> None:
    """Register all built-in authentication providers (alphabetical)."""
    from .azure_devops import AzureDevOpsAuth
    from .bitbucket import BitbucketAuth
    from .github import GitHubAuth

    _register(AzureDevOpsAuth())
    _register(BitbucketAuth())
    _register(GitHubAuth())


_register_builtins()


===== ARQUIVO: src/specify_cli/authentication/azure_devops.py =====
"""Azure DevOps authentication provider."""

from __future__ import annotations

import base64
import json as _json
import os
import shutil
import subprocess
from typing import TYPE_CHECKING

from .._download_security import MAX_JSON_METADATA_BYTES, read_response_limited
from .base import AuthProvider

if TYPE_CHECKING:
    from .config import AuthConfigEntry

# Azure DevOps resource ID for OAuth / Azure AD token acquisition.
_ADO_RESOURCE_ID = "499b84ac-1321-427f-aa17-267ca6975798"


class _TokenResponseTooLarge(Exception):
    """Raised when an Azure AD token response exceeds the bounded read limit."""


def _extract_token(payload: object, key: str) -> str | None:
    """Return a normalized token from a JSON object, or None for other shapes."""
    if not isinstance(payload, dict):
        return None
    token = payload.get(key)
    if not isinstance(token, str):
        return None
    return token.strip() or None


class AzureDevOpsAuth(AuthProvider):
    """Azure DevOps authentication provider.

    Supports four auth schemes:

    * ``basic-pat`` — PAT with empty username, Base64-encoded as ``:<PAT>``
    * ``bearer`` — pre-acquired OAuth / Azure AD token
    * ``azure-cli`` — acquires a token via ``az account get-access-token``
    * ``azure-ad`` — acquires a token via OAuth2 client credentials flow
    """

    key = "azure-devops"
    supported_auth_schemes = ("basic-pat", "bearer", "azure-cli", "azure-ad")

    def auth_headers(self, token: str, auth_scheme: str) -> dict[str, str]:
        """Build the ``Authorization`` header for the given scheme."""
        if auth_scheme == "basic-pat":
            encoded = base64.b64encode(f":{token}".encode("ascii")).decode("ascii")
            return {"Authorization": f"Basic {encoded}"}
        if auth_scheme in ("bearer", "azure-cli", "azure-ad"):
            return {"Authorization": f"Bearer {token}"}
        raise ValueError(
            f"AzureDevOpsAuth does not support auth scheme {auth_scheme!r}"
        )

    def resolve_token(self, entry: AuthConfigEntry) -> str | None:
        """Resolve token, with special handling for azure-cli and azure-ad."""
        if entry.auth == "azure-cli":
            return self._acquire_via_az_cli()
        if entry.auth == "azure-ad":
            return self._acquire_via_client_credentials(entry)
        return super().resolve_token(entry)

    # -- Token acquisition ------------------------------------------------

    @staticmethod
    def _acquire_via_az_cli() -> str | None:
        """Run ``az account get-access-token`` and return the access token."""
        try:
            # Windows: ``subprocess.run`` calls ``CreateProcess``, which does
            # not consult ``PATHEXT``, so a bare ``"az"`` (installed as
            # ``az.cmd``) fails with ``WinError 2`` even after ``az login``.
            # Resolve via ``shutil.which`` (which honors ``PATHEXT``) so the
            # ``.cmd`` shim works. On POSIX this is a harmless lookup that
            # returns the same executable.
            #
            # Require an ABSOLUTE result: on Windows ``shutil.which`` prepends
            # the current directory to the search path (unless
            # ``NoDefaultCurrentDirectoryInExePath`` is set), so a stray
            # ``.\az.cmd`` in the working directory would otherwise be resolved
            # ahead of the real Azure CLI and run for a credential operation. A
            # legitimate install always resolves to an absolute path, so this
            # costs nothing; falling back to the bare ``"az"`` preserves the
            # prior behavior (and the existing OSError path) when ``az`` is
            # absent.
            resolved = shutil.which("az")
            az = resolved if resolved and os.path.isabs(resolved) else "az"
            result = subprocess.run(  # noqa: S603, S607
                [
                    az,
                    "account",
                    "get-access-token",
                    "--resource",
                    _ADO_RESOURCE_ID,
                    "--output",
                    "json",
                ],
                capture_output=True,
                timeout=30,
                check=False,
            )
            if result.returncode != 0:
                return None
            stdout = result.stdout
            if isinstance(stdout, bytes):
                stdout = stdout.decode("utf-8")
            elif not isinstance(stdout, str):
                return None
            payload = _json.loads(stdout)
            return _extract_token(payload, "accessToken")
        except (
            OSError,
            subprocess.TimeoutExpired,
            _json.JSONDecodeError,
            UnicodeDecodeError,
            KeyError,
        ):
            return None

    @staticmethod
    def _acquire_via_client_credentials(entry: AuthConfigEntry) -> str | None:
        """Acquire a token via OAuth2 client credentials flow."""
        import urllib.error
        import urllib.request

        if not entry.tenant_id or not entry.client_id or not entry.client_secret_env:
            return None
        client_secret = os.environ.get(entry.client_secret_env, "").strip()
        if not client_secret:
            return None

        url = (
            f"https://login.microsoftonline.com/{entry.tenant_id}"
            "/oauth2/v2.0/token"
        )
        from urllib.parse import urlencode
        body = urlencode({
            "grant_type": "client_credentials",
            "client_id": entry.client_id,
            "client_secret": client_secret,
            "scope": f"{_ADO_RESOURCE_ID}/.default",
        }).encode("utf-8")

        req = urllib.request.Request(
            url,
            data=body,
            headers={"Content-Type": "application/x-www-form-urlencoded"},
        )
        try:
            from specify_cli.authentication.http import _StripAuthOnRedirect

            def reject_token_redirect(_old_url: str, new_url: str) -> None:
                # A 307/308 redirect preserves this POST body, including the
                # client_secret. Refuse every redirect so credentials cannot
                # leave the fixed Microsoft token endpoint.
                raise urllib.error.URLError(
                    f"Azure AD token request must not be redirected to {new_url}"
                )

            opener = urllib.request.build_opener(
                _StripAuthOnRedirect((), reject_token_redirect)
            )
            with opener.open(req, timeout=30) as resp:  # noqa: S310
                payload = _json.loads(
                    read_response_limited(
                        resp,
                        max_bytes=MAX_JSON_METADATA_BYTES,
                        error_type=_TokenResponseTooLarge,
                        label="Azure DevOps token response",
                    ).decode("utf-8")
                )
                return _extract_token(payload, "access_token")
        except (
            urllib.error.URLError,
            OSError,
            _json.JSONDecodeError,
            UnicodeDecodeError,
            _TokenResponseTooLarge,
        ):
            # Network failure, malformed JSON, or an oversized response — fall
            # through to the next strategy. Unrelated programming errors (other
            # ValueErrors, KeyErrors) intentionally propagate so they surface.
            return None


===== ARQUIVO: src/specify_cli/authentication/base.py =====
"""Abstract base class for authentication providers."""

from __future__ import annotations

from abc import ABC, abstractmethod
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .config import AuthConfigEntry


class AuthProvider(ABC):
    """Abstract base class every authentication provider must implement.

    Subclasses must set:

    * ``key`` — unique provider identifier (e.g. ``"github"``, ``"azure-devops"``)
    * ``supported_auth_schemes`` — tuple of auth scheme strings this provider handles

    And implement:

    * ``auth_headers(token, auth_scheme)`` — build headers from a resolved token
    * ``resolve_token(entry)`` — obtain the token for a config entry
    """

    key: str = ""
    """Unique provider identifier."""

    supported_auth_schemes: tuple[str, ...] = ()
    """Auth schemes this provider supports (e.g. ``("bearer",)``)."""

    @abstractmethod
    def auth_headers(self, token: str, auth_scheme: str) -> dict[str, str]:
        """Build authentication headers for *token* using *auth_scheme*.

        Must return a dict with at least an ``Authorization`` key.
        """

    def resolve_token(self, entry: AuthConfigEntry) -> str | None:
        """Resolve the token for *entry*.

        Default implementation reads from ``entry.token`` directly
        or from the environment variable named by ``entry.token_env``.
        Override for schemes that acquire tokens dynamically
        (e.g. ``azure-cli``, ``azure-ad``).
        """
        import os

        if entry.token:
            return entry.token.strip() or None
        if entry.token_env:
            val = os.environ.get(entry.token_env)
            if val is not None:
                val = val.strip()
                if val:
                    return val
        return None


===== ARQUIVO: src/specify_cli/authentication/bitbucket.py =====
"""Bitbucket authentication provider."""

from __future__ import annotations

import base64
from typing import TYPE_CHECKING

from .base import AuthProvider

if TYPE_CHECKING:
    from .config import AuthConfigEntry


class BitbucketAuth(AuthProvider):
    """Bitbucket authentication provider (Cloud and Data Center).

    Supports two auth schemes:

    * ``bearer`` — repository/project/workspace access tokens (Bitbucket
      Cloud) and HTTP access tokens (Bitbucket Data Center)
    * ``basic`` — username + secret, Base64-encoded as
      ``<username>:<secret>``. Used for Atlassian API tokens (username is
      the Atlassian account email).

    For the ``basic`` scheme the config entry's ``username`` field is
    required: :meth:`resolve_token` returns the combined
    ``<username>:<secret>`` credential, which :meth:`auth_headers` encodes
    verbatim. This keeps the ``AuthProvider`` interface unchanged (a single
    resolved token string flows from ``resolve_token`` to ``auth_headers``).
    """

    key = "bitbucket"
    supported_auth_schemes = ("bearer", "basic")

    def auth_headers(self, token: str, auth_scheme: str) -> dict[str, str]:
        """Build the ``Authorization`` header for the given scheme.

        For ``basic``, *token* must already be the full
        ``<username>:<secret>`` credential produced by :meth:`resolve_token`.
        """
        if auth_scheme == "bearer":
            return {"Authorization": f"Bearer {token}"}
        if auth_scheme == "basic":
            # Guard the internal contract: both halves must be present. A bare
            # secret, ":<secret>", or "<username>:" would otherwise become a
            # well-formed header with an empty user or secret and a 401.
            # partition() splits on the first colon only, so a secret that
            # itself contains ':' is preserved intact.
            username, sep, secret = token.partition(":")
            if not sep or not username or not secret:
                raise ValueError(
                    "BitbucketAuth 'basic' expects a '<username>:<secret>' "
                    "credential with both parts non-empty, as produced by "
                    "resolve_token()"
                )
            encoded = base64.b64encode(token.encode("utf-8")).decode("ascii")
            return {"Authorization": f"Basic {encoded}"}
        raise ValueError(
            f"BitbucketAuth does not support auth scheme {auth_scheme!r}"
        )

    def resolve_token(self, entry: AuthConfigEntry) -> str | None:
        """Resolve the credential, combining ``username`` for ``basic``.

        Returns ``None`` when the secret is missing, or — for ``basic`` —
        when ``username`` is absent or contains ``:``. Config validation
        already enforces both for ``auth.json`` entries, but a
        directly-constructed entry must not produce a malformed
        ``:<secret>`` credential or a ``user:name:<secret>`` one that the
        server would parse as user ``user`` (RFC 7617 §2).
        """
        secret = super().resolve_token(entry)
        if entry.auth != "basic":
            return secret
        username = (entry.username or "").strip()
        if not secret or not username or ":" in username:
            return None
        return f"{username}:{secret}"


===== ARQUIVO: src/specify_cli/authentication/config.py =====
"""Authentication configuration loader.

Reads ``~/.specify/auth.json`` to determine which hosts receive credentials
and which provider/auth-scheme to use.  No credentials are sent without
an explicit opt-in via this file.
"""

from __future__ import annotations

import json
import os
import stat
from dataclasses import dataclass
from pathlib import Path
from typing import Any
from urllib.parse import urlparse


@dataclass(frozen=True)
class AuthConfigEntry:
    """A single provider entry from ``auth.json``."""

    hosts: tuple[str, ...]
    provider: str
    auth: str
    token: str | None = None
    token_env: str | None = None
    # Azure AD service-principal fields
    tenant_id: str | None = None
    client_id: str | None = None
    client_secret_env: str | None = None
    # Username half of a Basic credential (required for auth="basic",
    # e.g. Bitbucket Atlassian API tokens). Appended last so existing
    # positional constructions keep their parameter positions.
    username: str | None = None


def _default_config_path() -> Path:
    """Return ``~/.specify/auth.json``."""
    return Path.home() / ".specify" / "auth.json"


def _is_valid_host_pattern(pattern: str) -> bool:
    """Return True for safe host patterns: exact hostnames or ``*.suffix`` only.

    Rejects patterns like ``*github.com`` (which would match
    ``github.com.evil.com``) or multi-wildcard forms.  Only these two
    forms are accepted:

    * ``example.com``           — exact hostname
    * ``*.example.com``         — leading ``*.`` wildcard; matches subdomains
      such as ``myorg.example.com`` but not ``example.com`` itself
    """
    if any(char in pattern for char in "?[]"):
        return False
    if "*" not in pattern:
        return True  # exact hostname — already validated as non-empty
    # Only *.suffix is allowed; no other wildcard positions
    return pattern.startswith("*.") and len(pattern) > 2 and "*" not in pattern[2:]


def _host_matches_pattern(hostname: str, pattern: str) -> bool:
    """Match a hostname against an exact host or leading ``*.`` wildcard."""
    hostname = hostname.lower()
    pattern = pattern.lower()
    if pattern.startswith("*.") and _is_valid_host_pattern(pattern):
        return hostname.endswith(pattern[1:])
    return hostname == pattern


def _norm(value: Any) -> Any:
    """Strip surrounding whitespace from a whitespace-insignificant string
    config reference (env-var names, tenant/client ids) before it is stored.

    These fields are validated on their ``.strip()``ed form, so an accidentally
    padded value passes validation but then silently breaks the verbatim
    ``os.environ.get(...)`` / URL lookups downstream. Normalizing at store time
    mirrors how ``hosts`` is already handled (``h.strip().lower()``). Non-string
    values (e.g. ``None``) pass through unchanged.
    """
    return value.strip() if isinstance(value, str) else value


def load_auth_config(
    path: Path | None = None,
) -> list[AuthConfigEntry]:
    """Load and validate ``auth.json``, returning configured entries.

    Returns an empty list when the file does not exist — this means
    all HTTP requests will be unauthenticated (opt-in model).

    Raises ``ValueError`` on schema violations.  Callers that want
    misconfigurations to fail fast can allow this exception to
    propagate; higher-level HTTP helpers may instead catch it,
    warn, and continue with unauthenticated requests.
    """
    config_path = path or _default_config_path()

    if not config_path.is_file():
        return []

    # Warn (but don't fail) if the file is world-readable (POSIX only).
    if os.name != "nt":
        try:
            mode = config_path.stat().st_mode
            if mode & (stat.S_IRGRP | stat.S_IROTH):
                import warnings

                warnings.warn(
                    f"{config_path} is readable by group/others. "
                    "Consider restricting with: chmod 600 "
                    f"{config_path}",
                    UserWarning,
                    stacklevel=2,
                )
        except OSError:
            pass  # stat failed — skip permission check

    try:
        raw = json.loads(config_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise ValueError(f"{config_path} contains invalid JSON: {exc}") from exc

    if not isinstance(raw, dict):
        raise ValueError(f"auth.json must be a JSON object, got {type(raw).__name__}")

    providers_raw = raw.get("providers")
    if not isinstance(providers_raw, list):
        raise ValueError("auth.json must contain a 'providers' array")

    entries: list[AuthConfigEntry] = []
    for i, entry_raw in enumerate(providers_raw):
        if not isinstance(entry_raw, dict):
            raise ValueError(f"providers[{i}]: must be a JSON object")

        hosts = entry_raw.get("hosts")
        if not isinstance(hosts, list) or not hosts:
            raise ValueError(f"providers[{i}]: 'hosts' must be a non-empty array")
        if not all(isinstance(h, str) and h.strip() for h in hosts):
            raise ValueError(f"providers[{i}]: each host must be a non-empty string")
        # Normalize hosts: strip whitespace and lowercase
        hosts = [h.strip().lower() for h in hosts]
        # Reject dangerous wildcard forms (e.g. *github.com matches github.com.evil.com)
        for h in hosts:
            if not _is_valid_host_pattern(h):
                raise ValueError(
                    f"providers[{i}]: invalid host pattern {h!r}. "
                    "Only exact hostnames or '*.suffix' forms are allowed "
                    "(e.g. 'github.com' or '*.visualstudio.com')."
                )

        provider = entry_raw.get("provider", "")
        if not isinstance(provider, str) or not provider:
            raise ValueError(f"providers[{i}]: 'provider' must be a non-empty string")

        auth = entry_raw.get("auth", "")
        if not isinstance(auth, str) or not auth:
            raise ValueError(f"providers[{i}]: 'auth' must be a non-empty string")

        token = entry_raw.get("token")
        token_env = entry_raw.get("token_env")

        # Validate token/token_env types
        if token is not None and (not isinstance(token, str) or not token.strip()):
            raise ValueError(f"providers[{i}]: 'token' must be a non-empty string")
        if token_env is not None and (not isinstance(token_env, str) or not token_env.strip()):
            raise ValueError(f"providers[{i}]: 'token_env' must be a non-empty string")

        # Validate provider+scheme compatibility
        from . import get_provider as _get_provider
        _prov = _get_provider(provider)
        if _prov is None:
            from . import AUTH_REGISTRY
            raise ValueError(
                f"providers[{i}]: unknown provider {provider!r}; "
                f"registered: {sorted(AUTH_REGISTRY.keys())}"
            )
        if auth not in _prov.supported_auth_schemes:
            raise ValueError(
                f"providers[{i}]: provider {provider!r} does not support "
                f"auth scheme {auth!r}; supported: {list(_prov.supported_auth_schemes)}"
            )

        username = entry_raw.get("username")
        if username is not None and (
            not isinstance(username, str) or not username.strip()
        ):
            raise ValueError(f"providers[{i}]: 'username' must be a non-empty string")
        # RFC 7617 §2: the user-id of a Basic credential must not contain ':'
        # — the server splits on the first colon, so this would silently
        # authenticate as the wrong user and fail with a confusing 401.
        if isinstance(username, str) and ":" in username:
            raise ValueError(f"providers[{i}]: 'username' must not contain ':'")

        # Validate token source based on auth scheme
        if auth in ("bearer", "basic-pat", "basic") and not token and not token_env:
            raise ValueError(
                f"providers[{i}]: auth={auth!r} requires 'token' or 'token_env'"
            )
        if auth == "basic" and not username:
            raise ValueError(
                f"providers[{i}]: auth='basic' requires 'username' "
                "(e.g. the Atlassian account email for Bitbucket API tokens)"
            )
        if auth == "azure-ad":
            tenant_id = entry_raw.get("tenant_id")
            client_id = entry_raw.get("client_id")
            client_secret_env = entry_raw.get("client_secret_env")
            if not all([tenant_id, client_id, client_secret_env]):
                raise ValueError(
                    f"providers[{i}]: auth='azure-ad' requires "
                    "'tenant_id', 'client_id', and 'client_secret_env'"
                )
            for field_name, field_val in [
                ("tenant_id", tenant_id),
                ("client_id", client_id),
                ("client_secret_env", client_secret_env),
            ]:
                if not isinstance(field_val, str) or not field_val.strip():
                    raise ValueError(
                        f"providers[{i}]: '{field_name}' must be a non-empty string"
                    )
        # azure-cli needs no extra fields

        entries.append(
            AuthConfigEntry(
                hosts=tuple(hosts),
                provider=provider,
                auth=auth,
                token=token,
                token_env=_norm(token_env),
                username=_norm(username),
                tenant_id=_norm(entry_raw.get("tenant_id")),
                client_id=_norm(entry_raw.get("client_id")),
                client_secret_env=_norm(entry_raw.get("client_secret_env")),
            )
        )

    return entries


def find_entries_for_url(
    url: str, entries: list[AuthConfigEntry]
) -> list[AuthConfigEntry]:
    """Return entries whose ``hosts`` match the hostname of *url*."""
    # A malformed authority (e.g. an unterminated IPv6 bracket "https://[::1")
    # makes urlparse, hostname, or port raise ValueError. Treat that the same as a
    # host-less URL: no entry can match, so return no matches rather than
    # leaking a raw ValueError out of the shared HTTP client (build_request /
    # open_url call this before any URL validation).
    try:
        parsed = urlparse(url)
        hostname = (parsed.hostname or "").lower()
        _ = parsed.port
    except ValueError:
        return []
    if not hostname:
        return []
    return [
        e
        for e in entries
        if any(_host_matches_pattern(hostname, pattern) for pattern in e.hosts)
    ]


===== ARQUIVO: src/specify_cli/authentication/github.py =====
"""GitHub authentication provider."""

from __future__ import annotations

import os
import shutil
import subprocess
from typing import TYPE_CHECKING
from urllib.error import URLError

from .base import AuthProvider

if TYPE_CHECKING:
    from .config import AuthConfigEntry


_GITHUB_CLI_TIMEOUT_SECONDS = 10


def _is_safe_cli_hostname(hostname: str) -> bool:
    """Return whether *hostname* is a shell-safe DNS hostname."""
    if not hostname or len(hostname) > 253 or not hostname.isascii():
        return False
    labels = hostname.split(".")
    return all(
        0 < len(label) <= 63
        and label[0].isalnum()
        and label[-1].isalnum()
        and all(char.isalnum() or char == "-" for char in label)
        for label in labels
    )


class GitHubCliAuthError(URLError):
    """Raised when GitHub CLI cannot provide a configured credential."""


class GitHubAuth(AuthProvider):
    """GitHub authentication provider."""

    key = "github"
    supported_auth_schemes = ("bearer", "github-cli")

    def __init__(self) -> None:
        self._github_cli_cache: dict[str, tuple[bool, str]] = {}

    def auth_headers(self, token: str, auth_scheme: str) -> dict[str, str]:
        """Return a bearer authorization header."""
        if auth_scheme not in self.supported_auth_schemes:
            raise ValueError(
                f"GitHubAuth does not support auth scheme {auth_scheme!r}"
            )
        return {"Authorization": "Bearer " + token}

    def resolve_token(self, entry: AuthConfigEntry) -> str | None:
        """Resolve a configured token or acquire one from GitHub CLI."""
        if entry.auth != "github-cli":
            return super().resolve_token(entry)

        credential_host = self._credential_hostname(entry)
        cached = self._github_cli_cache.get(credential_host)
        if cached is not None:
            succeeded, value = cached
            if succeeded:
                return value
            raise GitHubCliAuthError(value)

        try:
            token = self._acquire_via_gh_cli(credential_host)
        except GitHubCliAuthError as exc:
            message = str(exc.reason)
            self._github_cli_cache[credential_host] = (False, message)
            raise GitHubCliAuthError(message) from None

        self._github_cli_cache[credential_host] = (True, token)
        return token

    @staticmethod
    def _credential_hostname(entry: AuthConfigEntry) -> str:
        """Use the first configured host for GitHub CLI credential acquisition."""
        hostname = entry.hosts[0]
        if "*" in hostname:
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                "the first hostname in a github-cli entry must be an exact "
                "hostname, not a wildcard."
            )
        return hostname

    @staticmethod
    def _acquire_via_gh_cli(hostname: str) -> str:
        """Run the fixed GitHub CLI token command for *hostname*."""
        if not _is_safe_cli_hostname(hostname):
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                "the configured hostname is not valid for GitHub CLI authentication."
            )

        resolved = shutil.which("gh")
        if not resolved or not os.path.isabs(resolved):
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                "GitHub CLI ('gh') was not found."
            )

        try:
            result = subprocess.run(  # noqa: S603
                [resolved, "auth", "token", "--hostname", hostname],
                capture_output=True,
                timeout=_GITHUB_CLI_TIMEOUT_SECONDS,
                check=False,
                shell=False,
            )
        except subprocess.TimeoutExpired:
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI timed out while requesting a token for {hostname!r}."
            ) from None
        except (OSError, UnicodeDecodeError):
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI could not provide a token for {hostname!r}."
            ) from None

        if result.returncode != 0:
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI could not provide a token for {hostname!r}. "
                f"Run 'gh auth login --hostname {hostname}'."
            )

        stdout = result.stdout
        if isinstance(stdout, bytes):
            try:
                stdout = stdout.decode("utf-8")
            except UnicodeDecodeError:
                stdout = None
        if not isinstance(stdout, str):
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI could not provide a token for {hostname!r}."
            )

        token = stdout.strip()
        if not token:
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI returned an empty token for {hostname!r}. "
                f"Run 'gh auth login --hostname {hostname}'."
            )
        if not token.isascii() or "\r" in token or "\n" in token:
            raise GitHubCliAuthError(
                "GitHub authentication failed for provider 'github': "
                f"GitHub CLI returned a malformed token for {hostname!r}."
            )
        return token


===== ARQUIVO: src/specify_cli/authentication/github_http.py =====
"""GitHub-specific HTTP request helpers for the authentication domain.

Provides ``build_github_request()`` for attaching GITHUB_TOKEN / GH_TOKEN
credentials to requests targeting GitHub-hosted domains, and
``resolve_github_release_asset_api_url()`` — used by extensions, presets,
and workflow URL resolution — to translate browser release-download URLs
into GitHub REST API asset URLs. Authenticated downloads themselves go
through the config-driven helpers in :mod:`specify_cli.authentication.http`.
"""

import os
import urllib.request
from fnmatch import fnmatch
from ipaddress import ip_address
from typing import Callable, Dict, Optional
from urllib.parse import quote, unquote, urlparse

# GitHub-owned hostnames that should receive the Authorization header.
# Includes codeload.github.com because GitHub archive URL downloads
# (e.g. /archive/refs/tags/<tag>.zip) redirect there and require auth
# for private repositories.
GITHUB_HOSTS = frozenset({
    "raw.githubusercontent.com",
    "github.com",
    "api.github.com",
    "codeload.github.com",
})
_GHE_COM_SUFFIX = ".ghe.com"
_GHE_COM_API_PREFIX = "api."
_MAX_RELEASE_METADATA_BYTES = 5 * 1024 * 1024


def _has_valid_percent_escapes(value: str) -> bool:
    """Return whether every percent sign in *value* starts a percent escape."""
    hex_digits = "0123456789abcdefABCDEF"
    for index, character in enumerate(value):
        if character == "%" and (
            index + 2 >= len(value)
            or value[index + 1] not in hex_digits
            or value[index + 2] not in hex_digits
        ):
            return False
    return True


def _has_valid_asset_url_spelling(value: str) -> bool:
    """Return whether an asset URL uses an unambiguous raw spelling."""
    return (
        not any(
            ord(character) <= 0x20 or ord(character) == 0x7F
            for character in value
        )
        and not any(delimiter in value for delimiter in ("?", "#", ";"))
        and _has_valid_percent_escapes(value)
    )


def build_github_request(url: str) -> urllib.request.Request:
    """Build a urllib Request, adding a GitHub auth header when available.

    Reads GITHUB_TOKEN or GH_TOKEN from the environment and attaches an
    ``Authorization: Bearer <value>`` header when the target hostname is one
    of the known GitHub-owned domains. Non-GitHub URLs are returned as plain
    requests so credentials are never leaked to third-party hosts.

    Raises:
        ValueError: If ``url`` is empty or whitespace-only.
        ValueError: If ``url`` does not use the ``http`` or ``https`` scheme.
        ValueError: If ``url`` does not include a hostname.
        ValueError: If ``url`` includes a malformed explicit port.
    """
    headers: Dict[str, str] = {}
    url = url.strip()
    if not url:
        raise ValueError("url must not be empty")
    parsed = urlparse(url)
    if parsed.scheme not in {"http", "https"}:
        raise ValueError(f"url must start with http:// or https://, got: {url!r}")
    if not parsed.hostname:
        raise ValueError(f"url must include a hostname, got: {url!r}")
    # Accessing ``port`` validates any explicit port before request construction.
    parsed.port
    github_token = (os.environ.get("GITHUB_TOKEN") or "").strip()
    gh_token = (os.environ.get("GH_TOKEN") or "").strip()
    token = github_token or gh_token or None
    hostname = parsed.hostname.lower()
    if token and hostname in GITHUB_HOSTS:
        headers["Authorization"] = f"Bearer {token}"
    return urllib.request.Request(url, headers=headers)


def _host_matches(hostname: str, patterns: tuple[str, ...]) -> bool:
    """Return True when *hostname* matches a pattern (exact or ``*.suffix``)."""
    hostname = hostname.lower()
    return any(p == hostname or fnmatch(hostname, p) for p in patterns)


def _ghe_com_api_hostname(web_hostname: str) -> str | None:
    """Return the paired GHE.com API hostname for a tenant web hostname."""
    if (
        web_hostname == "ghe.com"
        or web_hostname.startswith(_GHE_COM_API_PREFIX)
        or not web_hostname.endswith(_GHE_COM_SUFFIX)
    ):
        return None
    return f"{_GHE_COM_API_PREFIX}{web_hostname}"


def _ghe_com_web_hostname(api_hostname: str) -> str | None:
    """Return the paired GHE.com web hostname for a tenant API hostname."""
    if not api_hostname.startswith(_GHE_COM_API_PREFIX):
        return None
    web_hostname = api_hostname.removeprefix(_GHE_COM_API_PREFIX)
    if web_hostname == "ghe.com" or not web_hostname.endswith(_GHE_COM_SUFFIX):
        return None
    return web_hostname


def resolve_github_release_asset_api_url(
    download_url: str,
    open_url_fn: Callable,
    timeout: int = 60,
    github_hosts: tuple[str, ...] = (),
    redirect_validator: Callable[[str, str], None] | None = None,
    max_metadata_bytes: int = _MAX_RELEASE_METADATA_BYTES,
) -> Optional[str]:
    """Resolve a GitHub release browser-download URL to its REST API asset URL.

    Works for public ``github.com``, GitHub Enterprise Cloud with data
    residency (GHE.com), and GitHub Enterprise Server (GHES). Enterprise hosts
    must match *github_hosts* (exact hostname or ``*.suffix``), which should be
    the hosts the user trusted under a ``github`` provider in ``auth.json``.
    GHE.com additionally requires both the tenant web hostname and its paired
    ``api.`` hostname to be trusted.

    Public GitHub uses ``https://api.github.com``; a GHE.com tenant
    ``tenant.ghe.com`` uses ``https://api.tenant.ghe.com``; GHES uses
    ``{scheme}://{host[:port]}/api/v3``. Returns the API asset URL
    (downloadable with ``Accept: application/octet-stream`` + a token), the
    input unchanged if it is already a recognized API asset URL, or ``None``
    when the URL is not a resolvable GitHub release download or the lookup
    fails.

    Args:
        download_url: The URL to resolve.
        open_url_fn: A callable compatible with
            :func:`specify_cli.authentication.http.open_url` used for the
            authenticated release-metadata lookup.
        timeout: Per-request timeout in seconds.
        github_hosts: Host patterns trusted as GitHub Enterprise deployments.
        redirect_validator: Optional policy applied to metadata redirects.
        max_metadata_bytes: Maximum release-metadata response size.
    """
    import json
    import urllib.error

    from .._download_security import read_response_limited

    # Accessing ``.hostname`` (like ``.port`` below) raises ValueError on a
    # malformed authority, e.g. an invalid bracketed IPv6 host
    # ``https://[not-an-ip]/...``. The function's contract is to return None for
    # anything it can't resolve, not to raise, so guard the read. ``download_url``
    # is server-controlled here (a catalog ``download_url`` payload), so a
    # malformed value must not leak a raw traceback past the caller.
    try:
        parsed = urlparse(download_url)
        hostname = (parsed.hostname or "").lower()
        parsed_port = parsed.port
    except ValueError:
        return None
    parts = [unquote(part) for part in parsed.path.strip("/").split("/")]

    ghe_com_api_hostname = _ghe_com_api_hostname(hostname)
    is_ghe_com = (
        ghe_com_api_hostname is not None
        and parsed.scheme == "https"
        and parsed_port in (None, 443)
        and _host_matches(hostname, github_hosts)
        and _host_matches(ghe_com_api_hostname, github_hosts)
    )
    is_ghes = (
        bool(hostname)
        and hostname not in GITHUB_HOSTS
        and not hostname.endswith(_GHE_COM_SUFFIX)
        and _host_matches(hostname, github_hosts)
    )

    def _is_asset_path(segments: list[str]) -> bool:
        return (
            len(segments) >= 6
            and segments[:1] == ["repos"]
            and segments[3:5] == ["releases", "assets"]
        )

    def _is_exact_raw_asset_path(path: str) -> bool:
        segments = path.split("/")
        return (
            len(segments) == 7
            and segments[:2] == ["", "repos"]
            and bool(segments[2])
            and bool(segments[3])
            and segments[4:6] == ["releases", "assets"]
            and segments[-1].isascii()
            and segments[-1].isdigit()
        )

    # Already a REST API asset URL — use it directly. Existing GitHub.com and
    # GHES passthrough behavior remains path-gated because it induces no new
    # request; the caller would fetch the same URL regardless. GHE.com is new
    # here and uses its stricter tenant-pair trust check below.
    if hostname == "api.github.com" and _is_asset_path(parts):
        return download_url
    if (
        hostname
        and not hostname.endswith(_GHE_COM_SUFFIX)
        and parts[:2] == ["api", "v3"]
        and _is_asset_path(parts[2:])
    ):
        return download_url
    ghe_com_web_hostname = _ghe_com_web_hostname(hostname)
    if (
        ghe_com_web_hostname is not None
        and _has_valid_asset_url_spelling(download_url)
        and parsed.scheme == "https"
        and parsed_port in (None, 443)
        and parsed.username is None
        and parsed.password is None
        and not parsed.query
        and not parsed.fragment
        and not parsed.params
        and _host_matches(hostname, github_hosts)
        and _host_matches(ghe_com_web_hostname, github_hosts)
        and _is_exact_raw_asset_path(parsed.path)
    ):
        return download_url

    # Browser download URLs must be usable HTTP(S) URLs before they can cause
    # a metadata request. Direct API-asset passthrough above intentionally
    # retains its existing path-only behavior.
    if parsed.scheme not in {"http", "https"}:
        return None

    # Determine the REST API base for browser release-download URLs.
    if hostname == "github.com":
        api_base = "https://api.github.com"
        expected_asset_prefix = ["", "repos"]
    elif is_ghe_com:
        api_base = f"https://{ghe_com_api_hostname}"
        expected_asset_prefix = ["", "repos"]
    elif is_ghes:
        # ``urlparse().hostname`` removes IPv6 brackets. Restore them when
        # constructing an authority so the derived API base remains a URL.
        authority_host = f"[{hostname}]" if ":" in hostname else hostname
        authority = (
            authority_host if parsed_port is None else f"{authority_host}:{parsed_port}"
        )
        api_base = f"{parsed.scheme}://{authority}/api/v3"
        expected_asset_prefix = ["", "api", "v3", "repos"]
    else:
        return None

    # Expecting /<owner>/<repo>/releases/download/<tag>/<asset>
    if len(parts) < 6 or parts[2:4] != ["releases", "download"]:
        return None

    owner, repo = parts[0], parts[1]
    tag = "/".join(parts[4:-1])
    asset_name = parts[-1]
    encoded_tag = quote(tag, safe="")
    release_url = f"{api_base}/repos/{owner}/{repo}/releases/tags/{encoded_tag}"

    def _is_expected_asset_url(asset_url: object) -> bool:
        """Return whether metadata names this release's exact API asset endpoint."""
        if not isinstance(asset_url, str):
            return False
        # ``urlparse`` tolerates some raw spellings (for example whitespace)
        # even though the original metadata value is returned to the caller.
        # Reject those spellings before parsing rather than normalizing them.
        if not _has_valid_asset_url_spelling(asset_url):
            return False
        try:
            asset_parsed = urlparse(asset_url)
            asset_host = asset_parsed.hostname
            asset_port = asset_parsed.port
            api_parsed = urlparse(api_base)
            api_host = api_parsed.hostname
            api_port = api_parsed.port
        except ValueError:
            return False

        if (
            asset_parsed.scheme not in {"http", "https"}
            or not asset_host
            or asset_parsed.username is not None
            or asset_parsed.password is not None
            or asset_parsed.query
            or asset_parsed.fragment
            or asset_parsed.params
        ):
            return False

        def _origin(parsed_url, host: str, port: int | None) -> tuple[str, str, int]:
            default_port = 443 if parsed_url.scheme == "https" else 80
            try:
                normalized_host = ip_address(host).compressed
            except ValueError:
                normalized_host = host.lower()
            return (
                parsed_url.scheme,
                normalized_host,
                default_port if port is None else port,
            )

        if _origin(asset_parsed, asset_host, asset_port) != _origin(
            api_parsed, api_host or "", api_port
        ):
            return False

        asset_parts = asset_parsed.path.split("/")
        owner_index = len(expected_asset_prefix)
        return (
            len(asset_parts) == owner_index + 5
            and asset_parts[:owner_index] == expected_asset_prefix
            and unquote(asset_parts[owner_index]).casefold() == owner.casefold()
            and unquote(asset_parts[owner_index + 1]).casefold() == repo.casefold()
            and asset_parts[owner_index + 2:owner_index + 4] == ["releases", "assets"]
            and asset_parts[-1].isascii()
            and asset_parts[-1].isdigit()
        )

    try:
        open_kwargs = {"timeout": timeout}
        if redirect_validator is not None:
            open_kwargs["redirect_validator"] = redirect_validator
        with open_url_fn(release_url, **open_kwargs) as response:
            release_data = json.loads(
                read_response_limited(
                    response,
                    max_bytes=max_metadata_bytes,
                    label=f"GitHub release metadata {release_url}",
                )
            )
    except (
        urllib.error.URLError,
        json.JSONDecodeError,
        TypeError,
        ValueError,
    ):
        return None

    if not isinstance(release_data, dict):
        return None
    assets = release_data.get("assets", [])
    if not isinstance(assets, list):
        return None
    for asset in assets:
        if isinstance(asset, dict) and asset.get("name") == asset_name:
            asset_url = asset.get("url")
            if _is_expected_asset_url(asset_url):
                return asset_url

    return None


===== ARQUIVO: src/specify_cli/authentication/http.py =====
"""Authenticated HTTP helpers driven by ``~/.specify/auth.json``.

No credentials are sent unless the user has created ``auth.json``.
For each outbound URL the helper matches the hostname against
configured entries, resolves the token via the appropriate provider
class, and attaches auth headers. Initial URLs must use HTTPS, except
for HTTP to unambiguous loopback hosts. Redirect safety is enforced:
the ``Authorization`` header is stripped when a redirect leaves the
entry's declared hosts.  On 401/403 the next matching entry is tried,
then unauthenticated.
"""

from __future__ import annotations

import urllib.error
import urllib.request
from typing import Callable
from urllib.parse import urlparse

from .._download_security import is_https_or_localhost_http, is_safe_download_redirect
from . import get_provider
from .config import (
    AuthConfigEntry,
    _default_config_path,
    _host_matches_pattern,
    find_entries_for_url,
    load_auth_config,
)


_config_override: list[AuthConfigEntry] | None = None
_config_cache: list[AuthConfigEntry] | None = None  # None = not yet loaded


def _load_config() -> list[AuthConfigEntry]:
    """Load auth config, using override if set (for testing).

    The result is cached per-process so ``auth.json`` is read at most once,
    and any warning about a malformed file fires only once.
    """
    global _config_cache
    if _config_override is not None:
        return _config_override
    if _config_cache is not None:
        return _config_cache
    try:
        _config_cache = load_auth_config()
    except (ValueError, OSError) as exc:
        import warnings
        config_path = _default_config_path()
        warnings.warn(
            f"Failed to load {config_path}: {exc}. "
            "All requests will be unauthenticated.",
            UserWarning,
            stacklevel=2,
        )
        _config_cache = []
    return _config_cache


def _hostname_in_hosts(hostname: str, hosts: tuple[str, ...]) -> bool:
    """Return True if *hostname* matches any pattern in *hosts*."""
    return any(_host_matches_pattern(hostname, pattern) for pattern in hosts)


RedirectValidator = Callable[[str, str], None]


class URLPolicyError(urllib.error.URLError):
    """A URL rejected because it violates the client's transport policy."""


class RedirectPolicyError(URLPolicyError):
    """A redirect rejected because it violates the client's security policy."""


def _validate_initial_url(url: str) -> None:
    if not is_https_or_localhost_http(url):
        raise URLPolicyError(
            "unsafe request URL: target must use HTTPS with a hostname, "
            "or HTTP to loopback (for example localhost, 127.0.0.1, ::1)"
        )


def _validate_strict_redirect(old_url: str, new_url: str) -> None:
    if not is_safe_download_redirect(old_url, new_url):
        raise RedirectPolicyError(
            f"unsafe redirect to {new_url}: target must use HTTPS with a hostname, "
            "must not enter a local target from a remote host, and may use HTTP only "
            "within loopback (for example localhost, 127.0.0.1, ::1)"
        )


class _StripAuthOnRedirect(urllib.request.HTTPRedirectHandler):
    """Redirect handler that guards every redirect it is installed for.

    1. Reject malformed absolute targets before urllib normalizes their headers.
    2. Run any caller-provided redirect validator.
    3. Reject redirects that are not HTTPS with a hostname. HTTP loopback is
       allowed only when the previous hop is also loopback.
    4. Drop ``Authorization`` when a redirect leaves trusted hosts or downgrades.
    """

    def __init__(
        self,
        hosts: tuple[str, ...],
        redirect_validator: RedirectValidator | None = None,
    ) -> None:
        super().__init__()
        self._hosts = hosts
        self._redirect_validator = redirect_validator

    def http_error_302(self, req, fp, code, msg, headers):
        if "location" in headers:
            target = headers["location"]
        elif "uri" in headers:
            target = headers["uri"]
        else:
            return super().http_error_302(req, fp, code, msg, headers)

        try:
            parsed = urlparse(target)
            hostname = parsed.hostname
            parsed.port
        except ValueError as exc:
            raise RedirectPolicyError(f"malformed redirect URL: {exc}") from exc

        # urllib can otherwise normalize a hostless absolute URL onto the
        # current host before redirect_request sees the original target.
        if parsed.scheme and (parsed.scheme not in ("http", "https") or not hostname):
            raise RedirectPolicyError(
                "unsafe redirect URL: an absolute target must use HTTP(S) with a hostname"
            )
        return super().http_error_302(req, fp, code, msg, headers)

    http_error_301 = http_error_303 = http_error_307 = http_error_308 = http_error_302

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        try:
            new_parsed = urlparse(newurl)
            # Force urllib's syntax and range validation before following.
            new_parsed.port
        except ValueError as exc:
            # Malformed redirect target (e.g. unterminated IPv6 bracket).
            # Surface as URLError so callers' download error handling applies.
            raise RedirectPolicyError(f"malformed redirect URL: {exc}") from exc

        if self._redirect_validator is not None:
            self._redirect_validator(req.full_url, newurl)
        _validate_strict_redirect(req.full_url, newurl)

        original_auth = (
            req.get_header("Authorization")
            or req.unredirected_hdrs.get("Authorization")
        )
        new_req = super().redirect_request(req, fp, code, msg, headers, newurl)
        if new_req is not None:
            old_scheme = urlparse(req.full_url).scheme
            hostname = (new_parsed.hostname or "").lower()
            is_https_downgrade = old_scheme == "https" and new_parsed.scheme != "https"
            if _hostname_in_hosts(hostname, self._hosts) and not is_https_downgrade:
                if original_auth:
                    new_req.add_unredirected_header("Authorization", original_auth)
            else:
                new_req.headers.pop("Authorization", None)
                new_req.unredirected_hdrs.pop("Authorization", None)
        return new_req


def build_request(url: str, extra_headers: dict[str, str] | None = None) -> urllib.request.Request:
    """Build a :class:`~urllib.request.Request`, attaching auth when config matches.

    Uses the first matching entry from ``auth.json`` whose token resolves.
    Returns a plain request when no entry matches or the file doesn't exist.
    A ``github-cli`` acquisition failure raises immediately, without trying
    later matching entries or returning an unauthenticated request.
    Rejects URLs that are not HTTPS or loopback HTTP before resolving tokens.
    """
    _validate_initial_url(url)
    headers: dict[str, str] = {}
    if extra_headers:
        # Strip Authorization from extra_headers to prevent bypass
        headers.update({k: v for k, v in extra_headers.items() if k.lower() != "authorization"})
    # Auth headers applied last — cannot be overridden by extra_headers
    entries = find_entries_for_url(url, _load_config())
    for entry in entries:
        provider = get_provider(entry.provider)
        if provider is None:
            continue
        token = provider.resolve_token(entry)
        if token:
            headers.update(provider.auth_headers(token, entry.auth))
            break
    return urllib.request.Request(url, headers=headers)


def github_provider_hosts() -> tuple[str, ...]:
    """Return host patterns from every ``github`` provider entry in ``auth.json``.

    Used to classify trusted GitHub Enterprise Cloud and GitHub Enterprise
    Server hosts when resolving release-asset download URLs. Returns an empty
    tuple when no ``auth.json`` exists or it contains no ``github`` entries.
    """
    hosts: list[str] = []
    for entry in _load_config():
        if entry.provider == "github":
            hosts.extend(entry.hosts)
    return tuple(hosts)


def open_url(
    url: str,
    timeout: int = 10,
    extra_headers: dict[str, str] | None = None,
    redirect_validator: RedirectValidator | None = None,
):
    """Open *url* with config-driven auth, redirect stripping, and fallthrough.

    1. Find ``auth.json`` entries whose hosts match the URL.
    2. For each entry, resolve the token and try the request. A ``github-cli``
       acquisition failure raises immediately, with no credential or
       unauthenticated fallback.
    3. On HTTP 401/403 after successful acquisition, try the next matching entry.
    4. After all entries exhausted without an acquisition failure (or none
       matched), try unauthenticated.
    5. Non-auth errors (404, 500, network) raise immediately.

    *extra_headers* (e.g. ``Accept``) are merged into every attempt.
    *redirect_validator*, when provided, is called with ``(old_url, new_url)``
    before following each redirect and may raise to reject the redirect.

    Every attempt uses an isolated opener so a process-wide opener installed
    with ``urllib.request.install_opener`` cannot replace the redirect guard.
    Redirect scheme safety: every attempt goes through
    ``_StripAuthOnRedirect``, which rejects redirects to non-HTTPS URLs except
    HTTP between loopback URLs, and rejects remote-to-local redirects.
    Initial URLs must also use HTTPS or loopback HTTP; unsafe URLs are
    rejected before resolving tokens or making any request.
    """
    _validate_initial_url(url)
    entries = find_entries_for_url(url, _load_config())

    def _make_req(auth_headers: dict[str, str]) -> urllib.request.Request:
        merged = {}
        if extra_headers:
            # Strip Authorization from extra_headers to prevent bypass
            merged.update({k: v for k, v in extra_headers.items() if k.lower() != "authorization"})
        # Auth headers applied last — cannot be overridden by extra_headers
        merged.update(auth_headers)
        return urllib.request.Request(url, headers=merged)

    # Try each matching entry
    for entry in entries:
        provider = get_provider(entry.provider)
        if provider is None:
            continue
        token = provider.resolve_token(entry)
        if not token:
            continue

        req = _make_req(provider.auth_headers(token, entry.auth))
        opener = urllib.request.build_opener(_StripAuthOnRedirect(entry.hosts, redirect_validator))
        try:
            return opener.open(req, timeout=timeout)
        except urllib.error.HTTPError as exc:
            exc.close()
            if exc.code in (401, 403):
                continue  # try next entry
            raise

    # No entry worked (or none matched) — unauthenticated fallback
    req = _make_req({})
    # No auth is attached on this path, so the handler's host list is empty:
    # here it runs redirect validation only, not auth stripping.
    opener = urllib.request.build_opener(_StripAuthOnRedirect((), redirect_validator))
    try:
        return opener.open(req, timeout=timeout)
    except urllib.error.HTTPError as exc:
        exc.close()
        raise


===== ARQUIVO: src/specify_cli/mcp_server/__init__.py =====
"""Experimental stdio MCP server for stable Specify CLI JSON commands."""

from .server import create_server, run_stdio_server

__all__ = ["create_server", "run_stdio_server"]


===== ARQUIVO: src/specify_cli/mcp_server/_worker.py =====
"""Private child-process entry point for invoking the real Specify CLI."""

from .. import main

if __name__ == "__main__":
    main()


===== ARQUIVO: src/specify_cli/mcp_server/catalog.py =====
"""Explicit command inventory for the experimental MCP server."""

from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict


class CommandArgument(BaseModel):
    """One named argument accepted by an MCP-exposed CLI command."""

    model_config = ConfigDict(extra="forbid")

    name: str
    type: str
    required: bool
    description: str


class CommandDescription(BaseModel):
    """Stable description of one MCP-exposed CLI command."""

    model_config = ConfigDict(extra="forbid")

    command: Literal["version"]
    description: str
    arguments: list[CommandArgument]
    read_only: Literal[True]
    json_output: Literal[True]


class CommandList(BaseModel):
    """List of commands currently exposed through MCP."""

    model_config = ConfigDict(extra="forbid")

    commands: list[CommandDescription]


class RuntimeInfo(BaseModel):
    """Runtime portion of the stable version JSON result."""

    model_config = ConfigDict(extra="forbid")

    python: str
    openssl: str | None


class SystemInfo(BaseModel):
    """System portion of the stable version JSON result."""

    model_config = ConfigDict(extra="forbid")

    platform: str
    architecture: str
    os_version: str


class VersionResult(BaseModel):
    """Direct success payload returned by ``specify version --json``."""

    model_config = ConfigDict(extra="forbid")

    cli_version: str
    runtime: RuntimeInfo
    system: SystemInfo
    features: dict[str, bool]


class CommandAdapterError(Exception):
    """Sanitized command error suitable for conversion to an MCP tool error."""

    def __init__(
        self,
        code: str,
        message: str,
        details: dict[str, object] | None = None,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.message = message
        self.details = details or {}

    def payload(self) -> dict[str, object]:
        """Return the stable structured tool-error payload."""
        return {
            "error": {
                "code": self.code,
                "message": self.message,
                "details": self.details,
            }
        }


_VERSION_DESCRIPTION = CommandDescription(
    command="version",
    description=(
        "Return the installed Spec Kit CLI version, runtime, system, and "
        "feature capabilities."
    ),
    arguments=[],
    read_only=True,
    json_output=True,
)
_SUPPORTED_COMMANDS = {"version": _VERSION_DESCRIPTION}


def list_commands() -> CommandList:
    """Return the deliberately minimal supported command inventory."""
    return CommandList(commands=list(_SUPPORTED_COMMANDS.values()))


def describe_command(command: str) -> CommandDescription:
    """Return one supported command description or an unavailable error."""
    description = _SUPPORTED_COMMANDS.get(command)
    if description is None:
        raise unavailable_command(command)
    return description


def unavailable_command(command: str) -> CommandAdapterError:
    """Build a stable error for a command outside the explicit inventory."""
    return CommandAdapterError(
        code="unavailable_command",
        message=(
            f"Command '{command}' is not available through the experimental "
            "Spec Kit MCP server."
        ),
        details={
            "command": command,
            "available_commands": list(_SUPPORTED_COMMANDS),
        },
    )


===== ARQUIVO: src/specify_cli/mcp_server/executor.py =====
"""Subprocess adapter for stable CLI JSON commands exposed through MCP."""

from __future__ import annotations

import json
import subprocess
import sys
from typing import Any

from pydantic import BaseModel, ConfigDict, ValidationError

from .catalog import CommandAdapterError, VersionResult, unavailable_command

_INVALID_OUTPUT_MESSAGE = (
    "The Specify CLI returned invalid machine-readable output."
)


class _CliError(BaseModel):
    model_config = ConfigDict(extra="forbid")

    code: str
    message: str
    details: dict[str, object]


class _CliFailure(BaseModel):
    model_config = ConfigDict(extra="forbid")

    error: _CliError


def _adapter_failure(reason: str) -> CommandAdapterError:
    return CommandAdapterError(
        code="adapter_internal_error",
        message=_INVALID_OUTPUT_MESSAGE,
        details={"command": "version", "reason": reason},
    )


def _run_cli_process(argv: list[str]) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        argv,
        check=False,
        capture_output=True,
    )


def _decode_streams(
    completed: subprocess.CompletedProcess[bytes],
) -> tuple[str, str]:
    try:
        return (
            completed.stdout.decode("utf-8"),
            completed.stderr.decode("utf-8"),
        )
    except UnicodeDecodeError as exc:
        raise _adapter_failure("invalid_utf8") from exc


def _parse_object(raw: str, *, reason: str) -> dict[str, Any]:
    if not raw.strip():
        raise _adapter_failure(reason)
    try:
        payload = json.loads(raw)
    except json.JSONDecodeError as exc:
        raise _adapter_failure(reason) from exc
    if not isinstance(payload, dict):
        raise _adapter_failure(reason)
    return payload


def _run_version() -> VersionResult:
    argv = [
        sys.executable,
        "-P",
        "-m",
        "specify_cli.mcp_server._worker",
        "version",
        "--json",
    ]
    try:
        completed = _run_cli_process(argv)
    except OSError as exc:
        raise _adapter_failure("process_launch_failed") from exc

    stdout, stderr = _decode_streams(completed)
    if completed.returncode == 0:
        if stderr.strip():
            raise _adapter_failure("mixed_success_output")
        payload = _parse_object(stdout, reason="invalid_success_output")
        try:
            return VersionResult.model_validate(payload, strict=True)
        except ValidationError as exc:
            raise _adapter_failure("invalid_success_payload") from exc

    if stdout.strip():
        raise _adapter_failure("mixed_failure_output")
    payload = _parse_object(stderr, reason="invalid_failure_output")
    try:
        failure = _CliFailure.model_validate(payload, strict=True)
    except ValidationError as exc:
        raise _adapter_failure("invalid_failure_payload") from exc
    raise CommandAdapterError(
        code=failure.error.code,
        message=failure.error.message,
        details=failure.error.details,
    )


def run_command(command: str) -> VersionResult:
    """Run one supported dotted CLI command through the real CLI process."""
    if command != "version":
        raise unavailable_command(command)
    return _run_version()


===== ARQUIVO: src/specify_cli/mcp_server/server.py =====
"""MCP tool registration and stdio server lifecycle."""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path

from mcp.server import MCPServer
from mcp.types import CallToolResult, TextContent

from ..artifacts._mcp import register as register_artifacts
from ..mcp_version import register as register_version
from ..workflows._mcp import register as register_workflows
from .catalog import (
    CommandAdapterError,
    CommandDescription,
    CommandList,
    VersionResult,
    describe_command,
    list_commands,
)
from .executor import run_command

CommandRunner = Callable[[str], VersionResult]


def _tool_error(exc: CommandAdapterError) -> CallToolResult:
    return CallToolResult(
        content=[
            TextContent(
                type="text",
                text=f"{exc.code}: {exc.message}",
            )
        ],
        structuredContent=exc.payload(),
        isError=True,
    )


def create_server(
    *,
    command_runner: CommandRunner = run_command,
    launch_directory: Path | None = None,
) -> MCPServer:
    """Create the experimental local stdio MCP server."""
    server_launch_directory = (
        Path.cwd() if launch_directory is None else Path(launch_directory)
    )
    if not server_launch_directory.is_absolute():
        raise ValueError("MCP server launch directory must be absolute")

    server = MCPServer(
        name="specify",
        title="Spec Kit CLI",
        description=(
            "Experimental stdio-only MCP adapter for stable Specify CLI JSON commands."
        ),
        version="experimental",
        log_level="ERROR",
    )

    @server.tool(
        name="specify_list_commands",
        description="List CLI commands supported by the Spec Kit MCP server.",
    )
    def specify_list_commands() -> CommandList:
        return list_commands()

    @server.tool(
        name="specify_describe_command",
        description="Describe one CLI command supported by the Spec Kit MCP server.",
    )
    def specify_describe_command(command: str) -> CommandDescription:
        try:
            return describe_command(command)
        except CommandAdapterError as exc:
            return _tool_error(exc)

    @server.tool(
        name="specify_run_command",
        description=(
            "Run one supported CLI command and return its direct stable JSON payload."
        ),
    )
    def specify_run_command(command: str) -> VersionResult:
        try:
            return command_runner(command)
        except CommandAdapterError as exc:
            return _tool_error(exc)

    register_version(server)
    register_artifacts(server, launch_directory=server_launch_directory)
    register_workflows(server, launch_directory=server_launch_directory)

    return server


def run_stdio_server() -> None:
    """Run the MCP server using stdio and no alternate transport."""
    create_server().run(transport="stdio")


===== ARQUIVO: src/specify_cli/selfs/__init__.py =====
"""Nested command group for ``specify self``.

The plural Python package name follows the repository's command-hierarchy
convention even though the user-facing CLI namespace is singular.
"""

import typer

self_app = typer.Typer(
    name="self",
    help=(
        "Manage the specify CLI itself: check for newer releases, "
        "preview upgrades with --dry-run, and upgrade in place."
    ),
    add_completion=False,
)


def _register_commands():
    """Register command adapters and return compatibility exports."""
    from .command_check import self_check
    from .command_upgrade import self_upgrade

    return self_check, self_upgrade


self_check, self_upgrade = _register_commands()
del _register_commands


===== ARQUIVO: src/specify_cli/selfs/command_check.py =====
"""CLI adapter for ``specify self check``."""

from __future__ import annotations

from . import self_app


@self_app.command("check")
def self_check() -> None:
    """Check whether a newer specify-cli release is available. Read-only.

    This command only checks for updates; it does not modify your installation.
    Use `specify self upgrade` to actually perform the upgrade once you've seen
    the result here, or `specify self upgrade --dry-run` to preview the
    installer command without running it.
    """
    from .._version import (
        _MANUAL_TAG_PLACEHOLDER,
        _fetch_latest_release_tag,
        _get_installed_version,
        _is_newer,
        _manual_source_spec,
        _manual_tag_or_placeholder,
        _normalize_tag,
        console,
    )

    installed = _get_installed_version()
    tag, failure_reason = _fetch_latest_release_tag()

    if tag is None:
        assert failure_reason is not None
        console.print(f"Installed: {installed}")
        console.print(f"[yellow]Could not check latest release:[/yellow] {failure_reason}")
        return

    manual_tag = _manual_tag_or_placeholder(tag)
    latest_display = manual_tag or _MANUAL_TAG_PLACEHOLDER

    if manual_tag is None:
        if installed == "unknown":
            console.print("Current version could not be determined.")
            console.print(f"Latest release: {latest_display}")
        else:
            console.print(f"Installed: {installed}")
            console.print(f"Latest release: {latest_display}")
        console.print("[yellow]Could not validate latest release tag from GitHub.[/yellow]")
        console.print("\nManual fallback:")
        console.print(
            f"  uv tool install specify-cli --force --from {_manual_source_spec(manual_tag)}"
        )
        console.print(f"  pipx install --force {_manual_source_spec(manual_tag)}")
        return

    if installed == "unknown":
        console.print("Current version could not be determined.")
        console.print(f"Latest release: {latest_display}")
        console.print("\nManual fallback:")
        console.print(
            f"  uv tool install specify-cli --force --from {_manual_source_spec(manual_tag)}"
        )
        console.print(f"  pipx install --force {_manual_source_spec(manual_tag)}")
        console.print("\nIf this install can still be detected:")
        console.print("  specify self upgrade")
        return

    latest_normalized = _normalize_tag(manual_tag)
    if _is_newer(latest_normalized, installed):
        console.print(f"[green]Update available:[/green] {installed} → {latest_display}")
        console.print("\nTo upgrade:")
        console.print("  specify self upgrade")
        console.print("\nManual fallback:")
        console.print(
            f"  uv tool install specify-cli --force --from {_manual_source_spec(manual_tag)}"
        )
        console.print(f"  pipx install --force {_manual_source_spec(manual_tag)}")
        return

    console.print(f"[green]Up to date:[/green] {installed}")


===== ARQUIVO: src/specify_cli/selfs/command_upgrade.py =====
"""CLI adapter for ``specify self upgrade``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from . import self_app


@self_app.command("upgrade")
def self_upgrade(
    dry_run: bool = typer.Option(
        False,
        "--dry-run",
        help="Print the preview (method, current, target, installer argv) and "
        "exit 0 without launching the installer subprocess.",
    ),
    tag: str | None = typer.Option(
        None,
        "--tag",
        help="Pin the target version (vX.Y.Z\\[suffix]). Without --tag, the "
        "latest stable release is resolved via GitHub Releases.",
    ),
) -> None:
    """Upgrade specify-cli to the latest release (or a pinned --tag).

    Bare invocation executes immediately with no confirmation prompt, matching
    pip install -U / uv tool upgrade / npm update conventions. Use --dry-run
    to preview without mutating anything. See `specify self check` for the
    non-destructive read-only counterpart.

    Detection classifies the runtime into uv-tool / pipx / uvx (ephemeral) /
    source-checkout / unsupported. Only uv-tool and pipx are upgraded
    automatically; the other three paths print path-specific guidance and
    exit 0. On Windows, uv cannot replace the uv-tool environment specify is
    running from, so uv-tool installs print the uv command to run once
    specify exits, and exit 0 without changes.

    Exit codes:
      0      success or no-op-success (already on latest, --dry-run, or
             non-upgradable path with guidance shown)
      1      target-tag resolution failure or --tag regex validation failure
      2      verification mismatch when the installer exited 0 but
             `specify --version` does not resolve to the target tag; if the
             installer itself exits 2, that installer failure code is
             propagated verbatim
      3      installer binary not found on PATH, or resolved installer path is
             rejected / missing / non-executable
      124    internal installer timeout when SPECIFY_UPGRADE_TIMEOUT_SECS is set,
             or a real installer exit code 124 propagated verbatim; scripts
             should treat 124 as ambiguous and inspect the failure message
      other  installer exit code propagated verbatim

    Environment variables:
      SPECIFY_UPGRADE_TIMEOUT_SECS  Optional integer/float seconds. Caps how
        long the installer subprocess may run. Unset (default) means no
        timeout — interrupt with Ctrl+C if the installer hangs.
    """
    from .._version import (
        _FAILURE_INSTALLER_FAILED,
        _FAILURE_INSTALLER_INVALID,
        _FAILURE_INSTALLER_MISSING,
        _FAILURE_INSTALLER_TIMEOUT,
        _FAILURE_TARGET_TAG_UNPARSEABLE,
        _FAILURE_VERIFICATION_MISMATCH,
        _InstallMethod,
        _InstallerResultKind,
        _build_upgrade_plan,
        _canonicalize_version_text,
        _emit_failure,
        _emit_guidance,
        _installer_binary_name,
        _method_label,
        _parse_version_text,
        _render_argv,
        _run_installer,
        _runs_from_uv_tool_env_on_windows,
        _UV_TOOL_MANUAL_INTRO,
        _uv_tool_manual_command,
        _validate_tag,
        _verify_upgrade,
        console,
    )

    if tag is not None:
        try:
            tag = _validate_tag(tag)
        except typer.BadParameter as exc:
            console.print(_escape_markup(str(exc)), soft_wrap=True)
            raise typer.Exit(1) from exc

    plan, failure_reason = _build_upgrade_plan(target_tag_override=tag)

    if plan is None:
        if failure_reason is None:
            raise RuntimeError(
                "internal contract violation: _build_upgrade_plan returned (None, None)"
            )
        _emit_failure(failure_reason)
        raise typer.Exit(1)

    if failure_reason is not None:
        _emit_failure(failure_reason, plan=plan)
        raise typer.Exit(1)

    for rejection in plan.installer_rejections:
        console.print(rejection, soft_wrap=True, markup=False)

    if dry_run:
        if plan.method in (
            _InstallMethod.UVX_EPHEMERAL,
            _InstallMethod.SOURCE_CHECKOUT,
            _InstallMethod.UNSUPPORTED,
        ):
            _emit_guidance(plan.method, plan.target_tag)
            raise typer.Exit(0)
        console.print("Dry run — no changes will be made.")
        console.print(plan.preview_summary, soft_wrap=True, markup=False)
        if (
            plan.method == _InstallMethod.UV_TOOL
            and plan.installer_argv is not None
            and _runs_from_uv_tool_env_on_windows()
        ):
            console.print(_UV_TOOL_MANUAL_INTRO, soft_wrap=True)
            console.print(f"  {_uv_tool_manual_command(plan.target_tag)}", soft_wrap=True)
        raise typer.Exit(0)

    if plan.method in (
        _InstallMethod.UVX_EPHEMERAL,
        _InstallMethod.SOURCE_CHECKOUT,
        _InstallMethod.UNSUPPORTED,
    ):
        _emit_guidance(plan.method, plan.target_tag)
        raise typer.Exit(0)

    if plan.installer_argv is None:
        if not plan.installer_rejected:
            _emit_failure(
                _FAILURE_INSTALLER_MISSING,
                plan=plan,
                installer_name=_installer_binary_name(plan.method),
            )
        raise typer.Exit(3)

    if plan.target_tag is None:
        raise RuntimeError("Upgrade target tag is required for upgradable install methods")
    target_tag = plan.target_tag
    target_version = _parse_version_text(target_tag)
    if target_version is None:
        _emit_failure(_FAILURE_TARGET_TAG_UNPARSEABLE, plan=plan)
        raise typer.Exit(1)
    if plan.current_version != "unknown":
        current_version = _parse_version_text(plan.current_version)
        if tag is None and current_version is not None and not (
            target_version > current_version
        ):
            if target_version == current_version:
                console.print(f"Already on latest release: {target_tag}")
            else:
                console.print(f"Already on latest release or newer: {plan.current_version}")
            raise typer.Exit(0)
        if (
            tag is not None
            and current_version is not None
            and target_version == current_version
        ):
            console.print(f"Already on requested release: {target_tag}")
            raise typer.Exit(0)

    if plan.method == _InstallMethod.UV_TOOL and _runs_from_uv_tool_env_on_windows():
        # uv deletes the tool environment before reinstalling it, and Windows
        # will not delete the python.exe this process is running from, so uv
        # would leave the environment without its packages. Leave the
        # reinstall to the user's shell instead.
        console.print(
            f"Not upgrading specify-cli {plan.current_version} → {target_tag}: "
            "on Windows, uv cannot replace the tool environment specify is "
            "running from. No changes were made.",
            soft_wrap=True,
        )
        console.print(_UV_TOOL_MANUAL_INTRO, soft_wrap=True)
        console.print(f"  {_uv_tool_manual_command(target_tag)}", soft_wrap=True)
        raise typer.Exit(0)

    installed_version = _parse_version_text(plan.current_version)
    verb = (
        "Downgrading"
        if tag is not None
        and installed_version is not None
        and target_version < installed_version
        else "Upgrading"
    )
    argv_str = _render_argv(plan.installer_argv) if plan.installer_argv else ""
    console.print(
        f"{verb} specify-cli {plan.current_version} → {plan.target_tag} "
        f"via {_method_label(plan.method)}: {argv_str}",
        soft_wrap=True,
    )

    installer_result = _run_installer(plan)
    installer_name = plan.installer_argv[0] if plan.installer_argv else None

    if installer_result.kind == _InstallerResultKind.MISSING:
        _emit_failure(_FAILURE_INSTALLER_MISSING, plan=plan, installer_name=installer_name)
        raise typer.Exit(3)

    if installer_result.kind == _InstallerResultKind.INVALID:
        _emit_failure(_FAILURE_INSTALLER_INVALID, plan=plan, installer_name=installer_name)
        raise typer.Exit(3)

    if installer_result.kind == _InstallerResultKind.TIMEOUT:
        _emit_failure(_FAILURE_INSTALLER_TIMEOUT, plan=plan)
        raise typer.Exit(124)

    if (
        installer_result.kind != _InstallerResultKind.EXITED
        or installer_result.returncode is None
    ):
        raise RuntimeError(f"Unknown installer result: {installer_result!r}")

    if installer_result.returncode != 0:
        _emit_failure(
            _FAILURE_INSTALLER_FAILED,
            plan=plan,
            installer_exit=installer_result.returncode,
        )
        raise typer.Exit(installer_result.returncode)

    verified = _verify_upgrade(plan)
    verified_version = _parse_version_text(verified) if verified is not None else None
    if verified_version is None or verified_version != target_version:
        _emit_failure(
            _FAILURE_VERIFICATION_MISMATCH,
            plan=plan,
            verified_version=verified,
        )
        raise typer.Exit(2)

    pre_upgrade_display = _canonicalize_version_text(plan.pre_upgrade_snapshot)
    verified_display = _canonicalize_version_text(verified)
    console.print(
        f"Upgraded specify-cli: {pre_upgrade_display} → {verified_display}",
        soft_wrap=True,
    )

