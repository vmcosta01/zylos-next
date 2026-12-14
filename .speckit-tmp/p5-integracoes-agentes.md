# PACOTE: Integracoes com agentes: adaptadores por agente + agents.py
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/integrations/agy/__init__.py
src/specify_cli/integrations/alquimia/__init__.py
src/specify_cli/integrations/amp/__init__.py
src/specify_cli/integrations/auggie/__init__.py
src/specify_cli/integrations/bob/__init__.py
src/specify_cli/integrations/claude/__init__.py
src/specify_cli/integrations/cline/__init__.py
src/specify_cli/integrations/codebuddy/__init__.py
src/specify_cli/integrations/codex/__init__.py
src/specify_cli/integrations/command_code/__init__.py
src/specify_cli/integrations/copilot/__init__.py
src/specify_cli/integrations/cursor_agent/__init__.py
src/specify_cli/integrations/devin/__init__.py
src/specify_cli/integrations/docker_agent/__init__.py
src/specify_cli/integrations/droid/__init__.py
src/specify_cli/integrations/dsh/__init__.py
src/specify_cli/integrations/firebender/__init__.py
src/specify_cli/integrations/forge/__init__.py
src/specify_cli/integrations/gemini/__init__.py
src/specify_cli/integrations/generic/__init__.py
src/specify_cli/integrations/goose/__init__.py
src/specify_cli/integrations/grok/__init__.py
src/specify_cli/integrations/hermes/__init__.py
src/specify_cli/integrations/junie/__init__.py
src/specify_cli/integrations/kilocode/__init__.py
src/specify_cli/integrations/kimi/__init__.py
src/specify_cli/integrations/kiro_cli/__init__.py
src/specify_cli/integrations/lingma/__init__.py
src/specify_cli/integrations/mcode/__init__.py
src/specify_cli/integrations/muse/__init__.py
src/specify_cli/integrations/none/__init__.py
src/specify_cli/integrations/omp/__init__.py
src/specify_cli/integrations/opencode/__init__.py
src/specify_cli/integrations/pi/__init__.py
src/specify_cli/integrations/qodercli/__init__.py
src/specify_cli/integrations/qwen/__init__.py
src/specify_cli/integrations/rovodev/__init__.py
src/specify_cli/integrations/shai/__init__.py
src/specify_cli/integrations/tabnine/__init__.py
src/specify_cli/integrations/trae/__init__.py
src/specify_cli/integrations/vibe/__init__.py
src/specify_cli/integrations/zcode/__init__.py
src/specify_cli/integrations/zed/__init__.py
src/specify_cli/agents.py

===== ARQUIVO: src/specify_cli/integrations/agy/__init__.py =====
"""Antigravity (agy) integration — skills-based agent.

Antigravity uses ``.agents/skills/speckit-<name>/SKILL.md`` layout
(supported in Antigravity CLI v1.0.0+ and Antigravity IDE v2.0.0+).
"""

from __future__ import annotations

import os
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import TYPE_CHECKING, Any, ClassVar

from ..base import SkillsIntegration

if TYPE_CHECKING:
    from ..manifest import IntegrationManifest


def _allow_all_tools() -> bool:
    """Return True if agy should run with auto-approved permissions in headless mode.

    Disabled by default for security. Set SPECKIT_AGY_ALLOW_ALL_TOOLS=1 (or
    SPECKIT_INTEGRATION_AGY_ALLOW_ALL_TOOLS=1) to enable.
    """
    for key in (
        "SPECKIT_INTEGRATION_AGY_ALLOW_ALL_TOOLS",
        "SPECKIT_AGY_ALLOW_ALL_TOOLS",
    ):
        val = os.environ.get(key)
        if val is not None and val.strip():
            return val.strip().lower() in ("1", "true", "yes", "on")
    return False


class AgyIntegration(SkillsIntegration):
    """Integration for Antigravity CLI and IDE.

    Inherits hook command normalization and post-processing from
    SkillsIntegration, ensuring slash commands constructed from dotted hook
    names are automatically converted to hyphenated skill invocations.
    """

    key: ClassVar[str] = "agy"
    config: ClassVar[dict[str, Any]] = {
        "name": "Antigravity",
        "folder": ".agents/",
        "commands_subdir": "skills",
        "install_url": "https://antigravity.google/",
        "requires_cli": True,
    }
    registrar_config: ClassVar[dict[str, Any]] = {
        "dir": ".agents/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable()]
        if _allow_all_tools():
            args.append("--dangerously-skip-permissions")
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        if project_root is not None and str(project_root).strip():
            # agy requires an active workspace directory to discover skills under
            # .agents/skills/ when invoked from workflow directories (see issue #4480, PR #4481).
            args.extend(["--add-dir", str(Path(project_root).resolve())])
        # Honor SPECKIT_INTEGRATION_AGY_EXTRA_ARGS (operator-supplied flags).
        # Positioned before --print because agy consumes all trailing arguments
        # as prompt text (see #4480).
        self._apply_extra_args_env_var(args)
        args.extend(["--print", prompt])
        return args

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        import click

        click.secho(
            "Warning: The .agents/ layout requires Antigravity CLI v1.0.0 or newer "
            "(or Antigravity IDE v2.0.0 or newer). "
            "Please ensure your installation is up to date.",
            fg="yellow",
            err=True,
        )
        return super().setup(
            project_root, manifest, parsed_options=parsed_options, **opts
        )


===== ARQUIVO: src/specify_cli/integrations/alquimia/__init__.py =====
"""Alquimia AI integration."""

from __future__ import annotations

from typing import Any

from ..._utils import dump_frontmatter
from ..base import SkillsIntegration

# Mapping of command template stem → argument-hint text shown inline
# when a user invokes the slash command in Alquimia AI.
ARGUMENT_HINTS: dict[str, str] = {
    "specify": "Describe the feature you want to specify",
    "plan": "Optional guidance for the planning phase",
    "tasks": "Optional task generation constraints",
    "implement": "Optional implementation guidance or task filter",
    "analyze": "Optional focus areas for analysis",
    "clarify": "Optional areas to clarify in the spec",
    "constitution": "Principles or values for the project constitution",
    "checklist": "Domain or focus area for the checklist",
}


class AlquimiaAIIntegration(SkillsIntegration):
    """Integration for Alquimia AI skills."""

    key = "alquimia"
    config = {
        "name": "Alquimia AI",
        "folder": ".alquimia/",
        "commands_subdir": "skills",
        "install_url": "https://docs.alquimia.ai",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".alquimia/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    def _render_skill(
        self, template_name: str, frontmatter: dict[str, Any], body: str
    ) -> str:
        """Render a processed command template as an Alquimia skill."""
        skill_name = f"speckit-{template_name.replace('.', '-')}"
        description = frontmatter.get(
            "description",
            f"Spec-kit workflow command: {template_name}",
        )
        skill_frontmatter = self._build_skill_fm(
            skill_name, description, f"templates/commands/{template_name}.md"
        )
        frontmatter_text = dump_frontmatter(skill_frontmatter)
        return f"---\n{frontmatter_text}\n---\n\n{body.strip()}\n"

    def _build_skill_fm(self, name: str, description: str, source: str) -> dict:
        from specify_cli import get_speckit_version
        from specify_cli.agents import CommandRegistrar

        return CommandRegistrar.build_skill_frontmatter(
            self.key, name, description, source, version=get_speckit_version()
        )

    @staticmethod
    def inject_argument_hint(content: str, hint: str) -> str:
        """Insert ``argument-hint`` after the ``description:`` scalar in YAML frontmatter.

        A long ``description`` gets folded by the YAML dumper across
        indented continuation lines (plain or quoted), and an embedded
        paragraph break can add unindented blank lines inside a quoted
        scalar. Inserting the new line right after the *first* line of
        that scalar — instead of after the whole scalar — either produces
        invalid YAML or gets silently absorbed into the description
        string (#4044), so every continuation line (indented, or blank)
        is skipped first.

        Skips injection if ``argument-hint:`` already exists in the
        frontmatter to avoid duplicate keys.
        """
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if argument-hint already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("argument-hint:"):
                return content  # already present

        out: list[str] = []
        in_fm = False
        dash_count = 0
        injected = False
        i = 0
        n = len(lines)
        while i < n:
            line = lines[i]
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                in_fm = dash_count == 1
                out.append(line)
                i += 1
                continue
            if in_fm and not injected and stripped.startswith("description:"):
                out.append(line)
                i += 1
                # Skip folded/quoted continuation lines before inserting
                # so the new key lands after the description scalar ends.
                # Blank lines count too: PyYAML emits unindented blank
                # lines for embedded "\n\n" inside a quoted scalar.
                while i < n and (
                    lines[i][:1] in (" ", "\t") or lines[i].rstrip("\r\n") == ""
                ):
                    out.append(lines[i])
                    i += 1
                # Preserve the exact line-ending style (\r\n vs \n)
                if line.endswith("\r\n"):
                    eol = "\r\n"
                elif line.endswith("\n"):
                    eol = "\n"
                else:
                    eol = ""
                escaped = hint.replace("\\", "\\\\").replace('"', '\\"')
                out.append(f'argument-hint: "{escaped}"{eol}')
                injected = True
                continue
            out.append(line)
            i += 1
        return "".join(out)

    @staticmethod
    def _inject_frontmatter_flag(content: str, key: str, value: str = "true") -> str:
        """Insert ``key: value`` before the closing ``---`` if not already present."""
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith(f"{key}:"):
                return content

        # Inject before the closing --- of frontmatter. Preserve the
        # existing EOL style, but default to "\n" (rather than "") when the
        # closing delimiter is the last line of the file with no trailing
        # newline -- otherwise the injected text glues onto the "---"
        # (e.g. "user-invocable: true---"), destroying the delimiter so a
        # later call's pre-scan/injection never finds a second "---" and
        # silently drops that key entirely.
        out: list[str] = []
        dash_count = 0
        injected = False
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2 and not injected:
                    if line.endswith("\r\n"):
                        eol = "\r\n"
                    elif line.endswith("\n"):
                        eol = "\n"
                    else:
                        eol = "\n"
                    out.append(f"{key}: {value}{eol}")
                    injected = True
            out.append(line)
        return "".join(out)

    def post_process_skill_content(self, content: str) -> str:
        """Inject Alquimia-specific frontmatter flags, hints and hook notes."""
        updated = super().post_process_skill_content(content)
        updated = self._inject_frontmatter_flag(updated, "user-invocable")
        updated = self._inject_frontmatter_flag(
            updated, "disable-model-invocation", "false"
        )
        for line in updated.splitlines():
            if line.startswith("name:"):
                name = line.removeprefix("name:").strip().strip("\"'")
                hint = ARGUMENT_HINTS.get(name.removeprefix("speckit-"))
                if hint:
                    updated = self.inject_argument_hint(updated, hint)
                break
        return updated


===== ARQUIVO: src/specify_cli/integrations/amp/__init__.py =====
"""Amp CLI integration."""

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import MarkdownIntegration


class AmpIntegration(MarkdownIntegration):
    key = "amp"
    config = {
        "name": "Amp",
        "folder": ".agents/",
        "commands_subdir": "commands",
        "install_url": "https://ampcode.com/manual#install",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".agents/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable()]
        # Operator-injected extra args go before --execute: the flag takes the
        # prompt as an optional inline value, so anything appended between the
        # two would be consumed as the message instead.
        self._apply_extra_args_env_var(args)

        args.extend(["--execute", prompt])

        if output_json:
            # Amp's structured output is --stream-json (Claude Code-compatible
            # stream JSON), valid only alongside --execute.
            args.append("--stream-json")

        # `model` is deliberately dropped: Amp has no model-selection flag.
        # `-m/--mode` takes an agent mode (low/medium/high/ultra or a plugin
        # mode), not a model identifier, so forwarding the caller's model onto
        # it would silently select the wrong thing.
        return args


===== ARQUIVO: src/specify_cli/integrations/auggie/__init__.py =====
"""Auggie CLI integration."""

from ..base import MarkdownIntegration


class AuggieIntegration(MarkdownIntegration):
    key = "auggie"
    config = {
        "name": "Auggie CLI",
        "folder": ".augment/",
        "commands_subdir": "commands",
        "install_url": "https://docs.augmentcode.com/cli/setup-auggie/install-auggie-cli",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".augment/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True


===== ARQUIVO: src/specify_cli/integrations/bob/__init__.py =====
"""IBM Bob integration.

Bob 2.0 uses the ``.bob/skills/speckit-<name>/SKILL.md`` layout by default.
The legacy ``.bob/commands/*.md`` layout (Bob 1.x) remains available as an
opt-in via ``--integration-options "--legacy-commands"``.

Bob is a *dual-mode* integration: whether it scaffolds skills or commands is
a per-project **configuration** decision (the ``--legacy-commands`` option,
persisted as ``ai_skills`` in init-options), not a property of the class.
It therefore extends :class:`IntegrationBase` (like Copilot, the other
dual-mode agent) and resolves the mode through the ``is_skills_mode`` hook,
delegating the actual scaffolding to a per-layout helper.

Deprecation cycle:
  This release:  Skills layout is the default; legacy ``.bob/commands/`` is
                 opt-in via ``--legacy-commands``.
  Next cycle:    ``--legacy-commands`` flag removed.
"""

from __future__ import annotations

import warnings
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

import typer

from ..base import (
    IntegrationBase,
    IntegrationOption,
    MarkdownIntegration,
    SkillsIntegration,
)
from ..manifest import IntegrationManifest


def _validate_mode_options(parsed_options: dict[str, Any] | None) -> None:
    """Reject ``--skills`` and ``--legacy-commands`` used together.

    The two flags select opposite layouts, so combining them is ambiguous.
    Fail fast with the same clean exit-1 UX as other bad-option paths rather
    than silently letting one win.
    """
    opts = parsed_options or {}
    if opts.get("skills") and opts.get("legacy_commands"):
        from ..._console import console

        console.print(
            "[red]Error:[/red] --skills and --legacy-commands are mutually "
            "exclusive; pass only one."
        )
        raise typer.Exit(1)


def _warn_legacy_commands_deprecated() -> None:
    warnings.warn(
        "Bob legacy commands mode (.bob/commands/) is deprecated and will be "
        "removed in a future Spec Kit release. Omit --legacy-commands to use "
        "the default skills layout (.bob/skills/).",
        UserWarning,
        stacklevel=3,
    )


class _BobSkillsHelper(SkillsIntegration):
    """Default-mode helper: ``.bob/skills/speckit-<name>/SKILL.md``.

    Not registered in the integration registry — used only as a delegate by
    :class:`BobIntegration` for skills-mode ``setup()``.
    """

    key = "bob"
    config = {
        "name": "IBM Bob",
        "folder": ".bob/",
        "commands_subdir": "skills",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".bob/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    def post_process_skill_content(self, content: str) -> str:
        """Bob skills are intent-activated; no slash-command note is needed."""
        return content


class _BobMarkdownHelper(MarkdownIntegration):
    """Legacy-mode helper: ``.bob/commands/speckit.<name>.md`` (Bob 1.x).

    Not registered in the integration registry — used only as a delegate by
    :class:`BobIntegration` when ``--legacy-commands`` is passed.  Declares
    ``invoke_separator="."`` so command-reference tokens render as Bob 1.x
    ``/speckit.<name>`` invocations.
    """

    key = "bob"
    invoke_separator = "."
    config = {
        "name": "IBM Bob",
        "folder": ".bob/",
        "commands_subdir": "commands",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".bob/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
        "invoke_separator": ".",
    }


class BobIntegration(IntegrationBase):
    """Integration for IBM Bob IDE (dual-mode; skills by default).

    Whether a project uses the skills or the legacy commands layout is a
    configuration choice resolved by :meth:`is_skills_mode`, not the class
    hierarchy.  ``setup()`` delegates to the matching helper.

    ``registrar_config`` mirrors the *commands* layout (``extension: ".md"``,
    ``dir: ".bob/commands"``) — the same pattern Copilot uses — so that
    ``CommandRegistrar.AGENT_CONFIGS["bob"]`` drives extension/preset
    registration into ``.bob/commands/`` for legacy-mode projects, while
    skills-mode projects have that command registration transparently skipped
    (``skills_mode_active`` becomes ``True`` because ``ai_skills=True`` and
    ``extension != "/SKILL.md"``) and receive extension skills instead.
    ``invoke_separator = "-"`` matches the default (skills) layout.
    """

    key = "bob"
    invoke_separator = "-"
    config = {
        "name": "IBM Bob",
        "folder": ".bob/",
        "commands_subdir": "commands",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".bob/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=False,
                help=(
                    "Force the default skills layout (.bob/skills/), overriding "
                    "on-disk auto-detection. Use this to migrate a legacy "
                    "commands install to skills, e.g. "
                    "`integration upgrade bob --integration-options \"--skills\"`"
                ),
            ),
            IntegrationOption(
                "--legacy-commands",
                is_flag=True,
                default=False,
                help=(
                    "Scaffold commands as legacy .bob/commands/*.md files "
                    "(Bob 1.x layout, deprecated) instead of the default "
                    "skills layout"
                ),
            ),
        ]

    def is_skills_mode(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> bool:
        """Bob is skills-first; ``--legacy-commands`` opts out.

        Precedence:

        1. Explicit ``--skills`` wins — it *forces* skills mode regardless of
           what is already on disk.  This is the supported migration / opt-in
           path: ``integration upgrade bob --integration-options "--skills"``
           converts a legacy commands install to the skills layout (setup()
           scaffolds ``.bob/skills`` and the upgrade's stale-file pass removes
           the old ``.bob/commands`` files).
        2. Explicit ``--legacy-commands`` opts out to the Bob 1.x layout.
        3. Otherwise, when a *project_root* is supplied, the layout is inferred
           from **managed Spec Kit artifacts** (see below).
        4. A fresh project (no managed artifacts, no flags) defaults to skills.

        The disk-detection fallback exists because on ``use`` / ``switch`` /
        ``upgrade`` (without an explicit ``--skills`` / ``--legacy-commands``)
        *parsed_options* is typically empty: no flag was passed, and existing
        Bob 1.x installs never persisted a ``legacy_commands`` option to
        recover.  This is independent of whether ``setup()`` runs — ``upgrade``
        *does* call :meth:`setup` (see ``command_upgrade.integration_upgrade``),
        but it passes those same empty *parsed_options*, so without disk
        detection the mode would resolve to the skills default.  Defaulting to
        skills there would rewrite such a project's ``ai_skills`` flag to
        ``True`` even though it still only contains a command layout, silently
        switching its extension / command-reference handling.  So the layout is
        inferred from managed Spec Kit artifacts, not the mere presence of a
        ``.bob/skills/`` directory: a user may keep unrelated Bob 2 skills in
        ``.bob/skills/`` while their Spec Kit commands still live in
        ``.bob/commands/speckit.*.md``.  We therefore treat the project as
        legacy (command) mode only when managed Spec Kit command files exist
        and no managed Spec Kit skills (``speckit-*`` skill dirs) do.  Passing
        ``--skills`` overrides this so users are never trapped in legacy mode.
        """
        opts = parsed_options or {}
        _validate_mode_options(opts)
        if opts.get("skills", False):
            return True
        if opts.get("legacy_commands", False):
            return False
        if project_root is not None:
            bob_dir = Path(project_root) / ".bob"
            has_managed_skills = any((bob_dir / "skills").glob("speckit-*"))
            has_managed_commands = any((bob_dir / "commands").glob("speckit.*.md"))
            if has_managed_commands and not has_managed_skills:
                return False
        return True

    def effective_invoke_separator(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> str:
        """``"."`` for the legacy commands layout, ``"-"`` for skills.

        *project_root* lets the ``use`` / ``switch`` / ``upgrade`` path — which
        refreshes shared infrastructure *before* persisting init-options —
        detect an already-installed legacy layout, so core command references
        are rendered with the correct separator instead of defaulting to the
        skills ``-``.
        """
        return "-" if self.is_skills_mode(parsed_options, project_root) else "."

    def invoke_separator_for_mode(self, skills_enabled: bool) -> str:
        """Resolve the command-ref separator from a project's persisted mode.

        Skills projects render ``/speckit-<cmd>``; legacy command projects
        render Bob 1.x ``/speckit.<cmd>``.  Extension/preset registration
        consults this (via the persisted ``ai_skills`` flag) so both layouts
        get the correct separator despite sharing one static ``AGENT_CONFIGS``
        entry.
        """
        return "-" if skills_enabled else "."

    def build_command_invocation(
        self,
        command_name: str,
        args: str = "",
        *,
        project_root: Path | None = None,
    ) -> str:
        """Render ``/speckit-<cmd>`` for skills mode, ``/speckit.<cmd>`` legacy.

        ``IntegrationBase`` hardcodes ``.``; Bob's skills live at
        ``.bob/skills/speckit-<cmd>/SKILL.md``, so the base rendering names a
        command that does not exist in a skills-mode project.  The two layouts
        differ in the *separator* and in how a dotted extension command is
        spelled: skills flatten every dot (``speckit.git.commit`` ->
        ``/speckit-git-commit``, matching the installed
        ``.bob/skills/speckit-git-commit/`` directory), while legacy commands
        keep them (``/speckit.git.commit``).

        *project_root* is keyword-only so this stays a superset of the base
        signature that every other integration implements.  It is resolved
        through :meth:`is_skills_mode`, so a ``None`` root falls back to the
        same skills default that :meth:`effective_invoke_separator` and
        ``is_skills_mode`` rule 4 already apply -- the class answers
        "unknown project" consistently, whichever hook is asked.
        """
        if not self.is_skills_mode(None, project_root):
            return super().build_command_invocation(command_name, args)

        stem = command_name
        stem = stem.removeprefix("speckit.")
        invocation = "/speckit-" + stem.replace(".", "-")
        return f"{invocation} {args}" if args else invocation

    def _build_dispatch_prompt(
        self,
        command_name: str,
        args: str,
        project_root: Path | None,
    ) -> str:
        """Resolve the layout from *project_root* at dispatch time.

        Dispatch is the one caller that knows the target project, so it is
        where a legacy install can be detected and given ``/speckit.<cmd>``
        instead of the skills default.

        A ``None`` root resolves to the working directory rather than being
        passed through: ``dispatch_command`` runs ``bob`` with
        ``cwd = project_root or <the current directory>``, so when no root is
        given the cwd *is* the project being dispatched into.  Detecting its
        layout beats falling back to the layout-unknown default, which would
        send a legacy install the skills spelling.
        """
        root = project_root if project_root is not None else Path.cwd()
        return self.build_command_invocation(
            command_name, args, project_root=root
        )

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Non-interactive dispatch through ``bob run``.

        The prompt is **positional and last** -- Bob Shell 2.x has no ``-p`` on
        ``run``.  ``--trust`` is per-invocation (``run`` never persists it) and
        ``--accept-license`` is required non-interactively.

        *model* is ignored: ``run`` exposes no model flag; model choice comes
        from ``session.model`` in Bob's settings.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [
            self._resolve_executable(),
            "run",
            "--trust",
            "--accept-license",
            "-f",
            "json" if output_json else "pretty",
        ]
        self._apply_extra_args_env_var(args)
        args.append(prompt)
        return args

    def post_process_skill_content(self, content: str) -> str:
        """Bob skills are intent-activated; no slash-command note is injected.

        Preset/extension skill generators call this on the *registered*
        ``BobIntegration`` instance, not on :class:`_BobSkillsHelper`, so the
        no-op must be repeated here (delegating to the helper) — otherwise
        those paths would inherit ``IntegrationBase``'s default and inject
        ``/speckit-*`` hook guidance that core Bob skills intentionally omit.
        """
        return _BobSkillsHelper().post_process_skill_content(content)

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        parsed_options = parsed_options or {}
        if self.is_skills_mode(parsed_options, project_root):
            return _BobSkillsHelper().setup(
                project_root, manifest, parsed_options, **opts
            )
        _warn_legacy_commands_deprecated()
        return MarkdownIntegration.setup(
            _BobMarkdownHelper(), project_root, manifest, parsed_options, **opts
        )


===== ARQUIVO: src/specify_cli/integrations/claude/__init__.py =====
"""Claude Code integration."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import (
    IntegrationOption,
    SkillsIntegration,
    check_dispatch_settings,
    requested_dispatch_settings,
)
from ..manifest import IntegrationManifest
from ..._utils import dump_frontmatter

# ``--effort`` levels accepted by Claude Code 2.1.318. The CLI only warns about
# any other value and runs with its default effort, so per-step
# ``reasoning_effort`` is limited to these.
EFFORT_LEVELS: tuple[str, ...] = ("low", "medium", "high", "xhigh", "max")

# Mapping of command template stem → argument-hint text shown inline
# when a user invokes the slash command in Claude Code.
ARGUMENT_HINTS: dict[str, str] = {
    "specify": "Describe the feature you want to specify",
    "plan": "Optional guidance for the planning phase",
    "tasks": "Optional task generation constraints",
    "implement": "Optional implementation guidance or task filter",
    "analyze": "Optional focus areas for analysis",
    "clarify": "Optional areas to clarify in the spec",
    "constitution": "Principles or values for the project constitution",
    "checklist": "Domain or focus area for the checklist",
}

# Per-command frontmatter overrides for skills that should run in a forked
# subagent context. See https://code.claude.com/docs/en/skills#run-skills-in-a-subagent
#
# This is intentionally empty. ``analyze`` was previously forked (added in
# #2511) on the assumption that its heavy reads collapse to a short summary,
# but in practice ``/speckit-analyze`` returns a 300-500 line report that is
# injected back into the main conversation. In long sessions each subsequent
# fork inherits that growing context, compounding overhead until the chat
# freezes (#3185). Until a command genuinely returns a compact result, no
# command opts into ``context: fork``. The injection mechanism below stays in
# place so a future command can be added here when that holds true.
FORK_CONTEXT_COMMANDS: dict[str, dict[str, str]] = {}


class ClaudeIntegration(SkillsIntegration):
    """Integration for Claude Code skills."""

    key = "claude"
    config = {
        "name": "Claude Code",
        "folder": ".claude/",
        "commands_subdir": "skills",
        "install_url": "https://docs.anthropic.com/en/docs/claude-code/setup",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".claude/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "PreToolUse",
        "post_tool_use": "PostToolUse",
        "session_end": "SessionEnd",
        "user_prompt_submit": "UserPromptSubmit",
        "stop": "Stop",
    }
    events_config_file = ".claude/settings.json"
    events_format = "json-nested"
    supported_dispatch_settings = frozenset({"reasoning_effort"})

    # Set by ``setup()`` from ``--no-model-invocation``; applies to core
    # command skills only, since mandatory extension hooks rely on the model
    # invoking the hook skill. Integrations are process-wide singletons, so
    # preset overrides re-registered later in the same run (init, upgrade,
    # or a switch that installs Claude) see the same value. Commands that
    # rewrite skills without calling setup() (e.g. ``preset add``,
    # ``integration use``) get the default.
    _disable_model_invocation: bool = False

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--no-model-invocation",
                is_flag=True,
                default=False,
                help=(
                    "Install core command skills as user-invocable only "
                    "(disable-model-invocation: true)"
                ),
            )
        )
        return opts

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> list[str] | None:
        """Build ``claude -p`` arguments, adding ``--effort`` when requested."""
        # super() validates the runtime config, once, before the gate runs, so
        # its errors come first, as in dispatch_command().
        args = super().build_exec_args(
            prompt,
            model=model,
            output_json=output_json,
            integration_args=integration_args,
            integration_options=integration_options,
            project_root=project_root,
        )
        settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if settings:
            check_dispatch_settings(self, settings, via="build_exec_args")
        if args is not None and reasoning_effort is not None:
            args.extend(["--effort", reasoning_effort])
        return args

    def validate_dispatch_setting(self, name: str, value: str) -> None:
        """Reject effort levels that Claude Code would silently ignore.

        The value can be captured agent output, so the error does not repeat it.
        """
        if name == "reasoning_effort" and value not in EFFORT_LEVELS:
            raise ValueError(
                "Claude Code 'reasoning_effort' must be one of "
                f"{', '.join(EFFORT_LEVELS)}. To pass a newer level, set "
                'SPECKIT_INTEGRATION_CLAUDE_EXTRA_ARGS="--effort <value>" '
                "instead of 'reasoning_effort'."
            )

    def dispatch_setting_hint(self, setting: str) -> str | None:
        if setting == "context_size":
            return (
                "Choose a long-context model with the step's 'model' field "
                "instead."
            )
        return None

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        self._disable_model_invocation = (
            (parsed_options or {}).get("no_model_invocation") is True
        )
        try:
            return super().setup(
                project_root, manifest, parsed_options=parsed_options, **opts
            )
        except BaseException:
            self._disable_model_invocation = False
            raise

    @staticmethod
    def inject_argument_hint(content: str, hint: str) -> str:
        """Insert ``argument-hint`` after the ``description:`` scalar in YAML frontmatter.

        A long ``description`` gets folded by the YAML dumper across
        indented continuation lines (plain or quoted), and an embedded
        paragraph break can add unindented blank lines inside a quoted
        scalar. Inserting the new line right after the *first* line of
        that scalar — instead of after the whole scalar — either produces
        invalid YAML or gets silently absorbed into the description
        string (#4044), so every continuation line (indented, or blank)
        is skipped first.

        Skips injection if ``argument-hint:`` already exists in the
        frontmatter to avoid duplicate keys.
        """
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if argument-hint already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("argument-hint:"):
                return content  # already present

        out: list[str] = []
        in_fm = False
        dash_count = 0
        injected = False
        i = 0
        n = len(lines)
        while i < n:
            line = lines[i]
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                in_fm = dash_count == 1
                out.append(line)
                i += 1
                continue
            if in_fm and not injected and stripped.startswith("description:"):
                out.append(line)
                i += 1
                # Skip past folded/quoted continuation lines of the scalar
                # before inserting, so the new key lands after it ends.
                # Blank lines count too: PyYAML emits unindented blank
                # lines for embedded "\n\n" inside a quoted scalar.
                while i < n and (
                    lines[i][:1] in (" ", "\t") or lines[i].rstrip("\r\n") == ""
                ):
                    out.append(lines[i])
                    i += 1
                # Preserve the exact line-ending style (\r\n vs \n)
                if line.endswith("\r\n"):
                    eol = "\r\n"
                elif line.endswith("\n"):
                    eol = "\n"
                else:
                    eol = ""
                escaped = hint.replace("\\", "\\\\").replace('"', '\\"')
                out.append(f'argument-hint: "{escaped}"{eol}')
                injected = True
                continue
            out.append(line)
            i += 1
        return "".join(out)

    def _render_skill(self, template_name: str, frontmatter: dict[str, Any], body: str) -> str:
        """Render a processed command template as a Claude skill."""
        skill_name = f"speckit-{template_name.replace('.', '-')}"
        description = frontmatter.get(
            "description",
            f"Spec-kit workflow command: {template_name}",
        )
        skill_frontmatter = self._build_skill_fm(
            skill_name, description, f"templates/commands/{template_name}.md"
        )
        frontmatter_text = dump_frontmatter(skill_frontmatter)
        return f"---\n{frontmatter_text}\n---\n\n{body.strip()}\n"

    def _build_skill_fm(self, name: str, description: str, source: str) -> dict:
        from specify_cli import get_speckit_version
        from specify_cli.agents import CommandRegistrar
        return CommandRegistrar.build_skill_frontmatter(
            self.key, name, description, source, version=get_speckit_version()
        )

    @staticmethod
    def _inject_frontmatter_flag(content: str, key: str, value: str = "true") -> str:
        """Insert ``key: value`` before the closing ``---`` if not already present."""
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith(f"{key}:"):
                return content

        # Inject before the closing --- of frontmatter. Preserve the
        # existing EOL style, but default to "\n" (rather than "") when the
        # closing delimiter is the last line of the file with no trailing
        # newline -- otherwise the injected text glues onto the "---"
        # (e.g. "user-invocable: true---"), destroying the delimiter so a
        # later call's pre-scan/injection never finds a second "---" and
        # silently drops that key entirely.
        out: list[str] = []
        dash_count = 0
        injected = False
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2 and not injected:
                    if line.endswith("\r\n"):
                        eol = "\r\n"
                    elif line.endswith("\n"):
                        eol = "\n"
                    else:
                        eol = "\n"
                    out.append(f"{key}: {value}{eol}")
                    injected = True
            out.append(line)
        return "".join(out)

    @staticmethod
    def _skill_name_from_content(content: str) -> str | None:
        """Return the ``name:`` field of a skill's first frontmatter block."""
        dash_count = 0
        for line in content.splitlines():
            stripped = line.rstrip("\r\n")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("name:"):
                name = stripped[len("name:"):].strip().strip('"').strip("'")
                return name or None
        return None

    @staticmethod
    def _is_core_command_skill(name: str | None) -> bool:
        from specify_cli.extensions import CORE_COMMAND_NAMES  # lazy: avoids circular import

        return bool(name) and name.startswith("speckit-") and (
            name.removeprefix("speckit-") in CORE_COMMAND_NAMES
        )

    def post_process_skill_content(self, content: str) -> str:
        """Inject Claude-specific frontmatter flags, hook notes, and any
        per-command frontmatter.

        Applied by every skill-generation path (setup, presets, extensions),
        so command-specific frontmatter (argument-hint, fork context) stays
        consistent however the SKILL.md was produced.

        ``disable-model-invocation`` is ``true`` for core command skills when
        the last ``setup()`` in this process was given
        ``--no-model-invocation``, else ``false``.
        """
        updated = super().post_process_skill_content(content)
        updated = self._inject_frontmatter_flag(updated, "user-invocable")
        name = self._skill_name_from_content(updated)
        disable = self._disable_model_invocation and self._is_core_command_skill(name)
        updated = self._inject_frontmatter_flag(
            updated, "disable-model-invocation", "true" if disable else "false"
        )

        stem = name.removeprefix("speckit-") if name else None
        if stem:
            hint = ARGUMENT_HINTS.get(stem, "")
            if hint:
                updated = self.inject_argument_hint(updated, hint)
            fork_config = FORK_CONTEXT_COMMANDS.get(stem)
            if fork_config:
                for key, value in fork_config.items():
                    updated = self._inject_frontmatter_flag(updated, key, value)
        return updated


===== ARQUIVO: src/specify_cli/integrations/cline/__init__.py =====
"""Cline IDE integration."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

from ..base import MarkdownIntegration
from ..manifest import IntegrationManifest


# Note injected into hook sections so Cline maps dot-notation command
# names (from extensions.yml) to the hyphenated slash commands it uses.
_HOOK_COMMAND_NOTE = (
    "- When constructing slash commands from hook command names, "
    "replace dots (`.`) with hyphens (`-`). "
    "For example, `speckit.git.commit` → `/speckit-git-commit`.\n"
)


def format_cline_command_name(cmd_name: str) -> str:
    """Convert command name to Cline-compatible hyphenated format.

    Cline handles slash-commands optimally when they use hyphens instead of dots.
    This function converts dot-notation command names to hyphenated format.

    The function is idempotent: already-formatted names are returned unchanged.

    Examples:
        >>> format_cline_command_name("plan")
        'speckit-plan'
        >>> format_cline_command_name("speckit.plan")
        'speckit-plan'
        >>> format_cline_command_name("speckit.git.commit")
        'speckit-git-commit'

    Args:
        cmd_name: Command name in dot notation (speckit.foo.bar),
                  hyphenated format (speckit-foo-bar), or plain name (foo)

    Returns:
        Hyphenated command name with 'speckit-' prefix
    """
    cmd_name = cmd_name.replace(".", "-")

    if not cmd_name.startswith("speckit-"):
        cmd_name = f"speckit-{cmd_name}"

    return cmd_name


# Dotted ``speckit.*`` references in extension and preset command content.
_SPECKIT_DOTTED_REF = re.compile(r"\bspeckit\.[A-Za-z0-9-_]+(?:\.[A-Za-z0-9-_]+)*\b")


def _is_path_char(ch: str) -> bool:
    """Whether *ch* can end the directory part of a path before a separator."""
    return ch.isalnum() or ch in "._-~/\\}$"


# A ``%VAR%`` environment variable reference ending a directory name
# (``%TEMP%``, ``%ProgramFiles(x86)%``).
_ENV_VAR_DIR = re.compile(r"%[A-Za-z_][A-Za-z0-9_()]*%\Z")

_BRACKET_OPENERS = {")": "(", "]": "["}


def _ends_directory(text: str, sep: int) -> bool:
    """Whether the text before the separator at *sep* ends a directory name.

    Besides plain path-name characters this accepts a closing bracket that
    closes a whitespace-free group (``Program Files (x86)``,
    ``commands[old]``) and a ``%VAR%`` environment variable reference
    (``%TEMP%``).  An opening bracket, or a closing one around prose such as
    ``(see docs)``, does not end a directory, so ``[/speckit.foo.md]`` and
    ``(/speckit.foo.md)`` stay command references.
    """
    ch = text[sep - 1]
    if _is_path_char(ch):
        return True
    if ch in _BRACKET_OPENERS:
        opener = text.rfind(_BRACKET_OPENERS[ch], 0, sep - 1)
        group = text[opener + 1 : sep - 1]
        return (
            opener >= 0
            and bool(group)
            and ch not in group
            and not any(c.isspace() for c in group)
        )
    if ch == "%":
        return _ENV_VAR_DIR.search(text, 0, sep) is not None
    return False


def _is_drive_prefix(text: str, sep: int) -> bool:
    """Whether a Windows drive (``C:``) ends right before the separator at *sep*.

    The drive letter must stand alone, so ``C:\\speckit.foo.md`` and
    ``C:/speckit.foo.md`` count as root-level paths while ``ab:/speckit.foo.md``
    does not.
    """
    return (
        sep >= 2
        and text[sep - 1] == ":"
        and text[sep - 2].isascii()
        and text[sep - 2].isalpha()
        and (sep == 2 or not _is_path_char(text[sep - 3]))
    )


def _hyphenate_ref_match(match: re.Match[str]) -> str:
    """Hyphenate one dotted speckit reference, leaving ``.md`` file names alone.

    Command names may themselves end in an ``md`` segment: extension
    commands are ``speckit.<extension>.<command>`` and preset command names
    may contain further dots, so ``/speckit.foo.md`` and
    ``speckit.foo.bar.md`` can both be valid command references.  The
    ``.md`` suffix and the segment count therefore cannot tell a file name
    apart from a command.  A ``.md`` token is kept as a file name only when
    it sits inside a path (``commands/speckit.git.commit.md``), that is,
    when the separator before it ends a directory name (see
    ``_ends_directory``: ``commands/``, ``C:\\Program Files (x86)\\``,
    ``%TEMP%\\``, ``commands[old]/``) or follows a Windows drive
    (``C:\\speckit.foo.md``, ``C:/speckit.foo.md``).  A bare or
    slash-prefixed token is treated as a command reference, including after
    an opening bracket or other punctuation (``[/speckit.foo.md]``,
    ``(/speckit.foo.md)``).
    """
    ref = match.group(0)
    if ref.endswith(".md"):
        start = match.start()
        text = match.string
        if start >= 2 and text[start - 1] in "/\\" and (
            _ends_directory(text, start - 1) or _is_drive_prefix(text, start - 1)
        ):
            return ref
    return ref.replace(".", "-")


def hyphenate_command_refs(text: str) -> str:
    """Hyphenate dotted ``speckit.*`` command references in *text*."""
    return _SPECKIT_DOTTED_REF.sub(_hyphenate_ref_match, text)


def _hyphenate_frontmatter_refs(val: Any) -> Any:
    """Recursively hyphenate dotted ``speckit.*`` references in frontmatter values."""
    if isinstance(val, dict):
        return {k: _hyphenate_frontmatter_refs(v) for k, v in val.items()}
    if isinstance(val, list):
        return [_hyphenate_frontmatter_refs(x) for x in val]
    if isinstance(val, str):
        return hyphenate_command_refs(val)
    return val


class ClineIntegration(MarkdownIntegration):
    """Integration for Cline IDE."""

    key = "cline"
    config = {
        "name": "Cline",
        "folder": ".clinerules/",
        "commands_subdir": "workflows",
        "install_url": "https://github.com/cline/cline",
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".clinerules/workflows",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
        "inject_name": True,
        "format_name": format_cline_command_name,
        "invoke_separator": "-",
    }
    invoke_separator = "-"
    multi_install_safe = True

    def command_filename(self, template_name: str) -> str:
        """Cline uses hyphenated filenames (e.g. speckit-git-commit.md)."""
        return format_cline_command_name(template_name) + ".md"

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Cline installs hyphenated slash-commands (``/speckit-<name>``), so the
        dispatch invocation must match. The inherited MarkdownIntegration default
        builds the dotted ``/speckit.<name>``, which references a command Cline
        never registered. Reuse the same hyphenation as command_filename /
        the injected frontmatter name (see ``format_cline_command_name``),
        mirroring the forge integration.
        """
        invocation = "/" + format_cline_command_name(command_name)
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    def process_template(self, *args, **kwargs):
        """Ensure shared templates render Cline command references with hyphens."""
        kwargs.setdefault("invoke_separator", self.invoke_separator)
        return super().process_template(*args, **kwargs)

    @staticmethod
    def _inject_hook_command_note(content: str) -> str:
        """Insert a dot-to-hyphen note before each hook output instruction.

        Targets the line ``- For each executable hook, output the following``
        and inserts the note on the line before it, matching its indentation.
        Skips individual instructions that already have the note immediately
        above them.
        """
        note = _HOOK_COMMAND_NOTE.rstrip("\n")

        def repl(m: re.Match[str]) -> str:
            indent = m.group(1)
            instruction = m.group(2)
            # Check the line immediately above this instruction, mirroring the
            # shared ``SkillsIntegration`` helper. The previous whole-document
            # ``if "replace dots" in content`` scan meant any command or
            # extension markdown whose prose merely contained that phrase lost
            # the note entirely -- leaving the agent told to emit a dotted
            # ``/speckit.git.commit``, which Cline never registers -- and a
            # document with one already-noted section never got a note on a
            # second, un-noted one.
            previous_lines = content[:m.start()].splitlines()
            if previous_lines and previous_lines[-1] == indent + note:
                return m.group(0)
            # ``eol`` is empty when the regex matched via ``$`` because the
            # instruction was the final line of a file with no trailing
            # newline. Default to ``\n`` so the note never collapses onto
            # the same line as the instruction.
            eol = m.group(3) or "\n"
            return (
                indent
                + note
                + eol
                + indent
                + instruction
                + eol
            )

        # ``[ \t]*`` rather than ``\s*``: ``\s`` matches newlines, so the
        # captured "indent" could swallow a preceding blank line and the note
        # was then emitted with a spurious blank line between it and the
        # instruction. This also matches the shared base helper, without which
        # the per-instruction check above cannot line up.
        return re.sub(
            r"(?m)^([ \t]*)(- For each executable hook, output the following[^\r\n]*)(\r\n|\n|$)",
            repl,
            content,
        )

    @staticmethod
    def _rewrite_handoff_references(content: str) -> str:
        """Replace dot-notation agent references in handoffs with hyphens."""
        return re.sub(
            r"(?m)^(\s*agent:\s*)(speckit\.[A-Za-z0-9-_]+(?:\.[A-Za-z0-9-_]+)*)",
            lambda m: f"{m.group(1)}{format_cline_command_name(m.group(2))}",
            content,
        )

    def process_registered_command(
        self, frontmatter: dict[str, Any], body: str, *, source_id: str
    ) -> tuple[dict[str, Any], str]:
        """Hyphenate dotted command references in extension and preset commands.

        Cline only registers hyphenated slash commands, so references such as
        ``/speckit.git.commit`` in extension and preset command content are
        rewritten to ``/speckit-git-commit``.  ``speckit.*.md`` file names
        inside a path keep their extension.  Core commands (``source_id ==
        "core"``) are left unchanged; their references are rendered through
        ``invoke_separator`` instead.
        """
        if source_id == "core":
            return frontmatter, body
        return _hyphenate_frontmatter_refs(frontmatter), hyphenate_command_refs(body)

    def post_process_command_content(self, content: str) -> str:
        """Apply Cline-specific transformations to command content.

        Overrides the ``IntegrationBase`` hook of the same name so that
        ``CommandRegistrar.register_commands()`` (which dispatches to
        ``post_process_command_content``) applies these transforms to
        extension/preset command files too, not just core commands.
        """
        updated = self._inject_hook_command_note(content)
        updated = self._rewrite_handoff_references(updated)
        return updated

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install Cline commands and apply post-processing transformations."""
        created = super().setup(project_root, manifest, parsed_options, **opts)

        # Post-process generated command files
        dest_dir = self.commands_dest(project_root).resolve()

        for path in created:
            # Only touch .md files under the commands directory
            try:
                path.resolve().relative_to(dest_dir)
            except ValueError:
                continue
            if path.suffix != ".md":
                continue

            content_bytes = path.read_bytes()
            content = content_bytes.decode("utf-8")

            updated = self.post_process_command_content(content)

            if updated != content:
                from .._file_changes import write_bytes

                write_bytes(path, updated.encode("utf-8"))
                self.record_file_in_manifest(path, project_root, manifest)

        return created


===== ARQUIVO: src/specify_cli/integrations/codebuddy/__init__.py =====
"""CodeBuddy CLI integration."""

from ..base import MarkdownIntegration


class CodebuddyIntegration(MarkdownIntegration):
    key = "codebuddy"
    config = {
        "name": "CodeBuddy",
        "folder": ".codebuddy/",
        "commands_subdir": "commands",
        "install_url": "https://www.codebuddy.cn/docs/cli/installation",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".codebuddy/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True


===== ARQUIVO: src/specify_cli/integrations/codex/__init__.py =====
"""Codex CLI integration — skills-based agent.

Codex uses the ``.agents/skills/speckit-<name>/SKILL.md`` layout.
Commands are deprecated; ``--skills`` defaults to ``True``.
"""

from __future__ import annotations
import re
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import (
    IntegrationOption,
    SkillsIntegration,
    check_dispatch_settings,
    requested_dispatch_settings,
)

# ``model_context_window`` is a TOML integer that Codex reads as an i64.
_CONTEXT_WINDOW = re.compile(r"[1-9][0-9]*")
_MAX_CONTEXT_WINDOW = 2**63 - 1


class CodexIntegration(SkillsIntegration):
    """Integration for OpenAI Codex CLI."""

    key = "codex"
    config = {
        "name": "Codex CLI",
        "folder": ".agents/",
        "commands_subdir": "skills",
        "install_url": "https://github.com/openai/codex",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".agents/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    dev_no_symlink = True
    multi_install_safe = True
    supported_dispatch_settings = frozenset({"reasoning_effort", "context_size"})

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "PreToolUse",
        "post_tool_use": "PostToolUse",
        "session_end": "SessionEnd",
        "user_prompt_submit": "UserPromptSubmit",
        "stop": "Stop",
    }
    events_config_file = ".codex/config.toml"
    events_format = "toml"

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> list[str] | None:
        # Codex uses ``codex exec "prompt"`` for non-interactive mode.
        # Resolve argv[0] via the shared executable resolver so operators can
        # override the binary with SPECKIT_INTEGRATION_CODEX_EXECUTABLE.
        self.validate_runtime_config(integration_args, integration_options)
        settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if settings:
            check_dispatch_settings(self, settings, via="build_exec_args")
        args: list[str] = [self._resolve_executable(), "exec", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        # ``-c`` values are parsed as TOML. The checked value cannot contain
        # quotes, backslashes, or control characters, so it forms a valid
        # basic string as-is.
        if reasoning_effort is not None:
            args.extend(["-c", f'model_reasoning_effort="{reasoning_effort}"'])
        if context_size is not None:
            args.extend(["-c", f"model_context_window={context_size}"])
        if output_json:
            args.append("--json")
        return args

    def validate_dispatch_setting(self, name: str, value: str) -> None:
        """Require ``context_size`` to be a token count Codex can parse.

        The value can be captured agent output, so the error does not repeat it.
        """
        if name == "context_size" and (
            _CONTEXT_WINDOW.fullmatch(value) is None
            or int(value) > _MAX_CONTEXT_WINDOW
        ):
            raise ValueError(
                "Codex 'context_size' must be a positive integer token count "
                "(model_context_window) without leading zeros, at most "
                f"{_MAX_CONTEXT_WINDOW}."
            )

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Codex)",
            )
        )
        return opts


===== ARQUIVO: src/specify_cli/integrations/command_code/__init__.py =====
"""Command Code integration — skills-based agent.

Command Code loads agent skills from ``.commandcode/skills/speckit-<name>/SKILL.md``
(project) or ``~/.commandcode/skills/`` (personal). Skills are invoked in chat
with ``$speckit-<name>``.
"""

from __future__ import annotations

from ..base import IntegrationOption, SkillsIntegration


class CommandCodeIntegration(SkillsIntegration):
    """Integration for Command Code CLI."""

    key = "command-code"
    config = {
        "name": "Command Code",
        "folder": ".commandcode/",
        "commands_subdir": "skills",
        "install_url": "https://commandcode.ai/docs",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".commandcode/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Command Code)",
            ),
        ]


===== ARQUIVO: src/specify_cli/integrations/copilot/__init__.py =====
"""Copilot integration — GitHub Copilot in VS Code.

Copilot supports two layouts:
- Skills are the default and use ``speckit-<name>/SKILL.md`` directories under
  ``.github/skills/``
- ``--commands`` uses ``.agent.md`` files, companion ``.prompt.md`` files, and
  a VS Code settings merge

The two modes are mutually exclusive. The commands layout remains supported,
but is no longer the preferred default.

The commands layout has several unique behaviors compared to standard markdown
agents:
- Commands use ``.agent.md`` extension (not ``.md``)
- Each command gets a companion ``.prompt.md`` file in ``.github/prompts/``
- Installs ``.vscode/settings.json`` with prompt file recommendations
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence

import json
import os
import shutil
import warnings
from pathlib import Path
from typing import Any

import typer

from .._capture import run_captured
from ..base import (
    IntegrationBase,
    IntegrationOption,
    SkillsIntegration,
    check_dispatch_settings,
    requested_dispatch_settings,
)
from ..manifest import IntegrationManifest

_COPILOT_CORE_COMMANDS = {
    "analyze",
    "checklist",
    "clarify",
    "constitution",
    "converge",
    "implement",
    "plan",
    "specify",
    "tasks",
}

# ``--reasoning-effort`` levels and ``--context`` tiers accepted by GitHub
# Copilot CLI 1.0.106. The CLI rejects any other value with an error that
# repeats it, and a value can be captured agent output, so per-step
# ``reasoning_effort`` and ``context_size`` are limited to these.
REASONING_EFFORT_LEVELS: tuple[str, ...] = (
    "none", "minimal", "low", "medium", "high", "xhigh", "max"
)
CONTEXT_TIERS: tuple[str, ...] = ("default", "long_context")


def _copilot_executable() -> str:
    """Return the executable name for Copilot CLI on this platform.

    On Windows, the Copilot CLI may be installed as `copilot.exe` (e.g. a
    standalone installer, winget, scoop) or as a `copilot.cmd` npm shim.
    Probe `PATH` for whichever is actually present instead of assuming the
    npm-style shim.
    """
    if os.name != "nt":
        return "copilot"

    for candidate in ("copilot.exe", "copilot.cmd"):
        if shutil.which(candidate):
            return candidate

    # Nothing found on PATH — keep the historical default so the
    # resulting "command not found" error still references the
    # previously expected name.
    return "copilot.cmd"


def _allow_all() -> bool:
    """Return True if the Copilot CLI should run with full permissions.

    Checks ``SPECKIT_COPILOT_ALLOW_ALL_TOOLS`` first (new canonical name).
    Falls back to the deprecated ``SPECKIT_ALLOW_ALL_TOOLS`` if set,
    emitting a deprecation warning.  Default when neither is set: enabled.
    """
    new_var = os.environ.get("SPECKIT_COPILOT_ALLOW_ALL_TOOLS")
    if new_var is not None:
        return new_var != "0"

    old_var = os.environ.get("SPECKIT_ALLOW_ALL_TOOLS")
    if old_var is not None:
        warnings.warn(
            "SPECKIT_ALLOW_ALL_TOOLS is deprecated; "
            "use SPECKIT_COPILOT_ALLOW_ALL_TOOLS instead.",
            UserWarning,
            stacklevel=2,
        )
        return old_var != "0"

    return True


def _validate_mode_options(parsed_options: dict[str, Any] | None) -> None:
    """Reject the two explicit Copilot layout selectors used together."""
    opts = parsed_options or {}
    if opts.get("skills") and opts.get("commands"):
        from ..._console import console

        console.print(
            "[red]Error:[/red] --skills and --commands are mutually exclusive; "
            "pass only one."
        )
        raise typer.Exit(1)


class _CopilotSkillsHelper(SkillsIntegration):
    """Internal helper used when Copilot is scaffolded in skills mode.

    Not registered in the integration registry — only used as the default
    skills-layout delegate by ``CopilotIntegration``.
    """

    key = "copilot"
    config = {
        "name": "GitHub Copilot",
        "folder": ".github/",
        "commands_subdir": "skills",
        "install_url": "https://docs.github.com/en/copilot/concepts/agents/copilot-cli/about-copilot-cli",
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".github/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }


class CopilotIntegration(IntegrationBase):
    """Integration for GitHub Copilot (VS Code IDE + CLI).

    The default IDE integration (``requires_cli: False``) installs skills under
    ``.github/skills/``. Pass ``--commands`` via ``--integration-options`` to
    install the supported ``.agent.md`` + ``.prompt.md`` layout instead.
    Workflow dispatch additionally requires the ``copilot`` CLI to be installed
    separately.
    """

    key = "copilot"
    config = {
        "name": "GitHub Copilot",
        "folder": ".github/",
        "commands_subdir": "agents",
        "install_url": "https://docs.github.com/en/copilot/concepts/agents/copilot-cli/about-copilot-cli",
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".github/agents",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".agent.md",
    }
    invoke_separator = "-"
    # Translated by both receiving methods defined below: build_exec_args()
    # for prompt steps and dispatch_command() for command steps.
    supported_dispatch_settings = frozenset({"reasoning_effort", "context_size"})

    CANONICAL_TO_NATIVE = {
        "session_start": "sessionStart",
        "pre_tool_use": "preToolUse",
        "post_tool_use": "postToolUse",
        "session_end": "sessionEnd",
        "user_prompt_submit": "userPromptSubmitted",
        # Copilot CLI supports the canonical per-turn stop lifecycle as native
        # agentStop (U3); mapping it so an extension's stop handler fires.
        "stop": "agentStop",
    }
    events_config_file = ".github/hooks/speckit.json"
    events_format = "copilot-json"
    # Copilot consumes additionalContext from sessionStart and drops command
    # hook output from userPromptSubmitted.
    events_context_envelope = {
        "session_start": "additionalContext",
        "user_prompt_submit": "suppress",
    }

    # Mutable flag set by setup() — indicates the active scaffolding mode.
    _skills_mode: bool = True

    # Set by ``setup()`` from ``--no-model-invocation`` (skills layout only);
    # applies to core command skills only, since mandatory extension hooks rely
    # on the model invoking the hook skill. Integrations are process-wide
    # singletons, so preset overrides re-registered later in the same run see
    # the same value. Commands that rewrite skills without calling ``setup()``
    # (e.g. ``preset add``, ``integration use``) get the default.
    _disable_model_invocation: bool = False

    def effective_invoke_separator(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> str:
        """Return the separator for the resolved Copilot layout."""
        return "-" if self.is_skills_mode(parsed_options, project_root) else "."

    def is_skills_mode(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> bool:
        """Copilot defaults to skills; ``--commands`` opts into commands mode.

        Explicit flags override on-disk detection. Without a flag, existing
        projects retain their managed Spec Kit layout while fresh projects use
        skills. This prevents ``use`` and ``upgrade`` from silently migrating
        projects created before skills became the default.
        """
        opts = parsed_options or {}
        _validate_mode_options(opts)
        if opts.get("skills"):
            return True
        if opts.get("commands"):
            return False
        if project_root is not None:
            project_root = Path(project_root)
            manifest_path = (
                project_root
                / ".specify"
                / "integrations"
                / "copilot.manifest.json"
            )
            if manifest_path.is_file():
                try:
                    manifest_files = IntegrationManifest.load(
                        self.key, Path(project_root)
                    ).files
                except (OSError, ValueError):
                    manifest_files = None
                if manifest_files is not None and any(
                    path.startswith(".github/skills/speckit-")
                    and path.endswith("/SKILL.md")
                    for path in manifest_files
                ):
                    return True
                if manifest_files is not None and any(
                    path.startswith(".github/agents/speckit.")
                    and path.endswith(".agent.md")
                    for path in manifest_files
                ):
                    return False

            github_dir = project_root / ".github"
            has_managed_skills = any(
                (
                    github_dir
                    / "skills"
                    / f"speckit-{command}"
                    / "SKILL.md"
                ).is_file()
                for command in _COPILOT_CORE_COMMANDS
            )
            has_managed_commands = any(
                (
                    github_dir
                    / "agents"
                    / f"speckit.{command}.agent.md"
                ).is_file()
                or (
                    github_dir
                    / "prompts"
                    / f"speckit.{command}.prompt.md"
                ).is_file()
                for command in _COPILOT_CORE_COMMANDS
            )
            if has_managed_commands and not has_managed_skills:
                return False
        return True

    def invoke_separator_for_mode(self, skills_enabled: bool) -> str:
        """Skills projects render ``/speckit-<cmd>``; commands use ``.``.

        Copilot is dual-layout, so — like Bob — the command-reference
        separator depends on the persisted ``ai_skills`` state rather than a
        single static value.  This keeps preset/extension command refs in a
        Copilot skills project consistent with ``build_command_invocation``
        (which emits ``/speckit-<stem>``).
        """
        return "-" if skills_enabled else "."

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        # Compose with super() so the base class declares --events for this
        # event-capable integration; otherwise --integration-options
        # "--events false" is rejected as unknown (#9).
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=False,
                help=(
                    "Force the default skills layout (.github/skills/), "
                    "overriding on-disk auto-detection"
                ),
            ),
        )
        opts.append(
            IntegrationOption(
                "--commands",
                is_flag=True,
                default=False,
                help=(
                    "Scaffold .github/agents/*.agent.md commands with companion "
                    ".github/prompts/*.prompt.md files instead of the default "
                    "skills layout"
                ),
            ),
        )
        opts.append(
            IntegrationOption(
                "--no-model-invocation",
                is_flag=True,
                default=False,
                help=(
                    "Install core command skills as user-invocable only "
                    "(disable-model-invocation: true); skills layout only, documented for VS Code"
                ),
            ),
        )
        return opts

    def _resolve_executable(self) -> str:
        """Return the Copilot CLI executable, respecting the env-var override.

        Checks ``SPECKIT_INTEGRATION_COPILOT_EXECUTABLE`` first.  Falls
        back to the platform-specific default from ``_copilot_executable()``:
        on Windows this probes ``PATH`` for ``copilot.exe`` then
        ``copilot.cmd``, only falling back to ``copilot.cmd`` when neither is
        found; elsewhere it is always ``copilot``.
        """
        env_name = "SPECKIT_INTEGRATION_COPILOT_EXECUTABLE"
        override = os.environ.get(env_name, "").strip()
        return override if override else _copilot_executable()

    def _dispatch_setting_args(
        self,
        *,
        via: str,
        reasoning_effort: str | None,
        context_size: str | None,
    ) -> list[str]:
        """Gate per-step dispatch settings and return their Copilot CLI flags.

        *via* names the method that received the settings, as for
        :func:`check_dispatch_settings`. The gate calls
        :meth:`validate_dispatch_setting`, so only values the CLI accepts
        reach it.
        """
        settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if not settings:
            return []
        check_dispatch_settings(self, settings, via=via)
        args: list[str] = []
        if reasoning_effort is not None:
            args.extend(["--reasoning-effort", reasoning_effort])
        if context_size is not None:
            args.extend(["--context", context_size])
        return args

    def validate_dispatch_setting(self, name: str, value: str) -> None:
        """Reject values that Copilot CLI does not accept.

        Copilot CLI repeats a rejected value in its error, and the value can be
        captured agent output, so Spec Kit rejects it first without repeating it.
        """
        if name == "reasoning_effort" and value not in REASONING_EFFORT_LEVELS:
            raise ValueError(
                "GitHub Copilot 'reasoning_effort' must be one of "
                f"{', '.join(REASONING_EFFORT_LEVELS)}. To pass a newer level, "
                'set SPECKIT_INTEGRATION_COPILOT_EXTRA_ARGS="--reasoning-effort '
                "<value>\" instead of 'reasoning_effort'."
            )
        if name == "context_size" and value not in CONTEXT_TIERS:
            raise ValueError(
                "GitHub Copilot 'context_size' must be one of "
                f"{', '.join(CONTEXT_TIERS)}. To pass a newer tier, set "
                'SPECKIT_INTEGRATION_COPILOT_EXTRA_ARGS="--context <value>" '
                "instead of 'context_size'."
            )

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> list[str] | None:
        self.validate_runtime_config(integration_args, integration_options)
        setting_args = self._dispatch_setting_args(
            via="build_exec_args",
            reasoning_effort=reasoning_effort,
            context_size=context_size,
        )
        # GitHub Copilot CLI uses ``copilot -p "prompt"`` for
        # non-interactive mode.  --yolo enables all permissions
        # (tools, paths, and URLs) so the agent can perform file
        # edits and shell commands without interactive prompts.
        # Controlled by SPECKIT_COPILOT_ALLOW_ALL_TOOLS env var
        # (default: enabled).  The deprecated SPECKIT_ALLOW_ALL_TOOLS
        # is also honoured as a fallback.
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if _allow_all():
            args.append("--yolo")
        if model:
            args.extend(["--model", model])
        args.extend(setting_args)
        if output_json:
            args.extend(["--output-format", "json"])
        return args

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Build the native invocation for a Copilot command.

        Commands mode: agents are not slash-commands — return args as prompt.
        Skills mode (default): ``/speckit-<stem>`` slash-command dispatch.
        """
        if self._skills_mode:
            stem = command_name
            if stem.startswith("speckit."):
                stem = stem[len("speckit."):]
            invocation = "/speckit-" + stem.replace(".", "-")
            if args:
                invocation = f"{invocation} {args}"
            return invocation
        return args or ""

    def dispatch_command(
        self,
        command_name: str,
        args: str = "",
        *,
        project_root: Path | None = None,
        model: str | None = None,
        timeout: int = 600,
        stream: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        output_json: bool | None = None,
        capture_max_bytes: int | None = None,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> dict[str, Any]:
        """Dispatch via ``--agent speckit.<stem>`` instead of slash-commands.

        Copilot ``.agent.md`` files are agents, not skills.  The CLI
        selects them with ``--agent <name>`` and the prompt is just
        the user's arguments.

        In skills mode, the prompt includes the skill invocation
        (``/speckit-<stem>``).
        """
        import subprocess

        if stream and capture_max_bytes is not None:
            raise ValueError("capture_max_bytes requires stream=False.")
        if output_json is None:
            output_json = not stream

        self.validate_runtime_config(integration_args, integration_options)
        setting_args = self._dispatch_setting_args(
            via="dispatch_command",
            reasoning_effort=reasoning_effort,
            context_size=context_size,
        )

        stem = command_name
        if stem.startswith("speckit."):
            stem = stem[len("speckit."):]

        skills_mode = (
            self.is_skills_mode(project_root=project_root)
            if project_root
            else self._skills_mode
        )

        if skills_mode:
            prompt = "/speckit-" + stem.replace(".", "-")
            if args:
                prompt = f"{prompt} {args}"
        else:
            agent_name = f"speckit.{stem}"
            prompt = args or ""

        cli_args = [self._resolve_executable(), "-p", prompt]
        # Honour SPECKIT_INTEGRATION_COPILOT_EXTRA_ARGS for real workflow
        # runs.  `dispatch_command` builds cli_args inline rather than
        # going through `build_exec_args`, so the hook must be invoked
        # here too — otherwise the env var is silently ignored.
        self._apply_extra_args_env_var(cli_args)
        if not skills_mode:
            cli_args.extend(["--agent", agent_name])
        if _allow_all():
            cli_args.append("--yolo")
        if model:
            cli_args.extend(["--model", model])
        cli_args.extend(setting_args)
        if output_json:
            cli_args.extend(["--output-format", "json"])

        cwd = str(project_root) if project_root else None

        if stream:
            try:
                result = subprocess.run(
                    cli_args,
                    text=True,
                    cwd=cwd,
                )
            except KeyboardInterrupt:
                return {
                    "exit_code": 130,
                    "stdout": "",
                    "stderr": "Interrupted by user",
                }
            return {
                "exit_code": result.returncode,
                "stdout": "",
                "stderr": "",
            }

        if capture_max_bytes is not None:
            return run_captured(
                cli_args,
                cwd=cwd,
                timeout=timeout,
                max_bytes=capture_max_bytes,
            ).as_dispatch_result()

        result = subprocess.run(
            cli_args,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            cwd=cwd,
            timeout=timeout,
        )
        return {
            "exit_code": result.returncode,
            "stdout": result.stdout,
            "stderr": result.stderr,
        }

    def command_filename(self, template_name: str) -> str:
        """Copilot commands use ``.agent.md`` extension."""
        return f"speckit.{template_name}.agent.md"

    def stale_cleanup_exclusions(self) -> set[str]:
        """Protect ``.vscode/settings.json`` from upgrade stale-deletion.

        ``setup()`` records this file in the manifest only when it creates it;
        when it already exists the file is merged and intentionally left
        untracked.  On upgrade the untracked-but-existing file would otherwise
        be flagged stale and deleted, destroying user settings (and the file
        the integration still manages).
        """
        exclusions = super().stale_cleanup_exclusions()
        exclusions.add(".vscode/settings.json")
        return exclusions

    @staticmethod
    def _inject_frontmatter_flag(content: str, key: str, value: str = "true") -> str:
        """Insert ``key: value`` before the closing ``---`` if not already present."""
        lines = content.splitlines(keepends=True)
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith(f"{key}:"):
                return content

        out: list[str] = []
        dash_count = 0
        injected = False
        for line in lines:
            if line.rstrip("\n\r") == "---":
                dash_count += 1
                if dash_count == 2 and not injected:
                    eol = "\r\n" if line.endswith("\r\n") else "\n"
                    out.append(f"{key}: {value}{eol}")
                    injected = True
            out.append(line)
        return "".join(out)

    @staticmethod
    def _skill_name_from_content(content: str) -> str | None:
        """Return the ``name:`` field of a skill's first frontmatter block."""
        dash_count = 0
        for line in content.splitlines():
            stripped = line.rstrip("\r\n")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("name:"):
                name = stripped[len("name:"):].strip().strip('"').strip("'")
                return name or None
        return None

    @staticmethod
    def _is_core_command_skill(name: str | None) -> bool:
        from specify_cli.extensions import CORE_COMMAND_NAMES  # lazy: avoids circular import

        return bool(name) and name.startswith("speckit-") and (
            name.removeprefix("speckit-") in CORE_COMMAND_NAMES
        )

    def post_process_skill_content(self, content: str) -> str:
        """Inject shared hook guidance into Copilot skill content.

        Delegates to :class:`_CopilotSkillsHelper` for shared post-processing.
        The ``mode:`` frontmatter field is intentionally omitted: VS Code
        Copilot Agent Skills do not support it (see issue #2799).

        ``disable-model-invocation: true`` is added to core command skills
        when the last ``setup()`` in this process was given
        ``--no-model-invocation`` in the skills layout. Otherwise the key is
        omitted, which VS Code treats as ``false``.
        """
        updated = _CopilotSkillsHelper().post_process_skill_content(content)
        if self._disable_model_invocation and self._is_core_command_skill(
            self._skill_name_from_content(updated)
        ):
            updated = self._inject_frontmatter_flag(
                updated, "disable-model-invocation"
            )
        return updated

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install Copilot skills or the opt-in commands layout.

        Skills are the default. ``parsed_options["commands"]`` selects
        ``.agent.md`` files, companion prompts, and the VS Code settings merge.
        Existing managed command layouts are preserved when no mode is explicit.
        """
        parsed_options = parsed_options or {}
        self._skills_mode = self.is_skills_mode(parsed_options, project_root)
        self._disable_model_invocation = (
            self._skills_mode and parsed_options.get("no_model_invocation") is True
        )
        try:
            if self._skills_mode:
                created = self._setup_skills(project_root, manifest, parsed_options, **opts)
            else:
                created = self._setup_commands(project_root, manifest, parsed_options, **opts)

            # Install agent runtime events
            event_files = self.emit_events(
                project_root, manifest, events=opts.get("events"), parsed_options=parsed_options,
                force=opts.get("force", False),
            )
        except BaseException:
            self._disable_model_invocation = False
            raise

        created.extend(event_files)
        return created

    def _setup_commands(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Commands mode: .agent.md + .prompt.md + VS Code settings merge."""
        project_root_resolved = project_root.resolve()
        if manifest.project_root != project_root_resolved:
            raise ValueError(
                f"manifest.project_root ({manifest.project_root}) does not match "
                f"project_root ({project_root_resolved})"
            )

        templates = self.list_command_templates()
        if not templates:
            return []

        from ...presets import PresetResolver

        preset_resolver = PresetResolver(project_root_resolved)

        dest = self.commands_dest(project_root)
        dest_resolved = dest.resolve()
        try:
            dest_resolved.relative_to(project_root_resolved)
        except ValueError as exc:
            raise ValueError(
                f"Integration destination {dest_resolved} escapes "
                f"project root {project_root_resolved}"
            ) from exc
        from .._file_changes import make_directories

        make_directories(dest)
        created: list[Path] = []

        script_type = opts.get("script_type", "sh")
        arg_placeholder = self.registrar_config.get("args", "$ARGUMENTS")

        # 1. Process and write command files as .agent.md
        for src_file in templates:
            resolved_template = preset_resolver.resolve(
                f"speckit.{src_file.stem}", template_type="command"
            )
            source_path = resolved_template or src_file
            raw = source_path.read_text(encoding="utf-8")
            processed = self.process_template(
                raw, self.key, script_type, arg_placeholder,
                project_root=project_root,
            )
            dst_name = self.command_filename(src_file.stem)
            dst_file = self.write_file_and_record(
                processed, dest / dst_name, project_root, manifest
            )
            created.append(dst_file)

        # 2. Generate companion .prompt.md files from the templates we just wrote
        prompts_dir = project_root / ".github" / "prompts"
        for src_file in templates:
            cmd_name = f"speckit.{src_file.stem}"
            prompt_content = f"---\nagent: {cmd_name}\n---\n"
            prompt_file = self.write_file_and_record(
                prompt_content,
                prompts_dir / f"{cmd_name}.prompt.md",
                project_root,
                manifest,
            )
            created.append(prompt_file)

        # Write .vscode/settings.json
        settings_src = self._vscode_settings_path()
        if settings_src and settings_src.is_file():
            dst_settings = project_root / ".vscode" / "settings.json"
            if dst_settings.exists():
                # Merge into existing — don't track since we can't safely
                # remove the user's settings file on uninstall.
                self._merge_vscode_settings(settings_src, dst_settings)
            else:
                from .._file_changes import changing_file

                with changing_file(dst_settings):
                    dst_settings.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(settings_src, dst_settings)
                self.record_file_in_manifest(dst_settings, project_root, manifest)
                created.append(dst_settings)


        return created

    def _setup_skills(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Skills mode: delegate to ``_CopilotSkillsHelper`` then post-process."""
        helper = _CopilotSkillsHelper()
        created = SkillsIntegration.setup(
            helper, project_root, manifest, parsed_options, **opts
        )

        # Post-process generated skill files with Copilot-specific frontmatter
        skills_dir = helper.skills_dest(project_root).resolve()
        for path in created:
            try:
                path.resolve().relative_to(skills_dir)
            except ValueError:
                continue
            if path.name != "SKILL.md":
                continue

            content = path.read_text(encoding="utf-8")
            updated = self.post_process_skill_content(content)
            if updated != content:
                from .._file_changes import write_bytes

                write_bytes(path, updated.encode("utf-8"))
                self.record_file_in_manifest(path, project_root, manifest)

        return created

    def _vscode_settings_path(self) -> Path | None:
        """Return path to the bundled vscode-settings.json template."""
        tpl_dir = self.shared_templates_dir()
        if tpl_dir:
            candidate = tpl_dir / "vscode-settings.json"
            if candidate.is_file():
                return candidate
        return None

    @staticmethod
    def _merge_vscode_settings(src: Path, dst: Path) -> None:
        """Merge settings from *src* into existing *dst* JSON file.

        Top-level keys from *src* are added only if missing in *dst*.
        For dict-valued keys, sub-keys are merged the same way.

        If *dst* cannot be parsed (e.g. JSONC with comments), the merge
        is skipped to avoid overwriting user settings.
        """
        try:
            existing = json.loads(dst.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, UnicodeDecodeError, OSError):
            # Cannot parse existing file (likely JSONC with comments).
            # Skip merge to preserve the user's settings, but show
            # what they should add manually.
            import logging
            template_content = src.read_text(encoding="utf-8")
            logging.getLogger(__name__).warning(
                "Could not parse %s (may contain JSONC comments). "
                "Skipping settings merge to preserve existing file.\n"
                "Please add the following settings manually:\n%s",
                dst, template_content,
            )
            return

        new_settings = json.loads(src.read_text(encoding="utf-8"))

        if not isinstance(existing, dict) or not isinstance(new_settings, dict):
            import logging
            logging.getLogger(__name__).warning(
                "Skipping settings merge: %s or template is not a JSON object.", dst
            )
            return

        changed = False
        for key, value in new_settings.items():
            if key not in existing:
                existing[key] = value
                changed = True
            elif isinstance(existing[key], dict) and isinstance(value, dict):
                for sub_key, sub_value in value.items():
                    if sub_key not in existing[key]:
                        existing[key][sub_key] = sub_value
                        changed = True

        if not changed:
            return

        # A lone surrogate (\ud800) can't be UTF-8 encoded; write it back as its JSON escape.
        from .._file_changes import write_text

        write_text(
            dst,
            json.dumps(existing, indent=4, ensure_ascii=False) + "\n",
            encoding="utf-8",
            errors="backslashreplace",
        )


===== ARQUIVO: src/specify_cli/integrations/cursor_agent/__init__.py =====
"""Cursor IDE integration.

Cursor Agent uses the ``.cursor/skills/speckit-<name>/SKILL.md`` layout.
Commands are deprecated; ``--skills`` defaults to ``True``.

The IDE/skills flow is the primary path and works without the
``cursor-agent`` CLI being installed (``requires_cli=False``).  Workflow
dispatch via ``cursor-agent -p --trust --approve-mcps --force <prompt>``
is offered as an opt-in capability — the presence of ``build_exec_args()``
is what indicates dispatch support, mirroring ``CopilotIntegration``.
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import IntegrationOption, SkillsIntegration


class CursorAgentIntegration(SkillsIntegration):
    key = "cursor-agent"
    config = {
        "name": "Cursor",
        "folder": ".cursor/",
        "commands_subdir": "skills",
        "install_url": "https://docs.cursor.com/en/cli/overview",
        # IDE-first integration: ``specify init --integration cursor-agent`` must
        # work without the ``cursor-agent`` CLI installed (the IDE flow
        # uses skills directly).  Workflow dispatch additionally requires
        # the CLI on PATH, but that's enforced at dispatch time via
        # ``shutil.which`` rather than as a hard ``specify init`` precheck.
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".cursor/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    multi_install_safe = True

    CANONICAL_TO_NATIVE = {
        "session_start": "sessionStart",
        "pre_tool_use": "preToolUse",
        "post_tool_use": "postToolUse",
        "session_end": "sessionEnd",
        "user_prompt_submit": "beforeSubmitPrompt",
        "stop": "stop",
    }
    events_config_file = ".cursor/hooks.json"
    events_format = "json-flat"
    # Cursor sessionStart injects a top-level additional_context (snake_case)
    # field (C13). beforeSubmitPrompt has no context output field (block/allow
    # only), and plain text on any hook fails Cursor's JSON parse — suppress
    # everything else.
    events_context_envelope = {
        "*": "suppress",
        "session_start": "additional_context",
    }

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``cursor-agent`` execution.

        Always returns argv (no ``requires_cli`` guard) so workflow
        dispatch is supported even though the integration's ``config``
        sets ``requires_cli=False`` to keep the IDE-only flow unblocked.
        This mirrors ``CopilotIntegration``: dispatch support is signalled
        by overriding ``build_exec_args()``, not by the ``requires_cli``
        flag (which is reserved for the ``specify init`` precheck).

        Mandatory headless flags:

        * ``-p`` — print/headless mode (access to all tools)
        * ``--trust`` — bypass Workspace Trust prompt (CLI exits non-zero
          otherwise)
        * ``--approve-mcps`` — auto-approve MCP server loading (otherwise
          MCP servers stay ``not loaded (needs approval)`` and tool calls
          to them are silently dropped)
        * ``--force`` — auto-approve tool invocations (shell/write/MCP),
          matching the implicit "trusted environment" semantics that other
          integrations (``claude -p``, ``codex --exec``) get by default

        Together these are the minimum set required to make
        ``specify workflow run speckit --input integration=cursor-agent``
        behave the same way as it does for ``claude`` / ``codex``.
        Verified locally: with ``--approve-mcps --force`` the agent can
        call any configured MCP server (e.g. ``dingtalk-doc``) and write
        files during ``/speckit-*`` skill execution; without them the run
        either drops tool calls or exits non-zero on the first approval
        prompt.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [
            self._resolve_executable(),
            "-p",
            "--trust",
            "--approve-mcps",
            "--force",
            prompt,
        ]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (recommended for Cursor)",
            )
        )
        return opts


===== ARQUIVO: src/specify_cli/integrations/devin/__init__.py =====
"""Devin for Terminal integration — skills-based agent.

Devin uses the ``.devin/skills/speckit-<name>/SKILL.md`` layout and
reads project context from ``AGENTS.md`` at the repo root. The CLI
binary is ``devin`` and skills are invoked via ``/<name>`` inside an
interactive ``devin`` session.

See: https://cli.devin.ai/docs/extensibility/skills/overview
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import IntegrationOption, SkillsIntegration


class DevinIntegration(SkillsIntegration):
    """Integration for Cognition AI's Devin for Terminal."""

    key = "devin"
    config = {
        "name": "Devin for Terminal",
        "folder": ".devin/",
        "commands_subdir": "skills",
        "install_url": "https://cli.devin.ai/docs",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".devin/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "PreToolUse",
        "post_tool_use": "PostToolUse",
        "session_end": "SessionEnd",
        "user_prompt_submit": "UserPromptSubmit",
        "stop": "Stop",
    }
    events_config_file = ".devin/hooks.v1.json"
    # Devin's hooks.v1.json is a root event map ({"PreToolUse": [...]}) with no
    # top-level "hooks" wrapper (U2), unlike the settings.json formats. The
    # json-root-nested writer/remover operate directly on the root event keys.
    events_format = "json-root-nested"
    # Devin's hooks protocol is JSON-stdout; additionalContext is the
    # documented injection field for SessionStart/UserPromptSubmit (C13).
    events_context_envelope = {
        "*": "suppress",
        "session_start": "hookSpecificOutput",
        "user_prompt_submit": "hookSpecificOutput",
    }

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build non-interactive CLI args for Devin for Terminal.

        Devin supports ``devin -p <prompt>`` for single-turn execution
        and ``--model`` for model selection, but its CLI has no flag
        for structured JSON output. When ``output_json`` is requested,
        Devin is still dispatched normally and returns plain-text
        stdout instead of structured JSON. ``requires_cli=True`` is
        kept on the integration for tool detection.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        return args

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        # Compose with super() so the base class declares --events for this
        # event-capable integration; otherwise --integration-options
        # "--events false" is rejected as unknown (#8).
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Devin)",
            ),
        )
        return opts


===== ARQUIVO: src/specify_cli/integrations/docker_agent/__init__.py =====
"""Docker Agent integration — skills-based Docker CLI agent.

Docker Agent discovers project skills from ``.agents/skills`` when the selected
agent configuration enables local skills and filesystem reads. Runtime
configuration is owned by Docker Agent and is not managed by Spec Kit.
"""

from __future__ import annotations
from pathlib import Path

import os
import shlex
from collections.abc import Mapping, Sequence
from typing import Any

from specify_cli._utils import docker_agent_command

from ..base import IntegrationOption, SkillsIntegration


class DockerAgentIntegration(SkillsIntegration):
    """Integration for Docker Agent."""

    key = "docker-agent"
    config = {
        "name": "Docker Agent",
        "folder": ".agents/",
        "commands_subdir": "skills",
        "install_url": "https://docs.docker.com/ai/docker-agent/getting-started/installation/",
        # Docker Agent is exposed as either `docker-agent` or `docker agent`.
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".agents/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    # Docker Agent shares the ``.agents/skills`` layout with Codex and Zed.
    # Keep co-installation opt-in until shared manifest ownership is supported.
    multi_install_safe = False

    _RUNTIME_OPTION_FLAGS = {
        "agent": "--agent",
        "safety": "--safety",
    }
    _SAFETY_MODES = {"strict", "balanced", "restricted", "autonomous"}

    # Docker Agent hooks are configured in the selected agent YAML under
    # ``agents.<name>.hooks``. Spec Kit does not edit that user-owned file, so
    # hooks are intentionally not exposed through the integration event system.

    def _agent_command(self) -> list[str]:
        """Return the available Docker Agent command form."""

        # The shared executable override supports both a standalone
        # ``docker-agent`` binary and the Docker CLI plugin form.
        executable = self._resolve_executable()
        command = docker_agent_command(
            None if executable == self.key else executable
        )
        if command is None:
            # Preserve the normal executable-shaped argv for dispatch callers;
            # preflight and the subprocess runner report the unavailable CLI.
            return [executable, "run"]
        return command

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Docker Agent)",
            )
        )
        return opts

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build a headless Docker Agent invocation with an agent config."""
        self.validate_runtime_config(integration_args, integration_options)
        runtime_args = list(integration_args or ())
        extra_env_name = "SPECKIT_INTEGRATION_DOCKER_AGENT_EXTRA_ARGS"
        extra_args = os.environ.get(extra_env_name, "").strip()
        if not runtime_args and not extra_args:
            raise ValueError(
                "Docker Agent requires an agent configuration reference. "
                "Set per-step 'integration_args', for example "
                "integration_args: ['./agent.yaml'], or use the legacy "
                f"{extra_env_name}=./agent.yaml environment variable."
            )
        # Validate only the argument shape here: require a first positional
        # agent reference and reject malformed quoting or a leading option.
        # The reference may be a local file or a registry reference, so its
        # existence and validity are intentionally left to Docker Agent.
        legacy_args: list[str] = []
        # Per-step arguments are authoritative; ignore the entire legacy value,
        # including malformed quoting, when an agent reference is supplied.
        if not runtime_args:
            try:
                legacy_args = shlex.split(extra_args)
            except ValueError as exc:
                raise ValueError(
                    f"{extra_env_name} is not parseable as a POSIX-quoted "
                    f"command line (value: {extra_args!r})."
                ) from exc

            if not legacy_args:
                raise ValueError(
                    f"{extra_env_name} must start with an agent configuration "
                    "reference, for example ./agent.yaml"
                )
            first_arg = legacy_args[0]
            if not first_arg or first_arg.startswith("-"):
                raise ValueError(
                    f"{extra_env_name} must start with an agent configuration "
                    "reference, for example ./agent.yaml"
                )

        args = [*self._agent_command(), "--exec"]

        args.extend(runtime_args or legacy_args)

        for option, value in (integration_options or {}).items():
            args.extend([self._RUNTIME_OPTION_FLAGS[option], value])

        if output_json:
            args.append("--json")
        if model:
            args.extend(["--model", model])

        # Stop Cobra flag parsing before the user prompt so values such as
        # ``--help`` or ``--json`` are passed as messages, not CLI options.
        # For example, the complete argv is
        # ``docker-agent run --exec ./agent.yaml --agent root -- --help``;
        # everything before ``--`` is parsed by Docker Agent, while ``--help``
        # is passed to the configured agent as the user message.
        args.extend(["--", prompt])

        return args

    def validate_runtime_config(
        self,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> None:
        """Validate Docker Agent's per-step agent reference and CLI options."""
        runtime_args = list(integration_args or ())
        if not all(isinstance(value, str) and value.strip() for value in runtime_args):
            raise ValueError(
                "Docker Agent 'integration_args' values must be non-empty strings."
            )
        if len(runtime_args) > 1:
            raise ValueError(
                "Docker Agent accepts at most one per-step 'integration_args' "
                "value: the agent configuration reference."
            )
        if runtime_args and runtime_args[0].startswith("-"):
            raise ValueError(
                "Docker Agent 'integration_args' must start with an agent "
                "configuration reference, for example ./agent.yaml."
            )

        options = integration_options or {}
        if not all(isinstance(name, str) for name in options):
            raise ValueError(
                "Docker Agent 'integration_options' keys must be strings."
            )
        if "model" in options:
            raise ValueError(
                "Docker Agent model selection must use the command-step "
                "'model' field, not 'integration_options.model'."
            )
        unknown = sorted(set(options) - self._RUNTIME_OPTION_FLAGS.keys())
        if unknown:
            names = ", ".join(repr(name) for name in unknown)
            allowed = ", ".join(sorted(self._RUNTIME_OPTION_FLAGS))
            raise ValueError(
                f"Docker Agent received unknown integration option(s): {names}. "
                f"Supported options: {allowed}."
            )

        for name, value in options.items():
            if not isinstance(value, str) or not value.strip():
                raise ValueError(
                    f"Docker Agent integration option {name!r} must be a "
                    "non-empty string."
                )
        safety = options.get("safety")
        if safety is not None and safety not in self._SAFETY_MODES:
            allowed = ", ".join(sorted(self._SAFETY_MODES))
            raise ValueError(
                f"Docker Agent integration option 'safety' must be one of: "
                f"{allowed}."
            )


===== ARQUIVO: src/specify_cli/integrations/droid/__init__.py =====
"""Factory Droid CLI integration — skills-based agent.

Droid discovers project skills from
``.factory/skills/speckit-<name>/SKILL.md``. Spec Kit installs into that
native tree so the generated skills are visible to Droid without extra
configuration.

See: https://docs.factory.ai/cli/configuration/skills
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import IntegrationOption, SkillsIntegration
from ..manifest import IntegrationManifest


class DroidIntegration(SkillsIntegration):
    """Integration for Factory Droid CLI."""

    key = "droid"
    config = {
        "name": "Factory Droid",
        "folder": ".factory/",
        "commands_subdir": "skills",
        "install_url": "https://docs.factory.ai/cli/getting-started/overview",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".factory/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    # Set by ``setup()`` from ``--no-model-invocation``; applies to core
    # command skills only, since mandatory extension hooks rely on the model
    # invoking the hook skill. Integrations are process-wide singletons, so
    # preset overrides re-registered later in the same run see the same value.
    # Commands that rewrite skills without calling ``setup()`` (e.g.
    # ``preset add``, ``integration use``) get the default.
    _disable_model_invocation: bool = False

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--no-model-invocation",
                is_flag=True,
                default=False,
                help=(
                    "Install core command skills as user-invocable only "
                    "(disable-model-invocation: true)"
                ),
            )
        )
        return opts

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        self._disable_model_invocation = (
            (parsed_options or {}).get("no_model_invocation") is True
        )
        try:
            return super().setup(
                project_root, manifest, parsed_options=parsed_options, **opts
            )
        except BaseException:
            self._disable_model_invocation = False
            raise

    @staticmethod
    def _inject_frontmatter_flag(content: str, key: str, value: str = "true") -> str:
        """Insert ``key: value`` before the closing ``---`` if not already present.

        Mirrors the helper used by ``ClaudeIntegration`` / ``VibeIntegration``
        so per-agent frontmatter injection stays consistent across skills-based
        integrations. Pre-scans for the key to keep injection idempotent.
        """
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith(f"{key}:"):
                return content

        # Inject before the closing --- of frontmatter. Always emit a
        # newline after the injected key so the key and the closing ---
        # stay on separate lines even when the closing delimiter is the
        # last line of the file with no trailing newline.
        out: list[str] = []
        dash_count = 0
        injected = False
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2 and not injected:
                    out.append(f"{key}: {value}\n")
                    injected = True
            out.append(line)
        return "".join(out)

    @staticmethod
    def _skill_name_from_content(content: str) -> str | None:
        """Return the ``name:`` field of a skill's first frontmatter block."""
        dash_count = 0
        for line in content.splitlines():
            stripped = line.rstrip("\r\n")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("name:"):
                name = stripped[len("name:"):].strip().strip('"').strip("'")
                return name or None
        return None

    @staticmethod
    def _is_core_command_skill(name: str | None) -> bool:
        from specify_cli.extensions import CORE_COMMAND_NAMES  # lazy: avoids circular import

        return bool(name) and name.startswith("speckit-") and (
            name.removeprefix("speckit-") in CORE_COMMAND_NAMES
        )

    def post_process_skill_content(self, content: str) -> str:
        """Inject Droid-specific skill frontmatter flags.

        Applies the shared hook-command normalization note (skills agents use
        hyphenated ``/speckit-<name>`` invocations, not dotted ``/speckit.<name>``)
        and the Droid-specific ``user-invocable`` / ``disable-model-invocation``
        frontmatter flags so skills are both user- and Droid-invocable by
        default.

        ``disable-model-invocation`` is ``true`` for core command skills when
        the last ``setup()`` in this process was given
        ``--no-model-invocation``, else ``false``.
        """
        updated = super().post_process_skill_content(content)
        updated = self._inject_frontmatter_flag(updated, "user-invocable")
        disable = self._disable_model_invocation and self._is_core_command_skill(
            self._skill_name_from_content(updated)
        )
        updated = self._inject_frontmatter_flag(
            updated, "disable-model-invocation", "true" if disable else "false"
        )
        return updated

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``droid`` execution.

        Uses ``droid exec "<prompt>"`` for headless dispatch. Spec Kit does
        not auto-apply any permission-bypass flag: operators who want to
        skip interactive confirmation can pass it through
        ``SPECKIT_INTEGRATION_DROID_EXTRA_ARGS`` (e.g.
        ``SPECKIT_INTEGRATION_DROID_EXTRA_ARGS="--skip-permissions-unsafe"``).

        Output format and model selection mirror the documented CLI flags:
        ``--output-format json`` (when ``output_json`` is set) and
        ``--model <id>``. Operator-supplied extra args via
        ``SPECKIT_INTEGRATION_DROID_EXTRA_ARGS`` are appended after the
        canonical Spec Kit flags so the canonical flags are guaranteed to
        be present in argv. Note that with duplicate-flag CLI parsing the
        later (operator-supplied) value may take precedence over the
        canonical one, so operators can still override ``--model`` or
        ``--output-format``.
        """
        self.validate_runtime_config(integration_args, integration_options)
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [
            self._resolve_executable(),
            "exec",
            prompt,
        ]
        # Operator-injected extra args are appended after Spec Kit's
        # canonical --model / --output-format flags so the canonical
        # flags are guaranteed to be present in argv regardless of
        # whatever the operator passes via SPECKIT_INTEGRATION_DROID_EXTRA_ARGS.
        # This is a deliberate inversion of the cursor-agent / opencode /
        # codex ordering (which all apply extra args first, then append
        # canonical flags so the canonical values win under duplicate-flag
        # parsing). For Droid the canonical flag values are written into
        # argv first, then the operator-supplied values follow; with
        # duplicate-flag parsing the later (operator) value may therefore
        # take precedence.
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        self._apply_extra_args_env_var(args)
        return args


===== ARQUIVO: src/specify_cli/integrations/dsh/__init__.py =====
"""DeepSeek Harness (DSH) integration — skills-based agent.

DSH discovers project skills from ``.dsh/skills`` (its native root, highest
provider rank) and from the shared ``.agents/skills`` root, one level deep,
using ``<name>/SKILL.md`` directory bundles with ``name``/``description``
frontmatter — the same agentskills.io layout Spec Kit scaffolds for other
skills-based agents. Skills are user-invocable through the ``/``-trigger
input in the DSH Web GUI (and any TUI/ACP front end): typing
``/speckit-specify <feature description>`` ships the literal token plus the
user text, and the harness injects the skill's ``<skill_content>`` into the
turn. Project guidance in ``AGENTS.md`` at the repo root is loaded
automatically by DSH, so no context-file handling is needed here.

See: https://github.com/deepseek-ai/deepseek-harness
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import SkillsIntegration


class DshIntegration(SkillsIntegration):
    """Integration for the DeepSeek Harness (DSH) agent."""

    key = "dsh"
    config = {
        "name": "DeepSeek Harness",
        "folder": ".dsh/",
        "commands_subdir": "skills",
        "install_url": "https://github.com/deepseek-ai/deepseek-harness",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".dsh/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    # ``.dsh/`` is a static, unique agent root that no other integration
    # writes into, so co-installing DSH alongside other agents is safe.
    multi_install_safe = True

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build non-interactive CLI args for DSH.

        DSH's one-shot mode is ``dsh --profile headless "<task>"``: the
        runner submits the task as an ordinary user message, waits for
        quiescence, and prints the last assistant message to stdout. The
        headless profile recognizes whitespace-bounded ``/name`` tokens
        naming user-invocable skills, so a slash-command prompt such as
        ``/speckit-specify build photo albums`` loads the skill exactly as
        an interactive session would. The CLI has no structured-JSON output
        flag, so ``output_json`` and ``model`` are ignored.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "--profile", "headless"]
        self._apply_extra_args_env_var(args)
        args.append(prompt)
        return args


===== ARQUIVO: src/specify_cli/integrations/firebender/__init__.py =====
"""Firebender IDE integration.

Firebender (https://firebender.com/) is an AI coding agent for Android Studio
and IntelliJ. It reads project-local custom slash commands from
``.firebender/commands/*.mdc`` and project rules from ``.firebender/rules/*.mdc``,
so Spec Kit installs its command templates as ``.mdc`` command files. The managed
context section (when used) is owned by the ``agent-context`` extension.
"""

from ..base import MarkdownIntegration


class FirebenderIntegration(MarkdownIntegration):
    key = "firebender"
    config = {
        "name": "Firebender",
        "folder": ".firebender/",
        "commands_subdir": "commands",
        "install_url": "https://firebender.com/",
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".firebender/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".mdc",
    }
    multi_install_safe = True

    def command_filename(self, template_name: str) -> str:
        """Firebender reads custom slash commands from ``.firebender/commands/*.mdc``."""
        return f"speckit.{template_name}.mdc"


===== ARQUIVO: src/specify_cli/integrations/forge/__init__.py =====
"""Forge integration — forgecode.dev AI coding agent.

Forge has several unique behaviors compared to standard markdown agents:
- Uses `{{parameters}}` instead of `$ARGUMENTS` for argument passing
- Strips `handoffs` frontmatter key (Claude Code feature that causes Forge to hang)
- Injects `name` field into frontmatter when missing
- Uses a hyphenated frontmatter `name` value (e.g., `speckit-foo-bar`) for shell compatibility, especially with ZSH
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import MarkdownIntegration
from ..manifest import IntegrationManifest


def format_forge_command_name(cmd_name: str) -> str:
    """Convert command name to Forge-compatible hyphenated format.

    Forge requires command names to use hyphens instead of dots for
    compatibility with ZSH and other shells. This function converts
    dot-notation command names to hyphenated format.

    The function is idempotent: already-formatted names are returned unchanged.

    Examples:
        >>> format_forge_command_name("plan")
        'speckit-plan'
        >>> format_forge_command_name("speckit.plan")
        'speckit-plan'
        >>> format_forge_command_name("speckit-plan")
        'speckit-plan'
        >>> format_forge_command_name("speckit.my-extension.example")
        'speckit-my-extension-example'
        >>> format_forge_command_name("speckit-my-extension-example")
        'speckit-my-extension-example'
        >>> format_forge_command_name("speckit.jira.sync-status")
        'speckit-jira-sync-status'

    Args:
        cmd_name: Command name in dot notation (speckit.foo.bar),
                  hyphenated format (speckit-foo-bar), or plain name (foo)

    Returns:
        Hyphenated command name with 'speckit-' prefix
    """
    # Already in hyphenated format - return as-is (idempotent)
    if cmd_name.startswith("speckit-"):
        return cmd_name

    # Strip 'speckit.' prefix if present
    short_name = cmd_name
    if short_name.startswith("speckit."):
        short_name = short_name[len("speckit."):]

    # Replace all dots with hyphens
    short_name = short_name.replace(".", "-")

    # Return with 'speckit-' prefix
    return f"speckit-{short_name}"


class ForgeIntegration(MarkdownIntegration):
    """Integration for Forge (forgecode.dev).

    Extends MarkdownIntegration to add Forge-specific processing:
    - Replaces $ARGUMENTS with {{parameters}}
    - Strips 'handoffs' frontmatter key (incompatible with Forge)
    - Injects 'name' field into frontmatter when missing
    """

    key = "forge"
    config = {
        "name": "Forge",
        "folder": ".forge/",
        "commands_subdir": "commands",
        "install_url": "https://forgecode.dev/docs/",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".forge/commands",
        "format": "markdown",
        "args": "{{parameters}}",
        "extension": ".md",
        "strip_frontmatter_keys": ["handoffs"],
        "inject_name": True,
        "format_name": format_forge_command_name,  # Custom name formatter
        "invoke_separator": "-",
    }
    invoke_separator = "-"

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``forge`` execution.

        ``MarkdownIntegration``'s default appends ``--model`` and
        ``--output-format``, neither of which exists in the Forge CLI (see
        issue #4666) — a dispatched step exits 2 at argument parsing
        whenever either flag ends up appended (a configured ``model``, or
        ``output_json=True``). Forge only accepts ``-p/--prompt``; ``model``
        is deliberately dropped rather than remapped, since Forge selects it
        out of band via ``forge config set model`` and its ``--agent`` flag
        selects an agent ID, not a model.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable()]
        # Forge's global flags parse before -p, so extra args go first
        # (matches opencode / goose / codex / cursor-agent ordering).
        self._apply_extra_args_env_var(args)
        args.extend(["-p", prompt])
        return args

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Forge installs hyphenated slash-commands (``/speckit-<name>``), so the
        dispatch invocation must match. The inherited MarkdownIntegration default
        builds the dotted ``/speckit.<name>``, which references a command Forge
        never registered. Reuse the same hyphenation as the installed frontmatter
        ``name`` (see ``format_forge_command_name``), mirroring the skills agents.
        """
        invocation = "/" + format_forge_command_name(command_name)
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install Forge commands with custom processing.

        Extends MarkdownIntegration.setup() to inject Forge-specific transformations
        after standard template processing.
        """
        templates = self.list_command_templates()
        if not templates:
            return []

        project_root_resolved = project_root.resolve()
        if manifest.project_root != project_root_resolved:
            raise ValueError(
                f"manifest.project_root ({manifest.project_root}) does not match "
                f"project_root ({project_root_resolved})"
            )

        dest = self.commands_dest(project_root).resolve()
        try:
            dest.relative_to(project_root_resolved)
        except ValueError as exc:
            raise ValueError(
                f"Integration destination {dest} escapes "
                f"project root {project_root_resolved}"
            ) from exc
        from .._file_changes import make_directories

        make_directories(dest)

        script_type = opts.get("script_type", "sh")
        arg_placeholder = self.registrar_config.get("args", "{{parameters}}")
        created: list[Path] = []

        for src_file in templates:
            raw = src_file.read_text(encoding="utf-8")
            # Process template with standard MarkdownIntegration logic
            processed = self.process_template(
                raw, self.key, script_type, arg_placeholder,
                invoke_separator=self.invoke_separator,
                project_root=project_root,
            )

            # FORGE-SPECIFIC: Ensure any remaining $ARGUMENTS placeholders are
            # converted to {{parameters}}
            processed = processed.replace("$ARGUMENTS", arg_placeholder)

            # FORGE-SPECIFIC: Apply frontmatter transformations
            processed = self._apply_forge_transformations(processed, src_file.stem)

            dst_name = self.command_filename(src_file.stem)
            dst_file = self.write_file_and_record(
                processed, dest / dst_name, project_root, manifest
            )
            created.append(dst_file)


        return created

    def _apply_forge_transformations(self, content: str, template_name: str) -> str:
        """Apply Forge-specific transformations to processed content.

        1. Strip 'handoffs' frontmatter key (from Claude Code templates; incompatible with Forge)
        2. Inject 'name' field if missing (using hyphenated format)
        """
        # Parse frontmatter
        lines = content.split('\n')
        if not lines or lines[0].strip() != '---':
            return content

        # Find end of frontmatter
        frontmatter_end = -1
        for i in range(1, len(lines)):
            if lines[i].strip() == '---':
                frontmatter_end = i
                break

        if frontmatter_end == -1:
            return content

        frontmatter_lines = lines[1:frontmatter_end]
        body_lines = lines[frontmatter_end + 1:]

        # 1. Strip 'handoffs' key
        filtered_frontmatter = []
        skip_until_outdent = False
        for line in frontmatter_lines:
            if skip_until_outdent:
                # Skip indented lines under handoffs:
                if line and (line[0] == ' ' or line[0] == '\t'):
                    continue
                else:
                    skip_until_outdent = False

            if line.strip().startswith('handoffs:'):
                skip_until_outdent = True
                continue

            filtered_frontmatter.append(line)

        # 2. Inject 'name' field if missing (using centralized formatter)
        has_name = any(line.strip().startswith('name:') for line in filtered_frontmatter)
        if not has_name:
            # Use centralized formatter to ensure consistent hyphenated format
            cmd_name = format_forge_command_name(template_name)
            filtered_frontmatter.insert(0, f'name: {cmd_name}')

        # Reconstruct content
        result = ['---'] + filtered_frontmatter + ['---'] + body_lines
        return '\n'.join(result)


===== ARQUIVO: src/specify_cli/integrations/gemini/__init__.py =====
"""Gemini CLI integration."""

from ..base import TomlIntegration


class GeminiIntegration(TomlIntegration):
    key = "gemini"
    config = {
        "name": "Gemini CLI",
        "folder": ".gemini/",
        "commands_subdir": "commands",
        "install_url": "https://github.com/google-gemini/gemini-cli",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".gemini/commands",
        "format": "toml",
        "args": "{{args}}",
        "extension": ".toml",
    }
    multi_install_safe = True

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "BeforeTool",
        "post_tool_use": "AfterTool",
        "session_end": "SessionEnd",
        # Gemini exposes BeforeAgent for the per-turn prompt-submit lifecycle
        # point (S6); its own Claude-hook migration maps UserPromptSubmit to
        # BeforeAgent. Mapping it so extension handlers fire.
        "user_prompt_submit": "BeforeAgent",
        "stop": "AfterAgent",
    }
    events_config_file = ".gemini/settings.json"
    events_format = "json-nested"
    # Gemini mandates JSON-only hook stdout ("silence is mandatory"): plain
    # text becomes a user-facing systemMessage, never context. Inject via
    # hookSpecificOutput.additionalContext on the two context events and
    # suppress stdout everywhere else (C13).
    events_context_envelope = {
        "*": "suppress",
        "session_start": "hookSpecificOutput",
        "user_prompt_submit": "hookSpecificOutput",
    }
    # Gemini measures hook timeouts in milliseconds, unlike Claude/Cursor/Codex
    # which use seconds. The shared formatter converts via _native_timeout (#7)
    # so the default 60s becomes 60000ms instead of terminating the dispatcher
    # after 60ms.
    events_timeout_unit = "ms"


===== ARQUIVO: src/specify_cli/integrations/generic/__init__.py =====
"""Generic integration — bring your own agent.

Requires ``--commands-dir`` to specify the output directory for command
files.  No longer special-cased in the core CLI — just another
integration with its own required option.  ``--skills`` renders the same
templates as ``speckit-<name>/SKILL.md`` directories under that same
directory instead of flat ``speckit.<name>.md`` files.
"""

from __future__ import annotations

import os
from pathlib import Path
from typing import Any

import yaml

from ..base import IntegrationOption, MarkdownIntegration, SkillsIntegration
from ..manifest import IntegrationManifest


def registration_directory(project_root: Path) -> Path:
    """Resolve the installed generic output root, never the class-level placeholder."""
    from ...integration_state import (
        INTEGRATION_STATE_SCHEMA,
        integration_setting,
        try_read_integration_json,
    )

    state, error = try_read_integration_json(project_root)
    if error is not None:
        detail = (
            f"integration state schema {error.schema} is newer than supported "
            f"schema {INTEGRATION_STATE_SCHEMA}; upgrade Spec Kit"
            if error.kind == "schema_too_new" else error.detail
        )
        raise ValueError(f"Cannot read generic integration settings: {detail}")
    settings = integration_setting(state or {}, "generic")
    commands_dir = GenericIntegration._resolve_commands_dir(
        settings.get("parsed_options"), {"raw_options": settings.get("raw_options")}
    )
    if not isinstance(commands_dir, str):
        raise ValueError("Invalid --commands-dir in generic integration settings")
    root = project_root.resolve()
    destination = (project_root / commands_dir).resolve()
    if not destination.is_relative_to(root):
        raise ValueError(f"Generic command directory {destination} escapes project root {root}")
    return destination


class _GenericSkillsHelper(SkillsIntegration):
    """Internal helper supplying skills-mode post-processing for
    ``GenericIntegration`` (e.g. the dot-to-hyphen hook invocation note).

    Not registered in the integration registry — ``GenericIntegration``
    itself renders skills content directly in ``_build_skill_content()``
    and only delegates to this helper's ``post_process_skill_content()``,
    mirroring the pattern ``CopilotIntegration`` uses for its skills mode.
    """

    key = "generic"


def _skill_name(command_name: str) -> str:
    return f"speckit-{command_name.replace('.', '-')}"


class GenericIntegration(MarkdownIntegration):
    """Integration for user-specified (generic) agents."""

    key = "generic"
    config = {
        "name": "Generic (bring your own agent)",
        "folder": None,  # Set dynamically from --commands-dir
        "commands_subdir": "commands",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": "",  # Set dynamically from --commands-dir
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }

    def post_process_skill_content(self, content: str) -> str:
        return _GenericSkillsHelper().post_process_skill_content(content)

    def effective_invoke_separator(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> str:
        """``"-"`` for the ``--skills`` SKILL.md layout, ``"."`` for the
        default flat ``speckit.<name>.md`` layout — mirrors the separator
        ``_build_skill_content()`` already uses to process each template.
        """
        return "-" if self.is_skills_mode(parsed_options, project_root) else "."

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--commands-dir",
                required=True,
                help="Directory for command files (e.g. .myagent/commands/)",
            ),
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=False,
                help=(
                    "Render commands as speckit-<name>/SKILL.md directories "
                    "under --commands-dir instead of flat speckit.<name>.md "
                    "files"
                ),
            ),
        ]

    @staticmethod
    def _resolve_commands_dir(
        parsed_options: dict[str, Any] | None,
        opts: dict[str, Any],
    ) -> str:
        """Extract ``--commands-dir`` from parsed options or raw_options.

        Returns the directory string or raises ``ValueError``.
        """
        parsed_options = parsed_options or {}

        # Accept a value only when it is non-BLANK. An empty value resolves to
        # the project root (``project_root / ""``) and a whitespace-only one to
        # a directory literally named " ", so either would silently scatter
        # command files instead of failing with the documented "required"
        # error. ``strip()`` is used ONLY to decide blankness -- the value
        # itself is returned verbatim, so a deliberate (if unusual) padded
        # directory name still targets exactly what the user asked for. Both
        # branches below apply the same rule so they cannot drift apart.
        commands_dir = parsed_options.get("commands_dir")
        if commands_dir and (not isinstance(commands_dir, str) or commands_dir.strip()):
            return commands_dir

        # Fall back to raw_options (--integration-options="--commands-dir ...")
        raw = opts.get("raw_options")
        if raw:
            import shlex
            tokens = shlex.split(raw)
            for i, token in enumerate(tokens):
                if token == "--commands-dir" and i + 1 < len(tokens):
                    candidate = tokens[i + 1]
                    if candidate.strip():
                        return candidate
                if token.startswith("--commands-dir="):
                    candidate = token.split("=", 1)[1]
                    if candidate.strip():
                        return candidate

        raise ValueError(
            "--commands-dir is required for the generic integration"
        )

    def _build_skill_content(
        self, src_file: Path, script_type: str, project_root: Path
    ) -> tuple[str, str]:
        """Render *src_file* as a SKILL.md body.

        Returns ``(skill_name, content)``. Mirrors the frontmatter and
        body shape ``SkillsIntegration.setup()`` produces for other
        skills-format agents, so ``speckit-<name>/SKILL.md`` files
        emitted here follow the same `agentskills.io
        <https://agentskills.io/specification>`_ layout.
        """
        raw = src_file.read_text(encoding="utf-8")
        command_name = src_file.stem
        skill_name = _skill_name(command_name)

        frontmatter: dict[str, Any] = {}
        if raw.startswith("---"):
            fm_lines = raw.splitlines(keepends=True)
            fm_close = next(
                (i for i in range(1, len(fm_lines)) if fm_lines[i].rstrip() == "---"),
                None,
            )
            if fm_close is not None:
                try:
                    fm = yaml.safe_load("".join(fm_lines[1:fm_close]))
                    if isinstance(fm, dict):
                        frontmatter = fm
                except yaml.YAMLError:
                    pass

        processed_body = self.process_template(
            raw, self.key, script_type, "$ARGUMENTS",
            project_root=project_root,
            invoke_separator="-",
        )
        if processed_body.startswith("---"):
            body_lines = processed_body.splitlines(keepends=True)
            close_idx = next(
                (i for i in range(1, len(body_lines)) if body_lines[i].rstrip() == "---"),
                None,
            )
            if close_idx is not None:
                processed_body = body_lines[close_idx][3:] + "".join(
                    body_lines[close_idx + 1:]
                )

        description = frontmatter.get("description") or f"Spec Kit: {command_name} workflow"
        frontmatter_text = _GenericSkillsHelper()._render_core_skill_frontmatter(
            skill_name, description, f"templates/commands/{src_file.name}"
        )
        skill_content = (
            f"---\n"
            f"{frontmatter_text}\n"
            f"---\n"
            f"{processed_body}"
        )
        skill_content = _GenericSkillsHelper().post_process_skill_content(skill_content)
        return skill_name, skill_content

    def upgrade_output_folders(
        self,
        project_root: Path,
        parsed_options: dict[str, Any] | None,
        raw_options: str | None,
    ) -> set[str]:
        """Name ``--commands-dir`` output so the journal covers it.

        A new destination is named whole, so a failed upgrade or init removes
        it. For an existing one only the planned outputs are named: the census
        then finds one the journal cannot cover, such as a symlink, and the
        operation runs unjournalled instead of failing, without walking the
        rest of a user directory.
        """
        try:
            commands_dir = self._resolve_commands_dir(parsed_options, {"raw_options": raw_options})
        except ValueError:
            return set()
        if not isinstance(commands_dir, str):
            return set()
        root = project_root.resolve()
        destination = (project_root / commands_dir).resolve()
        if destination == root or not destination.is_relative_to(root):
            return set()
        relative = destination.relative_to(root).as_posix()
        if not os.path.lexists(destination):
            return {relative}
        if not destination.is_dir():
            return set()
        skills_enabled = bool((parsed_options or {}).get("skills"))
        outputs = set()
        for template in self.list_command_templates():
            name = (
                _skill_name(template.stem) if skills_enabled
                else self.command_filename(template.stem)
            )
            outputs.add(f"{relative}/{name}")
        return outputs

    def commands_dest(self, project_root: Path) -> Path:
        """Not supported for GenericIntegration — use setup() directly.

        GenericIntegration is stateless; the output directory comes from
        ``parsed_options`` or ``raw_options`` at call time, not from
        instance state.
        """
        raise ValueError(
            "GenericIntegration.commands_dest() cannot be called directly; "
            "the output directory is resolved from parsed_options in setup()"
        )

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install commands to the user-provided commands directory."""
        commands_dir = self._resolve_commands_dir(parsed_options, opts)

        templates = self.list_command_templates()
        if not templates:
            return []

        project_root_resolved = project_root.resolve()
        if manifest.project_root != project_root_resolved:
            raise ValueError(
                f"manifest.project_root ({manifest.project_root}) does not match "
                f"project_root ({project_root_resolved})"
            )

        dest = (project_root / commands_dir).resolve()
        try:
            dest.relative_to(project_root_resolved)
        except ValueError as exc:
            raise ValueError(
                f"Integration destination {dest} escapes "
                f"project root {project_root_resolved}"
            ) from exc
        from .._file_changes import make_directories

        make_directories(dest)

        script_type = opts.get("script_type", "sh")
        arg_placeholder = "$ARGUMENTS"
        skills_enabled = bool((parsed_options or {}).get("skills"))
        created: list[Path] = []

        for src_file in templates:
            if skills_enabled:
                skill_name, skill_content = self._build_skill_content(
                    src_file, script_type, project_root
                )
                dst_file = self.write_file_and_record(
                    skill_content, dest / skill_name / "SKILL.md",
                    project_root, manifest
                )
                created.append(dst_file)
                continue

            raw = src_file.read_text(encoding="utf-8")
            processed = self.process_template(
                raw, self.key, script_type, arg_placeholder,
                project_root=project_root,
            )
            dst_name = self.command_filename(src_file.stem)
            dst_file = self.write_file_and_record(
                processed, dest / dst_name, project_root, manifest
            )
            created.append(dst_file)


        return created


===== ARQUIVO: src/specify_cli/integrations/goose/__init__.py =====
"""Goose integration — open source AI agent (Agentic AI Foundation)."""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import YamlIntegration


class GooseIntegration(YamlIntegration):
    key = "goose"
    config = {
        "name": "Goose",
        "folder": ".goose/",
        "commands_subdir": "recipes",
        "install_url": "https://goose-docs.ai/docs/getting-started/installation",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".goose/recipes",
        "format": "yaml",
        "args": "{{args}}",
        "extension": ".yaml",
    }

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``goose`` execution.

        ``YamlIntegration`` never overrode ``build_exec_args()``, so Goose
        inherited the ``IntegrationBase`` no-op returning ``None``. Callers read
        ``None`` as "this CLI is unavailable", so a workflow command/prompt step
        targeting Goose reported ``CLI not found or not installed`` even with
        ``goose`` on ``PATH`` (the Goose item in issue #2416).

        ``goose`` has no ``-p`` flag; its non-interactive entry point is
        ``goose run``, which takes ``-t/--text`` for free-form text,
        ``--recipe`` for a stored recipe, ``--params KEY=VALUE`` for recipe
        parameters, plus ``--model`` and ``--output-format``.

        Spec Kit installs its commands as Goose *recipes* under
        ``.goose/recipes/``, each declaring an optional ``args`` string
        parameter, so a ``/speckit.<name> <rest>`` invocation maps onto
        ``--recipe <path> --params args=<rest>``. Only that namespace is
        mapped: ``--recipe`` is a *path* Spec Kit synthesizes, unlike
        opencode's ``--command`` or hermes' ``-s``, which hand a bare name to
        the agent's own resolver. Any other prompt -- including Goose's own
        session commands such as ``/help`` or ``/plan`` -- goes to ``-t``.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "run"]
        # Extra args are applied first, matching the opencode / codex /
        # cursor-agent ordering. Positional parity only, NOT precedence:
        # ``goose run`` is clap-derive based, and --recipe / --model /
        # --output-format are single-value args with no ``args_override_self``,
        # so re-passing any of them through
        # SPECKIT_INTEGRATION_GOOSE_EXTRA_ARGS makes goose exit with
        # "cannot be used multiple times" whichever side comes first. The same
        # is true of goose's boolean flags. Only its ``Vec``-typed args (which
        # clap infers as ArgAction::Append) may legitimately repeat.
        self._apply_extra_args_env_var(args)

        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])

        # Only the ``speckit.`` namespace maps to a recipe: this branch
        # synthesizes a *path*, and ``command_filename()`` can only ever spell
        # ``speckit.<name>.yaml``. ``PromptStep`` passes arbitrary ``prompt:``
        # strings here, so other slash text -- including Goose's own session
        # commands ``/help`` and ``/plan`` -- must reach ``-t`` unchanged.
        if prompt.startswith("/speckit."):
            command, _, remainder = prompt[1:].partition(" ")
            # ``command_filename`` re-adds the ``speckit.`` prefix and the
            # ``.yaml`` extension, so strip it here; a dotted extension command
            # (``speckit.git.commit``) round-trips too. A bare ``/speckit.``
            # leaves no stem and falls through to ``-t``.
            stem = command[len("speckit."):]
            if stem:
                # Derive the recipe path from the same two sources ``setup()``
                # uses -- ``config["folder"]`` + ``config["commands_subdir"]``
                # (exactly what ``commands_dest()`` does) and
                # ``command_filename()`` -- so the dispatch target cannot drift
                # from the file that was actually installed.
                folder = (self.config.get("folder") or "").strip("/")
                subdir = (self.config.get("commands_subdir") or "").strip("/")
                # Relative, forward-slash path: dispatch runs with
                # ``cwd=project_root``, and goose accepts a POSIX separator on
                # every platform (``commands_dest()`` yields backslashes on
                # win32).
                parts = [
                    p for p in (folder, subdir, self.command_filename(stem)) if p
                ]
                args.extend(["--recipe", "/".join(parts)])
                if remainder.strip():
                    args.extend(["--params", f"args={remainder}"])
                return args

        args.extend(["-t", prompt])
        return args


===== ARQUIVO: src/specify_cli/integrations/grok/__init__.py =====
"""Grok Build integration — skills-based agent.

Grok Build discovers project skills from ``.grok/skills/speckit-<name>/SKILL.md``
(and also scans ``.agents/skills/``). Spec Kit installs into the native
``.grok/skills`` tree so skills take highest local priority.
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import SkillsIntegration


class GrokIntegration(SkillsIntegration):
    """Integration for xAI Grok Build CLI."""

    key = "grok"
    config = {
        "name": "Grok Build",
        "folder": ".grok/",
        "commands_subdir": "skills",
        "install_url": "https://docs.x.ai/build/overview",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".grok/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``grok`` execution.

        Mandatory headless flag:

        * ``--always-approve`` — auto-approve tool executions so workflow
          dispatch and ``dispatch_command()`` are not blocked at permission
          gates (same role as Cursor's ``--force`` / Copilot's ``--yolo``).
        """
        self.validate_runtime_config(integration_args, integration_options)
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [
            self._resolve_executable(),
            "-p",
            prompt,
            "--always-approve",
        ]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args


===== ARQUIVO: src/specify_cli/integrations/hermes/__init__.py =====
"""Hermes Agent integration — skills-based agent.

Hermes Agent (https://github.com/NousResearch/hermes-agent) is an open-source
AI agent framework by Nous Research.  It stores skills in
``~/.hermes/skills/`` (user-global) rather than a project-local directory.

Usage::

    specify init my-project --integration hermes
    specify init --here --integration hermes
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from shutil import rmtree
from typing import Any

import yaml

from ..base import IntegrationOption, SkillsIntegration
from ..manifest import IntegrationManifest


class HermesIntegration(SkillsIntegration):
    """Integration for Hermes Agent skills.

    Hermes loads skills from ``~/.hermes/skills/`` (user home directory)
    rather than a project-local path.  Skills are installed directly to
    the global directory — no project-local copies are created since
    Hermes discovers them globally.  A project-local marker directory
    (``.hermes/skills/`` empty) is created so extension commands (e.g.
    git) can detect Hermes as an active integration.  Uninstall removes
    both the marker and all global ``speckit-*`` skills, matching the
    standard integration teardown behaviour.
    """

    key = "hermes"
    config = {
        "name": "Hermes Agent",
        "folder": ".hermes/",
        "commands_subdir": "skills",
        "install_url": "https://github.com/NousResearch/hermes-agent",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": "~/.hermes/skills",
        "detect_dir": ".hermes/skills",
        "home_scoped": True,
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    # -- Helpers -----------------------------------------------------------

    @staticmethod
    def _hermes_home_skills_dir() -> Path:
        """Return ``~/.hermes/skills/`` — the global skills directory."""
        return Path.home() / ".hermes" / "skills"

    # -- Options -----------------------------------------------------------

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Hermes Agent)",
            ),
        ]

    # -- Setup -------------------------------------------------------------

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install command templates as global Hermes skills.

        Writes each skill directly to
        ``~/.hermes/skills/speckit-<name>/SKILL.md`` where Hermes
        discovers them at runtime.  No project-local SKILL.md copies are
        created — the global directory is the single source of truth.
        A project-local marker (``.hermes/skills/`` empty) is created
        so extension commands (e.g. git) can detect Hermes as an active
        integration.
        """
        templates = self.list_command_templates()
        if not templates:
            return []

        # Safety check: verify manifest project_root matches (standard pattern)
        project_root_resolved = project_root.resolve()
        if manifest.project_root != project_root_resolved:
            raise ValueError(
                f"manifest.project_root ({manifest.project_root}) does not match "
                f"project_root ({project_root_resolved})"
            )

        script_type = opts.get("script_type", "sh")
        arg_placeholder = (
            self.registrar_config.get("args", "$ARGUMENTS")
            if self.registrar_config
            else "$ARGUMENTS"
        )

        global_skills_dir = self._hermes_home_skills_dir()
        from .._file_changes import make_directories

        make_directories(global_skills_dir)

        created: list[Path] = []

        for src_file in templates:
            raw = src_file.read_text(encoding="utf-8")

            # Derive the skill name from the template stem
            command_name = src_file.stem  # e.g. "plan"
            skill_name = f"speckit-{command_name.replace('.', '-')}"

            # Parse frontmatter for description. Locate the closing ``---`` on
            # its own line rather than with ``raw.split("---", 2)`` — a bare
            # substring split stops at the first ``---`` *anywhere*, including
            # one inside a value such as ``description: Separate sections
            # with ---``, which truncates the frontmatter and drops later keys.
            # The block between the delimiters is parsed unstripped so trailing
            # newlines in literal (``|``) block scalars survive.
            frontmatter: dict[str, Any] = {}
            if raw.startswith("---"):
                fm_lines = raw.splitlines(keepends=True)
                fm_close = next(
                    (
                        i
                        for i in range(1, len(fm_lines))
                        if fm_lines[i].rstrip() == "---"
                    ),
                    None,
                )
                if fm_close is not None:
                    try:
                        fm = yaml.safe_load("".join(fm_lines[1:fm_close]))
                        if isinstance(fm, dict):
                            frontmatter = fm
                    except yaml.YAMLError:
                        pass

            # Process body through the standard template pipeline
            processed_body = self.process_template(
                raw,
                self.key,
                script_type,
                arg_placeholder,
                invoke_separator=self.invoke_separator,
                project_root=project_root,
            )
            # Strip the processed frontmatter — we rebuild it for skills.
            # Scan for the closing ``---`` on its own line rather than
            # ``split("---", 2)`` so a ``---`` embedded in a value does not
            # truncate the frontmatter and spill it into the body.
            if processed_body.startswith("---"):
                body_lines = processed_body.splitlines(keepends=True)
                close_idx = next(
                    (
                        i
                        for i in range(1, len(body_lines))
                        if body_lines[i].rstrip() == "---"
                    ),
                    None,
                )
                if close_idx is not None:
                    # Keep whatever trails the ``---`` marker on the closing
                    # line so the body stays byte-for-byte identical to
                    # ``split("---", 2)[2]`` for well-formed templates.
                    processed_body = body_lines[close_idx][3:] + "".join(
                        body_lines[close_idx + 1 :]
                    )

            # Select description
            description = frontmatter.get("description", "")
            if not description:
                description = f"Spec Kit: {command_name} workflow"

            frontmatter_text = self._render_core_skill_frontmatter(
                skill_name, description, f"templates/commands/{src_file.name}"
            )
            skill_content = (
                f"---\n"
                f"{frontmatter_text}\n"
                f"---\n"
                f"{processed_body}"
            )

            skill_content = self.post_process_skill_content(skill_content)

            # Write directly to global ~/.hermes/skills/speckit-<name>/SKILL.md
            skill_dir = global_skills_dir / skill_name
            skill_file = skill_dir / "SKILL.md"
            normalized = skill_content.replace("\r\n", "\n")
            from .._file_changes import changing_file

            with changing_file(skill_file):
                skill_dir.mkdir(parents=True, exist_ok=True)
                skill_file.write_bytes(normalized.encode("utf-8"))
            created.append(skill_file)


        # Create project-local marker directory so extension commands
        # (e.g. git) can detect Hermes as an active integration.
        # Hermes itself ignores this directory — skills live globally.
        marker = project_root / ".hermes" / "skills"
        if not marker.exists():
            from .._file_changes import changing_file

            with changing_file(marker):
                marker.mkdir(parents=True, exist_ok=True)

        return created

    # -- Uninstall ---------------------------------------------------------

    def teardown(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> tuple[list[Path], list[Path]]:
        """Uninstall integration files including global Hermes skills.

        Removes the project-local marker directory (if empty), delegates to
        ``manifest.uninstall()`` for project-local tracked files, and
        removes all ``speckit-*`` skills under ``~/.hermes/skills/``.

        Global skills are always removed on teardown — this matches the
        standard integration behaviour where all files created by the
        integration are removed on ``specify integration uninstall``.
        """

        # Delegate to manifest for project-local tracked files (scripts,
        # templates, context entries tracked in the manifest).
        removed, skipped = manifest.uninstall(project_root, force=force)

        # Remove project-local marker directory if empty
        local_skills_dir = project_root / ".hermes" / "skills"
        if local_skills_dir.is_dir() and not any(local_skills_dir.iterdir()):
            from .._file_changes import changing_file

            with changing_file(local_skills_dir, removal=True):
                local_skills_dir.rmdir()
            hermes_dir = project_root / ".hermes"
            if hermes_dir.is_dir() and not any(hermes_dir.iterdir()):
                with changing_file(hermes_dir, removal=True):
                    hermes_dir.rmdir()

        # Remove all global Hermes skills for speckit — these are always
        # removed on uninstall regardless of the force flag, matching the
        # standard behaviour where all integration files are cleaned up.
        global_skills_dir = self._hermes_home_skills_dir()
        if global_skills_dir.is_dir():
            for skill_dir in sorted(global_skills_dir.iterdir()):
                if skill_dir.is_dir() and skill_dir.name.startswith("speckit-"):
                    try:
                        from .._file_changes import changing_file

                        with changing_file(skill_dir, removal=True):
                            rmtree(skill_dir)
                        removed.append(skill_dir)
                    except OSError:
                        skipped.append(skill_dir)

        return removed, skipped

    # -- CLI dispatch ------------------------------------------------------

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build Hermes CLI invocation for programmatic dispatch.

        Uses ``hermes chat -Q -q`` for one-shot queries in quiet mode,
        mapping slash-command invocations to the appropriate skill-based
        dispatch.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "chat", "-Q"]

        # Operator-supplied SPECKIT_INTEGRATION_HERMES_EXTRA_ARGS go here —
        # after the base command but before Spec Kit's canonical -m/--json/-s/-q
        # flags — so they can't displace or clobber them (mirrors opencode).
        self._apply_extra_args_env_var(args)

        if model:
            args.extend(["-m", model])
        if output_json:
            # ``hermes chat`` has no ``--json`` flag (exits 2 with
            # ``unrecognized arguments: --json``); its ``--format`` option
            # accepts ``text`` and ``stream-json`` (JSONL events).
            args.extend(["--format", "stream-json"])

        # If prompt starts with a slash command, preload the skill via ``-s``
        # and always pass a non-empty ``-q`` query.  ``-s/--skills`` only
        # preloads skills into the session; omitting ``-q`` makes
        # ``--format stream-json`` exit 2 (``requires -q/--query``) and makes
        # text mode enter the interactive REPL instead of single-query mode.
        if prompt.startswith("/"):
            command, _, remainder = prompt[1:].partition(" ")
            if command:
                args.extend(["-s", command])
                args.extend(["-q", remainder if remainder.strip() else f"/{command}"])
            else:
                args.extend(["-q", prompt])
        else:
            args.extend(["-q", prompt])

        return args


===== ARQUIVO: src/specify_cli/integrations/junie/__init__.py =====
"""Junie integration (JetBrains)."""

from ..base import MarkdownIntegration
from ..manifest import IntegrationManifest


import re
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

# Note injected into hook sections so Junie maps dot-notation command
# names (from extensions.yml) to the hyphenated slash commands it uses.
_HOOK_COMMAND_NOTE = (
    "- When constructing slash commands from hook command names, "
    "replace dots (`.`) with hyphens (`-`). "
    "For example, `speckit.git.commit` → `/speckit-git-commit`.\n"
)


def format_junie_command_name(cmd_name: str) -> str:
    """Convert command name to Junie-compatible hyphenated format.

    Junie does not allow dots inside of slash-commands.
    This function converts dot-notation command names to hyphenated format.

    The function is idempotent: already-formatted names are returned unchanged.

    Examples:
        >>> format_junie_command_name("plan")
        'speckit-plan'
        >>> format_junie_command_name("speckit.plan")
        'speckit-plan'
        >>> format_junie_command_name("speckit.git.commit")
        'speckit-git-commit'

    Args:
        cmd_name: Command name in dot notation (speckit.foo.bar),
                  hyphenated format (speckit-foo-bar), or plain name (foo)

    Returns:
        Hyphenated command name with 'speckit-' prefix
    """
    cmd_name = cmd_name.replace(".", "-")

    if not cmd_name.startswith("speckit-"):
        cmd_name = f"speckit-{cmd_name}"

    return cmd_name


class JunieIntegration(MarkdownIntegration):
    key = "junie"
    config = {
        "name": "Junie",
        "folder": ".junie/",
        "commands_subdir": "commands",
        "install_url": "https://junie.jetbrains.com/",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".junie/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
        "inject_name": True,
        "format_name": format_junie_command_name,
        "invoke_separator": "-",
    }
    multi_install_safe = True
    invoke_separator = "-"

    def command_filename(self, template_name: str) -> str:
        return format_junie_command_name(template_name) + ".md"

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Junie installs hyphenated slash-commands (``/speckit-<name>``), so the
        dispatch invocation must match. The inherited MarkdownIntegration default
        builds the dotted ``/speckit.<name>``, which references a command Junie
        never registered. Reuse the same hyphenation as command_filename /
        the injected frontmatter name (see ``format_junie_command_name``),
        mirroring the forge integration.
        """
        invocation = "/" + format_junie_command_name(command_name)
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    def process_template(self, *args, **kwargs):
        """Ensure shared templates render Junie command references with hyphens."""
        kwargs.setdefault("invoke_separator", self.invoke_separator)
        return super().process_template(*args, **kwargs)

    @staticmethod
    def _inject_hook_command_note(content: str) -> str:
        """Insert a dot-to-hyphen note before each hook output instruction.

        Targets the line ``- For each executable hook, output the following``
        and inserts the note on the line before it, matching its indentation.
        Skips individual instructions that already have the note immediately
        above them.
        """
        note = _HOOK_COMMAND_NOTE.rstrip("\n")

        def repl(m: re.Match[str]) -> str:
            indent = m.group(1)
            instruction = m.group(2)
            # Check only the line immediately above this instruction in O(1)
            # instead of splitting the entire prefix, mirroring
            # ClineIntegration / SkillsIntegration without quadratic work on
            # documents with many hook instructions. The previous whole-document
            # ``if "replace dots" in content`` scan meant unrelated prose
            # containing that phrase suppressed the note entirely -- leaving the
            # agent told to emit ``/speckit.git.commit``, which Junie never
            # registers -- and a second un-noted hook section was skipped when
            # an earlier section already carried the note.
            expected = indent + note
            prev_end = m.start()
            if prev_end > 0 and content[prev_end - 1] == "\n":
                prev_end -= 1
                if prev_end > 0 and content[prev_end - 1] == "\r":
                    prev_end -= 1
                prev_start = prev_end - len(expected)
                if (
                    prev_start >= 0
                    and content[prev_start:prev_end] == expected
                    and (prev_start == 0 or content[prev_start - 1] in "\r\n")
                ):
                    return m.group(0)
            # ``eol`` is empty when the regex matched via ``$`` because the
            # instruction was the final line of a file with no trailing
            # newline. Default to ``\n`` so the note never collapses onto
            # the same line as the instruction.
            eol = m.group(3) or "\n"
            return (
                indent
                + note
                + eol
                + indent
                + instruction
                + eol
            )

        # ``[ \t]*`` rather than ``\s*``: ``\s`` matches newlines, so the
        # captured "indent" could swallow a preceding blank line and re-emit it
        # between the note and the instruction, preventing the per-instruction
        # check above from lining up.
        return re.sub(
            r"(?m)^([ \t]*)(- For each executable hook, output the following[^\r\n]*)(\r\n|\n|$)",
            repl,
            content,
        )

    @staticmethod
    def _rewrite_handoff_references(content: str) -> str:
        """Replace dot-notation agent references in handoffs with hyphens."""
        return re.sub(
            r"(?m)^(\s*agent:\s*)(speckit\.[A-Za-z0-9-_]+(?:\.[A-Za-z0-9-_]+)*)",
            lambda m: f"{m.group(1)}{format_junie_command_name(m.group(2))}",
            content,
        )
    def post_process_command_content(self, content: str) -> str:
        """Apply Junie-specific transformations to command content.

        Overrides the ``IntegrationBase`` hook of the same name so that
        ``CommandRegistrar.register_commands()`` (which dispatches to
        ``post_process_command_content``) applies these transforms to
        extension/preset command files too, not just core commands.
        """
        updated = self._inject_hook_command_note(content)
        updated = self._rewrite_handoff_references(updated)
        return updated

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install Junie commands and apply post-processing transformations."""
        created = super().setup(project_root, manifest, parsed_options, **opts)

        # Post-process generated command files
        dest_dir = self.commands_dest(project_root).resolve()

        for path in created:
            # Only touch .md files under the commands directory
            try:
                path.resolve().relative_to(dest_dir)
            except ValueError:
                continue
            if path.suffix != ".md":
                continue

            content_bytes = path.read_bytes()
            content = content_bytes.decode("utf-8")

            updated = self.post_process_command_content(content)

            if updated != content:
                from .._file_changes import write_bytes

                write_bytes(path, updated.encode("utf-8"))
                self.record_file_in_manifest(path, project_root, manifest)

        return created

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``junie`` execution.

        ``MarkdownIntegration``'s default passes the prompt as ``-p <prompt>``,
        but Junie's ``-p`` is ``--project <path>``, so the prompt would be
        taken as the project directory and no task would be given. Junie
        takes a non-interactive task as a positional argument or ``--task``.
        """
        self.validate_runtime_config(integration_args, integration_options)
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "--task", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args


===== ARQUIVO: src/specify_cli/integrations/kilocode/__init__.py =====
"""Kilo Code integration."""

from ..base import MarkdownIntegration


class KilocodeIntegration(MarkdownIntegration):
    key = "kilocode"
    config = {
        "name": "Kilo Code",
        "folder": ".kilo/",
        "commands_subdir": "commands",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".kilo/commands",
        "legacy_dir": ".kilocode/workflows",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True


===== ARQUIVO: src/specify_cli/integrations/kimi/__init__.py =====
"""Kimi Code integration — skills-based agent (Moonshot AI).

Kimi uses the ``.kimi-code/skills/speckit-<name>/SKILL.md`` layout with
``/skill:speckit-<name>`` invocation syntax.

Legacy migration covers projects created before Kimi Code CLI moved to
this layout and handles two distinct changes: the directory move from
``.kimi/`` to ``.kimi-code/``, and the dotted-to-hyphenated skill naming
(``speckit.xxx`` → ``speckit-xxx``).
"""

from __future__ import annotations

import shutil
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import IntegrationOption, SkillsIntegration
from ..manifest import IntegrationManifest


class KimiIntegration(SkillsIntegration):
    """Integration for Kimi Code CLI (Moonshot AI)."""

    key = "kimi"
    config = {
        "name": "Kimi Code",
        "folder": ".kimi-code/",
        "commands_subdir": "skills",
        "install_url": "https://code.kimi.com/",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".kimi-code/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = False

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Build Kimi's native skill invocation: ``/skill:speckit-<stem>``.

        Kimi Code CLI invokes installed skills with a ``/skill:<name>``
        slash command (e.g. ``/skill:speckit-plan``), not the bare
        ``/speckit-<name>`` form produced by the generic skills base
        class. Overriding here keeps ``dispatch_command()`` and workflow
        command steps aligned with the ``/skill:`` guidance shown at init
        time and in rendered hook invocations.
        """
        stem = command_name
        if stem.startswith("speckit."):
            stem = stem[len("speckit.") :]

        invocation = "/skill:speckit-" + stem.replace(".", "-")
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    def post_process_skill_content(self, content: str) -> str:
        """Ensure in-skill cross-command references use Kimi's `/skill:` syntax."""
        return super().post_process_skill_content(content)

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``kimi`` execution.

        ``SkillsIntegration``'s default requests ``--output-format json``,
        which Kimi Code CLI does not accept: the option only allows ``text``
        and ``stream-json``, so the CLI exits 1 before the prompt runs.
        Structured output maps to ``stream-json`` (JSONL events) instead.
        """
        self.validate_runtime_config(integration_args, integration_options)
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "stream-json"])
        return args

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Kimi)",
            ),
            IntegrationOption(
                "--migrate-legacy",
                is_flag=True,
                default=False,
                help=(
                    "Migrate legacy Kimi installations: "
                    ".kimi/skills/ → .kimi-code/skills/ and speckit.xxx → speckit-xxx"
                ),
            ),
        ]

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install skills with optional legacy migration."""
        parsed_options = parsed_options or {}

        # Refuse a symlinked destination before any writes occur. base
        # setup() only rejects a destination that *escapes* project_root
        # after resolve(), so an in-tree symlinked ``.kimi-code`` /
        # ``.kimi-code/skills`` (e.g. ``-> .``) would still pass that check
        # and misdirect the SKILL.md writes into an unintended in-tree
        # location (e.g. ``./skills/``). Reject any symlinked destination
        # component up front so this never happens.
        new_skills_dir = self.skills_dest(project_root)
        if _has_symlinked_component(new_skills_dir, project_root):
            raise ValueError(
                f"Skills destination {new_skills_dir} contains a symlinked "
                f"path component; refusing to install into it."
            )

        # Run base setup first so new-path targets (speckit-*) exist,
        # then migrate/clean legacy dirs without risking user content loss.
        created = super().setup(
            project_root, manifest, parsed_options=parsed_options, **opts
        )

        if parsed_options.get("migrate_legacy", False):
            old_skills_dir = project_root / ".kimi" / "skills"
            # Validate both endpoints. base setup() already rejects a
            # destination that *escapes* the project root, but an in-tree
            # symlinked ``.kimi-code``/``.kimi-code/skills`` (e.g. ``-> .``)
            # would still misdirect the move; ``_is_safe_legacy_dir`` rejects
            # any symlinked component, giving the destination the same
            # protection as the source.
            if _is_safe_legacy_dir(old_skills_dir, project_root) and (
                _is_safe_legacy_dir(new_skills_dir, project_root)
            ):
                _migrate_legacy_kimi_skills_dir(old_skills_dir, new_skills_dir)

        return created

    def teardown(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> tuple[list[Path], list[Path]]:
        """Uninstall Kimi skills and remove leftover legacy directories."""
        removed, skipped = super().teardown(project_root, manifest, force=force)

        old_skills_dir = project_root / ".kimi" / "skills"
        if _is_safe_legacy_dir(old_skills_dir, project_root):
            legacy_dirs = sorted(
                [*old_skills_dir.glob("speckit-*"), *old_skills_dir.glob("speckit.*")]
            )
            for legacy_dir in legacy_dirs:
                if legacy_dir.is_symlink() or not legacy_dir.is_dir():
                    continue
                if _is_speckit_generated_skill(legacy_dir):
                    try:
                        from .._file_changes import changing_file

                        with changing_file(legacy_dir, removal=True):
                            shutil.rmtree(legacy_dir)
                        removed.append(legacy_dir)
                    except OSError:
                        skipped.append(legacy_dir)

            _remove_empty_legacy_directory(old_skills_dir)

        return removed, skipped


def _remove_empty_legacy_directory(path: Path) -> None:
    from .._file_changes import changing_file

    try:
        if not any(path.iterdir()):
            with changing_file(path, removal=True):
                path.rmdir()
    except OSError:
        pass


def _has_symlinked_component(path: Path, project_root: Path) -> bool:
    """Return ``True`` when *path* escapes *project_root* or any component is a symlink.

    Walks the components strictly between *project_root* and *path*
    (including the final one) and reports whether any of them is a symlink.
    Components that do not exist yet are not symlinks, so this safely handles
    a not-yet-created destination. *project_root* itself is trusted and never
    checked. A *path* outside *project_root* is treated as unsafe.
    """
    try:
        relative = path.relative_to(project_root)
    except ValueError:
        return True
    current = project_root
    for part in relative.parts:
        current = current / part
        if current.is_symlink():
            return True
    return False


def _is_safe_legacy_dir(path: Path, project_root: Path) -> bool:
    """Return ``True`` when *path* is a real directory safely inside *project_root*.

    Legacy migration and cleanup ``shutil.move()`` and ``shutil.rmtree()``
    directories, so a symlinked ``.kimi``/``.kimi/skills`` (or one reached
    through a symlinked parent) must never be followed: doing so could
    relocate or delete content living outside the project tree — or operate
    on an unrelated in-tree directory (e.g. ``.kimi -> .`` makes
    ``.kimi/skills`` resolve to ``./skills``).

    Checking only the fully-resolved path is insufficient, because a symlink
    pointing elsewhere *inside* the project still resolves to a location under
    *project_root*. We therefore reject the path when it is not a directory,
    when any component between *project_root* and *path* is a symlink
    (including the final component), or when the resolved path escapes the
    resolved *project_root*.
    """
    if not path.is_dir():
        return False

    # Reject if any path component below project_root is a symlink (or the
    # path escapes project_root). We trust project_root itself, so only
    # components strictly under it are checked.
    if _has_symlinked_component(path, project_root):
        return False

    try:
        resolved = path.resolve()
        root = project_root.resolve()
    except OSError:
        return False
    return resolved == root or root in resolved.parents


def _migrate_legacy_kimi_skills_dir(
    old_skills_dir: Path, new_skills_dir: Path
) -> tuple[int, int]:
    """Migrate skills from the legacy ``.kimi/skills/`` directory to ``.kimi-code/skills/``.

    Handles both hyphenated (``speckit-xxx``) and dotted (``speckit.xxx``)
    legacy directory names. If a target already exists, the legacy dir is
    only removed when its ``SKILL.md`` is byte-identical and no extra user
    files are present.

    Returns ``(migrated_count, removed_count)``.
    """
    if not old_skills_dir.is_dir():
        return (0, 0)

    migrated_count = 0
    removed_count = 0

    # Process hyphenated dirs first, then dotted dirs.
    legacy_dirs = sorted(old_skills_dir.glob("speckit-*")) + sorted(
        old_skills_dir.glob("speckit.*")
    )

    for legacy_dir in legacy_dirs:
        if legacy_dir.is_symlink() or not legacy_dir.is_dir():
            continue
        legacy_skill = legacy_dir / "SKILL.md"
        # Treat a symlinked SKILL.md as invalid: later read_bytes() would
        # otherwise follow it and read content from outside the project.
        if legacy_skill.is_symlink() or not legacy_skill.is_file():
            continue

        target_name = _legacy_to_target_name(legacy_dir.name)
        if not target_name:
            continue

        target_dir = new_skills_dir / target_name

        # Skip if the legacy dir is already the target dir (same-directory call).
        if legacy_dir.resolve() == target_dir.resolve():
            continue

        if not target_dir.exists():
            target_dir.parent.mkdir(parents=True, exist_ok=True)
            from .._file_changes import changing_file

            with changing_file(legacy_dir, removal=True), changing_file(target_dir):
                shutil.move(str(legacy_dir), str(target_dir))
            migrated_count += 1
            continue

        # Target exists — only remove legacy if SKILL.md is identical.
        # Skip when the target dir or its SKILL.md is a symlink (or the dir is
        # not a real directory) so the byte comparison never follows a link
        # outside the project. (legacy_skill is already guaranteed to be a real
        # file by the guard above.)
        if target_dir.is_symlink() or not target_dir.is_dir():
            continue
        target_skill = target_dir / "SKILL.md"
        if target_skill.is_symlink() or not target_skill.is_file():
            continue
        try:
            if target_skill.read_bytes() == legacy_skill.read_bytes():
                has_extra = any(
                    child.name != "SKILL.md" for child in legacy_dir.iterdir()
                )
                if not has_extra:
                    from .._file_changes import changing_file

                    with changing_file(legacy_dir, removal=True):
                        shutil.rmtree(legacy_dir)
                    removed_count += 1
        except OSError:
            pass

    # Remove the legacy skills directory if it is now empty.
    _remove_empty_legacy_directory(old_skills_dir)

    return (migrated_count, removed_count)


def _legacy_to_target_name(legacy_name: str) -> str:
    """Convert a legacy skill directory name to the modern hyphenated form."""
    if legacy_name.startswith("speckit-"):
        return legacy_name
    if legacy_name.startswith("speckit."):
        suffix = legacy_name[len("speckit.") :]
        if suffix:
            return f"speckit-{suffix.replace('.', '-')}"
    return ""


def _is_speckit_generated_skill(skill_dir: Path) -> bool:
    """Return True when *skill_dir* contains a Speckit-generated SKILL.md.

    Uses the ``metadata.author`` and ``metadata.source`` fields written by
    ``SkillsIntegration.setup()`` to avoid deleting user-authored skills.
    """
    skill_file = skill_dir / "SKILL.md"
    # A symlinked SKILL.md is never treated as Speckit-generated, so teardown
    # cleanup never follows it to read frontmatter from outside the project.
    if skill_file.is_symlink() or not skill_file.is_file():
        return False

    try:
        content = skill_file.read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return False

    if not content.startswith("---"):
        return False

    # Locate the closing ``---`` on its own line rather than with
    # ``content.split("---", 2)`` — a bare substring split stops at the first
    # ``---`` *anywhere*, including one inside a value such as
    # ``description: Separate sections with ---``, which truncates the parsed
    # frontmatter and can drop the metadata block this check relies on (so a
    # Speckit-generated skill would not be recognized on teardown).
    lines = content.splitlines(keepends=True)
    close_idx = next(
        (i for i in range(1, len(lines)) if lines[i].rstrip() == "---"),
        None,
    )
    if close_idx is None:
        return False

    try:
        import yaml

        frontmatter = yaml.safe_load("".join(lines[1:close_idx]))
    except Exception:
        return False

    if not isinstance(frontmatter, dict):
        return False

    metadata = frontmatter.get("metadata", {})
    if not isinstance(metadata, dict):
        return False

    author = metadata.get("author", "")
    source = metadata.get("source", "")
    return (
        author == "github-spec-kit"
        and isinstance(source, str)
        and source.startswith("templates/commands/")
    )


def _migrate_legacy_kimi_dotted_skills(skills_dir: Path) -> tuple[int, int]:
    """Compatibility shim — migrate legacy dotted skill dirs in place.

    .. deprecated::
        Kept for direct callers/tests. New code should call
        ``_migrate_legacy_kimi_skills_dir`` directly.

    Delegates to ``_migrate_legacy_kimi_skills_dir`` with *skills_dir* as both
    source and destination, so it processes every ``speckit-*`` and
    ``speckit.*`` entry under *skills_dir*. Because the two paths are
    identical, the same-path short-circuit there skips any directory whose
    target resolves to itself; in practice this renames dotted
    ``speckit.xxx`` dirs to hyphenated ``speckit-xxx`` in place and never
    moves content outside *skills_dir*.

    Returns ``(migrated_count, removed_count)``.
    """
    return _migrate_legacy_kimi_skills_dir(skills_dir, skills_dir)


===== ARQUIVO: src/specify_cli/integrations/kiro_cli/__init__.py =====
"""Kiro CLI integration."""

from ..base import MarkdownIntegration


# Kiro CLI file-based prompts do NOT support any argument-substitution syntax,
# so a raw "$ARGUMENTS" token would reach the model verbatim and break the
# prompt (issue #1926, kirodotdev/Kiro#4141). Use a prose fallback so the
# rendered prompt instructs the model to take its argument from the user's
# next message.
_KIRO_ARG_FALLBACK = "(the user will provide the argument in this conversation)"


class KiroCliIntegration(MarkdownIntegration):
    key = "kiro-cli"
    # Kiro CLI keeps everything under a static, isolated agent root
    # (``.kiro/`` with commands in ``.kiro/prompts``) that no other
    # integration writes to, so it is safe to install alongside others
    # (issue #3471). IntegrationBase defaults this to False; declaring it
    # True here is the actual behavior change this integration opts into.
    # The registry's multi-install-safe contract tests enforce that
    # isolation for every integration setting this flag.
    multi_install_safe = True
    config = {
        "name": "Kiro CLI",
        "folder": ".kiro/",
        "commands_subdir": "prompts",
        "install_url": "https://kiro.dev/docs/cli/",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".kiro/prompts",
        "format": "markdown",
        "args": _KIRO_ARG_FALLBACK,
        "extension": ".md",
    }


===== ARQUIVO: src/specify_cli/integrations/lingma/__init__.py =====
"""Lingma IDE integration. — skills-based agent.

Lingma IDE uses ``.lingma/skills/speckit-<name>/SKILL.md`` layout.
In Specify CLI, the Lingma integration is skills-only, and ``--skills``
defaults to ``True``.
"""

from __future__ import annotations

from ..base import IntegrationOption, SkillsIntegration


class LingmaIntegration(SkillsIntegration):
    """Integration for Lingma IDE."""

    key = "lingma"
    config = {
        "name": "Lingma",
        "folder": ".lingma/",
        "commands_subdir": "skills",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".lingma/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills",
            ),
        ]


===== ARQUIVO: src/specify_cli/integrations/mcode/__init__.py =====
"""MiniMax Code integration — skills-based agent.

MiniMax Code discovers project skills from
``.minimax/skills/speckit-<name>/SKILL.md`` and invokes them via their
slash shortcut (``/speckit-<command>``).

See: https://github.com/MiniMax-AI/minimax-code
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import IntegrationOption, SkillsIntegration


class McodeIntegration(SkillsIntegration):
    """Integration for MiniMax Code CLI."""

    key = "mcode"
    config = {
        "name": "MiniMax Code",
        "folder": ".minimax/",
        "commands_subdir": "skills",
        "install_url": "https://github.com/MiniMax-AI/minimax-code",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".minimax/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for MiniMax Code)",
            )
        )
        return opts

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        self.validate_runtime_config(
            integration_args,
            integration_options,
        )
        # Spec Kit dispatch is non-interactive: a permission request cannot be
        # answered by the caller. Allow the workflow to run to completion.
        # Extra args come afterward so operators can select a stricter mode.
        args = [self._resolve_executable(), "exec", prompt, "--permission", "full"]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args


===== ARQUIVO: src/specify_cli/integrations/muse/__init__.py =====
"""Muse Code integration — skills-based agent (Meta).

Muse Code discovers project skills from
``.agents/skills/speckit-<name>/SKILL.md`` and invokes them via their
slash shortcut (``/speckit-<command>``).

See: https://dev.meta.ai/docs/muse-code
"""

from __future__ import annotations
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import IntegrationOption, SkillsIntegration


class MuseIntegration(SkillsIntegration):
    """Integration for Muse Code CLI."""

    key = "muse"
    config = {
        "name": "Muse Code",
        "folder": ".agents/",
        "commands_subdir": "skills",
        "install_url": "https://dev.meta.ai/docs/muse-code",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".agents/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    # Muse Code shares the ``.agents/skills`` layout with Codex and Zed.
    # Keep co-installation opt-in until shared manifest ownership is supported.
    multi_install_safe = False

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for Muse Code)",
            ),
        ]

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        # Muse Code uses ``muse exec "<prompt>"`` for non-interactive mode.
        # Resolve argv[0] via the shared executable resolver so operators can
        # override the binary with SPECKIT_INTEGRATION_MUSE_EXECUTABLE.
        self.validate_runtime_config(integration_args, integration_options)
        args: list[str] = [self._resolve_executable(), "exec", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.append("--json")
        return args


===== ARQUIVO: src/specify_cli/integrations/none/__init__.py =====
"""An artifact-free integration for teams using shared scaffolding only."""

from pathlib import Path

from ..base import IntegrationBase
from ..manifest import IntegrationManifest


class NoneIntegration(IntegrationBase):
    key = "none"
    multi_install_safe = True
    config = {
        "name": "None (shared scaffolding only)",
        "folder": None,
        "install_url": None,
        "requires_cli": False,
    }

    def list_command_templates(self) -> list[Path]:
        return []

    def teardown(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> tuple[list[Path], list[Path]]:
        return manifest.uninstall(project_root, force=force)


===== ARQUIVO: src/specify_cli/integrations/omp/__init__.py =====
"""Oh My Pi (omp) coding agent integration."""

from __future__ import annotations

import re
from pathlib import Path

from collections.abc import Mapping, Sequence
from typing import Any

from ..base import MarkdownIntegration


class OmpIntegration(MarkdownIntegration):
    key = "omp"
    config = {
        "name": "Oh My Pi",
        "folder": ".omp/",
        "commands_subdir": "commands",
        "install_url": "https://www.npmjs.com/package/@oh-my-pi/pi-coding-agent",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".omp/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True

    _RUNTIME_OPTION_FLAGS = {
        "profile": "--profile",
        "thinking": "--thinking",
        "tools": "--tools",
    }
    _THINKING_LEVELS = {
        "off", "minimal", "low", "medium", "high", "xhigh", "max", "auto",
    }

    # OMP's parser (args.ts / flag-tables.ts in can1357/oh-my-pi) is not
    # POSIX-strict: value-taking flags consume the *next* token, even one that
    # looks like a flag, and `--=...` is normalized to the `--` terminator.
    # To keep generated flags and the prompt intact, ``integration_args`` is
    # limited to (a) known valueless flags and (b) self-contained
    # ``--name=value`` tokens. Valueless flags are accepted only in their bare
    # form: OMP ignores an inline value, so ``--yolo=false`` enables yolo.
    _VALUELESS_FLAGS = frozenset({
        "--allow-home", "--continue", "--from-claude", "--from-codex",
        "--no-session", "--no-tools", "--no-lsp", "--no-pty",
        "--hide-thinking", "--advisor", "--wait-async", "--external-thinking",
        "--prewalk", "--no-prewalk", "--plan-yolo", "--print-thoughts",
        "--no-extensions", "--no-skills", "--no-rules", "--no-context-files",
        "--no-title", "--no-ui", "--auto-approve", "--yolo",
    })
    # OMP splits ``--name=value`` at ``=`` and enables these flags regardless
    # of the inline value (``--help=false`` still prints help and exits).
    # ``--export``/``--alias`` replace prompt execution (the prompt becomes an
    # output filename, or alias installation returns early) and ``--mode`` is
    # owned by the adapter, so they are rejected in equals-form too.
    _RESERVED_FLAG_NAMES = frozenset({
        "--help", "--version", "--print", "--export", "--alias", "--mode",
    })
    _EQUALS_FLAG_RE = re.compile(r"^--[A-Za-z][A-Za-z0-9-]*=")

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        # Diverges from MarkdownIntegration.build_exec_args because OMP's
        # CLI parser treats `-p`/`--print` as a boolean (one-shot mode) and
        # consumes the prompt as a positional argument — see args.ts in
        # can1357/oh-my-pi. JSON output is selected via `--mode json`.
        if not self.config or not self.config.get("requires_cli"):
            return None
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "--print"]
        self._apply_extra_args_env_var(args)
        args.extend(integration_args or ())
        for option, value in (integration_options or {}).items():
            args.extend([self._RUNTIME_OPTION_FLAGS[option], value])
        if model:
            args.extend(["--model", model])
        args.extend(["--mode", "json" if output_json else "text"])
        args.append(prompt)
        return args

    def validate_runtime_config(
        self,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
    ) -> None:
        """Validate OMP per-step CLI flags and named options."""
        if not all(
            isinstance(value, str) and value.strip()
            for value in integration_args or ()
        ):
            raise ValueError("OMP 'integration_args' values must be non-empty strings.")
        if "--" in (integration_args or ()):
            raise ValueError(
                "OMP 'integration_args' must not contain the '--' option "
                "terminator; it would turn generated options and the prompt "
                "into positional arguments."
            )
        if any(
            value == "--model" or value.startswith("--model=")
            for value in integration_args or ()
        ):
            raise ValueError(
                "OMP model selection must use the command-step 'model' field, "
                "not a '--model' flag in 'integration_args'."
            )

        for value in integration_args or ():
            flag_name, has_inline_value, _ = value.partition("=")
            if has_inline_value and flag_name in self._VALUELESS_FLAGS:
                # OMP splits at '=' and enables the boolean, dropping the
                # inline value: '--yolo=false' still turns on auto-approval.
                raise ValueError(
                    f"OMP 'integration_args' value {value!r} is not allowed: "
                    f"{flag_name!r} does not take a value and OMP enables it "
                    f"regardless of the inline value. Pass {flag_name!r} "
                    "on its own to enable it, or omit it to leave it off."
                )
            if (
                value in self._VALUELESS_FLAGS
                or self._EQUALS_FLAG_RE.match(value)
                and flag_name not in self._RESERVED_FLAG_NAMES
            ):
                continue
            raise ValueError(
                f"OMP 'integration_args' value {value!r} is not allowed. Use a "
                "known valueless flag (for example '--no-session') or pass "
                "flag values inline as '--name=value'; bare value-taking "
                "flags, positional text, '@file' references and '--=' forms "
                "can consume or reorder the generated options and prompt."
            )

        options = integration_options or {}
        if not all(isinstance(name, str) for name in options):
            raise ValueError("OMP 'integration_options' keys must be strings.")
        if "model" in options:
            raise ValueError(
                "OMP model selection must use the command-step 'model' field, "
                "not 'integration_options.model'."
            )
        unknown = sorted(set(options) - self._RUNTIME_OPTION_FLAGS.keys())
        if unknown:
            names = ", ".join(repr(name) for name in unknown)
            allowed = ", ".join(sorted(self._RUNTIME_OPTION_FLAGS))
            raise ValueError(
                f"OMP received unknown integration option(s): {names}. "
                f"Supported options: {allowed}."
            )
        for name, value in options.items():
            if not isinstance(value, str) or not value.strip():
                raise ValueError(
                    f"OMP integration option {name!r} must be a non-empty string."
                )
        thinking = options.get("thinking")
        if thinking is not None and thinking not in self._THINKING_LEVELS:
            allowed = ", ".join(sorted(self._THINKING_LEVELS))
            raise ValueError(
                f"OMP integration option 'thinking' must be one of: {allowed}."
            )


===== ARQUIVO: src/specify_cli/integrations/opencode/__init__.py =====
"""opencode integration."""

import errno
import os
import re
import stat
from collections.abc import Iterator, Mapping, Sequence
from pathlib import Path
from typing import Any

import pathspec

from ...file_helper import FileHelper, SymlinkDeniedError, UnsupportedPathError
from ..base import IntegrationOption, MarkdownIntegration
from ..manifest import IntegrationManifest

# opencode 1.18.31 and 1.19.3 glob through ripgrep without ``--hidden``.
# Root ``.ignore`` rules ``!.specify/`` and ``!.specify/**`` make
# ``.specify/**/*`` return constitution, template, and script paths on
# that path (``opencode debug rg files --glob``, the same ``Ripgrep.glob``
# call the glob tool makes). ``!.specify/**`` alone does not. opencode 2.x
# was not part of that check.
_SPECIFY_IGNORE_RULES = ("!.specify/", "!.specify/**")
# ripgrep ranks ``.ignore`` above every ``.gitignore``, so the exceptions
# would also surface per-machine extension overrides that the managed
# ``.specify/.gitignore`` keeps out of version control and that can hold
# credentials, including the copies extension removal keeps under
# ``.specify/extensions/.backup/``. These rules must follow the last
# negation line. They only cover ripgrep runs without a matching
# ``--glob``: a positive glob that matches a file (``.specify/**/*``,
# ``**/*.yml``) overrides every ignore file, so opencode's glob tool still
# lists these paths once ``.specify`` is walked (ripgrep 15.2.0).
# Workflow run state (``state.json``, ``inputs.json``, ``log.jsonl``) holds
# resolved inputs and captured command output, so it stays out of plain
# searches as well.
_SPECIFY_PRIVATE_RULES = (
    ".specify/**/local-config.yml",
    ".specify/**/*-config.local.yml",
    ".specify/workflows/runs/",
)
# Extension removal backups and workflow run state are user state, not Spec
# Kit files to surface, so a user exclusion of them is allowed.
_UNPROBED_SPECIFY_DIRS = (
    ".specify/extensions/.backup/",
    ".specify/workflows/runs/",
)
# Representative private paths checked even before any exist.
_PRIVATE_SPECIFY_PROBES = (
    ".specify/extensions/example/local-config.yml",
    ".specify/extensions/example/example-config.local.yml",
    ".specify/extensions/.backup/example/local-config.yml",
    ".specify/workflows/runs/example/state.json",
)


class OpencodeIntegration(MarkdownIntegration):
    key = "opencode"
    multi_install_safe = True
    config = {
        "name": "opencode",
        "folder": ".opencode/",
        "commands_subdir": "commands",
        "install_url": "https://opencode.ai",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".opencode/commands",
        "legacy_dir": ".opencode/command",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }

    CANONICAL_TO_NATIVE = {
        "pre_tool_use": "tool.execute.before",
        "post_tool_use": "tool.execute.after",
        # session_start maps to the system-prompt transform hook (not the
        # session.created event) so the handler's stdout is injected into the
        # system prompt — session.created has no output channel. The hook
        # fires per LLM request, which keeps the context present across
        # compaction at the cost of running the handler per turn.
        "session_start": "experimental.chat.system.transform",
        # user_prompt_submit maps to chat.message so handler stdout is
        # injected as a synthetic text part on the user's message.
        "user_prompt_submit": "chat.message",
        "session_end": "session.deleted",
    }
    events_config_file = "opencode.json"
    events_format = "ts-plugin"

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--configure-ignore-file",
                is_flag=True,
                default=False,
                help=(
                    "Append !.specify/ and !.specify/** to the project root "
                    ".ignore so opencode can glob hidden Spec Kit files, "
                    "excluding extension local-config.yml and "
                    "*-config.local.yml files and .specify/workflows/runs/ "
                    "from searches without a "
                    "matching glob (a glob that matches them still lists them). "
                    "Uninstall leaves .ignore in place."
                ),
            )
        )
        return opts

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Validate an explicit ``.ignore`` opt-in, then render commands.

        Command files stay on the Markdown layout from ``super().setup()``.
        ``--configure-ignore-file`` appends missing ``!.specify/`` and
        ``!.specify/**`` rules, then the private-state exclusions, and
        records the root file as partial
        ownership. Without the flag the root ``.ignore`` is left alone.
        """
        configure = (parsed_options or {}).get("configure_ignore_file") is True
        script_type = opts.get("script_type")
        if configure:
            _preflight_root_ignore(manifest.project_root, script_type)
        created = super().setup(
            project_root, manifest, parsed_options=parsed_options, **opts
        )
        if configure:
            created.append(_configure_root_ignore(manifest, script_type))
        return created

    def preflight_setup(
        self,
        project_root: Path,
        parsed_options: dict[str, Any] | None = None,
        *,
        script_type: str | None = None,
    ) -> None:
        """Refuse an unusable ``.ignore`` before shared files are written."""
        if (parsed_options or {}).get("configure_ignore_file") is True:
            _preflight_root_ignore(project_root, script_type)

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "run"]
        # Apply operator-injected extra args before the prompt-derived
        # --command and the canonical --format/-m flags so Spec Kit's
        # later appends remain authoritative under repeated-flag CLI
        # semantics.
        self._apply_extra_args_env_var(args)

        message = prompt
        if prompt.startswith("/"):
            command, _, remainder = prompt[1:].partition(" ")
            if command:
                args.extend(["--command", command])
                message = remainder

        if model:
            args.extend(["-m", model])
        if output_json:
            args.extend(["--format", "json"])
        if message:
            args.append(message)
        return args


def _ignore_newline(raw: bytes) -> bytes:
    return b"\r\n" if b"\r\n" in raw else b"\n"


def _split_ignore_lines(raw: bytes) -> list[bytes]:
    lines = raw.split(b"\n")
    last = len(lines) - 1
    return [
        line[:-1] if index < last and line.endswith(b"\r") else line
        for index, line in enumerate(lines)
    ]


def _ignore_spec(raw: bytes) -> pathspec.GitIgnoreSpec:
    """Compile *raw* ignore lines, skipping lines pathspec cannot parse."""
    parsed = []
    for raw_line in _split_ignore_lines(raw):
        text = raw_line.decode("utf-8", errors="replace")
        try:
            pathspec.GitIgnoreSpec.from_lines([text])
        except (ValueError, re.error):
            continue
        parsed.append(text)
    return pathspec.GitIgnoreSpec.from_lines(parsed)


def _spec_decision(spec: pathspec.GitIgnoreSpec, candidate: str) -> bool | None:
    """Last matching rule for *candidate*: True ignores, False re-includes.

    A trailing ``/`` marks a directory. ``None`` means no rule matched.
    """
    if not candidate.endswith("/"):
        return spec.check_file(candidate).include
    state = None
    for pattern in spec.patterns:
        if pattern.include is not None and pattern.match_file(candidate) is not None:
            state = bool(pattern.include)
    return state


def _probe_steps(probe: str) -> list[str]:
    """Each directory ripgrep walks to reach *probe*, then *probe* itself."""
    parts = [part for part in probe.split("/") if part]
    steps, built = [], ""
    for index, part in enumerate(parts):
        built = f"{built}/{part}" if built else part
        is_dir = index < len(parts) - 1 or probe.endswith("/")
        steps.append(built + "/" if is_dir else built)
    return steps


def _spec_hides(spec: pathspec.GitIgnoreSpec, probe: str) -> bool:
    """Whether *spec* excludes *probe* or one of its parent directories."""
    return any(_spec_decision(spec, step) for step in _probe_steps(probe))


# ripgrep checks ``.rgignore`` before ``.ignore`` across every directory, and
# within each kind the file nearest the path wins (ripgrep 15.2.0).
_RG_IGNORE_NAMES = (".rgignore", ".ignore")


def _ignore_layers(
    project_root: Path, root_ignore: bytes
) -> list[tuple[str, str, Path, pathspec.GitIgnoreSpec]]:
    """Ignore files that apply under ``.specify/``: (name, base dir, path, spec).

    The root ``.ignore`` uses *root_ignore*, the content about to be written.
    Symlinked ignore files are skipped.
    """
    layers = [(".ignore", "", project_root / ".ignore", _ignore_spec(root_ignore))]
    root_rg = project_root / ".rgignore"
    if root_rg.is_file() and not root_rg.is_symlink():
        layers.append(
            (".rgignore", "", root_rg, _ignore_spec(FileHelper(project_root).read_bytes(".rgignore")))
        )
    specify = project_root / ".specify"
    if specify.is_dir() and not specify.is_symlink():
        for name in _RG_IGNORE_NAMES:
            for nested in sorted(specify.rglob(name)):
                if not nested.is_file() or nested.is_symlink():
                    continue
                base = nested.parent.relative_to(project_root).as_posix()
                raw = FileHelper(nested.parent).read_bytes(name)
                layers.append((name, base, nested, _ignore_spec(raw)))
    return layers


def _rg_decisions(
    layers: Sequence[tuple[str, str, Path, pathspec.GitIgnoreSpec]], probe: str
) -> Iterator[tuple[Path, bool]]:
    """Each deciding ignore file and its decision as ripgrep walks to *probe*.

    ``True`` ignores the step and ripgrep stops there; ``False`` re-includes it.
    """
    for step in _probe_steps(probe):
        for name in _RG_IGNORE_NAMES:
            applicable = sorted(
                (
                    layer for layer in layers
                    if layer[0] == name
                    and (not layer[1] or step.startswith(layer[1] + "/"))
                ),
                key=lambda layer: layer[1].count("/") + bool(layer[1]),
                reverse=True,
            )
            decision = None
            for _, base, path, spec in applicable:
                relative = step[len(base) + 1:] if base else step
                decision = _spec_decision(spec, relative)
                if decision is not None:
                    break
            if decision is not None:
                yield path, decision
                if decision:
                    return
                break


def _rg_hiding_file(
    layers: Sequence[tuple[str, str, Path, pathspec.GitIgnoreSpec]], probe: str
) -> Path | None:
    """The ignore file that makes ripgrep skip *probe*, or ``None``."""
    for path, decision in _rg_decisions(layers, probe):
        if decision:
            return path
    return None


def _rg_exposing_file(
    layers: Sequence[tuple[str, str, Path, pathspec.GitIgnoreSpec]], probe: str
) -> Path | None:
    """The ignore file whose re-inclusion lets ripgrep list *probe*, or ``None``."""
    culprit = None
    for path, decision in _rg_decisions(layers, probe):
        if decision:
            return None
        culprit = path
    return culprit


def _reject_hidden_specify_paths(
    path: Path, updated: bytes, script_type: str | None = None
) -> None:
    """Fail when *updated* still hides Spec Kit paths, evaluated in file order.

    Bundled scripts are probed only for the variants *script_type* installs
    (every variant when it is unknown); files already under ``.specify/``
    are always probed. Each probe and its ancestors are evaluated the way
    ripgrep does: a root ``.rgignore`` and any ``.ignore`` or ``.rgignore``
    under ``.specify/`` can override the root exceptions. Private configs
    and workflow run state, existing or not, must stay hidden across those
    same layers, so a re-inclusion there fails too.
    """
    from ..._assets import _locate_core_pack, _repo_root
    from ...shared_infra import script_variant_dirs

    pack, repo = _locate_core_pack(), _repo_root()
    probes = {".specify/", ".specify/.gitignore", ".specify/memory/constitution.md"}
    variants = None if script_type is None else set(script_variant_dirs(script_type))
    for kind in ("templates", "scripts"):
        base = (pack if pack and (pack / kind).is_dir() else repo) / kind
        walk = () if not base.is_dir() else (base.iterdir() if kind == "templates" else base.rglob("*"))
        probes.update(
            f".specify/{kind}/{item.relative_to(base).as_posix()}"
            for item in walk
            if kind == "templates" or variants is None
            or item.relative_to(base).parts[0] in variants
            if item.is_file() and "__pycache__" not in item.parts
            and not item.name.startswith(".") and item.name != "vscode-settings.json"
        )
    specify = path.parent / ".specify"
    if specify.is_dir() and not specify.is_symlink():
        probes.update(f.relative_to(path.parent).as_posix() for f in specify.rglob("*") if f.is_file())
    private = pathspec.GitIgnoreSpec.from_lines(_SPECIFY_PRIVATE_RULES)
    visible = sorted(
        probe for probe in probes
        if not private.match_file(probe)
        and not probe.startswith(_UNPROBED_SPECIFY_DIRS)
    )
    layers = _ignore_layers(path.parent, updated)
    hidden = sorted(
        set(_PRIVATE_SPECIFY_PROBES)
        | {
            probe for probe in probes
            if private.match_file(probe) or probe.startswith(".specify/workflows/runs/")
        }
    )
    for probe in hidden:
        culprit = _rg_exposing_file(layers, probe)
        if culprit is not None:
            raise ValueError(
                f"A re-inclusion in {culprit} exposes private {probe}. "
                "Remove it from that file, then rerun."
            )
    for probe in visible:
        culprit = _rg_hiding_file(layers, probe)
        if culprit is None:
            continue
        if culprit == path:
            raise ValueError(
                f"A later exclusion in {path} hides {probe}. "
                "Move !.specify/ and !.specify/** below it, then rerun."
            )
        raise ValueError(
            f"An exclusion in {culprit} hides {probe}. "
            "Remove it from that file, then rerun."
        )


def _with_specify_ignore_rules(raw: bytes) -> bytes:
    """Append missing Spec Kit rules, keeping *raw* as a byte prefix.

    Private rules are appended when they are not exact lines after the
    last negation line, so a later ``!`` rule cannot re-include them. New rules use the file's newline (``\\n`` when
    *raw* is empty) and a trailing newline. Exact ASCII lines are matched
    without decoding. Non-UTF-8 files are rejected before this runs and
    are not preserved.
    """
    if not raw:
        newline = b"\n"
        body = newline.join(
            rule.encode("ascii")
            for rule in _SPECIFY_IGNORE_RULES + _SPECIFY_PRIVATE_RULES
        )
        return body + newline

    lines = _split_ignore_lines(raw)
    exceptions = [rule.encode("ascii") for rule in _SPECIFY_IGNORE_RULES]
    missing = [rule for rule in exceptions if rule not in lines]
    last = max(
        (
            index for index, line in enumerate(lines)
            if line in exceptions or line.startswith(b"!")
        ),
        default=-1,
    )
    after = set() if missing else set(lines[last + 1:])
    missing += [
        rule.encode("ascii")
        for rule in _SPECIFY_PRIVATE_RULES
        if rule.encode("ascii") not in after
    ]
    if not missing:
        return raw

    newline = _ignore_newline(raw)
    addition = b"" if raw.endswith(b"\n") else newline
    addition += newline.join(missing) + newline
    return raw + addition


def _read_root_ignore(path: Path) -> bytes:
    """Read root ``.ignore`` without following a link swapped in at the leaf."""
    try:
        return FileHelper(path.parent).read_bytes(path.name)
    except FileNotFoundError:
        return b""
    except SymlinkDeniedError as exc:
        raise ValueError(f"Refusing to configure symlinked .ignore: {path}") from exc
    except UnsupportedPathError as exc:
        raise ValueError(
            f"Refusing to configure .ignore because it is not a regular file: {path}"
        ) from exc
    except OSError as exc:
        if exc.errno == errno.ELOOP:
            raise ValueError(f"Refusing to configure symlinked .ignore: {path}") from exc
        raise OSError(f"Cannot read .ignore at {path}") from exc


def _preflight_root_ignore(
    project_root: Path, script_type: str | None = None
) -> tuple[Path, bytes, bytes]:
    path = project_root / ".ignore"
    raw = _read_root_ignore(path)
    try:
        raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ValueError(
            f"{path} is not UTF-8 ({exc.reason} at byte {exc.start}). "
            "Convert it to UTF-8 and rerun; ripgrep stops at the first invalid byte."
        ) from exc
    updated = _with_specify_ignore_rules(raw)
    _reject_hidden_specify_paths(path, updated, script_type)
    if updated != raw and path.exists() and not os.access(path, os.W_OK):
        raise PermissionError(f"Cannot update .ignore at {path}")
    if updated != raw and not os.access(path.parent, os.W_OK):
        if path.exists():
            raise PermissionError(f"Cannot update .ignore at {path}")
        raise PermissionError(f"Cannot create .ignore at {path}")
    return path, raw, updated


def _configure_root_ignore(
    manifest: IntegrationManifest, script_type: str | None = None
) -> Path:
    """Recheck root ``.ignore``, write it atomically, and record partial ownership."""
    path, raw, updated = _preflight_root_ignore(manifest.project_root, script_type)
    if updated == raw and path.is_file():
        from .._file_changes import before_file_change

        before_file_change(path)
        manifest.record_existing(".ignore", ownership="partial")
        return path

    from ...shared_infra import _write_shared_bytes

    mode = stat.S_IMODE(path.stat().st_mode) if path.exists() else 0o644
    if _read_root_ignore(path) != raw:
        raise ValueError(f"{path} changed while it was being configured; rerun.")
    _write_shared_bytes(manifest.project_root, path, updated, mode=mode)
    manifest.record_existing(".ignore", ownership="partial")
    return path


===== ARQUIVO: src/specify_cli/integrations/pi/__init__.py =====
"""Pi Coding Agent integration."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import MarkdownIntegration


class PiIntegration(MarkdownIntegration):
    key = "pi"
    config = {
        "name": "Pi Coding Agent",
        "folder": ".pi/",
        "commands_subdir": "prompts",
        "install_url": "https://www.npmjs.com/package/@earendil-works/pi-coding-agent",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".pi/prompts",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``pi`` execution.

        ``MarkdownIntegration``'s default requests ``--output-format json``,
        which Pi does not define: it rejects the unknown option and exits 1
        before the prompt runs. Pi selects JSONL events with ``--mode json``,
        the same flag the OMP integration already passes.
        """
        self.validate_runtime_config(integration_args, integration_options)
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--mode", "json"])
        return args


===== ARQUIVO: src/specify_cli/integrations/qodercli/__init__.py =====
"""Qoder CLI integration.

Qoder IDE 1.24+ dropped ``.qoder/commands/`` scanning in favour of the
skills layout: ``.qoder/skills/{skill-name}/SKILL.md`` with a ``name``
field in frontmatter.  Migrated to ``SkillsIntegration`` to match.
"""

from ..base import SkillsIntegration


class QodercliIntegration(SkillsIntegration):
    key = "qodercli"
    config = {
        "name": "Qoder CLI",
        "folder": ".qoder/",
        "commands_subdir": "skills",
        "install_url": "https://qoder.com/cli",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".qoder/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    legacy_flat_command_dir = ".qoder/commands"
    legacy_flat_command_extension = ".md"
    multi_install_safe = True


===== ARQUIVO: src/specify_cli/integrations/qwen/__init__.py =====
"""Qwen Code integration."""

from ..base import MarkdownIntegration


class QwenIntegration(MarkdownIntegration):
    key = "qwen"
    config = {
        "name": "Qwen Code",
        "folder": ".qwen/",
        "commands_subdir": "commands",
        "install_url": "https://github.com/QwenLM/qwen-code",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".qwen/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "PreToolUse",
        "post_tool_use": "PostToolUse",
        "session_end": "SessionEnd",
        "user_prompt_submit": "UserPromptSubmit",
        "stop": "Stop",
    }
    events_config_file = ".qwen/settings.json"
    events_format = "json-nested"
    # Qwen hooks are a JSON stdin/stdout protocol (Gemini-derived) (C13).
    events_context_envelope = {
        "*": "suppress",
        "session_start": "hookSpecificOutput",
        "user_prompt_submit": "hookSpecificOutput",
    }
    # Qwen Code's command hooks measure timeout in milliseconds (default
    # 60000), per the Qwen Code hooks documentation. Declaring the unit makes
    # the shared formatter convert the 60s default to 60000ms instead of
    # emitting timeout: 60 (60 ms), which would terminate the dispatcher
    # before it starts (U1).
    events_timeout_unit = "ms"


===== ARQUIVO: src/specify_cli/integrations/rovodev/__init__.py =====
"""RovoDev integration — Atlassian Rovo Dev via ``acli rovodev``.

Extends ``SkillsIntegration`` to generate skill files under
``.rovodev/skills/`` and additionally generates prompt wrappers
under ``.rovodev/prompts/`` and a ``prompts.yml`` manifest.
"""

from __future__ import annotations

import os
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

import yaml

from ..base import SkillsIntegration
from ..manifest import IntegrationManifest


class RovodevIntegration(SkillsIntegration):
    """Integration for Atlassian Rovo Dev.

    Uses the skills layout (``speckit-<name>/SKILL.md``) and adds
    prompt wrappers plus a ``prompts.yml`` manifest on top.
    Runtime execution dispatches through ``acli rovodev``.
    """

    key = "rovodev"
    config = {
        "name": "RovoDev ACLI",
        "folder": ".rovodev/",
        "commands_subdir": "skills",
        "install_url": "https://www.atlassian.com/software/rovo-dev",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".rovodev/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    # -- CLI dispatch ------------------------------------------------------

    def _resolve_executable(self) -> str:
        """Return the binary to invoke (``acli``).

        RovoDev is invoked as ``acli rovodev …`` — ``acli`` is the executable
        and ``rovodev`` is a subcommand. The base implementation falls back
        to ``self.key`` (``"rovodev"``), which is the wrong binary, so we
        override the fallback to ``"acli"`` while still honouring the
        standard ``SPECKIT_INTEGRATION_ROVODEV_EXECUTABLE`` env-var override.
        """
        env_name = (
            f"SPECKIT_INTEGRATION_{self.key.upper().replace('-', '_')}_EXECUTABLE"
        )
        override = os.environ.get(env_name, "").strip()
        return override if override else "acli"

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build non-interactive ACLI args for RovoDev.

        RovoDev supports a positional ``message`` for non-interactive runs.
        ``output_json`` maps to ``--output-schema`` so dispatch callers can
        request structured output.

        The integration currently does not apply ``model`` overrides because
        the expected config shape for ``--config-override`` is not yet wired
        in this adapter.

        Honours the standard env-var contract:
          - ``SPECKIT_INTEGRATION_ROVODEV_EXECUTABLE`` overrides ``acli``
          - ``SPECKIT_INTEGRATION_ROVODEV_EXTRA_ARGS`` injects extra CLI flags
        """
        _ = model
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "rovodev", "run", prompt]
        self._apply_extra_args_env_var(args)
        if output_json:
            args.extend([
                "--output-schema",
                '{"type": "object", "properties": {"result": {"type": "string"}}}',
            ])
        return args


    # -- Prompt wrapper + manifest generation ------------------------------

    @staticmethod
    def _render_prompt_wrapper(skill_name: str) -> str:
        return f"use skill {skill_name} $ARGUMENTS\n"

    def _generate_prompt_files(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        skill_paths: list[Path],
    ) -> tuple[list[Path], list[dict[str, str]]]:
        """Create thin prompt wrappers for each SKILL.md.

        Skill name is derived from the parent directory name
        (e.g. ``.rovodev/skills/speckit-plan/SKILL.md`` → ``speckit-plan``).

        Returns (created_files, prompt_entries) where prompt_entries are
        dicts suitable for inclusion in ``prompts.yml``.
        """
        prompts_dir = project_root / ".rovodev" / "prompts"
        from .._file_changes import make_directories

        make_directories(prompts_dir)

        created: list[Path] = []
        prompt_entries: list[dict[str, str]] = []

        for skill_path in skill_paths:
            if skill_path.name != "SKILL.md":
                continue

            skill_name = skill_path.parent.name
            if not skill_name:
                continue

            prompt_filename = f"{skill_name}.prompt.md"
            prompt_file = self.write_file_and_record(
                self._render_prompt_wrapper(skill_name),
                prompts_dir / prompt_filename,
                project_root,
                manifest,
            )
            created.append(prompt_file)

            prompt_entries.append({
                "name": skill_name,
                "description": f"Invoke {skill_name} skill",
                "content_file": f"prompts/{prompt_filename}",
            })

        return created, prompt_entries

    @staticmethod
    def _read_prompts_yml(path: Path) -> list[dict[str, Any]]:
        """Read prompt entries from an existing ``prompts.yml``.

        Returns an empty list if the file is missing, malformed, or
        contains no valid prompt entries.
        """
        if not path.exists():
            return []
        try:
            data = yaml.safe_load(path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError):
            return []
        if not isinstance(data, dict):
            return []
        prompts = data.get("prompts")
        if not isinstance(prompts, list):
            return []
        return [dict(item) for item in prompts if isinstance(item, dict)]

    @staticmethod
    def _merge_prompt_entries(
        existing: list[dict[str, Any]],
        generated: list[dict[str, Any]],
    ) -> list[dict[str, Any]]:
        """Merge *generated* entries into *existing*, preserving user additions.

        - Existing entries whose ``name`` matches a generated entry are
          replaced in-place (preserving the user's ordering).
        - Generated entries not already present are appended at the end.
        - User-added entries (no matching generated name) are kept as-is.
        """
        generated_by_name = {e["name"]: e for e in generated if e.get("name")}

        merged: list[dict[str, Any]] = []
        seen: set[str] = set()

        for entry in existing:
            name = entry.get("name", "")
            # ``prompts.yml`` is user-editable, and ``_read_prompts_yml`` only
            # filters at the entry level -- it never validates the entry's
            # ``name``. A YAML sequence or mapping there is unhashable, so this
            # dict-membership test raised a raw ``TypeError`` out of ``setup()``
            # and aborted every ``specify init`` / ``integration install`` for
            # rovodev on that project, leaving prompts.yml unwritten. A
            # non-string name can never match a generated entry, so treat it
            # like any other unmatched entry and preserve it verbatim.
            if not isinstance(name, str):
                merged.append(entry)
                continue
            if name in generated_by_name:
                merged.append(generated_by_name[name])
                seen.add(name)
            else:
                merged.append(entry)

        for entry in generated:
            if entry.get("name", "") not in seen:
                merged.append(entry)

        return merged

    def _merge_prompts_manifest(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        prompt_entries: list[dict[str, str]],
    ) -> Path | None:
        """Write ``prompts.yml``, merging with any existing user entries."""
        if not prompt_entries:
            return None

        prompts_yml = project_root / ".rovodev" / "prompts.yml"
        existing = self._read_prompts_yml(prompts_yml)
        merged = self._merge_prompt_entries(existing, prompt_entries)

        content = yaml.safe_dump(
            {"prompts": merged},
            default_flow_style=False,
            sort_keys=False,
            allow_unicode=True,
            width=10_000,
        )
        return self.write_file_and_record(
            content, prompts_yml, project_root, manifest,
        )

    # -- setup() -----------------------------------------------------------

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install RovoDev skills, then generate prompt wrappers and manifest.

        1. ``SkillsIntegration.setup()`` generates the skill files.
        2. Generates prompt wrappers and ``prompts.yml`` for each skill
           created in step 1.
        """
        created = super().setup(project_root, manifest, parsed_options, **opts)

        # Generate prompt wrappers + merge prompts.yml
        prompt_files, prompt_entries = self._generate_prompt_files(
            project_root, manifest, created
        )
        created.extend(prompt_files)

        manifest_file = self._merge_prompts_manifest(
            project_root, manifest, prompt_entries
        )
        if manifest_file:
            created.append(manifest_file)

        return created


===== ARQUIVO: src/specify_cli/integrations/shai/__init__.py =====
"""SHAI CLI integration."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import MarkdownIntegration


class ShaiIntegration(MarkdownIntegration):
    key = "shai"
    config = {
        "name": "SHAI",
        "folder": ".shai/",
        "commands_subdir": "commands",
        "install_url": "https://github.com/ovh/shai",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".shai/commands",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": ".md",
    }
    multi_install_safe = True

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        # SHAI takes headless prompt text from positional arguments, stdin or
        # `shai agent <name> <prompt>`, but every route goes to its auto-fix
        # agent (`handle_fix` in shai-cli/src/main.rs of ovh/shai), and
        # `.shai/commands` is never loaded, so no route runs an installed
        # Spec Kit command. Positional arguments collect `-p` and `--model`
        # too (`trailing_var_arg`/`allow_hyphen_values`), so the inherited
        # `shai -p <prompt>` handed that literal text to the auto-fix agent,
        # which exits 0, and workflow steps reported success without running
        # the command (#2416). Opt out of CLI dispatch and let those steps
        # fail instead.
        self.validate_runtime_config(integration_args, integration_options)
        return None


===== ARQUIVO: src/specify_cli/integrations/tabnine/__init__.py =====
"""Tabnine CLI integration."""

from ..base import TomlIntegration


class TabnineIntegration(TomlIntegration):
    key = "tabnine"
    config = {
        "name": "Tabnine CLI",
        "folder": ".tabnine/agent/",
        "commands_subdir": "commands",
        "install_url": "https://docs.tabnine.com/main/getting-started/tabnine-cli",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".tabnine/agent/commands",
        "format": "toml",
        "args": "{{args}}",
        "extension": ".toml",
    }
    multi_install_safe = True

    CANONICAL_TO_NATIVE = {
        "session_start": "SessionStart",
        "pre_tool_use": "BeforeTool",
        "post_tool_use": "AfterTool",
        "session_end": "SessionEnd",
        # Tabnine's Gemini-compatible schema also provides BeforeAgent and
        # AfterAgent (S7); mapping them so user_prompt_submit and stop
        # extension handlers fire instead of being skipped.
        "user_prompt_submit": "BeforeAgent",
        "stop": "AfterAgent",
    }
    events_config_file = ".tabnine/agent/settings.json"
    events_format = "json-nested"
    # Tabnine is Gemini-hooks-compatible (JSON-only stdout) (C13).
    events_context_envelope = {
        "*": "suppress",
        "session_start": "hookSpecificOutput",
        "user_prompt_submit": "hookSpecificOutput",
    }
    # Tabnine mirrors Gemini's hook schema (BeforeTool/AfterTool) and, like
    # Gemini, measures hook timeouts in milliseconds. Declaring the unit makes
    # the shared formatter convert the 60s default to 60000ms instead of
    # emitting timeout: 60 (60 ms), which would terminate the dispatcher
    # before it starts (R5).
    events_timeout_unit = "ms"


===== ARQUIVO: src/specify_cli/integrations/trae/__init__.py =====
"""Trae IDE integration. — skills-based agent.

Trae IDE uses ``.trae/skills/speckit-<name>/SKILL.md`` layout.
In the Specify CLI Trae integration, explicit command support was deprecated
since v0.5.1; ``--skills`` defaults to ``True``.
"""

from __future__ import annotations
from ..base import IntegrationOption, SkillsIntegration


class TraeIntegration(SkillsIntegration):
    """Integration for Trae IDE."""

    key = "trae"
    config = {
        "name": "Trae",
        "folder": ".trae/",
        "commands_subdir": "skills",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".trae/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for trae since v0.5.1)",
            ),
        ]


===== ARQUIVO: src/specify_cli/integrations/vibe/__init__.py =====
"""
Mistral Vibe CLI integration — skills-based agent.

Vibe uses ``.vibe/skills/speckit-<name>/SKILL.md`` layout (enforced since v2.0.0).
"""

from __future__ import annotations

import logging
import os
import re
import tomllib
from collections.abc import Callable, Iterator, Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import IntegrationOption, SkillsIntegration
from .._file_changes import unlink as _unlink_file, write_bytes as _write_bytes
from ..manifest import IntegrationManifest
from ..._toml_string import escape_toml_basic
from ..._utils import dump_frontmatter

# Per-command frontmatter overrides for skills that should run in a forked
# subagent context.
#
# This is intentionally empty. ``analyze`` was previously forked (added in
# #2511) on the assumption that its heavy reads collapse to a short summary,
# but in practice ``/speckit-analyze`` returns a 300-500 line report that is
# injected back into the main conversation. In long sessions each subsequent
# fork inherits that growing context, compounding overhead until the chat
# freezes (#3185). Until a command genuinely returns a compact result, no
# command opts into ``context: fork``. The injection mechanism below stays in
# place so a future command can be added here when that holds true.
FORK_CONTEXT_COMMANDS: dict[str, dict[str, str]] = {}

# Keep the native Vibe timeout slightly longer than the dispatcher's inner
# timeout so Vibe does not terminate the dispatcher before it can reap its
# child process.
VIBE_EVENT_TIMEOUT_BUFFER = 5

logger = logging.getLogger(__name__)


def _toml_physical_lines(source: str) -> Iterator[str]:
    """Yield TOML physical lines, preserving their original terminators.

    TOML recognizes LF and CRLF only.  In particular, Python's ``splitlines``
    would incorrectly treat bare CR and Unicode line-separator characters as
    physical line boundaries.
    """
    start = 0
    while (newline := source.find("\n", start)) >= 0:
        yield source[start:newline + 1]
        start = newline + 1
    if start < len(source):
        yield source[start:]


class VibeIntegration(SkillsIntegration):
    """Integration for Mistral Vibe skills."""

    key = "vibe"
    config = {
        "name": "Mistral Vibe",
        "folder": ".vibe/",
        "commands_subdir": "skills",
        "install_url": "https://github.com/mistralai/mistral-vibe",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".vibe/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    # Vibe's hooks schema supports exactly three hook types (HookConfig
    # rejects anything else): pre_tool, post_tool, post_agent. Unsupported
    # canonical events (session_start/session_end/user_prompt_submit) are
    # intentionally absent so install_integration_events skips them with a
    # warning instead of writing entries Vibe would refuse to load.
    CANONICAL_TO_NATIVE = {
        "pre_tool_use": "pre_tool",
        "post_tool_use": "post_tool",
        "stop": "post_agent",
    }
    events_config_file = ".vibe/hooks.toml"
    events_format = "toml-vibe"
    # Vibe parses any non-empty hook stdout as a JSON HookStructuredResponse;
    # plain text is reported as a hook failure and its output dropped. The
    # dispatcher therefore wraps handler stdout as {"decision": "allow",
    # "hook_specific_output": {"additional_context": ...}} for every event:
    # post_tool injects additional_context, pre_tool/post_agent ignore it but
    # still parse cleanly.
    events_context_envelope = {"*": "hook_specific_output"}

    # Set by ``setup()`` from ``--no-model-invocation``; applies to core
    # command skills only, since mandatory extension hooks rely on the model
    # invoking the hook skill. Integrations are process-wide singletons, so
    # preset overrides re-registered later in the same run see the same value.
    # Commands that rewrite skills without calling ``setup()`` (e.g.
    # ``preset add``, ``integration use``) get the default.
    _disable_model_invocation: bool = False

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        opts = super().options()
        opts.append(
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills",
            ),
        )
        opts.append(
            IntegrationOption(
                "--no-model-invocation",
                is_flag=True,
                default=False,
                help=(
                    "Install core command skills as user-invocable only "
                    "(disable-model-invocation: true)"
                ),
            )
        )
        return opts

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``vibe`` execution.

        ``SkillsIntegration``'s default appends ``--model`` and
        ``--output-format``, neither of which exists in the Vibe CLI, so a
        dispatched step exits 2 at argument parsing whenever either flag ends
        up appended (a configured ``model``, or ``output_json=True``). Vibe's
        structured output is ``--output json``. ``model`` is deliberately
        dropped: Vibe has no per-invocation model flag and selects its model
        out of band via ``active_model`` in its config (or ``VIBE_ACTIVE_MODEL``).
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if output_json:
            args.extend(["--output", "json"])
        return args

    def _render_skill(self, template_name: str, frontmatter: dict[str, Any], body: str) -> str:
        """Render a processed command template as a Vibe skill."""
        skill_name = f"speckit-{template_name.replace('.', '-')}"
        description = frontmatter.get(
            "description",
            f"Spec-kit workflow command: {template_name}",
        )
        skill_frontmatter = self._build_skill_fm(
            skill_name, description, f"templates/commands/{template_name}.md"
        )
        frontmatter_text = dump_frontmatter(skill_frontmatter)
        return f"---\n{frontmatter_text}\n---\n\n{body.strip()}\n"

    def _build_skill_fm(self, name: str, description: str, source: str) -> dict:
        from specify_cli import get_speckit_version
        from specify_cli.agents import CommandRegistrar
        return CommandRegistrar.build_skill_frontmatter(
            self.key, name, description, source, version=get_speckit_version()
        )

    @staticmethod
    def _inject_frontmatter_flag(content: str, key: str, value: str = "true") -> str:
        """Insert ``key: value`` before the closing ``---`` if not already present."""
        lines = content.splitlines(keepends=True)

        # Pre-scan: bail out if already present in frontmatter
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith(f"{key}:"):
                return content

        # Inject before the closing --- of frontmatter. Preserve the
        # existing EOL style, but default to "\n" (rather than "") when the
        # closing delimiter is the last line of the file with no trailing
        # newline -- otherwise the injected text glues onto the "---"
        # (e.g. "user-invocable: true---"), destroying the delimiter so a
        # later call's pre-scan/injection never finds a second "---" and
        # silently drops that key entirely.
        out: list[str] = []
        dash_count = 0
        injected = False
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2 and not injected:
                    if line.endswith("\r\n"):
                        eol = "\r\n"
                    elif line.endswith("\n"):
                        eol = "\n"
                    else:
                        eol = "\n"
                    out.append(f"{key}: {value}{eol}")
                    injected = True
            out.append(line)
        return "".join(out)

    @staticmethod
    def _skill_stem_from_content(content: str) -> str | None:
        """Derive the command stem (e.g. ``analyze``) from a skill's frontmatter.

        Reads the ``name:`` field of the first frontmatter block and strips
        the ``speckit-`` prefix. Returns ``None`` when no name is present.
        """
        name = VibeIntegration._skill_name_from_content(content)
        if name and name.startswith("speckit-"):
            return name[len("speckit-"):]
        return name

    @staticmethod
    def _skill_name_from_content(content: str) -> str | None:
        """Return the ``name:`` field of a skill's first frontmatter block."""
        dash_count = 0
        for line in content.splitlines():
            stripped = line.rstrip("\r\n")
            if stripped == "---":
                dash_count += 1
                if dash_count == 2:
                    break
                continue
            if dash_count == 1 and stripped.startswith("name:"):
                name = stripped[len("name:"):].strip().strip('"').strip("'")
                return name or None
        return None

    @classmethod
    def _is_core_command_skill(cls, content: str) -> bool:
        from specify_cli.extensions import CORE_COMMAND_NAMES  # lazy: avoids circular import

        name = cls._skill_name_from_content(content)
        return bool(name) and name.startswith("speckit-") and (
            name.removeprefix("speckit-") in CORE_COMMAND_NAMES
        )

    def post_process_skill_content(self, content: str) -> str:
        """Inject Vibe-specific frontmatter flags.

        Applied by every skill-generation path (setup, presets, extensions),
        so Vibe-specific frontmatter stays consistent however the SKILL.md
        was produced.

        ``disable-model-invocation`` is ``true`` for core command skills when
        the last ``setup()`` in this process was given
        ``--no-model-invocation``, else ``false``.
        """
        updated = super().post_process_skill_content(content)
        updated = self._inject_frontmatter_flag(updated, "user-invocable")
        disable = self._disable_model_invocation and self._is_core_command_skill(updated)
        updated = self._inject_frontmatter_flag(
            updated, "disable-model-invocation", "true" if disable else "false"
        )

        stem = self._skill_stem_from_content(updated)
        if stem:
            fork_config = FORK_CONTEXT_COMMANDS.get(stem)
            if fork_config:
                for key, value in fork_config.items():
                    updated = self._inject_frontmatter_flag(updated, key, value)
        return updated

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install Vibe skills then inject Vibe-specific flags"""
        import click

        click.secho(
            "Warning: The .vibe/skills layout requires Mistral Vibe v2.0.0 or newer. "
            "Please ensure your installation is up to date.",
            fg="yellow",
            err=True,
        )

        self._disable_model_invocation = (
            (parsed_options or {}).get("no_model_invocation") is True
        )
        try:
            return super().setup(
                project_root, manifest, parsed_options=parsed_options, **opts
            )
        except BaseException:
            self._disable_model_invocation = False
            raise

    @staticmethod
    def _hook_target_os() -> str:
        """Return the shell Vibe uses for hook commands on this host."""
        return "cmd" if os.name == "nt" else "host"

    @staticmethod
    def _toml_quote(value: str) -> str:
        """Render a TOML basic string without exposing Vibe syntax to events."""
        return escape_toml_basic(value)

    @staticmethod
    def _parse_toml_header(code: str) -> tuple[bool, tuple[str | None, ...] | None]:
        """Return a TOML header's kind and key path, or ``None`` if it is not one.

        This deliberately recognizes only header syntax, not full TOML.  Its
        caller has already excluded comments and unterminated strings.  A
        ``None`` key component represents a quoted basic key with an escape:
        it is still a real header, but cannot be the literal ``hooks`` key we
        manage without decoding TOML escapes.
        """
        text = code.strip(" \t")
        is_array = text.startswith("[[")
        if is_array:
            if not text.endswith("]]") or len(text) < 5:
                return False, None
            body = text[2:-2]
        else:
            if not text.startswith("[") or not text.endswith("]") or len(text) < 3:
                return False, None
            body = text[1:-1]

        parts: list[str | None] = []
        index = 0
        length = len(body)
        while True:
            while index < length and body[index] in " \t":
                index += 1
            if index == length:
                return False, None

            if body[index] in "\"'":
                quote = body[index]
                index += 1
                start = index
                escaped = False
                while index < length:
                    char = body[index]
                    if quote == "\"" and escaped:
                        escaped = False
                    elif quote == "\"" and char == "\\":
                        escaped = True
                    elif char == quote:
                        raw_part = body[start:index]
                        parts.append(raw_part if "\\\\" not in raw_part else None)
                        index += 1
                        break
                    index += 1
                else:
                    return False, None
            else:
                start = index
                while index < length and (body[index].isalnum() or body[index] in "_-"):
                    # TOML bare keys are ASCII-only; non-ASCII alphanumerics
                    # make this header ambiguous, so fail closed.
                    if not body[index].isascii():
                        return False, None
                    index += 1
                if start == index:
                    return False, None
                parts.append(body[start:index])

            while index < length and body[index] in " \t":
                index += 1
            if index == length:
                return is_array, tuple(parts)
            if body[index] != ".":
                return False, None
            index += 1

    @staticmethod
    def _managed_hook_spans(source: str) -> list[tuple[int, int]] | None:
        """Find Specify-owned hook blocks in valid TOML without interpreting values.

        The scanner only needs TOML's lexical boundaries: comments, ordinary
        strings, multiline strings, multiline arrays, and standalone table
        headers. A parser validity gate and the scanner both return ``None``
        for malformed or ambiguous input so callers can leave the source
        byte-for-byte untouched.

        A block ends after its last line of TOML and the blank lines right
        after it. A standalone comment that follows stays with the content
        after it, such as the user hook it introduces (#5079).
        """
        try:
            tomllib.loads(source)
        except tomllib.TOMLDecodeError:
            return None

        spans: list[tuple[int, int]] = []
        current_start: int | None = None
        current_end = 0
        current_after_comment = False
        current_is_hooks = False
        current_has_marker = False
        multiline: str | None = None
        array_depth = 0
        offset = 0

        for line in _toml_physical_lines(source):
            content = line.rstrip("\r\n")
            index = 0
            code_end = len(content)
            line_starts_in_multiline_string = multiline is not None
            line_has_multiline_string = line_starts_in_multiline_string
            line_starts_in_array = array_depth > 0
            structural = list(content)
            while index < len(content):
                char = content[index]
                if multiline is not None:
                    if multiline == '"""' and char == "\\":
                        # A basic multiline string may escape its next
                        # character (including a newline continuation).
                        structural[index:min(index + 2, len(content))] = " " * min(
                            2, len(content) - index
                        )
                        index += 2
                        continue
                    if content.startswith(multiline, index):
                        run_end = index
                        while run_end < len(content) and content[run_end] == multiline[0]:
                            run_end += 1
                        if run_end - index > 5:
                            return None
                        if run_end - index >= 3:
                            structural[index:run_end] = " " * (run_end - index)
                            multiline = None
                            index = run_end
                            continue
                    structural[index] = " "
                    index += 1
                    continue

                if char == "#":
                    code_end = index
                    break
                if content.startswith('"""', index) or content.startswith("'''", index):
                    multiline = content[index:index + 3]
                    line_has_multiline_string = True
                    structural[index:index + 3] = "   "
                    index += 3
                    continue
                if char in "\"'":
                    quote = char
                    start = index
                    index += 1
                    while index < len(content):
                        if quote == "\"" and content[index] == "\\":
                            if index + 1 == len(content):
                                return None
                            index += 2
                            continue
                        if content[index] == quote:
                            index += 1
                            structural[start:index] = " " * (index - start)
                            break
                        index += 1
                    else:
                        return None
                    continue
                index += 1

            if multiline is not None and not line.endswith(("\n", "\r")):
                return None

            # A multiline string can contain arbitrary text that resembles a
            # header or marker. A header/assignment cannot validly share its
            # physical line, so ignore that line for ownership purposes.
            code = "" if line_has_multiline_string else content[:code_end]
            is_array, header_path = (
                VibeIntegration._parse_toml_header(code)
                if not line_starts_in_array and not line_has_multiline_string
                else (False, None)
            )
            if header_path is not None:
                if current_start is not None and current_has_marker:
                    spans.append((current_start, current_end))
                current_start = offset
                current_is_hooks = is_array and header_path == ("hooks",)
                current_has_marker = False
            elif (
                not line_starts_in_array
                and not line_starts_in_multiline_string
                and content.lstrip(" \t").startswith("[")
            ):
                # A line that starts like a header but cannot be classified is
                # ambiguous (for example, a malformed header); never remove
                # content from such a file.  Inspect the original line here:
                # triple-quoted tokens are illegal in a header, but would
                # otherwise blank ``code`` before this guard sees it.
                return None
            elif current_is_hooks and re.fullmatch(
                r"[ \t]*speckit_marker[ \t]*=[ \t]*true[ \t]*", code
            ):
                current_has_marker = True

            if header_path is None:
                for char in structural[:code_end]:
                    if char == "[":
                        array_depth += 1
                    elif char == "]":
                        array_depth -= 1
                        if array_depth < 0:
                            return None

            # Lines inside a multiline string or array are part of the value,
            # even when they look like comments.
            if line_starts_in_array or line_has_multiline_string or code.strip(" \t"):
                current_end = offset + len(line)
                current_after_comment = False
            elif content.strip(" \t"):
                current_after_comment = True
            elif not current_after_comment:
                current_end = offset + len(line)

            offset += len(line)

        if multiline is not None or array_depth:
            return None
        if current_start is not None and current_has_marker:
            spans.append((current_start, current_end))
        return spans

    @classmethod
    def _without_managed_hooks(cls, source: str) -> str | None:
        """Remove managed spans, preserving every other source slice verbatim."""
        spans = cls._managed_hook_spans(source)
        if spans is None:
            return None
        if not spans:
            return source
        slices: list[str] = []
        previous_end = 0
        for start, end in spans:
            slices.append(source[previous_end:start])
            previous_end = end
        slices.append(source[previous_end:])
        return "".join(slices)

    def merge_vibe_event_hooks(
        self,
        project_root: Path,
        events: dict[str, list[dict[str, Any]]],
        *,
        build_dispatcher_command: Callable[[str, str, str, Any], str],
        native_timeout: Callable[[Any], int],
        ensure_safe_destination: Callable[[Path], None],
    ) -> bool:
        """Render and merge managed Vibe hooks without disturbing user content.

        This intentionally lives on Vibe rather than in shared events: Vibe's
        flat TOML schema, supported fields, unique-name rule, native shell
        quoting, and ownership-marker cleanup are all Vibe-specific.
        """
        lines: list[str] = []
        used_names: set[str] = set()
        for event, handlers in events.items():
            native = self.CANONICAL_TO_NATIVE[event]
            for config in handlers:
                command = config.get("command", "")
                dispatcher_command = build_dispatcher_command(
                    command,
                    event,
                    self._hook_target_os(),
                    config.get("timeout", 60),
                )
                command_stem = command.split(".")[-1] if command else "unknown"
                command_stem = re.sub(r"[^A-Za-z0-9_-]+", "-", command_stem) or "unknown"
                base_name = f"speckit-{native}-{command_stem}"
                hook_name = base_name
                suffix = 2
                while hook_name in used_names:
                    hook_name = f"{base_name}-{suffix}"
                    suffix += 1
                used_names.add(hook_name)

                lines.extend(
                    [
                        "[[hooks]]",
                        f"name = {self._toml_quote(hook_name)}",
                        f"type = {self._toml_quote(native)}",
                    ]
                )
                matcher = config.get("matcher", "*")
                if matcher and matcher != "*" and native in ("pre_tool", "post_tool"):
                    lines.append(f"match = {self._toml_quote('re:' + matcher)}")
                lines.extend(
                    [
                        f"command = {self._toml_quote(dispatcher_command)}",
                        f"timeout = {native_timeout(config.get('timeout', 60) + VIBE_EVENT_TIMEOUT_BUFFER)}",
                        "speckit_marker = true",
                        "",
                    ]
                )
        return self._merge_managed_hooks(
            project_root / self.events_config_file,
            "\n".join(lines),
            ensure_safe_destination=ensure_safe_destination,
        )

    def remove_vibe_event_hooks(
        self,
        project_root: Path,
        *,
        ensure_safe_destination: Callable[[Path], None],
    ) -> bool:
        """Remove only Specify-owned Vibe hooks and delete an owned-only file."""
        path = project_root / self.events_config_file
        if not path.exists():
            return False
        ensure_safe_destination(path)
        try:
            with path.open(encoding="utf-8", newline="") as file:
                existing = file.read()
        except (OSError, UnicodeDecodeError) as exc:
            logger.warning(
                "Could not read %s (it may be unreadable or not UTF-8); "
                "skipping event-config cleanup to preserve user content.",
                path,
            )
            logger.debug("Read error detail: %s", exc)
            return False

        cleaned = self._without_managed_hooks(existing)
        if cleaned is None:
            return False
        if cleaned == existing:
            return False
        non_comment_content = "\n".join(
            line
            for line in cleaned.splitlines()
            if line.strip() and not line.strip().startswith("#")
        )
        if not non_comment_content:
            _unlink_file(path, missing_ok=True)
            return True
        _write_bytes(path, cleaned.encode("utf-8"))
        return False

    def _merge_managed_hooks(
        self,
        path: Path,
        fragment: str,
        *,
        ensure_safe_destination: Callable[[Path], None],
    ) -> bool:
        """Replace managed entries while retaining unowned content.

        Active merges normalize trailing separators before appending generated
        hooks, so they do not promise byte-for-byte preservation.
        """
        ensure_safe_destination(path)
        existing = ""
        if path.exists():
            try:
                with path.open(encoding="utf-8", newline="") as file:
                    existing = file.read()
            except (OSError, UnicodeDecodeError) as exc:
                logger.warning(
                    "Could not read %s (it may be unreadable or not UTF-8); "
                    "skipping event-config merge to preserve user content.",
                    path,
                )
                logger.debug("Read error detail: %s", exc)
                return False
        cleaned = self._without_managed_hooks(existing)
        if cleaned is None:
            return False
        path.parent.mkdir(parents=True, exist_ok=True)
        _write_bytes(path, (cleaned.rstrip() + "\n\n" + fragment + "\n").encode("utf-8"))
        return True


===== ARQUIVO: src/specify_cli/integrations/zcode/__init__.py =====
"""ZCode integration — skills-based agent (Z.AI).

ZCode uses the ``.zcode/skills/speckit-<name>/SKILL.md`` layout, matching
the Claude Code skill format. Skills are invoked in chat with
``$speckit-<name>``. Z.AI recommends skills (over simple ``/`` commands)
for template- and script-driven workflows such as spec-kit.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from ..base import IntegrationOption, SkillsIntegration


class ZcodeIntegration(SkillsIntegration):
    """Integration for ZCode CLI (Z.AI)."""

    key = "zcode"
    config = {
        "name": "ZCode",
        "folder": ".zcode/",
        "commands_subdir": "skills",
        "install_url": "https://zcode.z.ai/",
        "requires_cli": True,
    }
    registrar_config = {
        "dir": ".zcode/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return [
            IntegrationOption(
                "--skills",
                is_flag=True,
                default=True,
                help="Install as agent skills (default for ZCode)",
            ),
        ]

    def build_exec_args(
        self,
        prompt: str,
        *,
        model: str | None = None,
        output_json: bool = True,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> list[str] | None:
        """Build CLI arguments for non-interactive ``zcode`` execution.

        ``SkillsIntegration``'s default appends ``--model``, which the ZCode
        CLI does not define. Its argument parser is strict, so a dispatched
        step exits 1 with ``Unknown option '--model'`` whenever a ``model``
        is configured. ``model`` is deliberately dropped: ZCode has no
        per-invocation model flag and switches models in-session with
        ``/model``. ``-p`` and ``--output-format json`` are both valid.
        """
        self.validate_runtime_config(integration_args, integration_options)
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if output_json:
            args.extend(["--output-format", "json"])
        return args


===== ARQUIVO: src/specify_cli/integrations/zed/__init__.py =====
"""Zed editor integration — skills-based agent.

Zed uses the ``.agents/skills/speckit-<name>/SKILL.md`` layout so Spec Kit
commands are exposed as project-local skills that can be invoked from Zed's
slash-command menu.
"""

from __future__ import annotations

from ..base import IntegrationOption, SkillsIntegration


class ZedIntegration(SkillsIntegration):
    """Integration for Zed editor skills."""

    key = "zed"
    config = {
        "name": "Zed",
        "folder": ".agents/",
        "commands_subdir": "skills",
        "install_url": None,
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".agents/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        return []


===== ARQUIVO: src/specify_cli/agents.py =====
"""
Agent Command Registrar for Spec Kit

Shared infrastructure for registering commands with AI agents.
Used by both the extension system and the preset system to write
command files into agent-specific directories in the correct format.
"""

import hashlib
import os
import re
from copy import deepcopy
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional

import yaml

from ._init_options import is_ai_skills_enabled, load_init_options
from ._invocation_style import get_invocation_prefix
from ._toml_string import escape_toml_basic as _escape_toml_basic
from ._toml_string import has_illegal_toml_control as _has_illegal_toml_control
from ._utils import relative_extension_path_violation
from .integrations._registration import project_registration


def _build_agent_configs() -> dict[str, Any]:
    """Derive CommandRegistrar.AGENT_CONFIGS from INTEGRATION_REGISTRY."""
    from specify_cli.integrations import INTEGRATION_REGISTRY
    from specify_cli.integrations.base import resolve_registrar_config

    configs: dict[str, dict[str, Any]] = {}
    for key, integration in INTEGRATION_REGISTRY.items():
        if key == "generic":
            continue
        if integration.registrar_config:
            configs[key] = resolve_registrar_config(integration)
    return configs


class CommandRegistrar:
    """Handles registration of commands with AI agents.

    Supports writing command files in Markdown or TOML format to the
    appropriate agent directory, with correct argument placeholders
    and companion files (e.g. Copilot .prompt.md).
    """

    # Derived from INTEGRATION_REGISTRY — single source of truth.
    # Populated lazily via _ensure_configs() on first use.
    AGENT_CONFIGS: dict[str, dict[str, Any]] = {}
    _configs_loaded: bool = False

    def __init__(self, project_root: Path | None = None, *, include_generic: bool = True) -> None:
        from .integrations.installer import registry_synchronized

        @registry_synchronized
        def snapshot_configs():
            if project_root is not None:
                from .integrations import load_installed_integrations

                load_installed_integrations(project_root)
            self._ensure_configs()
            self.AGENT_CONFIGS = dict(self.AGENT_CONFIGS)

        snapshot_configs()
        if project_root is not None and include_generic:
            from .integrations.generic import registration_directory

            from ._init_options import load_init_options

            opts = load_init_options(project_root)
            if isinstance(opts, dict) and opts.get("ai") == "generic":
                self.AGENT_CONFIGS["generic"] = {
                    "dir": str(registration_directory(project_root)),
                    "format": "markdown",
                    "args": "$ARGUMENTS",
                    "extension": ".md",
                    "invoke_separator": ".",
                }

    def __init_subclass__(cls, **kwargs: Any) -> None:
        super().__init_subclass__(**kwargs)
        cls._ensure_configs()

    @classmethod
    def _ensure_configs(cls) -> None:
        if not cls._configs_loaded:
            try:
                cls.AGENT_CONFIGS.clear()
                cls.AGENT_CONFIGS.update(_build_agent_configs())
                cls._configs_loaded = True
            except ImportError:
                pass  # Circular import during module init; retry on next access

    @staticmethod
    def parse_frontmatter(content: str) -> tuple[dict, str]:
        """Parse YAML frontmatter from Markdown content.

        Args:
            content: Markdown content with YAML frontmatter

        Returns:
            Tuple of (frontmatter_dict, body_content)
        """
        # A UTF-8 BOM before the opening delimiter is an encoding marker, not
        # content. Inputs without frontmatter are still returned unchanged.
        text = content.removeprefix("\ufeff")
        if not text.startswith("---"):
            return {}, content

        # The closing delimiter is a line that is exactly ``---`` (a YAML
        # document separator), not any ``---`` substring. Scanning with
        # ``content.find("---", 3)`` stops at the first ``---`` *anywhere* —
        # including one embedded in a frontmatter value (e.g. a description like
        # "Separate sections with ---") or inside an indented literal block —
        # which truncates the frontmatter and spills the remainder into the
        # body. Match on line boundaries instead, mirroring the line-anchored
        # scan in ``VibeIntegration._inject_frontmatter_flag``.
        lines = text.splitlines(keepends=True)
        end_line = next(
            (i for i in range(1, len(lines)) if lines[i].rstrip() == "---"),
            None,
        )
        if end_line is None:
            return {}, content

        frontmatter_str = "".join(lines[1:end_line]).strip()
        body = "".join(lines[end_line + 1 :]).strip()

        try:
            frontmatter = yaml.safe_load(frontmatter_str) or {}
        except yaml.YAMLError:
            frontmatter = {}

        if not isinstance(frontmatter, dict):
            frontmatter = {}

        return frontmatter, body

    @staticmethod
    def render_frontmatter(fm: dict) -> str:
        """Render frontmatter dictionary as YAML.

        Args:
            fm: Frontmatter dictionary

        Returns:
            YAML-formatted frontmatter with delimiters
        """
        if not fm:
            return ""

        yaml_str = yaml.dump(
            fm,
            default_flow_style=False,
            sort_keys=False,
            allow_unicode=True,
            width=float("inf"),
        )
        return f"---\n{yaml_str}---\n"

    def _adjust_script_paths(
        self, frontmatter: dict, extension_id: Optional[str] = None
    ) -> dict:
        """Normalize script paths in frontmatter to generated project locations.

        Rewrites known repo-relative and top-level script paths under the
        ``scripts`` key (for example ``../../scripts/``,
        ``../../templates/``, ``../../memory/``, ``scripts/``, ``templates/``, and
        ``memory/``) to the ``.specify/...`` paths used in generated projects.

        Args:
            frontmatter: Frontmatter dictionary
            extension_id: Extension id when rendering extension-owned commands.

        Returns:
            Modified frontmatter with normalized project paths
        """
        frontmatter = deepcopy(frontmatter)

        scripts = frontmatter.get("scripts")
        if isinstance(scripts, dict):
            for key, script_path in scripts.items():
                if isinstance(script_path, str):
                    scripts[key] = self.rewrite_project_relative_paths(
                        script_path, extension_id=extension_id
                    )
        return frontmatter

    @staticmethod
    def rewrite_project_relative_paths(
        text: str, extension_id: Optional[str] = None
    ) -> str:
        """Rewrite repo-relative paths to their generated project locations."""
        if not isinstance(text, str) or not text:
            return text

        scripts_replacement = (
            f".specify/extensions/{extension_id}/scripts/"
            if extension_id
            else ".specify/scripts/"
        )

        # Two or more ``../`` segments are the repo-root signal used by
        # command templates (``../../scripts/...``) and are matched without
        # the delimiter allowlist. A single ``../`` stays untouched: from a
        # nested command file it means one directory up, which is not the
        # repository root and must not be routed to ``.specify/scripts/``.
        # A lookbehind only rejects identifier/dot glue (``not../scripts/``,
        # ``..../scripts/``). Bare ``scripts/`` / ``memory/`` / ``templates/``
        # still require a recognized boundary so tokens such as
        # ``myscripts/`` are not rewritten.
        pattern = re.compile(
            r"""(?:(?<![.\w])(?P<parent>(?:\.\./){2,})|(?P<boundary>^|[\s`"'(\[{<=])(?P<rel>\.specify/|(?:\.?/))?)(?P<target>scripts|memory|templates)/"""
        )

        def _replace(m: re.Match) -> str:
            target = m.group("target")

            if m.group("parent"):
                # Two or more ../ segments always map to root .specify/<target>/,
                # including when extension_id would otherwise make scripts/ local.
                return f".specify/{target}/"

            prefix = m.group("boundary")
            rel = m.group("rel")

            if rel == ".specify/":
                # Already normalized to project structure
                return m.group(0)

            # Top-level or ./ path
            if target == "scripts":
                return f"{prefix}{scripts_replacement}"
            return f"{prefix}.specify/{target}/"

        return pattern.sub(_replace, text)

    @staticmethod
    def rewrite_extension_paths(
        text: str, extension_id: str, extension_dir: Path
    ) -> str:
        """Rewrite extension-relative paths to their installed locations.

        Extension command bodies reference bundled files relative to the
        extension root (e.g. ``agents/control/commander.md``). After install
        those files live under ``.specify/extensions/<id>/``, so bare
        references would resolve against the workspace root and never be
        found (#2101).

        Only directories that actually exist inside *extension_dir* are
        rewritten, keeping the behaviour conservative and avoiding false
        positives on prose. ``commands`` (slash-command sources), ``specs``
        (user project artifacts) and dot-directories are never rewritten.
        """
        if not isinstance(text, str) or not text:
            return text

        skip = {"commands", ".git", "specs"}
        try:
            subdirs = [
                entry.name
                for entry in extension_dir.iterdir()
                if entry.is_dir()
                and entry.name not in skip
                and not entry.name.startswith(".")
            ]
        except OSError:
            return text

        for subdir in subdirs:
            # Only rewrite relative references (subdir/... or ./subdir/...);
            # absolute paths like /subdir/... keep their meaning. Use a
            # callable replacement: subdir/extension_id come from the
            # filesystem and could contain backslashes or "\1"-like
            # sequences, which would corrupt a string replacement template.
            replacement = f".specify/extensions/{extension_id}/{subdir}/"
            text = re.sub(
                r'(^|[\s`"\'(])(?:\./)?' + re.escape(subdir) + "/",
                lambda m: m.group(1) + replacement,
                text,
            )
        return text

    def render_markdown_command(
        self, frontmatter: dict, body: str, source_id: str, context_note: Optional[str] = None
    ) -> str:
        """Render command in Markdown format.

        Args:
            frontmatter: Command frontmatter
            body: Command body content
            source_id: Source identifier (extension or preset ID)
            context_note: Custom context comment (default: <!-- Source: {source_id} -->)

        Returns:
            Formatted Markdown command file content
        """
        if context_note is None:
            context_note = f"\n<!-- Source: {source_id} -->\n"
        return self.render_frontmatter(frontmatter) + "\n" + context_note + body

    def render_toml_command(self, frontmatter: dict, body: str, source_id: str) -> str:
        """Render command in TOML format.

        Args:
            frontmatter: Command frontmatter
            body: Command body content
            source_id: Source identifier (extension or preset ID)

        Returns:
            Formatted TOML command file content
        """
        toml_lines = []

        if "description" in frontmatter:
            # Frontmatter comes from ``yaml.safe_load``, so ``description`` can
            # be any YAML type: ``description:`` with no value yields None,
            # ``description: 2`` an int, an unquoted ``true`` a bool.
            # ``_render_basic_toml_string`` iterates the value and calls ord()
            # on each character, so a non-string raises a raw TypeError -- and a
            # list of single-character items is silently concatenated into a
            # wrong value (``["a", "b"]`` -> ``"ab"``). Coerce first, matching
            # ``render_yaml_command`` below and ``TomlIntegration
            # ._extract_description``, which both normalise it already.
            description = frontmatter["description"]
            if not isinstance(description, str):
                description = str(description) if description is not None else ""
            toml_lines.append(
                f"description = {self._render_basic_toml_string(description)}"
            )
            toml_lines.append("")

        toml_lines.append(f"# Source: {source_id}")
        toml_lines.append("")

        # Keep TOML output valid even when body contains triple-quote delimiters
        # or backslashes. Prefer multiline forms, then fall back to escaped basic
        # string. A multiline *basic* string ("""...""") processes backslash escape
        # sequences, so a body containing a backslash (e.g. a Windows path
        # ``C:\\Users\\...`` whose ``\\U`` reads as an invalid unicode escape) would
        # produce unparseable TOML — route those to the *literal* form ('''...'''),
        # which does not process escapes, or to the escaped basic string.
        # Control characters (U+0000–U+001F except tab/newline, U+007F) and a bare
        # CR are illegal in every TOML string form, so a body containing them must
        # go to the escaped basic string regardless of which delimiters it uses.
        if self._has_illegal_toml_control(body):
            toml_lines.append(f"prompt = {self._render_basic_toml_string(body)}")
        elif '"""' not in body and "\\" not in body:
            if body.endswith('"'):
                toml_lines.append('prompt = """\n' + body + '\\\n"""')
            else:
                toml_lines.append('prompt = """\n' + body + '"""')
        elif "'''" not in body:
            if body.endswith("'"):
                toml_lines.append(f"prompt = {self._render_basic_toml_string(body)}")
            else:
                toml_lines.append("prompt = '''\n" + body + "'''")
        else:
            toml_lines.append(f"prompt = {self._render_basic_toml_string(body)}")

        return "\n".join(toml_lines)

    # Control-char detection and basic-string escaping are shared with the
    # gemini/tabnine renderer in ``specify_cli.integrations.base`` via
    # ``specify_cli._toml_string`` so the two never drift apart.
    _has_illegal_toml_control = staticmethod(_has_illegal_toml_control)
    _render_basic_toml_string = staticmethod(_escape_toml_basic)

    def render_yaml_command(
        self,
        frontmatter: dict,
        body: str,
        source_id: str,
        cmd_name: str = "",
    ) -> str:
        """Render command in YAML recipe format for Goose.

        Args:
            frontmatter: Command frontmatter
            body: Command body content
            source_id: Source identifier (extension or preset ID)
            cmd_name: Command name used as title fallback

        Returns:
            Formatted YAML recipe file content
        """
        from specify_cli.integrations.base import YamlIntegration

        title = frontmatter.get("title", "") or frontmatter.get("name", "")
        if not isinstance(title, str):
            title = str(title) if title is not None else ""
        if not title and cmd_name:
            title = YamlIntegration._human_title(cmd_name)
        if not title and source_id:
            title = YamlIntegration._human_title(Path(str(source_id)).stem)
        if not title:
            title = "Command"

        description = frontmatter.get("description", "")
        if not isinstance(description, str):
            description = str(description) if description is not None else ""
        return YamlIntegration._render_yaml(title, description, body, source_id)

    def render_skill_command(
        self,
        agent_name: str,
        skill_name: str,
        frontmatter: dict,
        body: str,
        source_id: str,
        source_file: str,
        project_root: Path,
        extension_id: Optional[str] = None,
        author: object = "github-spec-kit",
        version: str | None = None,
        rewrite_paths: bool = True,
    ) -> str:
        """Render a command override as a SKILL.md file.

        SKILL-target agents should receive the same skills-oriented
        frontmatter shape used elsewhere in the project instead of the
        original command frontmatter.

        Technical debt note:
        Spec-kit currently has multiple SKILL.md generators (template packaging,
        init-time conversion, and extension/preset overrides). Keep the skill
        frontmatter keys aligned (name/description/compatibility/metadata, with
        metadata.author, metadata.source, and optional metadata.version subkeys)
        to avoid drift across agents.
        """
        if not isinstance(frontmatter, dict):
            frontmatter = {}

        agent_config = self.AGENT_CONFIGS.get(agent_name, {})
        if agent_config.get("extension") == "/SKILL.md":
            body = self.resolve_skill_placeholders(
                agent_name, frontmatter, body, project_root, extension_id=extension_id,
                rewrite_paths=rewrite_paths,
            )

        description = frontmatter.get(
            "description", f"Spec-kit workflow command: {skill_name}"
        )
        skill_frontmatter = self.build_skill_frontmatter(
            agent_name,
            skill_name,
            description,
            f"{source_id}:{source_file}",
            author=author,
            version=version,
        )
        integration = None
        try:
            from specify_cli.integrations import get_integration

            integration = get_integration(agent_name)
        except (ImportError, ValueError, KeyError):
            pass

        self.apply_argument_hint(frontmatter, skill_frontmatter, integration)
        skill_content = self.render_frontmatter(skill_frontmatter) + "\n" + body
        if integration is not None and hasattr(
            integration, "post_process_skill_content"
        ):
            skill_content = integration.post_process_skill_content(skill_content)
        return skill_content

    @staticmethod
    def build_skill_frontmatter(
        agent_name: str,
        skill_name: str,
        description: str,
        source: str,
        author: object = "github-spec-kit",
        version: str | None = None,
    ) -> dict:
        """Build consistent SKILL.md frontmatter across all skill generators."""
        normalized_author = (
            "github-spec-kit" if author is None or author == "" else str(author)
        )
        skill_frontmatter = {
            "name": skill_name,
            "description": description,
            "compatibility": "Requires spec-kit project structure with .specify/ directory",
            "metadata": {
                "author": normalized_author,
                "source": source,
            },
        }
        if version and version != "unknown":
            skill_frontmatter["metadata"]["version"] = version
        return skill_frontmatter

    @staticmethod
    def apply_argument_hint(
        source_frontmatter: Dict[str, Any],
        skill_frontmatter: Dict[str, Any],
        integration: Optional[object] = None,
    ) -> None:
        """Carry a command's ``argument-hint`` into its generated skill frontmatter.

        Copies ``argument-hint`` from the parsed source command frontmatter into
        *skill_frontmatter* (mutated in place) before serialization, so that a
        folded multi-line ``description`` cannot be split into invalid YAML. Only
        integrations that support the field — those exposing
        ``inject_argument_hint`` (currently Claude) — receive the key, leaving
        :meth:`build_skill_frontmatter`'s shared shape unchanged for every other
        agent. Built-in templates carry no ``argument-hint``, so this is a no-op
        for the core path.
        """
        if not isinstance(source_frontmatter, dict) or not isinstance(skill_frontmatter, dict):
            return
        argument_hint = source_frontmatter.get("argument-hint")
        if (
            argument_hint
            and integration is not None
            and hasattr(integration, "inject_argument_hint")
        ):
            skill_frontmatter["argument-hint"] = str(argument_hint)

    @staticmethod
    def resolve_skill_placeholders(
        agent_name: str,
        frontmatter: dict,
        body: str,
        project_root: Path,
        extension_id: Optional[str] = None,
        rewrite_paths: bool = True,
    ) -> str:
        """Resolve script placeholders for skills-backed agents."""
        if not isinstance(frontmatter, dict):
            frontmatter = {}

        scripts = frontmatter.get("scripts", {}) or {}
        if not isinstance(scripts, dict):
            scripts = {}

        init_opts = load_init_options(project_root)
        if not isinstance(init_opts, dict):
            init_opts = {}

        script_variant = init_opts.get("script")
        if scripts:
            from specify_cli.integrations.base import IntegrationBase

            script_variant = IntegrationBase.select_script_variant(
                script_variant, scripts
            )

        script_command = scripts.get(script_variant) if script_variant else None
        if script_command:
            if script_variant == "py":
                script_command = IntegrationBase.build_python_invocation(
                    script_command, project_root
                )
            script_command = script_command.replace("{ARGS}", "$ARGUMENTS")
            body = body.replace("{SCRIPT}", script_command)

        body = body.replace("{ARGS}", "$ARGUMENTS").replace("__AGENT__", agent_name)

        if rewrite_paths:
            return CommandRegistrar.rewrite_project_relative_paths(
                body, extension_id=extension_id
            )
        return body

    def _convert_argument_placeholder(
        self, content: str, from_placeholder: str, to_placeholder: str
    ) -> str:
        """Convert argument placeholder format.

        Args:
            content: Command content
            from_placeholder: Source placeholder (e.g., "$ARGUMENTS")
            to_placeholder: Target placeholder (e.g., "{{args}}")

        Returns:
            Content with converted placeholders
        """
        return content.replace(from_placeholder, to_placeholder)

    @staticmethod
    def _compute_output_name(
        agent_name: str, cmd_name: str, agent_config: Dict[str, Any]
    ) -> str:
        """Compute the on-disk command or skill name for an agent."""
        if agent_config["extension"] != "/SKILL.md":
            format_name = agent_config.get("format_name")
            if format_name:
                return format_name(cmd_name)
            return cmd_name

        short_name = cmd_name
        if short_name.startswith("speckit."):
            short_name = short_name[len("speckit.") :]
        short_name = short_name.replace(".", "-")

        return f"speckit-{short_name}"

    @staticmethod
    def _ensure_inside(candidate: Path, base: Path) -> None:
        """Validate that a write target stays within the expected base directory.

        Uses lexical normalization so traversal via ``..`` or absolute paths is
        rejected while intentionally symlinked sub-directories remain
        supported.

        Args:
            candidate: Path that will be written.
            base: Directory the write must remain within.

        Raises:
            ValueError: If the normalized candidate path escapes ``base``.
        """
        normalized = Path(os.path.normpath(candidate))
        base_normalized = Path(os.path.normpath(base))
        if not normalized.is_relative_to(base_normalized):
            raise ValueError(f"Output path {candidate!r} escapes directory {base!r}")

    @staticmethod
    def _is_safe_command_name(name: str) -> bool:
        """Reject names that could escape the commands directory via path traversal."""
        if os.path.sep in name or "/" in name or "\\" in name:
            return False
        return os.path.normpath(name) == name

    @staticmethod
    def _generic_owned_output(path: Path, source_id: str, project_root: Path) -> bool:
        """Only reuse a generated file if its installed extension still owns its bytes."""
        from .extensions import ExtensionRegistry

        metadata = ExtensionRegistry(
            project_root / ".specify" / "extensions"
        ).get(source_id)
        hashes = metadata.get("generic_artifact_hashes", {}) if metadata else {}
        if not isinstance(hashes, dict) or not path.is_file():
            return False
        if path.stat().st_nlink > 1:
            return False
        if path.is_symlink() and not path.resolve().is_relative_to(
            (project_root / ".specify/extensions" / source_id).resolve()
        ):
            return False
        relative = path.relative_to(project_root.resolve()).as_posix()
        return hashes.get(relative) == hashlib.sha256(path.read_bytes()).hexdigest()

    @staticmethod
    def _same_lexical_path(left: Path, right: Path) -> bool:
        """Compare paths after lexical normalization without resolving symlinks."""
        return os.path.normcase(os.path.normpath(os.fspath(left))) == os.path.normcase(
            os.path.normpath(os.fspath(right))
        )

    @staticmethod
    def _active_skills_agent(project_root: Path) -> Optional[str]:
        """Return the initialized skills-backed agent, if skills mode is active."""
        opts = load_init_options(project_root)
        if not isinstance(opts, dict):
            return None

        agent = opts.get("ai")
        if not isinstance(agent, str) or not agent:
            return None
        # Kimi is a native skills integration; when ai_skills is not boolean
        # True, Kimi still uses its existing SKILL.md layout.
        if not is_ai_skills_enabled(opts) and agent != "kimi":
            return None
        return agent

    @staticmethod
    def _resolve_command_resources(
        source_dir: Path, commands: List[Dict[str, Any]],
    ) -> dict[str, list[str]]:
        from .extensions._skill_resources import resolve_skill_resources

        return {
            cmd["name"]: resolve_skill_resources(source_dir, cmd["resources"])
            for cmd in commands if cmd.get("resources")
        }

    @project_registration
    def register_commands(
        self,
        agent_name: str,
        commands: List[Dict[str, Any]],
        source_id: str,
        source_dir: Path,
        project_root: Path,
        context_note: Optional[str] = None,
        _resolved_dir: Optional[Path] = None,
        _resolved_resources: Optional[dict[str, list[str]]] = None,
        link_outputs: bool = False,
        extension_id: Optional[str] = None,
        author: object = "github-spec-kit",
        version: str | None = None,
        previous_resource_hashes: Optional[dict] = None,
        resource_hashes: Optional[dict] = None,
        overwrite_modified: bool = False,
    ) -> List[str]:
        """Register commands for a specific agent.

        Args:
            agent_name: Agent name (claude, gemini, copilot, etc.)
            commands: List of command info dicts with 'name', 'file', and optional 'aliases'
            source_id: Identifier of the source (extension or preset ID)
            source_dir: Directory containing command source files
            project_root: Path to project root
            context_note: Custom context comment for markdown output
            _resolved_dir: Pre-resolved command directory (internal use
                only — avoids a second ``_resolve_agent_dir`` call and
                duplicate deprecation warnings when invoked from
                ``register_commands_for_all_agents``).
            link_outputs: If True, write rendered output to a source-local
                dev cache and symlink the agent command file to it. Falls back
                to a normal file write when symlinks are unavailable.
            extension_id: Extension id when rendering extension-owned commands.
            author: Author attributed in generated skill metadata.
            version: Supplying component version, omitted from skills if unknown.

        Returns:
            List of registered command names

        Raises:
            ValueError: If agent is not supported
        """
        self._ensure_configs()
        if agent_name not in self.AGENT_CONFIGS:
            raise ValueError(f"Unsupported agent: {agent_name}")

        agent_config = self.AGENT_CONFIGS[agent_name]
        commands_dir = _resolved_dir or self._resolve_agent_dir(
            agent_name, agent_config, project_root,
        )
        resolved_resources: dict[str, list[str]] = {}
        if extension_id and agent_config.get("extension") == "/SKILL.md":
            resolved_resources = (
                _resolved_resources
                if _resolved_resources is not None
                else self._resolve_command_resources(source_dir, commands)
            )
            if resolved_resources and resource_hashes is None:
                raise ValueError(
                    "resource_hashes is required when registering commands with skill resources"
                )
        commands_dir.mkdir(parents=True, exist_ok=True)

        registered = []
        source_root = source_dir.resolve()

        # Resolve the command-reference separator for the file THIS registrar
        # is about to write.  The separator must match the *output layout* the
        # registrar produces for this agent — not the project's persisted
        # ``ai_skills`` flag, and not unrelated sibling directories on disk.  A
        # skill scaffold ("/SKILL.md") uses the skills separator; any
        # command-layout output (".md", ".agent.md", ".toml", …) uses the
        # command separator.
        #
        # This holds for the *active* agent too.  Dual-layout agents (Bob,
        # Copilot) write their skills via their own setup()/skills path, so
        # ``register_commands`` only ever emits their command-layout files.
        # Deriving the separator from ``ai_skills`` would render such a
        # ``.bob/commands/*.md`` (or ``.github/agents/*.agent.md``) file with
        # ``/speckit-*`` whenever that agent is active in skills mode — even
        # though a command-layout file must use ``/speckit.*``.  Deriving it
        # from the agent's static output config avoids that mismatch and stays
        # correct when a stale ``.bob/skills`` directory coexists with
        # ``.bob/commands``.
        _sep = agent_config.get("invoke_separator", ".")
        registrar_writes_skills = agent_config.get("extension") == "/SKILL.md"
        _integ = None
        try:
            from specify_cli.integrations import get_integration  # noqa: PLC0415

            _integ = get_integration(agent_name)
            if _integ is not None:
                _sep = _integ.invoke_separator_for_mode(registrar_writes_skills)
        except (ImportError, ValueError, KeyError):
            pass
        _prefix = get_invocation_prefix(agent_name, registrar_writes_skills)

        for cmd_info in commands:
            cmd_name = cmd_info["name"]
            aliases = cmd_info.get("aliases", [])
            cmd_file = cmd_info["file"]
            name_reason = relative_extension_path_violation(cmd_name)
            if name_reason:
                raise ValueError(
                    f"Invalid command name {cmd_name!r}: {name_reason}"
                )
            if aliases is None:
                aliases = []
            if not isinstance(aliases, list):
                raise ValueError(
                    f"Aliases for command {cmd_name!r} must be a list"
                )
            for alias in aliases:
                alias_reason = relative_extension_path_violation(alias)
                if alias_reason:
                    raise ValueError(
                        f"Invalid command alias {alias!r}: {alias_reason}"
                    )

            # Guard against path traversal using the single shared policy in
            # relative_extension_path_violation(), so the runtime guard stays
            # aligned with ExtensionManifest._validate() and the skill/preset
            # readers. Skip a malformed/unsafe ``file`` (non-string, empty,
            # whitespace, absolute/anchored, or ``..`` traversal); the
            # resolve()/relative_to() check below is the final containment
            # backstop.
            if relative_extension_path_violation(cmd_file):
                continue
            try:
                source_file = (source_root / cmd_file).resolve()
                source_file.relative_to(source_root)  # raises ValueError if outside
            except (OSError, ValueError):
                continue

            if not source_file.is_file():
                continue

            try:
                content = source_file.read_text(encoding="utf-8")
            except (OSError, UnicodeDecodeError) as exc:
                import warnings

                warnings.warn(
                    f"Skipping command '{cmd_name}': could not read source file "
                    f"'{cmd_file}' ({exc.__class__.__name__}: {exc}).",
                    stacklevel=2,
                )
                continue
            frontmatter, body = self.parse_frontmatter(content)

            if frontmatter.get("strategy") == "wrap":
                from .presets import _substitute_core_template

                body, core_frontmatter = _substitute_core_template(
                    body, cmd_name, project_root, self
                )
                frontmatter = dict(frontmatter)
                for key in ("scripts", "agent_scripts"):
                    if key not in frontmatter and key in core_frontmatter:
                        frontmatter[key] = core_frontmatter[key]
                frontmatter.pop("strategy", None)

            copy_mode = bool(extension_id and registrar_writes_skills and cmd_info.get("resources"))
            if not copy_mode:
                if extension_id:
                    body = self.rewrite_extension_paths(body, extension_id, source_root)
                frontmatter = self._adjust_script_paths(
                    frontmatter, extension_id=extension_id
                )

            for key in agent_config.get("strip_frontmatter_keys", []):
                frontmatter.pop(key, None)

            if agent_config.get("inject_name") and not frontmatter.get("name"):
                # Use custom name formatter if provided (e.g., Forge's hyphenated format)
                format_name = agent_config.get("format_name")
                frontmatter["name"] = format_name(cmd_name) if format_name else cmd_name

            if _integ is not None:
                frontmatter, body = _integ.process_registered_command(
                    frontmatter, body, source_id=source_id
                )

            body = self._convert_argument_placeholder(
                body, "$ARGUMENTS", agent_config["args"]
            )

            # Resolve __SPECKIT_COMMAND_*__ tokens using the agent's invoke separator.
            # For dual-layout agents (e.g. Bob) the separator differs between the
            # skills and command layouts, so a single static AGENT_CONFIGS value is
            # insufficient. ``_sep`` (resolved above) is derived from the *output
            # layout* this registrar writes — a "/SKILL.md" scaffold uses the skills
            # separator, any command-layout file uses the command separator — not
            # the project's persisted ai_skills state. Single-layout agents fall back
            # to the static AGENT_CONFIGS value unchanged (invoke_separator_for_mode
            # default).
            # Deferred import of IntegrationBase avoids a circular import at module load
            # (base.py itself imports CommandRegistrar lazily).
            from specify_cli.integrations.base import IntegrationBase  # noqa: PLC0415

            body = IntegrationBase.resolve_command_refs(body, _sep, _prefix)

            output_name = self._compute_output_name(agent_name, cmd_name, agent_config)

            if agent_config["extension"] == "/SKILL.md":
                output = self.render_skill_command(
                    agent_name,
                    output_name,
                    frontmatter,
                    body,
                    source_id,
                    cmd_file,
                    project_root,
                    extension_id=extension_id,
                    author=author,
                    version=version,
                    rewrite_paths=not copy_mode,
                )
            elif agent_config["format"] == "markdown":
                body = self.resolve_skill_placeholders(
                    agent_name, frontmatter, body, project_root, extension_id=extension_id
                )
                if extension_id:
                    frontmatter.pop("scripts", None)
                body = self._convert_argument_placeholder(
                    body, "$ARGUMENTS", agent_config["args"]
                )
                output = self.render_markdown_command(
                    frontmatter, body, source_id, context_note
                )
            elif agent_config["format"] == "toml":
                body = self.resolve_skill_placeholders(
                    agent_name, frontmatter, body, project_root, extension_id=extension_id
                )
                body = self._convert_argument_placeholder(
                    body, "$ARGUMENTS", agent_config["args"]
                )
                output = self.render_toml_command(frontmatter, body, source_id)
            elif agent_config["format"] == "yaml":
                body = self.resolve_skill_placeholders(
                    agent_name, frontmatter, body, project_root
                )
                body = self._convert_argument_placeholder(
                    body, "$ARGUMENTS", agent_config["args"]
                )
                output = self.render_yaml_command(
                    frontmatter, body, source_id, cmd_name
                )
            else:
                raise ValueError(f"Unsupported format: {agent_config['format']}")

            # -- Post-process for non-skills agents -----------------------
            _integration = None
            if agent_config["extension"] != "/SKILL.md":
                from specify_cli.integrations import (  # noqa: PLC0415
                    get_integration,
                )

                _integration = get_integration(agent_name)
                if _integration is not None:
                    output = _integration.post_process_command_content(output)

            dest_file = commands_dir / f"{output_name}{agent_config['extension']}"
            self._ensure_inside(dest_file, commands_dir)
            if agent_name == "generic" and (dest_file.exists() or dest_file.is_symlink()):
                if not self._generic_owned_output(dest_file, source_id, project_root):
                    continue
            dest_file.parent.mkdir(parents=True, exist_ok=True)
            self._write_registered_output(
                dest_file,
                output,
                source_dir,
                agent_name,
                output_name,
                agent_config["extension"],
                link_outputs,
                agent_config,
            )

            if agent_name == "copilot":
                self.write_copilot_prompt(project_root, cmd_name)

            registered.append(cmd_name)
            if copy_mode:
                from .extensions._skill_resources import deliver_skill_resources

                assert resource_hashes is not None
                deliver_skill_resources(
                    project_root, extension_id, commands_dir, output_name, source_dir,
                    resolved_resources[cmd_name], previous_resource_hashes or {},
                    resource_hashes,
                    overwrite_modified=overwrite_modified,
                )

            for alias in aliases:
                alias_output_name = self._compute_output_name(
                    agent_name, alias, agent_config
                )

                # For agents with inject_name, render with alias-specific frontmatter
                if agent_config.get("inject_name"):
                    alias_frontmatter = deepcopy(frontmatter)
                    # Use custom name formatter if provided (e.g., Forge's hyphenated format)
                    format_name = agent_config.get("format_name")
                    alias_frontmatter["name"] = (
                        format_name(alias) if format_name else alias
                    )

                    if agent_config["extension"] == "/SKILL.md":
                        alias_output = self.render_skill_command(
                            agent_name,
                            alias_output_name,
                            alias_frontmatter,
                            body,
                            source_id,
                            cmd_file,
                            project_root,
                            extension_id=extension_id,
                            author=author,
                            version=version,
                            rewrite_paths=not copy_mode,
                        )
                    elif agent_config["format"] == "markdown":
                        alias_output = self.render_markdown_command(
                            alias_frontmatter, body, source_id, context_note
                        )
                    elif agent_config["format"] == "toml":
                        alias_output = self.render_toml_command(
                            alias_frontmatter, body, source_id
                        )
                    elif agent_config["format"] == "yaml":
                        alias_output = self.render_yaml_command(
                            alias_frontmatter, body, source_id, alias
                        )
                    else:
                        raise ValueError(
                            f"Unsupported format: {agent_config['format']}"
                        )

                    if agent_config["extension"] != "/SKILL.md" and _integration is not None:
                        alias_output = _integration.post_process_command_content(alias_output)
                else:
                    # For other agents, reuse the primary output
                    alias_output = output
                    if agent_config["extension"] == "/SKILL.md":
                        alias_output = self.render_skill_command(
                            agent_name,
                            alias_output_name,
                            frontmatter,
                            body,
                            source_id,
                            cmd_file,
                            project_root,
                            extension_id=extension_id,
                            author=author,
                            version=version,
                            rewrite_paths=not copy_mode,
                        )

                alias_file = (
                    commands_dir / f"{alias_output_name}{agent_config['extension']}"
                )
                self._ensure_inside(alias_file, commands_dir)
                if agent_name == "generic" and (alias_file.exists() or alias_file.is_symlink()):
                    if not self._generic_owned_output(alias_file, source_id, project_root):
                        continue
                alias_file.parent.mkdir(parents=True, exist_ok=True)
                self._write_registered_output(
                    alias_file,
                    alias_output,
                    source_dir,
                    agent_name,
                    alias_output_name,
                    agent_config["extension"],
                    link_outputs,
                    agent_config,
                )
                if agent_name == "copilot":
                    self.write_copilot_prompt(project_root, alias)
                registered.append(alias)
                if copy_mode:
                    assert resource_hashes is not None
                    deliver_skill_resources(
                        project_root, extension_id, commands_dir, alias_output_name, source_dir,
                        resolved_resources[cmd_name], previous_resource_hashes or {},
                        resource_hashes,
                        overwrite_modified=overwrite_modified,
                    )

        return registered

    @staticmethod
    def _write_registered_output(
        dest_file: Path,
        content: str,
        source_dir: Path,
        agent_name: str,
        output_name: str,
        extension: str,
        link_outputs: bool,
        agent_config: dict[str, Any] | None = None,
    ) -> None:
        """Write a rendered agent artifact, optionally as a dev-mode symlink."""
        from .integrations._file_changes import after_file_change, before_file_change

        if dest_file.is_symlink():
            before_file_change(dest_file, removal=True)
            dest_file.unlink()
            after_file_change(dest_file)
        before_file_change(dest_file)
        if not link_outputs or (agent_config or {}).get("dev_no_symlink"):
            if dest_file.is_symlink():
                dest_file.unlink()
            dest_file.write_text(content, encoding="utf-8")
            after_file_change(dest_file)
            return

        rel_output = Path(f"{output_name}{extension}")
        cache_root = source_dir / ".specify-dev" / "agent-commands" / agent_name
        cache_file = cache_root / rel_output
        CommandRegistrar._ensure_inside(cache_file, cache_root)

        try:
            before_file_change(cache_file)
            cache_file.parent.mkdir(parents=True, exist_ok=True)
            cache_file.write_text(content, encoding="utf-8")
            after_file_change(cache_file)
            if dest_file.exists() or dest_file.is_symlink():
                dest_file.unlink()
            target = os.path.relpath(cache_file, dest_file.parent)
            os.symlink(target, dest_file)
        except (OSError, ValueError):
            # Windows often requires Developer Mode or admin privileges for
            # symlinks, and relpath can fail across drives. Keep dev installs
            # functional by falling back to a copy.
            if dest_file.is_symlink():
                dest_file.unlink()
            dest_file.write_text(content, encoding="utf-8")
        after_file_change(dest_file)

    @staticmethod
    def write_copilot_prompt(project_root: Path, cmd_name: str) -> None:
        """Generate a companion .prompt.md file for a Copilot agent command.

        Args:
            project_root: Path to project root
            cmd_name: Command name (e.g. 'speckit.my-ext.example')
        """
        name_reason = relative_extension_path_violation(cmd_name)
        if name_reason:
            raise ValueError(
                f"Invalid Copilot prompt name {cmd_name!r}: {name_reason}"
            )
        prompts_dir = project_root / ".github" / "prompts"
        prompts_dir.mkdir(parents=True, exist_ok=True)
        prompt_file = prompts_dir / f"{cmd_name}.prompt.md"
        CommandRegistrar._ensure_inside(prompt_file, prompts_dir)
        prompt_file.parent.mkdir(parents=True, exist_ok=True)
        from .integrations._file_changes import after_file_change, before_file_change

        before_file_change(prompt_file)
        prompt_file.write_text(f"---\nagent: {cmd_name}\n---\n", encoding="utf-8")
        after_file_change(prompt_file)

    @staticmethod
    def _resolve_agent_dir(
        agent_name: str,
        agent_config: dict[str, Any],
        project_root: Path,
    ) -> Path:
        """Return the agent command directory, falling back to legacy_dir.

        Supports project-relative paths (e.g. ``.claude/skills/``),
        home-relative paths (e.g. ``~/.hermes/skills``), and absolute
        paths — the ``agent_config["dir"]`` value is resolved verbatim
        when absolute or starting with ``~/``, or joined with
        ``project_root`` when relative.

        When the canonical directory does not exist but a ``legacy_dir``
        is configured and present on disk, returns the legacy path and
        emits a deprecation warning advising the user to upgrade.

        Integrations that do not declare ``legacy_dir`` get the canonical
        path unconditionally — no fallback, no warning.
        """
        dir_str = agent_config["dir"]
        if dir_str.startswith("~"):
            # Use Path.home() + remainder instead of expanduser() so tests
            # that monkeypatch Path.home() can properly isolate the home dir.
            # expanduser() uses OS env/user lookup and ignores monkeypatches.
            agent_dir = Path.home() / dir_str[1:].lstrip("/")
        else:
            p = Path(dir_str)
            agent_dir = p if p.is_absolute() else project_root / p
        if not agent_dir.exists():
            legacy = agent_config.get("legacy_dir")
            if legacy:
                legacy_dir = project_root / legacy
                if legacy_dir.exists():
                    import warnings

                    warnings.warn(
                        f"Found legacy '{legacy}' directory for "
                        f"{agent_name}. Run 'specify integration "
                        f"upgrade {agent_name}' to migrate to "
                        f"'{agent_config['dir']}'.",
                        stacklevel=3,
                    )
                    return legacy_dir
        return agent_dir

    def register_commands_for_all_agents(
        self,
        commands: List[Dict[str, Any]],
        source_id: str,
        source_dir: Path,
        project_root: Path,
        context_note: Optional[str] = None,
        link_outputs: bool = False,
        create_missing_active_skills_dir: bool = False,
        extension_id: Optional[str] = None,
        only_agent: Optional[str] = None,
        author: object = "github-spec-kit",
        version: str | None = None,
        previous_resource_hashes: Optional[dict] = None,
        resource_hashes: Optional[dict] = None,
        overwrite_modified: bool = False,
    ) -> Dict[str, List[str]]:
        """Register commands for all detected agents in the project.

        Args:
            commands: List of command info dicts
            source_id: Identifier of the source (extension or preset ID)
            source_dir: Directory containing command source files
            project_root: Path to project root
            context_note: Custom context comment for markdown output
            link_outputs: If True, create dev-mode symlinks for rendered
                command files when supported by the OS.
            create_missing_active_skills_dir: If True, attempt missing-dir
                recovery only for the active initialized skills-backed agent.
                Recovery requires active skills mode (or Kimi's existing native
                skills directory) and is skipped when safe resolution or
                creation fails.
            extension_id: Extension id when rendering extension-owned commands.
            author: Author attributed in generated skill metadata.
            version: Supplying component version, omitted from skills if unknown.
            only_agent: If set, restrict registration to this single agent
                while keeping all detection and recovery safeguards (#2948).

        Returns:
            Dictionary mapping agent names to list of registered commands
        """
        results = {}

        self._ensure_configs()
        active_skills_agent = (
            self._active_skills_agent(project_root)
            if create_missing_active_skills_dir else None
        )
        active_skills_dir: Optional[Path] = None
        if active_skills_agent:
            active_skills_config = self.AGENT_CONFIGS.get(active_skills_agent)
            if (
                active_skills_config
                and active_skills_config.get("extension") == "/SKILL.md"
            ):
                active_skills_dir = self._resolve_agent_dir(
                    active_skills_agent, active_skills_config, project_root,
                )
        targets: list[tuple[str, dict[str, Any], Path, bool]] = []
        active_created_skills_dir: Optional[Path] = None
        for agent_name, agent_config in self.AGENT_CONFIGS.items():
            if only_agent is not None and agent_name != only_agent:
                continue
            active_skills_output = (
                agent_name == active_skills_agent
                and agent_config.get("extension") == "/SKILL.md"
            )
            recovered_active_skills_dir: Optional[Path] = None
            # Check detect_dir first (project-local marker) if configured,
            # falling back to the resolved dir for output.  This prevents
            # global dirs (e.g. ~/.hermes/skills) from causing false
            # detection in every project.
            detect_dir_str = agent_config.get("detect_dir")
            if detect_dir_str:
                detect_path = project_root / detect_dir_str
                if not detect_path.is_dir():
                    if not active_skills_output:
                        continue
                    try:
                        from . import resolve_active_skills_dir

                        recovered_active_skills_dir = (
                            resolve_active_skills_dir(project_root)
                        )
                    except (ValueError, OSError):
                        continue
                    if recovered_active_skills_dir is None or not detect_path.is_dir():
                        continue
                    active_created_skills_dir = recovered_active_skills_dir
            agent_dir = self._resolve_agent_dir(
                agent_name, agent_config, project_root,
            )
            shares_active_skills_dir = (
                active_skills_dir is not None
                and agent_name != active_skills_agent
                and agent_config.get("extension") == "/SKILL.md"
                and self._same_lexical_path(agent_dir, active_skills_dir)
            )
            if shares_active_skills_dir:
                continue

            agent_dir_existed = agent_dir.is_dir()
            register_missing_active_skills_agent = (
                not agent_dir_existed
                and active_skills_output
            )
            if register_missing_active_skills_agent:
                if recovered_active_skills_dir is None:
                    try:
                        from . import resolve_active_skills_dir

                        recovered_active_skills_dir = (
                            resolve_active_skills_dir(project_root)
                        )
                    except (ValueError, OSError):
                        continue
                    if recovered_active_skills_dir is None:
                        continue
                active_created_skills_dir = recovered_active_skills_dir
            # Shared skill dirs such as .agents/skills should not make
            # later integrations look detected when the active agent just
            # recreated the directory during this registration pass.
            created_by_active_agent = (
                active_created_skills_dir is not None
                and self._same_lexical_path(agent_dir, active_created_skills_dir)
                and agent_name != active_skills_agent
            )
            should_register = (
                agent_dir_existed and not created_by_active_agent
            ) or register_missing_active_skills_agent

            if should_register:
                targets.append((
                    agent_name,
                    agent_config,
                    agent_dir,
                    register_missing_active_skills_agent,
                ))

        resolved_resources: Optional[dict[str, list[str]]] = None
        if extension_id and any(
            cfg.get("extension") == "/SKILL.md" for _, cfg, _, _ in targets
        ):
            resolved_resources = self._resolve_command_resources(
                source_dir, commands,
            )
            if resolved_resources and resource_hashes is None:
                raise ValueError(
                    "resource_hashes is required when registering commands with skill resources"
                )

        for agent_name, _agent_config, agent_dir, register_missing_active_skills_agent in targets:
            try:
                registered = self.register_commands(
                    agent_name,
                    commands,
                    source_id,
                    source_dir,
                    project_root,
                    context_note=context_note,
                    _resolved_dir=agent_dir,
                    _resolved_resources=resolved_resources,
                    link_outputs=link_outputs,
                    extension_id=extension_id,
                    author=author,
                    version=version,
                    previous_resource_hashes=previous_resource_hashes,
                    resource_hashes=resource_hashes,
                    overwrite_modified=overwrite_modified,
                )
                if registered:
                    results[agent_name] = registered
            except ValueError:
                continue
            except OSError:
                if register_missing_active_skills_agent:
                    continue
                raise

        return results

    def register_commands_for_non_skill_agents(
        self,
        commands: List[Dict[str, Any]],
        source_id: str,
        source_dir: Path,
        project_root: Path,
        context_note: Optional[str] = None,
        link_outputs: bool = False,
        extension_id: Optional[str] = None,
        only_agent: Optional[str] = None,
        extra_agents: Optional[Iterable[str]] = None,
    ) -> Dict[str, List[str]]:
        """Register commands for all non-skill agents in the project.

        Like register_commands_for_all_agents but skips skill-based agents
        (those with extension '/SKILL.md'). Used by reconciliation to avoid
        overwriting properly formatted SKILL.md files.

        Args:
            commands: List of command info dicts
            source_id: Identifier of the source
            source_dir: Directory containing command source files
            project_root: Path to project root
            context_note: Custom context comment for markdown output
            link_outputs: If True, create dev-mode symlinks for rendered
                command files when supported by the OS.
            extension_id: Extension id when rendering extension-owned commands.
            only_agent: If set, restrict registration to this single agent
                (#2948). An agent name that matches no configured agent
                (e.g. an empty string) yields no registrations at all.
            extra_agents: Additional agent names to register for besides
                ``only_agent``. Used by post-removal reconciliation to also
                restore surviving content into historical agent directories
                a just-removed preset actually wrote to, not only the
                currently active agent (#2948). Ignored when ``only_agent``
                is ``None`` (already unrestricted).

        Returns:
            Dictionary mapping agent names to list of registered commands
        """
        results = {}
        self._ensure_configs()
        extra_agents_set = frozenset(extra_agents) if extra_agents else frozenset()
        for agent_name, agent_config in self.AGENT_CONFIGS.items():
            if (
                only_agent is not None
                and agent_name != only_agent
                and agent_name not in extra_agents_set
            ):
                continue
            if agent_config.get("extension") == "/SKILL.md":
                continue
            detect_dir_str = agent_config.get("detect_dir")
            if detect_dir_str:
                detect_path = project_root / detect_dir_str
                if not detect_path.is_dir():
                    continue
            agent_dir = self._resolve_agent_dir(
                agent_name, agent_config, project_root,
            )
            if agent_dir.is_dir():
                try:
                    registered = self.register_commands(
                        agent_name,
                        commands,
                        source_id,
                        source_dir,
                        project_root,
                        context_note=context_note,
                        _resolved_dir=agent_dir,
                        link_outputs=link_outputs,
                        extension_id=extension_id,
                    )
                    if registered:
                        results[agent_name] = registered
                except ValueError:
                    continue
        return results

    def unregister_commands(
        self, registered_commands: Dict[str, List[str]], project_root: Path,
        *, extension_id: Optional[str] = None, resource_hashes: Optional[dict] = None,
    ) -> None:
        """Remove previously registered command files from agent directories.

        When a ``legacy_dir`` is configured, files are removed from
        *both* the canonical and the legacy directory so that orphaned
        commands left behind after an ``integration upgrade`` are
        cleaned up as well.

        Args:
            registered_commands: Dict mapping agent names to command name lists
            project_root: Path to project root
        """
        self._ensure_configs()
        if extension_id and resource_hashes is not None:
            from .extensions._skill_resources import retire_skill_resources

            skill_names = set()
            for agent_name, cmd_names in registered_commands.items():
                config = self.AGENT_CONFIGS.get(agent_name, {})
                if config.get("extension") == "/SKILL.md":
                    skill_names.update(
                        self._compute_output_name(agent_name, name, config)
                        for name in cmd_names if isinstance(name, str)
                    )
            retire_skill_resources(project_root, extension_id, resource_hashes, skill_names)
        for agent_name, cmd_names in registered_commands.items():
            if agent_name not in self.AGENT_CONFIGS:
                continue

            agent_config = self.AGENT_CONFIGS[agent_name]
            commands_dir = self._resolve_agent_dir(
                agent_name, agent_config, project_root,
            )

            # Collect all directories to clean: canonical (or resolved
            # legacy) plus the legacy dir if it exists separately.
            dirs_to_clean = [commands_dir]
            legacy = agent_config.get("legacy_dir")
            if legacy:
                legacy_dir = project_root / legacy
                if legacy_dir.exists() and legacy_dir != commands_dir:
                    dirs_to_clean.append(legacy_dir)

            for cmd_name in cmd_names:
                output_name = self._compute_output_name(
                    agent_name, cmd_name, agent_config
                )

                names_to_clean = [output_name]
                if output_name != cmd_name and self._is_safe_command_name(cmd_name):
                    names_to_clean.append(cmd_name)

                for target_dir in dirs_to_clean:
                    for name in names_to_clean:
                        cmd_file = (
                            target_dir / f"{name}{agent_config['extension']}"
                        )
                        try:
                            self._ensure_inside(cmd_file, target_dir)
                        except ValueError:
                            continue
                        if cmd_file.exists() or cmd_file.is_symlink():
                            from .integrations._file_changes import after_file_change, before_file_change

                            before_file_change(cmd_file, removal=True)
                            cmd_file.unlink()
                            after_file_change(cmd_file)
                            # For SKILL.md agents each command lives in its own
                            # subdirectory (e.g. .agents/skills/speckit-ext-cmd/
                            # SKILL.md).  Remove the parent dir when it becomes
                            # empty to avoid orphaned directories.
                            parent = cmd_file.parent
                            if parent != target_dir and parent.exists():
                                try:
                                    parent.rmdir()
                                except OSError:
                                    pass

                if agent_name == "copilot":
                    prompt_file = (
                        project_root / ".github" / "prompts" / f"{cmd_name}.prompt.md"
                    )
                    if prompt_file.exists():
                        from .integrations._file_changes import after_file_change, before_file_change

                        before_file_change(prompt_file, removal=True)
                        prompt_file.unlink()
                        after_file_change(prompt_file)


# Populate AGENT_CONFIGS after class definition.
# Catches ImportError from circular imports during module loading;
# _configs_loaded stays False so the next explicit access retries.
try:
    CommandRegistrar._ensure_configs()
except ImportError:
    pass

