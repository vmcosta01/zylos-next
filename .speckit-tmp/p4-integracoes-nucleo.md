# PACOTE: Integracoes com agentes: nucleo (base, installer, manifest, lifecycle, comandos)
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/integrations/__init__.py
src/specify_cli/integrations/_capture.py
src/specify_cli/integrations/_catalog_versions.py
src/specify_cli/integrations/_command_scaffold_generation.py
src/specify_cli/integrations/_command_upgrade_layout.py
src/specify_cli/integrations/_commands.py
src/specify_cli/integrations/_file_changes.py
src/specify_cli/integrations/_helpers.py
src/specify_cli/integrations/_lifecycle.py
src/specify_cli/integrations/_registration.py
src/specify_cli/integrations/base.py
src/specify_cli/integrations/command_info.py
src/specify_cli/integrations/command_install.py
src/specify_cli/integrations/command_list.py
src/specify_cli/integrations/command_scaffold.py
src/specify_cli/integrations/command_search.py
src/specify_cli/integrations/command_status.py
src/specify_cli/integrations/command_switch.py
src/specify_cli/integrations/command_uninstall.py
src/specify_cli/integrations/command_upgrade.py
src/specify_cli/integrations/command_use.py
src/specify_cli/integrations/installer.py
src/specify_cli/integrations/manifest.py
src/specify_cli/integrations/catalog/__init__.py
src/specify_cli/integrations/catalog/command_add.py
src/specify_cli/integrations/catalog/command_list.py
src/specify_cli/integrations/catalog/command_remove.py

===== ARQUIVO: src/specify_cli/integrations/__init__.py =====
"""Integration registry and domain API for AI coding assistants.

Each integration is a self-contained subpackage that handles setup/teardown
for a specific AI assistant (Copilot, Claude, Gemini, etc.). CLI adapters live
in ``command_*.py`` modules, with nested catalog commands under ``catalog/``.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Tuple

import yaml
from packaging import version as pkg_version

from .._download_security import MAX_JSON_METADATA_BYTES, read_response_limited
from ..catalogs import CatalogEntry, CatalogStackBase

if TYPE_CHECKING:
    from .base import IntegrationBase

# Maps integration key → IntegrationBase instance.
# Populated by later stages as integrations are migrated.
INTEGRATION_REGISTRY: dict[str, IntegrationBase] = {}


def _register(integration: IntegrationBase) -> None:
    """Register an integration instance in the global registry.

    Raises ``ValueError`` for falsy keys and ``KeyError`` for duplicates.
    """
    key = integration.key
    if not key:
        raise ValueError("Cannot register integration with an empty key.")
    if key in INTEGRATION_REGISTRY:
        raise KeyError(f"Integration with key {key!r} is already registered.")
    INTEGRATION_REGISTRY[key] = integration


def get_integration(key: str) -> IntegrationBase | None:
    """Return the integration for *key*, or ``None`` if not registered."""
    from .installer import dispatch_registry

    scoped = dispatch_registry.get()
    if scoped is not None:
        return scoped.get(key)
    return INTEGRATION_REGISTRY.get(key)


# -- Register built-in integrations --------------------------------------


def _register_builtins() -> None:
    """Register all built-in integrations.

    Package directories use Python-safe identifiers (e.g. ``kiro_cli``,
    ``cursor_agent``).  The user-facing integration key stored in
    ``IntegrationBase.key`` stays hyphenated (``"kiro-cli"``,
    ``"cursor-agent"``) to match the actual CLI tool / binary name that
    users install and invoke.
    """
    # -- Imports (alphabetical) -------------------------------------------
    from .agy import AgyIntegration
    from .alquimia import AlquimiaAIIntegration
    from .amp import AmpIntegration
    from .auggie import AuggieIntegration
    from .bob import BobIntegration
    from .claude import ClaudeIntegration
    from .cline import ClineIntegration
    from .codebuddy import CodebuddyIntegration
    from .codex import CodexIntegration
    from .command_code import CommandCodeIntegration
    from .copilot import CopilotIntegration
    from .cursor_agent import CursorAgentIntegration
    from .devin import DevinIntegration
    from .docker_agent import DockerAgentIntegration
    from .droid import DroidIntegration
    from .dsh import DshIntegration
    from .firebender import FirebenderIntegration
    from .forge import ForgeIntegration
    from .gemini import GeminiIntegration
    from .generic import GenericIntegration
    from .goose import GooseIntegration
    from .grok import GrokIntegration
    from .hermes import HermesIntegration
    from .junie import JunieIntegration
    from .kilocode import KilocodeIntegration
    from .kimi import KimiIntegration
    from .kiro_cli import KiroCliIntegration
    from .lingma import LingmaIntegration
    from .mcode import McodeIntegration
    from .muse import MuseIntegration
    from .none import NoneIntegration
    from .omp import OmpIntegration
    from .opencode import OpencodeIntegration
    from .pi import PiIntegration
    from .qodercli import QodercliIntegration
    from .qwen import QwenIntegration
    from .rovodev import RovodevIntegration
    from .shai import ShaiIntegration
    from .tabnine import TabnineIntegration
    from .trae import TraeIntegration
    from .vibe import VibeIntegration
    from .zcode import ZcodeIntegration
    from .zed import ZedIntegration

    # -- Registration (alphabetical) --------------------------------------
    _register(AgyIntegration())
    _register(AlquimiaAIIntegration())
    _register(AmpIntegration())
    _register(AuggieIntegration())
    _register(BobIntegration())
    _register(ClaudeIntegration())
    _register(ClineIntegration())
    _register(CodebuddyIntegration())
    _register(CodexIntegration())
    _register(CommandCodeIntegration())
    _register(CopilotIntegration())
    _register(CursorAgentIntegration())
    _register(DevinIntegration())
    _register(DockerAgentIntegration())
    _register(DroidIntegration())
    _register(DshIntegration())
    _register(FirebenderIntegration())
    _register(ForgeIntegration())
    _register(GeminiIntegration())
    _register(GenericIntegration())
    _register(GooseIntegration())
    _register(GrokIntegration())
    _register(HermesIntegration())
    _register(JunieIntegration())
    _register(KilocodeIntegration())
    _register(KimiIntegration())
    _register(KiroCliIntegration())
    _register(LingmaIntegration())
    _register(McodeIntegration())
    _register(MuseIntegration())
    _register(NoneIntegration())
    _register(OmpIntegration())
    _register(OpencodeIntegration())
    _register(PiIntegration())
    _register(QodercliIntegration())
    _register(QwenIntegration())
    _register(RovodevIntegration())
    _register(ShaiIntegration())
    _register(TabnineIntegration())
    _register(TraeIntegration())
    _register(VibeIntegration())
    _register(ZcodeIntegration())
    _register(ZedIntegration())


_register_builtins()
BUILTIN_INTEGRATION_KEYS: frozenset[str] = frozenset(INTEGRATION_REGISTRY)


def load_installed_integrations(project_root: Path) -> list[str]:
    """Load trusted project adapters, refreshing derived agent configuration."""
    from .installer import load_installed_integrations as load

    return load(project_root)


# ---------------------------------------------------------------------------
# Errors
# ---------------------------------------------------------------------------

class IntegrationCatalogError(Exception):
    """Raised when a catalog operation fails."""


class IntegrationValidationError(IntegrationCatalogError):
    """Validation error for catalog config or catalog management operations."""


class IntegrationDescriptorError(Exception):
    """Raised when an integration.yml descriptor is invalid."""


def _optional_metadata_error(metadata: dict[str, Any]) -> str | None:
    for field in ("author", "repository", "license"):
        if field in metadata and (
            not isinstance(metadata[field], str) or not metadata[field].strip()
        ):
            return f"{field} must be a non-empty string"
    return None


def _catalog_shape_error(payload: Any) -> Optional[str]:
    """Return a human-readable reason if *payload* is not a valid integration
    catalog document, else ``None``.

    Shared by the fresh-fetch and cache-read paths so both enforce the same
    format contract: a JSON object carrying ``schema_version`` and a mapping
    ``integrations``. Keeping a single validator prevents the two paths from
    drifting (e.g. a cache that skips the ``schema_version`` check and lets an
    older/poisoned payload bypass validation).
    """
    if not isinstance(payload, dict):
        return "expected a JSON object"
    if "schema_version" not in payload or "integrations" not in payload:
        return "missing required 'schema_version' or 'integrations' key"
    if not isinstance(payload.get("integrations"), dict):
        return "'integrations' must be a JSON object"
    from ._catalog_versions import _validated_releases

    for integration_id, entry in payload["integrations"].items():
        if isinstance(entry, dict) and "releases" in entry:
            if entry.get("id", integration_id) != integration_id:
                return f"Integration '{integration_id}' has an inconsistent id."
            try:
                _validated_releases({**entry, "id": integration_id})
            except IntegrationCatalogError as exc:
                return str(exc)
    return None


# ---------------------------------------------------------------------------
# IntegrationCatalogEntry
# ---------------------------------------------------------------------------

@dataclass
class IntegrationCatalogEntry(CatalogEntry):
    """Represents a single catalog source in the catalog stack."""


# ---------------------------------------------------------------------------
# IntegrationCatalog
# ---------------------------------------------------------------------------

class IntegrationCatalog(CatalogStackBase):
    """Manages integration catalog fetching, caching, and searching."""

    DEFAULT_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/integrations/catalog.json"
    )
    COMMUNITY_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/integrations/catalog.community.json"
    )
    CACHE_DURATION = 3600  # 1 hour
    CONFIG_FILENAME = "integration-catalogs.yml"
    ENTRY_CLASS = IntegrationCatalogEntry
    ERROR_TYPE = IntegrationCatalogError
    VALIDATION_ERROR_TYPE = IntegrationValidationError

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.cache_dir = project_root / ".specify" / "integrations" / ".cache"

    def get_active_catalogs(self) -> List[IntegrationCatalogEntry]:
        """Return the ordered list of active integration catalogs.

        Resolution:
        1. ``SPECKIT_INTEGRATION_CATALOG_URL`` env var
        2. Project ``.specify/integration-catalogs.yml``
        3. User ``~/.specify/integration-catalogs.yml``
        4. Built-in defaults (built-in + community)
        """
        import sys

        env_value = os.environ.get("SPECKIT_INTEGRATION_CATALOG_URL", "").strip()
        if env_value:
            self._validate_catalog_url(env_value)
            if env_value != self.DEFAULT_CATALOG_URL:
                if not getattr(self, "_non_default_catalog_warning_shown", False):
                    print(
                        "Warning: Using non-default integration catalog. "
                        "Only use catalogs from sources you trust.",
                        file=sys.stderr,
                    )
                    self._non_default_catalog_warning_shown = True
            return [
                IntegrationCatalogEntry(
                    url=env_value,
                    name="custom",
                    priority=1,
                    install_allowed=True,
                    description="Custom catalog via SPECKIT_INTEGRATION_CATALOG_URL",
                )
            ]

        project_cfg = self.project_root / ".specify" / self.CONFIG_FILENAME
        catalogs = self._load_catalog_config(project_cfg)
        if catalogs is not None:
            return catalogs

        user_cfg = Path.home() / ".specify" / self.CONFIG_FILENAME
        catalogs = self._load_catalog_config(user_cfg)
        if catalogs is not None:
            return catalogs

        return [
            IntegrationCatalogEntry(
                url=self.DEFAULT_CATALOG_URL,
                name="default",
                priority=1,
                install_allowed=True,
                description="Built-in catalog of installable integrations",
            ),
            IntegrationCatalogEntry(
                url=self.COMMUNITY_CATALOG_URL,
                name="community",
                priority=2,
                install_allowed=False,
                description="Community-contributed integrations (discovery only)",
            ),
        ]

    # -- Fetching ---------------------------------------------------------

    def _fetch_single_catalog(
        self,
        entry: IntegrationCatalogEntry,
        force_refresh: bool = False,
    ) -> Dict[str, Any]:
        """Fetch one catalog, with per-URL caching."""
        import urllib.error

        url_hash = hashlib.sha256(entry.url.encode()).hexdigest()[:16]
        cache_file = self.cache_dir / f"catalog-{url_hash}.json"
        cache_meta = self.cache_dir / f"catalog-{url_hash}-metadata.json"

        if not force_refresh and cache_file.exists() and cache_meta.exists():
            try:
                meta = json.loads(cache_meta.read_text(encoding="utf-8"))
                cached_at = datetime.fromisoformat(meta.get("cached_at", ""))
                if cached_at.tzinfo is None:
                    cached_at = cached_at.replace(tzinfo=timezone.utc)
                age = (datetime.now(timezone.utc) - cached_at).total_seconds()
                if age < self.CACHE_DURATION:
                    cached = json.loads(cache_file.read_text(encoding="utf-8"))
                    # A poisoned/older-format cache must clear the SAME shape
                    # contract as a fresh fetch (via the shared validator) —
                    # otherwise a payload like [], {"integrations": []}, or one
                    # missing "schema_version" is returned and later crashes on
                    # .items()/.get() or silently bypasses the format contract.
                    # The ValueError is caught just below, which drops the
                    # corrupt cache and refetches from source.
                    shape_error = _catalog_shape_error(cached)
                    if shape_error is not None:
                        raise ValueError(f"cached catalog has invalid shape: {shape_error}")
                    return cached
            except (json.JSONDecodeError, ValueError, KeyError, TypeError, AttributeError, OSError, UnicodeError):
                # Cache is invalid or stale metadata; delete and refetch from source.
                try:
                    cache_file.unlink(missing_ok=True)
                    cache_meta.unlink(missing_ok=True)
                except OSError:
                    pass  # Cache cleanup is best-effort; ignore deletion failures.

        try:
            from specify_cli.authentication.http import open_url

            def _validate_redirect(_old_url: str, new_url: str) -> None:
                self._validate_catalog_url(new_url)

            with open_url(
                entry.url, timeout=10, redirect_validator=_validate_redirect
            ) as resp:
                # Validate final URL after redirects
                final_url = resp.geturl()
                if final_url != entry.url:
                    self._validate_catalog_url(final_url)
                catalog_data = json.loads(
                    read_response_limited(
                        resp,
                        max_bytes=MAX_JSON_METADATA_BYTES,
                        error_type=IntegrationCatalogError,
                        label=f"catalog from {entry.url}",
                    ).decode("utf-8")
                )

            shape_error = _catalog_shape_error(catalog_data)
            if shape_error is not None:
                raise IntegrationCatalogError(
                    f"Invalid catalog format from {entry.url}: {shape_error}"
                )

            try:
                self.cache_dir.mkdir(parents=True, exist_ok=True)
                cache_file.write_text(json.dumps(catalog_data, indent=2), encoding="utf-8")
                cache_meta.write_text(
                    json.dumps(
                        {
                            "cached_at": datetime.now(timezone.utc).isoformat(),
                            "catalog_url": entry.url,
                        },
                        indent=2,
                    ),
                    encoding="utf-8",
                )
            except OSError:
                pass  # Cache is best-effort; proceed with fetched data
            return catalog_data

        except urllib.error.URLError as exc:
            raise IntegrationCatalogError(
                f"Failed to fetch catalog from {entry.url}: {exc}"
            )
        except UnicodeDecodeError as exc:
            # A non-UTF-8 response body fails at .decode() before json.loads()
            # ever runs, so JSONDecodeError below does not cover it (the two are
            # sibling ValueError subclasses, not parent/child). Without this the
            # raw UnicodeDecodeError escapes _get_merged_integrations()'s
            # "warn and skip this catalog" handler and kills the whole command.
            raise IntegrationCatalogError(
                f"Catalog from {entry.url} is not valid UTF-8: {exc}"
            )
        except json.JSONDecodeError as exc:
            raise IntegrationCatalogError(
                f"Invalid JSON in catalog from {entry.url}: {exc}"
            )

    def _get_merged_integrations(
        self, force_refresh: bool = False
    ) -> List[Dict[str, Any]]:
        """Fetch and merge integrations from all active catalogs.

        Catalogs are processed in the order returned by
        :meth:`get_active_catalogs`.  On conflicts, the first catalog in that
        order wins (lower numeric priority = higher precedence).  Each dict is
        annotated with ``_catalog_name`` and ``_install_allowed``.
        """
        import sys

        active = self.get_active_catalogs()
        merged: Dict[str, Dict[str, Any]] = {}
        any_success = False

        for entry in active:
            try:
                data = self._fetch_single_catalog(entry, force_refresh)
                any_success = True
            except IntegrationCatalogError as exc:
                print(
                    f"Warning: Could not fetch catalog '{entry.name}': {exc}",
                    file=sys.stderr,
                )
                continue

            for integ_id, integ_data in data.get("integrations", {}).items():
                if not isinstance(integ_data, dict):
                    continue
                if integ_id not in merged:
                    merged[integ_id] = {
                        **integ_data,
                        "id": integ_id,
                        "_declared_id": integ_data.get("id", integ_id),
                        "_catalog_name": entry.name,
                        "_install_allowed": entry.install_allowed,
                    }

        if not any_success and active:
            raise IntegrationCatalogError(
                "Failed to fetch any integration catalog"
            )

        return list(merged.values())

    # -- Search / info ----------------------------------------------------

    def search(
        self,
        query: Optional[str] = None,
        tag: Optional[str] = None,
        author: Optional[str] = None,
    ) -> List[Dict[str, Any]]:
        """Search catalogs for integrations matching the given filters."""
        results: List[Dict[str, Any]] = []
        for item in self._get_merged_integrations():
            author_val = item.get("author", "")
            if not isinstance(author_val, str):
                author_val = str(author_val) if author_val is not None else ""
            if author and author_val.lower() != author.lower():
                continue
            if tag:
                raw_tags = item.get("tags", [])
                tags_list = raw_tags if isinstance(raw_tags, list) else []
                if tag.lower() not in [t.lower() for t in tags_list if isinstance(t, str)]:
                    continue
            if query:
                raw_tags = item.get("tags", [])
                tags_list = raw_tags if isinstance(raw_tags, list) else []
                name_val = item.get("name", "")
                desc_val = item.get("description", "")
                id_val = item.get("id", "")
                haystack = " ".join(
                    [
                        str(name_val) if name_val else "",
                        str(desc_val) if desc_val else "",
                        str(id_val) if id_val else "",
                    ]
                    + [t for t in tags_list if isinstance(t, str)]
                ).lower()
                if query.lower() not in haystack:
                    continue
            results.append(item)
        return results

    def get_integration_info(
        self, integration_id: str, version: str | None = None
    ) -> Optional[Dict[str, Any]]:
        """Return current or exact-version metadata from the winning catalog."""
        from ._catalog_versions import select_release

        for item in self._get_merged_integrations():
            if item["id"] == integration_id:
                return select_release(item, version)
        return None

    def get_integration_versions(self, integration_id: str) -> list[str]:
        """Return the current and historical versions from the winning catalog."""
        from ._catalog_versions import available_versions

        for item in self._get_merged_integrations():
            if item["id"] == integration_id:
                return available_versions(item)
        return []

    # -- Cache management -------------------------------------------------

    def clear_cache(self) -> None:
        """Remove all cached catalog files."""
        if self.cache_dir.exists():
            for pattern in ("catalog-*.json", "catalog-*-metadata.json"):
                for f in self.cache_dir.glob(pattern):
                    f.unlink(missing_ok=True)

    # -- Catalog-source management ----------------------------------------

    def get_catalog_configs(self) -> List[Dict[str, Any]]:
        """Return the active catalog stack as a list of dicts.

        Thin adapter over :meth:`get_active_catalogs` that yields plain dicts
        suitable for CLI rendering and JSON-like consumers.
        """
        return [
            {
                "name": e.name,
                "url": e.url,
                "priority": e.priority,
                "install_allowed": e.install_allowed,
                "description": e.description,
            }
            for e in self.get_active_catalogs()
        ]

    def get_project_catalog_configs(self) -> Optional[List[Dict[str, Any]]]:
        """Return removable project-level catalog config entries, if configured."""
        config_path = self.project_root / ".specify" / self.CONFIG_FILENAME
        entries = self._load_catalog_config(config_path)
        if entries is None:
            return None
        return [
            {
                "name": e.name,
                "url": e.url,
                "priority": e.priority,
                "install_allowed": e.install_allowed,
                "description": e.description,
            }
            for e in entries
        ]

    def add_catalog(self, url: str, name: Optional[str] = None) -> str:
        """Add a catalog source to the project-level config file.

        The URL is normalized (whitespace stripped) and validated before being
        written. An existing URL is unchanged when no name is supplied or the
        supplied name matches; a different explicit name is rejected. Priority
        is derived as ``max(existing) + 1`` so the new entry sorts last in the
        resolution order unless the user edits the file manually.
        """
        url = url.strip()
        if not url:
            raise IntegrationValidationError("Catalog URL must be non-empty.")
        self._validate_catalog_url(url)
        config_path = self.project_root / ".specify" / self.CONFIG_FILENAME

        data: Dict[str, Any] = {"catalogs": []}
        if config_path.exists():
            try:
                raw = yaml.safe_load(config_path.read_text(encoding="utf-8"))
            except (yaml.YAMLError, OSError, UnicodeError) as exc:
                raise IntegrationValidationError(
                    f"Failed to read catalog config {config_path}: {exc}"
                ) from exc
            if raw is None:
                raw = {}
            if not isinstance(raw, dict):
                raise IntegrationValidationError(
                    f"Catalog config file {config_path} is corrupted "
                    "(expected a mapping)."
                )
            data = raw

        catalogs = data.get("catalogs", [])
        if not isinstance(catalogs, list):
            raise IntegrationValidationError(
                f"Catalog config {config_path} has invalid 'catalogs' value: "
                "must be a list."
            )

        # Validate each existing entry before mutating anything. Fail fast so
        # we don't silently preserve a corrupt sibling entry or derive a new
        # priority from a bogus value.
        normalized_name = str(name).strip() if name is not None else ""
        existing_priorities: List[int] = []
        valid_catalog_count = 0
        for idx, cat in enumerate(catalogs):
            if not isinstance(cat, dict):
                raise IntegrationValidationError(
                    f"Invalid catalog entry at index {idx} in {config_path}: "
                    f"expected a mapping, got {type(cat).__name__}."
                )
            existing_url = str(cat.get("url", "")).strip()
            if not existing_url:
                continue
            # Re-run the same URL validation used when loading, so a corrupt
            # entry surfaces here instead of at the next `integration` call.
            try:
                self._validate_catalog_url(existing_url)
            except IntegrationCatalogError as exc:
                raise IntegrationValidationError(
                    f"Invalid catalog entry at index {idx} in {config_path}: {exc}"
                ) from exc
            if existing_url == url:
                generated_name = f"catalog-{valid_catalog_count + 1}"
                existing_name = str(cat.get("name") or generated_name).strip()
                if not normalized_name or existing_name == normalized_name:
                    self._load_catalog_config(config_path)
                    return "unchanged"
                raise IntegrationValidationError(
                    f"Catalog URL already configured: {url}"
                )
            valid_catalog_count += 1
            if "priority" in cat:
                raw_priority = cat.get("priority")
                if isinstance(raw_priority, bool):
                    raise IntegrationValidationError(
                        f"Invalid catalog entry at index {idx} in {config_path}: "
                        f"'priority' must be an integer, got "
                        f"{type(raw_priority).__name__}."
                    )
                try:
                    normalized_priority = int(raw_priority)
                except (TypeError, ValueError, OverflowError):
                    # OverflowError: int(float("inf")) — a ``priority: .inf``.
                    raise IntegrationValidationError(
                        f"Invalid catalog entry at index {idx} in {config_path}: "
                        f"'priority' must be an integer, got "
                        f"{raw_priority!r}."
                    ) from None
                existing_priorities.append(normalized_priority)
            else:
                # Match `_load_catalog_config()`'s defaulting rule so the new
                # entry still sorts after implicit-priority siblings.
                existing_priorities.append(idx + 1)
        max_priority = max(existing_priorities, default=0)
        generated_name = f"catalog-{valid_catalog_count + 1}"
        catalogs.append(
            {
                "name": normalized_name or generated_name,
                "url": url,
                "priority": max_priority + 1,
                "install_allowed": True,
                "description": "",
            }
        )
        data["catalogs"] = catalogs

        config_path.parent.mkdir(parents=True, exist_ok=True)
        with open(config_path, "w", encoding="utf-8") as f:
            yaml.dump(
                data,
                f,
                default_flow_style=False,
                sort_keys=False,
                allow_unicode=True,
            )
        return "added"

    def remove_catalog(self, index: int) -> str:
        """Remove a catalog source by 0-based index.

        ``index`` is interpreted in the same display order shown by
        ``integration catalog list`` (i.e. sorted ascending by priority,
        with missing priority defaulting to ``yaml_index + 1``, matching
        ``_load_catalog_config()``). This way, the index a user sees in
        ``catalog list`` is the index they pass to ``catalog remove``,
        even if the underlying YAML lists entries in a different order
        from how they sort by priority.

        Returns the removed catalog's name.
        """
        if os.environ.get("SPECKIT_INTEGRATION_CATALOG_URL", "").strip():
            raise IntegrationValidationError(
                "The active catalog comes from SPECKIT_INTEGRATION_CATALOG_URL. "
                "Unset that variable to remove a project catalog source."
            )

        config_path = self.project_root / ".specify" / self.CONFIG_FILENAME
        if not config_path.exists():
            raise IntegrationValidationError("No catalog config file found.")

        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError) as exc:
            raise IntegrationValidationError(
                f"Failed to read catalog config {config_path}: {exc}"
            ) from exc
        if data is None:
            data = {}
        if not isinstance(data, dict):
            raise IntegrationValidationError(
                f"Catalog config file {config_path} is corrupted "
                "(expected a mapping)."
            )

        catalogs = data.get("catalogs", [])
        if not isinstance(catalogs, list):
            raise IntegrationValidationError(
                f"Catalog config {config_path} has invalid 'catalogs' value: "
                "must be a list."
            )

        if not catalogs:
            # An empty list is the kind of state that only happens if the
            # user hand-edited the file; our own `remove_catalog` deletes
            # the file when the last entry is popped. Surface a clear
            # message instead of `out of range (0--1)`.
            raise IntegrationValidationError(
                "Catalog config contains no catalog entries."
            )

        # Map displayed index -> raw YAML index using the same priority
        # defaulting as ``_load_catalog_config``. We deliberately stay
        # tolerant here (no new validation errors) because the goal is
        # only to mirror the order shown by ``catalog list``; entries
        # that ``_load_catalog_config`` would have rejected outright
        # would have failed ``catalog list`` already.
        def _is_removable_catalog_entry(item: Any) -> bool:
            if not isinstance(item, dict):
                return False
            raw_url = item.get("url")
            if raw_url is None:
                return False
            return bool(str(raw_url).strip())

        priority_pairs: List[Tuple[int, int]] = []
        for yaml_idx, item in enumerate(catalogs):
            if not _is_removable_catalog_entry(item):
                continue

            raw_priority = item.get("priority", yaml_idx + 1)
            if isinstance(raw_priority, bool):
                priority = yaml_idx + 1
            else:
                try:
                    priority = int(raw_priority)
                except (TypeError, ValueError, OverflowError):
                    # OverflowError: int(float("inf")) — a ``priority: .inf``.
                    priority = yaml_idx + 1
            priority_pairs.append((priority, yaml_idx))
        if not priority_pairs:
            raise IntegrationValidationError(
                "Catalog config contains no removable catalog entries."
            )
        # Stable sort: ties keep their YAML order, matching list-view ordering.
        priority_pairs.sort(key=lambda p: p[0])
        display_order: List[int] = [yaml_idx for _, yaml_idx in priority_pairs]

        if index < 0 or index >= len(display_order):
            raise IntegrationValidationError(
                f"Catalog index {index} out of range (0-{len(display_order) - 1})."
            )

        target_yaml_idx = display_order[index]
        removed = catalogs.pop(target_yaml_idx)

        if any(_is_removable_catalog_entry(item) for item in catalogs):
            data["catalogs"] = catalogs
            with open(config_path, "w", encoding="utf-8") as f:
                yaml.dump(
                    data,
                    f,
                    default_flow_style=False,
                    sort_keys=False,
                    allow_unicode=True,
                )
        else:
            # Removing the final entry: delete the config file rather than
            # leaving behind an empty `catalogs:` list. `_load_catalog_config`
            # treats an empty list as an error, so leaving the file would
            # break every subsequent `integration` command until the user
            # manually deletes `.specify/integration-catalogs.yml`.
            # Deleting the file lets the project fall back to built-in
            # defaults, which matches the behavior before any
            # `catalog add` was ever run.
            try:
                config_path.unlink(missing_ok=True)
            except OSError as exc:
                raise IntegrationValidationError(
                    f"Failed to delete catalog config {config_path}: {exc}"
                ) from exc

        fallback_name = f"catalog-{index + 1}"
        if isinstance(removed, dict):
            removed_name = removed.get("name")
            if removed_name is not None:
                normalized_name = str(removed_name).strip()
                if normalized_name:
                    return normalized_name

            removed_url = removed.get("url")
            if removed_url is not None:
                normalized_url = str(removed_url).strip()
                if normalized_url:
                    return normalized_url
        return fallback_name


# ---------------------------------------------------------------------------
# IntegrationDescriptor  (integration.yml)
# ---------------------------------------------------------------------------

class IntegrationDescriptor:
    """Loads and validates an ``integration.yml`` descriptor.

    The descriptor mirrors ``extension.yml`` and ``preset.yml``::

        schema_version: "1.0"
        integration:
          id: "my-agent"
          name: "My Agent"
          version: "1.0.0"
          description: "Integration for My Agent"
          author: "my-org"
        requires:
          speckit_version: ">=0.6.0"
          tools: [...]

    Optional legacy ``provides`` metadata is validated but is not an adapter
    command inventory. Commands are rendered from the host's shared templates.
    """

    SCHEMA_VERSION = "1.0"
    REQUIRED_TOP_LEVEL = ["schema_version", "integration", "requires"]

    def __init__(self, descriptor_path: Path) -> None:
        self.path = descriptor_path
        self.data = self._load(descriptor_path)
        self._validate()

    # -- Loading ----------------------------------------------------------

    @staticmethod
    def _load(path: Path) -> dict:
        try:
            text = path.read_text(encoding="utf-8")
        except FileNotFoundError:
            raise IntegrationDescriptorError(f"Descriptor not found: {path}")
        except (OSError, UnicodeError) as exc:
            raise IntegrationDescriptorError(
                f"Unable to read descriptor {path}: {exc}"
            )
        try:
            # ``safe_load`` returns None for BOTH an empty document and an
            # explicit null scalar (``null``, ``~``, ``Null``, ``NULL``), so it
            # cannot tell them apart on its own. ``compose`` yields no node
            # only for a genuinely empty document.
            node = yaml.compose(text)
            data = yaml.safe_load(text)
            is_empty_document = node is None or (
                data is None
                and isinstance(node, yaml.nodes.ScalarNode)
                and node.value == ""
                and node.start_mark.index == node.end_mark.index
            )
        except yaml.YAMLError as exc:
            raise IntegrationDescriptorError(f"Invalid YAML in {path}: {exc}")
        # Only a genuinely EMPTY document becomes an empty mapping, so its
        # missing-field errors are reported. Every non-mapping document --
        # including an explicit ``null``/``~`` and the falsy shapes ``[]``,
        # ``false``, ``0``, ``''`` that a plain ``or {}`` would mask -- must
        # reach ``_validate`` unchanged so it reports the wrong descriptor
        # shape, like the truthy twins (``- a``, ``hello``) already do.
        if is_empty_document:
            data = {}
        return data

    # -- Validation -------------------------------------------------------

    def _validate(self) -> None:
        if not isinstance(self.data, dict):
            raise IntegrationDescriptorError(
                f"Descriptor root must be a YAML mapping, got {type(self.data).__name__}"
            )
        for field in self.REQUIRED_TOP_LEVEL:
            if field not in self.data:
                raise IntegrationDescriptorError(
                    f"Missing required field: {field}"
                )

        if self.data["schema_version"] != self.SCHEMA_VERSION:
            raise IntegrationDescriptorError(
                f"Unsupported schema version: {self.data['schema_version']} "
                f"(expected {self.SCHEMA_VERSION})"
            )

        integ = self.data["integration"]
        if not isinstance(integ, dict):
            raise IntegrationDescriptorError(
                "'integration' must be a mapping"
            )
        for field in ("id", "name", "version", "description"):
            if field not in integ:
                raise IntegrationDescriptorError(
                    f"Missing integration.{field}"
                )
            if not isinstance(integ[field], str):
                raise IntegrationDescriptorError(
                    f"integration.{field} must be a string, got {type(integ[field]).__name__}"
                )

        optional_error = _optional_metadata_error(integ)
        if optional_error:
            raise IntegrationDescriptorError(f"integration.{optional_error}")

        if not re.match(r"^[a-z0-9-]+$", integ["id"]):
            raise IntegrationDescriptorError(
                f"Invalid integration ID '{integ['id']}': "
                "must be lowercase alphanumeric with hyphens only"
            )

        try:
            pkg_version.Version(integ["version"])
        except (pkg_version.InvalidVersion, TypeError):
            raise IntegrationDescriptorError(
                f"Invalid version '{integ['version']}'"
            )

        requires = self.data["requires"]
        if not isinstance(requires, dict):
            raise IntegrationDescriptorError(
                "'requires' must be a mapping"
            )
        if "speckit_version" not in requires:
            raise IntegrationDescriptorError(
                "Missing requires.speckit_version"
            )
        if not isinstance(requires["speckit_version"], str) or not requires["speckit_version"].strip():
            raise IntegrationDescriptorError(
                "requires.speckit_version must be a non-empty string"
            )
        from packaging.specifiers import InvalidSpecifier, SpecifierSet

        try:
            SpecifierSet(requires["speckit_version"])
        except InvalidSpecifier as exc:
            raise IntegrationDescriptorError(
                f"Invalid requires.speckit_version: {exc}"
            ) from exc
        tools = requires.get("tools")
        if tools is not None:
            if not isinstance(tools, list):
                raise IntegrationDescriptorError(
                    "requires.tools must be a list"
                )
            for tool in tools:
                if not isinstance(tool, dict):
                    raise IntegrationDescriptorError(
                        "Each requires.tools entry must be a mapping"
                    )
                tool_name = tool.get("name")
                if not isinstance(tool_name, str) or not tool_name.strip():
                    raise IntegrationDescriptorError(
                        "requires.tools entry 'name' must be a non-empty string"
                    )
                if "required" in tool and not isinstance(tool["required"], bool):
                    raise IntegrationDescriptorError(
                        "requires.tools entry 'required' must be a boolean"
                    )
                if "version" in tool:
                    if not isinstance(tool["version"], str):
                        raise IntegrationDescriptorError(
                            "requires.tools entry 'version' must be a string"
                        )
                    try:
                        SpecifierSet(tool["version"])
                    except InvalidSpecifier as exc:
                        raise IntegrationDescriptorError(
                            f"Invalid requires.tools version: {exc}"
                        ) from exc

        provides = self.data.get("provides", {})
        if not isinstance(provides, dict):
            raise IntegrationDescriptorError(
                "'provides' must be a mapping"
            )
        commands = provides.get("commands", [])
        scripts = provides.get("scripts", [])
        if "commands" in provides and not isinstance(commands, list):
            raise IntegrationDescriptorError(
                "Invalid provides.commands: expected a list"
            )
        if "scripts" in provides and not isinstance(scripts, list):
            raise IntegrationDescriptorError(
                "Invalid provides.scripts: expected a list"
            )
        for cmd in commands:
            if not isinstance(cmd, dict):
                raise IntegrationDescriptorError(
                    "Each command entry must be a mapping"
                )
            if "name" not in cmd or "file" not in cmd:
                raise IntegrationDescriptorError(
                    "Command entry missing 'name' or 'file'"
                )
            cmd_name = cmd["name"]
            cmd_file = cmd["file"]
            if not isinstance(cmd_name, str) or not cmd_name.strip():
                raise IntegrationDescriptorError(
                    "Command entry 'name' must be a non-empty string"
                )
            if not isinstance(cmd_file, str) or not cmd_file.strip():
                raise IntegrationDescriptorError(
                    "Command entry 'file' must be a non-empty string"
                )
            if os.path.isabs(cmd_file) or ".." in Path(cmd_file).parts or Path(cmd_file).drive or Path(cmd_file).anchor:
                raise IntegrationDescriptorError(
                    f"Command entry 'file' must be a relative path without '..': {cmd_file}"
                )
        for script_entry in scripts:
            if not isinstance(script_entry, str) or not script_entry.strip():
                raise IntegrationDescriptorError(
                    "Script entry must be a non-empty string"
                )
            if os.path.isabs(script_entry) or ".." in Path(script_entry).parts or Path(script_entry).drive or Path(script_entry).anchor:
                raise IntegrationDescriptorError(
                    f"Script entry must be a relative path without '..': {script_entry}"
                )

    # -- Property accessors -----------------------------------------------

    @property
    def id(self) -> str:
        return self.data["integration"]["id"]

    @property
    def name(self) -> str:
        return self.data["integration"]["name"]

    @property
    def version(self) -> str:
        return self.data["integration"]["version"]

    @property
    def description(self) -> str:
        return self.data["integration"]["description"]

    @property
    def requires_speckit_version(self) -> str:
        return self.data["requires"]["speckit_version"]

    @property
    def commands(self) -> List[Dict[str, Any]]:
        return self.data.get("provides", {}).get("commands", [])

    @property
    def scripts(self) -> List[str]:
        return self.data.get("provides", {}).get("scripts", [])

    @property
    def tools(self) -> List[Dict[str, Any]]:
        return self.data.get("requires", {}).get("tools") or []

    def get_hash(self) -> str:
        """SHA-256 hash of the descriptor file."""
        h = hashlib.sha256()
        with open(self.path, "rb") as fh:
            for chunk in iter(lambda: fh.read(8192), b""):
                h.update(chunk)
        return f"sha256:{h.hexdigest()}"


===== ARQUIVO: src/specify_cli/integrations/_capture.py =====
"""Bounded capture of an integration CLI's stdout and stderr.

``subprocess.run(capture_output=True)`` buffers everything a process writes,
decodes it with the locale encoding, and loses the output on a timeout. Captured
workflow dispatch needs the opposite on all three: a per-stream byte cap, a
fixed UTF-8 decoding, and whatever was read before a timeout or interruption.
"""

from __future__ import annotations

import codecs
import os
import signal
import subprocess
import threading
import time
from collections.abc import Iterator, Sequence
from contextlib import contextmanager
from dataclasses import dataclass
from typing import Any

DEFAULT_CAPTURE_MAX_BYTES = 1024 * 1024
UNLIMITED_CAPTURE = -1

_READ_CHUNK_BYTES = 64 * 1024
# After a kill, a descendant that inherited the pipes can keep them open; wait
# this long for end-of-file before returning what has been read so far.
_DRAIN_GRACE_SECONDS = 2.0


def capture_max_bytes_is_valid(value: Any) -> bool:
    """Return whether *value* is a positive int or ``-1`` (unlimited).

    bool is a subclass of int, but ``capture_max_bytes: true`` is a config
    error rather than a one-byte limit, so it is rejected explicitly.
    """
    if isinstance(value, bool) or not isinstance(value, int):
        return False
    return value > 0 or value == UNLIMITED_CAPTURE


@dataclass(frozen=True)
class CapturedProcess:
    """Outcome of one captured process.

    ``stdout_truncated``/``stderr_truncated`` report size-based truncation
    only. Output can also be incomplete because the process was stopped;
    ``timed_out`` and ``interrupted`` report that separately.
    """

    exit_code: int
    stdout: str
    stderr: str
    stdout_truncated: bool = False
    stderr_truncated: bool = False
    timed_out: bool = False
    interrupted: bool = False

    def as_dispatch_result(self) -> dict[str, Any]:
        """Return the ``dispatch_command`` result dict for this process."""
        return {
            "exit_code": self.exit_code,
            "stdout": self.stdout,
            "stderr": self.stderr,
            "stdout_truncated": self.stdout_truncated,
            "stderr_truncated": self.stderr_truncated,
            "timed_out": self.timed_out,
            "interrupted": self.interrupted,
        }


class _Sink:
    """Retain at most *limit* bytes of a stream; count the rest as truncated."""

    def __init__(self, limit: int) -> None:
        self._limit = limit
        self._data = bytearray()
        self._truncated = False
        self._lock = threading.Lock()

    def feed(self, chunk: bytes) -> None:
        with self._lock:
            if self._limit != UNLIMITED_CAPTURE:
                room = self._limit - len(self._data)
                if len(chunk) > room:
                    self._truncated = True
                    chunk = chunk[:room]
            self._data += chunk

    def snapshot(self) -> tuple[bytes, bool]:
        with self._lock:
            return bytes(self._data), self._truncated


def _drain(pipe: Any, sink: _Sink) -> None:
    """Read *pipe* to end-of-file, including past the sink's limit.

    Reading continues after the cap so the process never blocks writing to a
    full pipe; the sink discards what it does not retain.
    """
    try:
        while chunk := pipe.read1(_READ_CHUNK_BYTES):
            sink.feed(chunk)
    except (OSError, ValueError):
        pass
    finally:
        try:
            pipe.close()
        except OSError:
            pass


# How often a reader join checks whether the capture was cancelled.
_JOIN_POLL_SECONDS = 0.1


def _join(
    readers: Sequence[threading.Thread],
    deadline: float | None,
    cancelled: Any = None,
) -> bool:
    """Join *readers* until *deadline*; return whether all reached end-of-file.

    When *cancelled* is given, it is polled while waiting, and the join stops
    early, returning False, once it returns true.
    """
    for reader in readers:
        while reader.is_alive():
            if cancelled is not None and cancelled():
                return False
            if deadline is None:
                wait = None if cancelled is None else _JOIN_POLL_SECONDS
            else:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    return False
                wait = (
                    remaining
                    if cancelled is None
                    else min(remaining, _JOIN_POLL_SECONDS)
                )
            reader.join(wait)
    return True


# Windows process creation flag; not exported by ``subprocess``.
_CREATE_SUSPENDED = 0x00000004


class _ProcessTree:
    """Run a process so that it and its process group or job can be killed.

    Killing only the CLI would leave the tools it started running, still
    changing the project and holding the pipes open after the step has
    failed. On POSIX the CLI leads a new session and its process group is
    killed; on Windows it runs inside a job object that is terminated. The
    boundary is that group or job, not every descendant: a process that
    moves to another session or process group (POSIX) or breaks away from
    the job (Windows), as a daemonising helper can, survives the kill.
    A separate session also keeps the terminal's Ctrl+C from reaching the CLI
    directly: the interrupt is handled here, by killing the group or job.
    """

    def __init__(self, args: Sequence[str], cwd: str | None) -> None:
        isolation: dict[str, Any] = (
            {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP | _CREATE_SUSPENDED}
            if os.name == "nt"
            else {"start_new_session": True}
        )
        self.proc = subprocess.Popen(
            args,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            cwd=cwd,
            **isolation,
        )
        self._job: Any = None
        if os.name == "nt":
            try:
                self._job = _start_in_job(self.proc)
            except BaseException:
                # Fail closed: a CLI whose descendants could not be killed
                # never runs.
                self.proc.kill()
                self.proc.wait()
                for pipe in (self.proc.stdout, self.proc.stderr):
                    if pipe is not None:
                        pipe.close()
                raise

        self._lock = threading.Lock()
        # Set when another thread kills the tree through interrupt().
        self.interrupted = False

    def _send_kill(self) -> None:
        if self._job is not None:
            _windows().TerminateJobObject(self._job, 1)
        elif os.name != "nt":
            try:
                os.killpg(self.proc.pid, signal.SIGKILL)
            except OSError:
                pass
        try:
            self.proc.kill()
        except OSError:
            pass

    def interrupt(self) -> None:
        """Kill the process group or job from another thread.

        The thread running the capture sees the process exit and reports
        the capture as interrupted.
        """
        with self._lock:
            self.interrupted = True
            self._send_kill()

    def kill(self) -> None:
        """Kill the process group or job, then reap the process."""
        with self._lock:
            self._send_kill()
        self.proc.wait()

    def close(self) -> None:
        with self._lock:
            if self._job is not None:
                _windows().CloseHandle(self._job)
                self._job = None


# Captures running in any thread, so an interrupt of the main thread can
# reach the ones running in worker threads; see cancel_captures().
_active_lock = threading.Lock()
_active: set[_ProcessTree] = set()
_cancelling = 0


def _register(tree: _ProcessTree) -> None:
    with _active_lock:
        _active.add(tree)
        cancelling = _cancelling > 0
    if cancelling:
        tree.interrupt()


def _unregister(tree: _ProcessTree) -> None:
    with _active_lock:
        _active.discard(tree)


@contextmanager
def cancel_captures() -> Iterator[None]:
    """Kill every running capture, and any that starts, until the block ends.

    Ctrl+C raises ``KeyboardInterrupt`` in the main thread only, and a
    captured CLI runs in its own session or job, so it does not receive the
    terminal's Ctrl+C either. When the main thread is interrupted while
    worker threads run captures, wait for those workers inside this block:
    their captures are killed and report ``interrupted``, and a capture that
    starts meanwhile is killed as soon as it is registered.
    """
    global _cancelling
    with _active_lock:
        _cancelling += 1
        trees = list(_active)
    try:
        for tree in trees:
            tree.interrupt()
        yield
    finally:
        with _active_lock:
            _cancelling -= 1


@contextmanager
def _deferred_interrupt() -> Iterator[list[int]]:
    """Record Ctrl+C instead of raising it until cleanup is in place.

    A ``KeyboardInterrupt`` raised after ``Popen`` returned but before the
    code that kills the process on interruption would leave the CLI running
    in its own session (POSIX) or suspended outside its job (Windows).
    Within this block a SIGINT is appended to the yielded list; the caller
    treats a non-empty list as an interruption. Only the main thread
    receives SIGINT, and only Python's default handler is replaced, so a
    custom or ignoring handler keeps its behaviour.
    """
    pending: list[int] = []
    if (
        threading.current_thread() is not threading.main_thread()
        or signal.getsignal(signal.SIGINT) is not signal.default_int_handler
    ):
        yield pending
        return
    previous = signal.signal(
        signal.SIGINT, lambda signum, frame: pending.append(signum)
    )
    try:
        yield pending
    finally:
        signal.signal(signal.SIGINT, previous)


_kernel32: Any = None


def _windows() -> Any:
    """Return kernel32 with the signatures the job-object helpers use."""
    global _kernel32
    if _kernel32 is None:
        import ctypes
        from ctypes import wintypes

        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        signatures = {
            "CreateJobObjectW": ((wintypes.LPVOID, wintypes.LPCWSTR), wintypes.HANDLE),
            "AssignProcessToJobObject": (
                (wintypes.HANDLE, wintypes.HANDLE),
                wintypes.BOOL,
            ),
            "TerminateJobObject": ((wintypes.HANDLE, wintypes.UINT), wintypes.BOOL),
            "CreateToolhelp32Snapshot": (
                (wintypes.DWORD, wintypes.DWORD),
                wintypes.HANDLE,
            ),
            "Thread32First": ((wintypes.HANDLE, ctypes.c_void_p), wintypes.BOOL),
            "Thread32Next": ((wintypes.HANDLE, ctypes.c_void_p), wintypes.BOOL),
            "OpenThread": (
                (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD),
                wintypes.HANDLE,
            ),
            "ResumeThread": ((wintypes.HANDLE,), wintypes.DWORD),
            "CloseHandle": ((wintypes.HANDLE,), wintypes.BOOL),
        }
        for name, (argtypes, restype) in signatures.items():
            function = getattr(kernel32, name)
            function.argtypes = argtypes
            function.restype = restype
        _kernel32 = kernel32
    return _kernel32


def _start_in_job(proc: subprocess.Popen) -> Any:
    """Put the suspended *proc* in a new job object, then resume it.

    *proc* was created suspended, so it cannot start a descendant before it
    is in the job; every process it starts afterwards joins the job too.
    Returns the job handle. Raises OSError if any step fails.
    """
    import ctypes

    kernel32 = _windows()
    job = kernel32.CreateJobObjectW(None, None)
    if not job:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        if not kernel32.AssignProcessToJobObject(job, int(proc._handle)):
            raise ctypes.WinError(ctypes.get_last_error())
        _resume_threads(proc.pid)
    except BaseException:
        # The CLI may already be running if the failure or interruption came
        # after a thread was resumed: kill everything in the job before the
        # handle goes, because closing it does not.
        kernel32.TerminateJobObject(job, 1)
        kernel32.CloseHandle(job)
        raise
    return job


def _resume_threads(pid: int) -> None:
    """Resume the threads of the suspended process *pid*.

    ``subprocess`` closes the main thread's handle, so the thread is found
    through a thread snapshot.
    """
    import ctypes
    from ctypes import wintypes

    class THREADENTRY32(ctypes.Structure):
        _fields_ = [
            ("dwSize", wintypes.DWORD),
            ("cntUsage", wintypes.DWORD),
            ("th32ThreadID", wintypes.DWORD),
            ("th32OwnerProcessID", wintypes.DWORD),
            ("tpBasePri", wintypes.LONG),
            ("tpDeltaPri", wintypes.LONG),
            ("dwFlags", wintypes.DWORD),
        ]

    th32cs_snapthread = 0x00000004
    thread_suspend_resume = 0x0002
    resume_failed = 0xFFFFFFFF
    invalid_handle = wintypes.HANDLE(-1).value

    kernel32 = _windows()
    snapshot = kernel32.CreateToolhelp32Snapshot(th32cs_snapthread, 0)
    if not snapshot or snapshot == invalid_handle:
        raise ctypes.WinError(ctypes.get_last_error())
    resumed = 0
    try:
        entry = THREADENTRY32()
        entry.dwSize = ctypes.sizeof(THREADENTRY32)
        more = kernel32.Thread32First(snapshot, ctypes.byref(entry))
        while more:
            if entry.th32OwnerProcessID == pid:
                thread = kernel32.OpenThread(
                    thread_suspend_resume, False, entry.th32ThreadID
                )
                if not thread:
                    raise ctypes.WinError(ctypes.get_last_error())
                try:
                    if kernel32.ResumeThread(thread) == resume_failed:
                        raise ctypes.WinError(ctypes.get_last_error())
                finally:
                    kernel32.CloseHandle(thread)
                resumed += 1
            more = kernel32.Thread32Next(snapshot, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(snapshot)
    if not resumed:
        raise OSError(f"Could not find the threads of process {pid} to resume.")


def _decode(data: bytes, *, complete: bool) -> str:
    """Decode captured bytes as UTF-8, replacing invalid sequences with U+FFFD.

    When the capture is not *complete* (cut at the byte limit, or the process
    was stopped), a trailing partial multibyte sequence is dropped rather than
    replaced, so a cut never invents a replacement character. Line endings are
    normalised to ``\\n`` as ``subprocess`` text mode does.
    """
    decoder = codecs.getincrementaldecoder("utf-8")(errors="replace")
    text = decoder.decode(data, final=complete)
    return text.replace("\r\n", "\n").replace("\r", "\n")


def run_captured(
    args: Sequence[str],
    *,
    cwd: str | None = None,
    timeout: float | None = None,
    max_bytes: int = DEFAULT_CAPTURE_MAX_BYTES,
) -> CapturedProcess:
    """Run *args* and capture stdout and stderr, each capped at *max_bytes*.

    *max_bytes* counts raw bytes before decoding; ``-1`` disables the cap. A
    timeout or ``KeyboardInterrupt`` kills the process and is reported on the
    result (exit code ``-1`` or ``130``) together with the output read so far,
    instead of being raised, after the process's group (POSIX) or job
    (Windows) is killed; a descendant that left it is not killed. ``OSError``
    from starting the process propagates.
    """
    if not capture_max_bytes_is_valid(max_bytes):
        raise ValueError(
            f"max_bytes must be a positive integer or -1, got {max_bytes!r}."
        )

    tree: _ProcessTree | None = None
    sinks = (_Sink(max_bytes), _Sink(max_bytes))
    readers: list[threading.Thread] = []
    deadline = None if timeout is None else time.monotonic() + timeout
    timed_out = interrupted = False
    try:
        try:
            with _deferred_interrupt() as pending_interrupt:
                tree = _ProcessTree(args, cwd)
                _register(tree)
                for pipe, sink in zip((tree.proc.stdout, tree.proc.stderr), sinks):
                    reader = threading.Thread(
                        target=_drain, args=(pipe, sink), daemon=True
                    )
                    reader.start()
                    readers.append(reader)
            # From here a Ctrl+C raises KeyboardInterrupt inside this try.
            if pending_interrupt:
                raise KeyboardInterrupt
            try:
                tree.proc.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
            else:
                # The process can exit while a descendant still holds the
                # pipes open; the same deadline bounds the wait for
                # end-of-file.
                # cancel_captures() kills the CLI, but a detached helper can
                # still hold the pipes, so this wait also stops on it.
                timed_out = not _join(readers, deadline, lambda: tree.interrupted)
        except KeyboardInterrupt:
            interrupted = True
            if tree is None:
                # Setup was interrupted, and the constructor has already
                # killed the process it started.
                return CapturedProcess(
                    exit_code=130, stdout="", stderr="", interrupted=True
                )
        except BaseException:
            if tree is not None:
                tree.kill()
            raise
        if tree.interrupted:
            # Killed through cancel_captures() while this thread waited.
            interrupted, timed_out = True, False

        if timed_out or interrupted:
            # Killing the group or job closes the write ends of the pipes its
            # processes hold, so the readers reach end-of-file. Only a
            # descendant that left the group or job could keep them open; the
            # grace period bounds that wait.
            tree.kill()
            _join(readers, time.monotonic() + _DRAIN_GRACE_SECONDS)
            # A pipe whose reader never started is closed here instead.
            for pipe in (tree.proc.stdout, tree.proc.stderr)[len(readers) :]:
                pipe.close()
    finally:
        if tree is not None:
            _unregister(tree)
            tree.close()

    (stdout, stdout_truncated), (stderr, stderr_truncated) = (
        sink.snapshot() for sink in sinks
    )
    stopped = timed_out or interrupted
    if interrupted:
        exit_code = 130
    elif timed_out:
        exit_code = -1
    else:
        exit_code = tree.proc.returncode
    return CapturedProcess(
        exit_code=exit_code,
        stdout=_decode(stdout, complete=not (stopped or stdout_truncated)),
        stderr=_decode(stderr, complete=not (stopped or stderr_truncated)),
        stdout_truncated=stdout_truncated,
        stderr_truncated=stderr_truncated,
        timed_out=timed_out,
        interrupted=interrupted,
    )


===== ARQUIVO: src/specify_cli/integrations/_catalog_versions.py =====
"""Validate and select display-only integration catalog release metadata."""

from __future__ import annotations

from typing import Any

from packaging.version import InvalidVersion, Version

from . import IntegrationCatalogError

_RELEASE_FIELDS = frozenset(
    {
        "name",
        "description",
        "author",
        "repository",
        "license",
        "tags",
        "requires",
    }
)
_CURRENT_ONLY = frozenset(
    {
        "version",
        "description",
        "repository",
        "license",
        "tags",
        "requires",
        "provides",
        "download_url",
        "sha256",
        "bundled",
        "verified",
        "releases",
    }
)


def _validated_releases(entry: dict[str, Any]) -> dict[str, dict[str, Any]]:
    if "releases" not in entry:
        return {}
    integration_id = entry.get("id", "<unknown>")
    releases = entry["releases"]
    if not isinstance(releases, dict):
        raise IntegrationCatalogError(
            f"Integration '{integration_id}' has an invalid releases mapping."
        )

    current = entry.get("version")
    if not isinstance(current, str) or not current.strip():
        raise IntegrationCatalogError(
            f"Integration '{integration_id}' has releases but no current version."
        )
    try:
        seen = {Version(current)}
    except InvalidVersion:
        raise IntegrationCatalogError(
            f"Integration '{integration_id}' has an invalid current version '{current}'."
        ) from None

    for advertised, metadata in releases.items():
        if not isinstance(advertised, str) or not advertised.strip():
            raise IntegrationCatalogError(
                f"Integration '{integration_id}' has an invalid release version key."
            )
        try:
            normalized = Version(advertised)
        except InvalidVersion:
            raise IntegrationCatalogError(
                f"Integration '{integration_id}' has invalid release version '{advertised}'."
            ) from None
        if normalized in seen:
            raise IntegrationCatalogError(
                f"Integration '{integration_id}' repeats release version '{advertised}'."
            )
        seen.add(normalized)
        if not isinstance(metadata, dict):
            raise IntegrationCatalogError(
                f"Integration '{integration_id}' release '{advertised}' must be an object."
            )
        for field, value in metadata.items():
            if field not in _RELEASE_FIELDS:
                label = (
                    "reserved"
                    if field
                    in {
                        "id",
                        "version",
                        "releases",
                        "_catalog_name",
                        "_install_allowed",
                    }
                    else "unsupported"
                )
                raise IntegrationCatalogError(
                    f"Integration '{integration_id}' release '{advertised}' has {label} field '{field}'."
                )
            if field == "tags":
                valid = isinstance(value, list) and all(
                    isinstance(tag, str) and tag.strip() for tag in value
                )
            elif field == "requires":
                valid = isinstance(value, dict)
            else:
                valid = isinstance(value, str) and (
                    bool(value.strip()) or field == "description"
                )
            if not valid:
                raise IntegrationCatalogError(
                    f"Integration '{integration_id}' release '{advertised}' has invalid {field}."
                )
    return releases


def select_release(entry: dict[str, Any], version: str | None) -> dict[str, Any] | None:
    """Select from the winning source without inheriting current-only metadata."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if version is None or (
        isinstance(current, str) and current.strip() and version == current
    ):
        return entry
    try:
        requested = Version(version)
    except (InvalidVersion, TypeError):
        return None
    if isinstance(current, str):
        try:
            if requested == Version(current):
                return entry
        except InvalidVersion:
            pass  # Legacy single-release catalogs may use non-PEP 440 versions.
    for advertised, metadata in releases.items():
        if requested == Version(advertised):
            shared = {
                key: value for key, value in entry.items() if key not in _CURRENT_ONLY
            }
            return {**shared, **metadata, "version": advertised}
    return None


def available_versions(entry: dict[str, Any]) -> list[str]:
    """Return current first, then older release spellings in descending order."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if not isinstance(current, str) or not current:
        return []
    return [current, *sorted(releases, key=Version, reverse=True)]


===== ARQUIVO: src/specify_cli/integrations/_command_scaffold_generation.py =====
"""Generation phase for the ``specify integration scaffold`` command."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class IntegrationScaffoldResult:
    """Files and next steps produced by an integration scaffold run."""

    key: str
    package_name: str
    class_name: str
    integration_file: Path
    test_file: Path
    next_steps: tuple[str, ...]


@dataclass(frozen=True)
class _IntegrationTemplate:
    base_class: str
    commands_subdir: str
    registrar_format: str
    args: str
    extension: str


_KEY_RE = re.compile(r"^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$")
_TEMPLATES = {
    "markdown": _IntegrationTemplate(
        base_class="MarkdownIntegration",
        commands_subdir="commands",
        registrar_format="markdown",
        args="$ARGUMENTS",
        extension=".md",
    ),
    "toml": _IntegrationTemplate(
        base_class="TomlIntegration",
        commands_subdir="commands",
        registrar_format="toml",
        args="{{args}}",
        extension=".toml",
    ),
    "yaml": _IntegrationTemplate(
        base_class="YamlIntegration",
        commands_subdir="recipes",
        registrar_format="yaml",
        args="{{args}}",
        extension=".yaml",
    ),
    "skills": _IntegrationTemplate(
        base_class="SkillsIntegration",
        commands_subdir="skills",
        registrar_format="markdown",
        args="$ARGUMENTS",
        extension="/SKILL.md",
    ),
}


def supported_integration_scaffold_types() -> tuple[str, ...]:
    """Return supported scaffold template names."""
    return tuple(sorted(_TEMPLATES))


def _clean_key(key: str) -> str:
    clean = key.strip()
    if not _KEY_RE.fullmatch(clean):
        raise ValueError(
            "Integration key must be lowercase kebab-case, for example 'my-agent'."
        )
    return clean


def _package_name(key: str) -> str:
    return key.replace("-", "_")


def _class_name(key: str) -> str:
    return "".join(part.capitalize() for part in key.split("-")) + "Integration"


def _display_name(key: str) -> str:
    return " ".join(part.capitalize() for part in key.split("-"))


def _integration_content(
    *,
    key: str,
    class_name: str,
    integration_type: str,
) -> str:
    template = _TEMPLATES[integration_type]
    display_name = _display_name(key)
    folder = f".{key}/"
    commands_dir = f"{folder}{template.commands_subdir}"
    return f'''"""{display_name} integration."""

from ..base import {template.base_class}


class {class_name}({template.base_class}):
    key = "{key}"
    config = {{
        "name": "{display_name}",
        "folder": "{folder}",
        "commands_subdir": "{template.commands_subdir}",
        "install_url": None,
        "requires_cli": False,
    }}
    registrar_config = {{
        "dir": "{commands_dir}",
        "format": "{template.registrar_format}",
        "args": "{template.args}",
        "extension": "{template.extension}",
    }}
    multi_install_safe = False
'''


def _test_content(
    *,
    key: str,
    class_name: str,
    integration_type: str,
) -> str:
    template = _TEMPLATES[integration_type]
    display_name = _display_name(key)
    package_name = _package_name(key)
    commands_dir = f".{key}/{template.commands_subdir}"
    return f'''"""Tests for the {key} integration."""

from specify_cli.integrations.{package_name} import {class_name}
from specify_cli.integrations.base import {template.base_class}


def test_metadata():
    integration = {class_name}()

    assert isinstance(integration, {template.base_class})
    assert integration.key == "{key}"
    assert integration.config["name"] == "{display_name}"
    assert integration.config["folder"] == ".{key}/"
    assert integration.config["commands_subdir"] == "{template.commands_subdir}"
    assert integration.config["requires_cli"] is False
    assert integration.registrar_config["dir"] == "{commands_dir}"
    assert integration.registrar_config["format"] == "{template.registrar_format}"
    assert integration.registrar_config["args"] == "{template.args}"
    assert integration.registrar_config["extension"] == "{template.extension}"
    assert integration.multi_install_safe is False
'''


def _is_spec_kit_repo_root(project_root: Path) -> bool:
    """Return True when `project_root` looks like the Spec Kit repository root."""
    return all(
        (
            (project_root / "pyproject.toml").is_file(),
            (project_root / "src" / "specify_cli" / "__init__.py").is_file(),
            (project_root / "src" / "specify_cli" / "integrations").is_dir(),
            (
                project_root / "src" / "specify_cli" / "integrations" / "__init__.py"
            ).is_file(),
            (project_root / "tests" / "integrations").is_dir(),
        )
    )


def _assert_safe_scaffold_target(project_root: Path, target: Path) -> None:
    """Refuse to scaffold through a symlinked path that could escape the repo.

    Walks each component of *target* under *project_root* and rejects any
    existing symlinked directory (or symlinked target), then confirms the
    write destination still resolves inside the repository root. Mirrors the
    symlink-aware guarding used for integration manifests.
    """
    try:
        rel = target.relative_to(project_root)
    except ValueError:
        raise ValueError(
            f"Refusing to scaffold outside the repository root: {target}"
        ) from None

    current = project_root
    for part in rel.parts:
        current = current / part
        if current.is_symlink():
            label = current.relative_to(project_root).as_posix()
            raise ValueError(f"Refusing to scaffold through symlinked path: {label}")

    root_resolved = project_root.resolve()
    try:
        target.parent.resolve().relative_to(root_resolved)
    except (OSError, ValueError):
        raise ValueError(
            f"Refusing to scaffold outside the repository root: {target}"
        ) from None


def scaffold_integration(
    project_root: Path,
    key: str,
    integration_type: str,
) -> IntegrationScaffoldResult:
    """Create a minimal built-in integration package and test skeleton."""
    clean_key = _clean_key(key)
    normalized_type = integration_type.strip().lower()
    if normalized_type not in _TEMPLATES:
        supported = ", ".join(supported_integration_scaffold_types())
        raise ValueError(
            f"Unsupported integration type '{normalized_type}'. Use one of: {supported}."
        )

    integrations_root = project_root / "src" / "specify_cli" / "integrations"
    tests_root = project_root / "tests" / "integrations"
    if not _is_spec_kit_repo_root(project_root):
        raise ValueError("Run this command from the Spec Kit repository root.")

    package_name = _package_name(clean_key)
    class_name = _class_name(clean_key)
    integration_dir = integrations_root / package_name
    integration_file = integration_dir / "__init__.py"
    test_file = tests_root / f"test_integration_{package_name}.py"

    for target in (integration_file, test_file):
        _assert_safe_scaffold_target(project_root, target)

    existing = [path for path in (integration_file, test_file) if path.exists()]
    if existing:
        labels = ", ".join(path.relative_to(project_root).as_posix() for path in existing)
        raise FileExistsError(f"Refusing to overwrite existing scaffold file(s): {labels}")

    created_integration_dir = not integration_dir.exists()
    try:
        integration_dir.mkdir(exist_ok=True)
        integration_file.write_text(
            _integration_content(
                key=clean_key,
                class_name=class_name,
                integration_type=normalized_type,
            ),
            encoding="utf-8",
        )
        test_file.write_text(
            _test_content(
                key=clean_key,
                class_name=class_name,
                integration_type=normalized_type,
            ),
            encoding="utf-8",
        )
    except OSError:
        for path in (test_file, integration_file):
            try:
                if path.is_file() or path.is_symlink():
                    path.unlink()
            except OSError:
                pass
        if created_integration_dir:
            try:
                integration_dir.rmdir()
            except OSError:
                pass
        raise

    next_steps = (
        f"Register {class_name} in src/specify_cli/integrations/__init__.py.",
        "Review config metadata, install_url, requires_cli, and multi_install_safe.",
        f"Run pytest tests/integrations/test_integration_{package_name}.py -v.",
    )
    return IntegrationScaffoldResult(
        key=clean_key,
        package_name=package_name,
        class_name=class_name,
        integration_file=integration_file,
        test_file=test_file,
        next_steps=next_steps,
    )


===== ARQUIVO: src/specify_cli/integrations/_command_upgrade_layout.py =====
"""Layout-migration guards for ``specify integration upgrade``."""

from __future__ import annotations

import json
from pathlib import Path, PurePath

def _manifest_tracks_skill_layout(manifest) -> bool:
    """Return True when *manifest* tracks any skills-layout artifact.

    A skill scaffold is written as ``.../speckit-<name>/SKILL.md``, so a
    manifest whose tracked files include a ``/SKILL.md`` key is in the skills
    layout; otherwise it is in the command layout. Used by ``upgrade`` to
    detect a dual-mode agent (e.g. Bob) flipping between the legacy commands
    layout and the skills layout so orphaned extension artifacts from the old
    layout can be reconciled.
    """
    return any(str(rel).endswith("/SKILL.md") for rel in manifest.files)


def _manifest_path_under(rel_path: str, root: str) -> bool:
    """Return True when manifest key *rel_path* is inside project-relative *root*."""
    normalized_root = PurePath(root).as_posix().strip("/")
    normalized_rel = PurePath(rel_path).as_posix().strip("/")
    if not normalized_root:
        return False
    return normalized_rel == normalized_root or normalized_rel.startswith(
        f"{normalized_root}/"
    )


def _legacy_command_root_changed(
    integration,
    project_root: Path,
    old_manifest,
    new_manifest,
) -> bool:
    """Return True when command artifacts moved from legacy_dir to canonical dir."""
    config = integration.registrar_config or {}
    canonical = config.get("dir")
    legacy = config.get("legacy_dir")
    if (
        not isinstance(canonical, str)
        or not canonical.strip()
        or not isinstance(legacy, str)
        or not legacy.strip()
        or PurePath(canonical).as_posix() == PurePath(legacy).as_posix()
    ):
        return False

    canonical_dir = project_root / canonical
    legacy_dir = project_root / legacy
    if not canonical_dir.is_dir() or not legacy_dir.is_dir():
        return False

    old_had_legacy = any(
        _manifest_path_under(rel, legacy) for rel in old_manifest.files
    )
    new_has_canonical = any(
        _manifest_path_under(rel, canonical) for rel in new_manifest.files
    )
    return old_had_legacy and new_has_canonical


def _legacy_command_root_upgrade_pending(integration, old_manifest) -> bool:
    """Return True when the old manifest tracks command files under legacy_dir."""
    config = integration.registrar_config or {}
    canonical = config.get("dir")
    legacy = config.get("legacy_dir")
    if (
        not isinstance(canonical, str)
        or not canonical.strip()
        or not isinstance(legacy, str)
        or not legacy.strip()
        or PurePath(canonical).as_posix() == PurePath(legacy).as_posix()
    ):
        return False
    return any(_manifest_path_under(rel, legacy) for rel in old_manifest.files)


class _PresetRegistryUnreadableError(Exception):
    """Raised when an existing preset registry cannot be read or parsed.

    Distinct from a *genuinely absent* registry (no presets installed): an
    unreadable registry means we cannot verify whether preset overrides would
    be orphaned by a layout change, so the migration must be rejected rather
    than proceeding on a false "no presets" assumption.
    """


def _installed_presets_affecting_agent(
    project_root,
    agent_key: str,
    *,
    include_skills: bool = True,
) -> list[str]:
    """Return IDs of installed presets with artifacts registered for *agent_key*.

    Preset registration is active-agent-only (#2948): command overrides are
    written for the active non-skills agent and skills for the active skills
    agent, tracked per preset in ``registered_commands`` /
    ``registered_skills``. Entries for *other* agents may still exist from
    when those agents were active. Callers use this to reject command-root or
    command↔skills layout migrations before mutation: preset rescaffolding is
    best-effort and cannot guarantee every tracked artifact has a replacement.

    Fails **closed**: a genuinely absent registry (no presets ever installed)
    returns an empty list, but if the registry file exists and cannot be read
    or parsed (e.g. a permission error or corruption) this raises
    :class:`_PresetRegistryUnreadableError`.  Reporting "no presets" in that
    case would let a ``--force`` layout-changing upgrade delete
    preset-overridden files while their registry state can't be reconciled —
    the exact inconsistency the guard exists to prevent.
    """
    from ..presets import PresetRegistry

    registry_path = (
        Path(project_root) / ".specify" / "presets" / PresetRegistry.REGISTRY_FILE
    )
    # Genuinely absent registry → no presets installed → safe to proceed.
    if not registry_path.exists():
        return []

    # The registry exists: any failure to read or parse it must surface as an
    # error, not be swallowed into an empty ("no presets") result.
    try:
        data = json.loads(registry_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise _PresetRegistryUnreadableError(str(exc)) from exc
    if not isinstance(data, dict) or not isinstance(data.get("presets", {}), dict):
        raise _PresetRegistryUnreadableError(
            "preset registry structure is malformed"
        )

    affected: list[str] = []
    for preset_id, meta in data.get("presets", {}).items():
        # A malformed entry means we cannot verify whether this preset owns
        # artifacts for the agent, so fail closed rather than skip it.
        if not isinstance(meta, dict):
            raise _PresetRegistryUnreadableError(
                f"preset '{preset_id}' entry is malformed"
            )
        registered_commands = meta.get("registered_commands", {})
        if not isinstance(registered_commands, dict) or not all(
            isinstance(names, list) for names in registered_commands.values()
        ):
            raise _PresetRegistryUnreadableError(
                f"preset '{preset_id}' registered_commands is malformed"
            )
        registered_skills = meta.get("registered_skills", [])
        if isinstance(registered_skills, dict):
            # Per-agent provenance ({agent: [skill names]}): only entries for
            # *this* agent make the preset affect it. Values must be lists —
            # anything else (e.g. null) leaves ownership undecidable, so fail
            # closed rather than read it as "no artifacts".
            if not all(
                isinstance(names, list) for names in registered_skills.values()
            ):
                raise _PresetRegistryUnreadableError(
                    f"preset '{preset_id}' registered_skills is malformed"
                )
            has_skills = include_skills and bool(
                registered_skills.get(agent_key)
            )
        elif isinstance(registered_skills, (list, tuple)):
            # Legacy flat list: not agent-scoped, so any recorded skill may
            # belong to this agent — fail closed and count it as affecting.
            has_skills = include_skills and bool(registered_skills)
        else:
            raise _PresetRegistryUnreadableError(
                f"preset '{preset_id}' registered_skills is malformed"
            )
        has_commands = bool(registered_commands.get(agent_key))
        if has_commands or has_skills:
            affected.append(preset_id)
    return affected


def _installed_command_presets_affecting_agent(
    project_root,
    agent_key: str,
) -> list[str]:
    """Return installed presets with command artifacts registered for *agent_key*."""
    return _installed_presets_affecting_agent(
        project_root,
        agent_key,
        include_skills=False,
    )


===== ARQUIVO: src/specify_cli/integrations/_commands.py =====
"""Shared infrastructure and registration for ``specify integration`` commands.

Command handlers belong in ``command_*.py`` modules. Compatibility exports
required by external CLI consumers remain at this registration boundary.
"""
from __future__ import annotations

import typer

from .._assets import get_speckit_version  # noqa: F401 — re-exported for monkeypatching in tests
from .catalog import catalog_app as integration_catalog_app  # noqa: F401 — compatibility alias

# Re-export helpers used by command_init.py and tests
from ._helpers import (  # noqa: F401
    _cli_error_detail,
    _cli_phase_label,
    _parse_integration_options,
    _write_integration_json,
)

integration_app = typer.Typer(
    name="integration",
    help="Manage coding agent integrations",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the integration command group to the root Typer app."""
    from .catalog import register as register_catalog

    register_catalog(integration_app)

    # isort: off
    from . import command_install  # noqa: F401 — registers handler via decorator
    from . import command_uninstall  # noqa: F401 — registers handler via decorator
    from . import command_switch  # noqa: F401 — registers handler via decorator
    from . import command_upgrade  # noqa: F401 — registers handler via decorator
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_status  # noqa: F401 — registers handler via decorator
    from . import command_use  # noqa: F401 — registers handler via decorator
    from . import command_search  # noqa: F401 — registers handler via decorator
    from . import command_info  # noqa: F401 — registers handler via decorator
    from . import command_scaffold  # noqa: F401 — registers handler via decorator
    # isort: on

    app.add_typer(integration_app, name="integration")


===== ARQUIVO: src/specify_cli/integrations/_file_changes.py =====
"""Observe integration-owned writes only while a lifecycle transaction is active."""

from __future__ import annotations

import errno
import os
import secrets
import stat
from collections.abc import Callable
from contextlib import ExitStack, contextmanager
from contextvars import ContextVar
from pathlib import Path

file_change_observer: ContextVar[Callable[[Path, bool, bool], None] | None] = ContextVar(
    "integration_file_change_observer", default=None
)
directory_creation_observer: ContextVar[Callable[[Path], None] | None] = ContextVar(
    "integration_directory_creation_observer", default=None
)


def make_directories(path: Path) -> None:
    """``path.mkdir(parents=True, exist_ok=True)`` that reports each directory it creates.

    Only directories this call's own ``mkdir()`` created are reported, so a
    failed operation's rollback can remove them without touching one that
    appeared from elsewhere in the meantime.
    """
    observer = directory_creation_observer.get()
    if observer is None:
        path.mkdir(parents=True, exist_ok=True)
        return
    path = path.absolute()
    missing = []
    for candidate in (path, *path.parents):
        if candidate.is_dir():
            break
        missing.append(candidate)
    for candidate in reversed(missing):
        try:
            candidate.mkdir()
        except FileExistsError:
            if not candidate.is_dir():
                raise
            continue
        observer(candidate)


def directory_created(path: Path) -> None:
    """Report a directory the caller's own ``mkdir()`` just created, so rollback can remove it."""
    observer = directory_creation_observer.get()
    if observer is not None:
        observer(path)


def before_file_change(path: Path, *, removal: bool = False) -> None:
    observer = file_change_observer.get()
    if observer is not None:
        observer(path, True, removal)


def after_file_change(path: Path) -> None:
    observer = file_change_observer.get()
    if observer is not None:
        observer(path, False, False)


@contextmanager
def changing_file(path: Path, *, removal: bool = False):
    """Journal a host mutation without claiming the file for uninstall."""
    before_file_change(path, removal=removal)
    yield
    after_file_change(path)


def write_text(path: Path, content: str, *, encoding: str = "utf-8", errors: str | None = None) -> int:
    with changing_file(path):
        return path.write_text(content, encoding=encoding, errors=errors)


def write_bytes(path: Path, content: bytes) -> int:
    with changing_file(path):
        return path.write_bytes(content)


def atomic_write_bytes(
    path: Path,
    content: bytes,
    mode: int,
    *,
    exact: bool = False,
    before_replace: Callable[[], None] | None = None,
) -> None:
    """Publish *content* at *path* atomically, created with *mode* from the start.

    The bytes go to an exclusively created sibling file whose creation mode is
    *mode*, so the process umask can only narrow it, then replace *path*. No
    reader ever sees the content under a wider mode, and none sees a partial
    write. With ``exact`` the file is finally chmodded to exactly *mode*,
    ignoring the umask, as a restore of a saved mode needs.

    The temporary name is fixed-length: one derived from the destination would
    overflow the filesystem's component limit for long but valid file names.
    ``before_replace`` runs last, so a caller can re-check the destination
    right before it is replaced. This does no journaling; callers wrap it.
    """
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_BINARY", 0)
    flags |= getattr(os, "O_NOFOLLOW", 0)
    temp = path.with_name(f".{secrets.token_hex(8)}.tmp")
    fd = os.open(temp, flags, mode)
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(content)
        if exact:
            temp.chmod(mode)
        if before_replace is not None:
            before_replace()
        os.replace(temp, path)
    finally:
        temp.unlink(missing_ok=True)


def unlink(path: Path, *, missing_ok: bool = False) -> None:
    with changing_file(path, removal=True):
        path.unlink(missing_ok=missing_ok)


def unlink_in_directory(path: Path, *, root: Path) -> None:
    """Remove a generated file and its empty parent beneath a trusted root."""
    directory = path.absolute().parent
    root = root.absolute()
    try:
        relative = directory.relative_to(root)
    except ValueError:
        return
    if not relative.parts or ".." in relative.parts:
        return
    if (
        getattr(os, "O_DIRECTORY", 0)
        and getattr(os, "O_NOFOLLOW", 0)
        and {os.open, os.unlink, os.rmdir, os.stat} <= os.supports_dir_fd
        and os.listdir in os.supports_fd
    ):
        flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | getattr(os, "O_CLOEXEC", 0)
        with ExitStack() as stack:
            try:
                parent_fd = os.open(root, flags & ~os.O_NOFOLLOW)
                stack.callback(os.close, parent_fd)
                for part in relative.parts[:-1]:
                    parent_fd = os.open(part, flags, dir_fd=parent_fd)
                    stack.callback(os.close, parent_fd)
                directory_fd = os.open(directory.name, flags, dir_fd=parent_fd)
                stack.callback(os.close, directory_fd)
            except OSError as exc:
                if exc.errno not in (errno.ENOENT, errno.ELOOP, errno.ENOTDIR):
                    raise
                return
            with changing_file(path, removal=True):
                try:
                    os.unlink(path.name, dir_fd=directory_fd)
                except FileNotFoundError:
                    pass

            def same_directory() -> bool:
                return os.path.samestat(
                    os.fstat(directory_fd),
                    os.stat(directory.name, dir_fd=parent_fd, follow_symlinks=False),
                )

            try:
                empty = not os.listdir(directory_fd) and same_directory()
            except (FileNotFoundError, NotADirectoryError):
                return
            if empty:
                before_file_change(path.parent, removal=True)
                try:
                    if not same_directory():
                        return
                    os.rmdir(directory.name, dir_fd=parent_fd)
                except OSError as exc:
                    if exc.errno not in (errno.ENOTEMPTY, errno.EEXIST, errno.ENOENT, errno.ENOTDIR):
                        raise
                    return
                after_file_change(path.parent)
        return

    # Without dir_fd (notably Windows), re-check before each path-based
    # deletion. This narrows, but cannot eliminate, concurrent swap races.
    def safe_directory() -> os.stat_result | None:
        parent = root
        for part in relative.parts:
            parent = parent / part
            try:
                info = parent.lstat()
            except OSError as exc:
                if exc.errno not in (errno.ENOENT, errno.ELOOP, errno.ENOTDIR):
                    raise
                return None
            if not stat.S_ISDIR(info.st_mode) or (
                getattr(info, "st_file_attributes", 0)
                & stat.FILE_ATTRIBUTE_REPARSE_POINT
            ):
                return None
        return info

    original = safe_directory()
    if original is None:
        return
    with changing_file(path, removal=True):
        if safe_directory() is None:
            return
        try:
            path.unlink()
        except FileNotFoundError:
            pass
    try:
        empty = not any(directory.iterdir())
    except OSError as exc:
        if exc.errno not in (errno.ENOENT, errno.ELOOP, errno.ENOTDIR):
            raise
        return
    if empty:
        before_file_change(path.parent, removal=True)
        current = safe_directory()
        if current is None or not os.path.samestat(original, current):
            return
        try:
            directory.rmdir()
        except OSError as exc:
            if exc.errno not in (errno.ENOTEMPTY, errno.EEXIST, errno.ENOENT, errno.ENOTDIR):
                raise
            return
        after_file_change(path.parent)


===== ARQUIVO: src/specify_cli/integrations/_helpers.py =====
"""specify integration helpers — internal utilities shared across command modules."""
from __future__ import annotations

import os
from pathlib import Path
from typing import Any, Callable

import typer
from rich.markup import escape

from .._agent_config import SCRIPT_TYPE_CHOICES
from .._console import console
from ..integration_runtime import (
    invoke_prefix_for_integration as _invoke_prefix_for_integration,
    invoke_separator_for_integration as _invoke_separator_for_integration,
    resolve_integration_options as _resolve_integration_options_impl,
    with_integration_setting as _with_integration_setting,
)
from ..integration_state import (
    INTEGRATION_JSON,
    INTEGRATION_STATE_SCHEMA,
    integration_setting as _integration_setting,
    try_read_integration_json as _try_read_integration_json,
    write_integration_json as _write_integration_json_file,
)


def _get_speckit_version() -> str:
    """Return the current Spec Kit version.

    Resolved lazily through ``_commands.get_speckit_version`` so that tests
    that monkeypatch ``specify_cli.integrations._commands.get_speckit_version``
    still affect helpers called from the command handlers.
    """
    from . import _commands  # noqa: PLC0415 — intentional late import to avoid circular + enable patching
    return _commands.get_speckit_version()


# ---------------------------------------------------------------------------
# JSON read / write helpers
# ---------------------------------------------------------------------------

def _read_integration_json(project_root: Path) -> dict[str, Any]:
    """Load ``.specify/integration.json``. Returns normalized state when present.

    Delegates the parse / schema-guard logic to the shared
    :func:`_try_read_integration_json` helper so the CLI and workflow engine
    cannot drift on validation rules. Each error variant is translated into
    the existing loud-fail UX (console message + ``typer.Exit(1)``).
    """
    path = project_root / INTEGRATION_JSON
    state, error = _try_read_integration_json(project_root)
    if error is None:
        return state or {}
    if error.kind == "decode":
        console.print(f"[red]Error:[/red] {path} contains invalid JSON or is not valid UTF-8.")
        console.print(f"Please fix or delete {INTEGRATION_JSON} and retry.")
        console.print(f"[dim]Details:[/dim] {error.detail}")
    elif error.kind == "os":
        console.print(f"[red]Error:[/red] Could not read {path}.")
        console.print(f"Please fix file permissions or delete {INTEGRATION_JSON} and retry.")
        console.print(f"[dim]Details:[/dim] {error.detail}")
    elif error.kind == "not_object":
        console.print(
            f"[red]Error:[/red] {path} must contain a JSON object, got {error.detail}."
        )
        console.print(f"Please fix or delete {INTEGRATION_JSON} and retry.")
    elif error.kind == "schema_too_new":
        console.print(
            f"[red]Error:[/red] {path} uses integration state schema {error.schema}, "
            f"but this CLI only supports schema {INTEGRATION_STATE_SCHEMA}."
        )
        console.print("Please upgrade Spec Kit before modifying integrations.")
    raise typer.Exit(1)


def _write_integration_json(
    project_root: Path,
    integration_key: str | None,
    installed_integrations: list[str] | None = None,
    integration_settings: dict[str, dict[str, Any]] | None = None,
) -> None:
    """Write ``.specify/integration.json`` with legacy-compatible state."""
    _write_integration_json_file(
        project_root,
        version=_get_speckit_version(),
        integration_key=integration_key,
        installed_integrations=installed_integrations,
        settings=integration_settings,
    )


# ---------------------------------------------------------------------------
# init-options.json helpers
# ---------------------------------------------------------------------------

def _refresh_init_options_speckit_version(project_root: Path) -> None:
    """Refresh only the Spec Kit version recorded in init-options.json."""
    from .. import save_init_options
    from .._file_policy import read_project_options

    opts = read_project_options(project_root)
    if not isinstance(opts, dict) or not opts:
        return
    opts["speckit_version"] = _get_speckit_version()
    save_init_options(project_root, opts)


def _clear_init_options_for_integration(project_root: Path, integration_key: str) -> None:
    """Clear active integration keys from init-options.json when they match."""
    from .. import save_init_options
    from .._file_policy import read_project_options

    opts = read_project_options(project_root)
    if opts.get("integration") == integration_key or opts.get("ai") == integration_key:
        opts.pop("integration", None)
        opts.pop("ai", None)
        opts.pop("ai_skills", None)
        save_init_options(project_root, opts)


def _remove_integration_json(project_root: Path) -> None:
    """Remove ``.specify/integration.json`` if it exists."""
    path = project_root / INTEGRATION_JSON
    from ._file_changes import after_file_change, before_file_change

    before_file_change(path, removal=True)
    path.unlink(missing_ok=True)
    after_file_change(path)


# ---------------------------------------------------------------------------
# Error sentinels
# ---------------------------------------------------------------------------

_MANIFEST_READ_ERRORS = (ValueError, FileNotFoundError, OSError, UnicodeDecodeError)


class _SharedTemplateRefreshError(RuntimeError):
    """Raised when default integration metadata should not be persisted."""


# ---------------------------------------------------------------------------
# Script type resolution
# ---------------------------------------------------------------------------

def _normalize_script_type(script_type: str, source: str) -> str:
    """Normalize and validate a script type from CLI/config sources."""
    normalized = script_type.strip().lower()
    if normalized in SCRIPT_TYPE_CHOICES:
        return normalized
    console.print(
        f"[red]Error:[/red] Invalid script type {script_type!r} from {source}. "
        f"Expected one of: {', '.join(sorted(SCRIPT_TYPE_CHOICES.keys()))}."
    )
    raise typer.Exit(1)


def _resolve_script_type(project_root: Path, script_type: str | None) -> str:
    """Resolve the script type from the CLI flag or init-options.json."""
    from .. import load_init_options
    if script_type:
        return _normalize_script_type(script_type, "--script")
    opts = load_init_options(project_root)
    saved = opts.get("script")
    if isinstance(saved, str) and saved.strip():
        return _normalize_script_type(saved, ".specify/init-options.json")
    return "ps" if os.name == "nt" else "sh"


def _resolve_integration_script_type(
    project_root: Path,
    state: dict[str, Any],
    key: str,
    script_type: str | None = None,
) -> str:
    """Resolve script type for an integration, preferring stored settings."""
    if script_type:
        return _normalize_script_type(script_type, "--script")

    stored = _integration_setting(state, key).get("script")
    if isinstance(stored, str) and stored.strip():
        return _normalize_script_type(stored, f"{INTEGRATION_JSON} integration_settings.{key}.script")

    return _resolve_script_type(project_root, None)


# ---------------------------------------------------------------------------
# Integration options
# ---------------------------------------------------------------------------

def _parse_integration_options(integration: Any, raw_options: str) -> dict[str, Any] | None:
    """Parse --integration-options string into a dict matching the integration's declared options.

    Returns ``None`` when no options are provided.
    """
    import shlex
    parsed: dict[str, Any] = {}
    try:
        tokens = shlex.split(raw_options)
    except ValueError as exc:
        # An unbalanced quote (e.g. --integration-options='--commands-dir "foo')
        # makes shlex raise "No closing quotation". Translate it into the same
        # clean exit-1 UX as every other bad-input path below rather than
        # letting a raw traceback escape.
        console.print(f"[red]Error:[/red] Could not parse integration options: {exc}.")
        raise typer.Exit(1)
    declared_options = list(integration.options())
    declared = {opt.name.lstrip("-"): opt for opt in declared_options}
    allowed = ", ".join(sorted(opt.name for opt in declared_options))
    i = 0
    while i < len(tokens):
        token = tokens[i]
        if not token.startswith("-"):
            console.print(f"[red]Error:[/red] Unexpected integration option value '{escape(token)}'.")
            if allowed:
                console.print(f"Allowed options: {allowed}")
            raise typer.Exit(1)
        name = token.lstrip("-")
        value: str | None = None
        # Handle --name=value syntax
        if "=" in name:
            name, value = name.split("=", 1)
        opt = declared.get(name)
        if not opt:
            console.print(f"[red]Error:[/red] Unknown integration option '{escape(token)}'.")
            if allowed:
                console.print(f"Allowed options: {allowed}")
            raise typer.Exit(1)
        key = name.replace("-", "_")
        if opt.is_flag:
            if value is not None:
                console.print(f"[red]Error:[/red] Option '{opt.name}' is a flag and does not accept a value.")
                raise typer.Exit(1)
            parsed[key] = True
            i += 1
        elif value is not None:
            parsed[key] = value
            i += 1
        elif i + 1 < len(tokens) and not tokens[i + 1].startswith("-"):
            parsed[key] = tokens[i + 1]
            i += 2
        else:
            console.print(f"[red]Error:[/red] Option '{opt.name}' requires a value.")
            raise typer.Exit(1)
    return parsed or None


def _preflight_setup_or_exit(
    integration: Any,
    project_root: Path,
    parsed_options: dict[str, Any] | None,
    script_type: str,
    action: str,
) -> None:
    """Run ``integration.preflight_setup()`` and exit before any write on refusal."""
    try:
        integration.preflight_setup(
            project_root, parsed_options, script_type=script_type
        )
    except (ValueError, OSError) as exc:
        console.print(
            f"[red]Error:[/red] Cannot {action} integration "
            f"'{escape(integration.key)}': {escape(_cli_error_detail(exc))}"
        )
        console.print("No files were changed.")
        raise typer.Exit(1) from exc


def _resolve_integration_options(
    integration: Any,
    state: dict[str, Any],
    key: str,
    raw_options: str | None,
) -> tuple[str | None, dict[str, Any] | None]:
    """Resolve raw and parsed options for an integration operation."""
    return _resolve_integration_options_impl(
        integration,
        state,
        key,
        raw_options,
        parse_options=_parse_integration_options,
    )


def _update_init_options_for_integration(
    project_root: Path,
    integration: Any,
    script_type: str | None = None,
    parsed_options: dict[str, Any] | None = None,
) -> None:
    """Update init-options.json to reflect *integration* as the active one.

    Agent context/instruction files are owned entirely by the opt-in
    agent-context extension, so this function never touches the extension
    or its config.
    """
    from .. import save_init_options
    from .._file_policy import read_project_options

    opts = read_project_options(project_root)
    opts["integration"] = integration.key
    opts["ai"] = integration.key
    opts["speckit_version"] = _get_speckit_version()
    if script_type:
        opts["script"] = script_type
    # Whether skills mode is active is owned by each integration via the
    # ``is_skills_mode`` hook (base default honors ``--skills``;
    # SkillsIntegration returns True; skills-first integrations with a legacy
    # opt-out such as Bob override it). This keeps shared code free of
    # ``isinstance`` / ``_skills_mode`` probing. Passing parsed_options lets it
    # work on the ``use``/``install`` path where no setup() runs (issue #3550).
    if integration.is_skills_mode(parsed_options, project_root=project_root):
        opts["ai_skills"] = True
    else:
        opts.pop("ai_skills", None)

    save_init_options(project_root, opts)


# ---------------------------------------------------------------------------
# Default integration persistence
# ---------------------------------------------------------------------------

def _set_default_integration(
    project_root: Path,
    state: dict[str, Any],
    key: str,
    integration: Any,
    installed_keys: list[str],
    *,
    script_type: str | None = None,
    raw_options: str | None = None,
    parsed_options: dict[str, Any] | None = None,
    refresh_templates: bool = True,
    refresh_templates_force: bool = False,
    refresh_hint: str | None = None,
) -> None:
    """Persist *key* as default and align active runtime metadata."""
    from .. import _install_shared_infra
    resolved_script = _resolve_integration_script_type(project_root, state, key, script_type)
    settings = _with_integration_setting(
        state,
        key,
        integration,
        script_type=resolved_script,
        raw_options=raw_options,
        parsed_options=parsed_options,
        project_root=project_root,
    )

    if refresh_templates:
        try:
            _install_shared_infra(
                project_root,
                resolved_script,
                invoke_separator=_invoke_separator_for_integration(
                    integration, {"integration_settings": settings}, key, parsed_options,
                    project_root=project_root,
                ),
                invoke_prefix=_invoke_prefix_for_integration(
                    integration, key, parsed_options, project_root
                ),
                force=refresh_templates_force,
                refresh_managed=True,
                refresh_hint=refresh_hint,
            )
        except (ValueError, OSError) as exc:
            raise _SharedTemplateRefreshError(
                f"Failed to refresh shared infrastructure for '{key}': {exc}"
            ) from exc

    _write_integration_json(project_root, key, installed_keys, settings)
    _update_init_options_for_integration(
        project_root, integration, script_type=resolved_script, parsed_options=parsed_options
    )


def _set_default_integration_or_exit(*args: Any, **kwargs: Any) -> None:
    try:
        _set_default_integration(*args, **kwargs)
    except _SharedTemplateRefreshError as exc:
        console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1)


# ---------------------------------------------------------------------------
# Extension (un)registration helpers (shared by use / switch / upgrade)
# ---------------------------------------------------------------------------

def _best_effort_extension_op(
    project_root: Path,
    agent_key: str,
    op: Callable[[Any, str], None],
    *,
    phase: str,
    continuing: str,
) -> None:
    """Run a best-effort ``ExtensionManager`` operation for ``agent_key``.

    ``op`` receives the ``ExtensionManager`` and ``agent_key``. Any failure is
    surfaced as a warning via ``_print_cli_warning`` and never aborts the
    surrounding integration operation. ``continuing`` describes what already
    succeeded so the warning makes the partial outcome clear.
    """
    try:
        from ..extensions import ExtensionManager

        ext_mgr = ExtensionManager(project_root)
        op(ext_mgr, agent_key)
    except Exception as ext_err:
        from .. import _print_cli_warning

        _print_cli_warning(phase, "integration", agent_key, ext_err, continuing=continuing)


def _register_extensions_for_agent(
    project_root: Path,
    agent_key: str,
    *,
    continuing: str,
    force: bool = False,
    overwrite_modified: bool = False,
) -> None:
    """Register all enabled extensions' commands/skills for ``agent_key``.

    ``use`` / ``switch`` re-register enabled extensions for the agent they
    activate (rescaffold); ``upgrade`` does so only for the *active*
    integration. Plain ``install`` and upgrade of a non-active integration
    deliberately skip this helper so a secondary integration has no extension
    side effects until it is selected. See issues #2886 and #2948.

    Callers always pass the active agent (use/switch activate the target
    before registering), so extension *skill* rendering — which is scoped to
    the active ``ai`` / ``ai_skills`` init-options — matches ``agent_key``.

    When ``force=True``, existing skill files are overwritten even when they
    are not dev-mode symlinks. Pass ``force=True`` in the upgrade path so that
    extension content is layered on top of the core-template files that
    ``setup()`` just regenerated (fixes the skip-guard bug for skills mode).

    Best-effort: never aborts the surrounding integration operation. Callers
    invoke it *after* the use/upgrade/switch transaction has committed so a
    failure here cannot trigger a rollback.
    """
    _best_effort_extension_op(
        project_root,
        agent_key,
        lambda mgr, key: mgr.register_enabled_extensions_for_agent(
            key, force=force, overwrite_modified=overwrite_modified
        ),
        phase="register extension artifacts for",
        continuing=continuing,
    )


def _unregister_extensions_for_agent(
    project_root: Path,
    agent_key: str,
    *,
    continuing: str,
    preserve_modified: bool = False,
) -> None:
    """Best-effort removal of ``agent_key``'s extension artifacts.

    Used by ``switch`` when uninstalling the previous integration so its
    extension command/skill files don't linger as orphans in the old agent's
    directory. Unforced switches preserve edited native skill resources (#5366).
    """
    _best_effort_extension_op(
        project_root,
        agent_key,
        lambda mgr, key: mgr.unregister_agent_artifacts(key, preserve_modified=preserve_modified),
        phase="clean up extension artifacts for",
        continuing=continuing,
    )


def _register_presets_for_agent(
    project_root: Path,
    agent_key: str,
    *,
    continuing: str,
) -> None:
    """Register all enabled presets' command overrides/skills for ``agent_key``.

    Presets follow the same single-active rule as extensions (#2948):
    ``use`` / ``switch`` re-register enabled presets for the agent they
    activate (rescaffold), so a preset installed while a different
    integration was active is not left targeting that inactive integration.

    Best-effort: never aborts the surrounding integration operation.
    """
    try:
        from ..presets import PresetManager

        preset_mgr = PresetManager(project_root)
        preset_mgr.register_enabled_presets_for_agent(agent_key)
    except Exception as preset_err:
        from .. import _print_cli_warning

        _print_cli_warning(
            "register preset artifacts for",
            "integration",
            agent_key,
            preset_err,
            continuing=continuing,
        )


def _snapshot_manifest_before_registration(
    project_root: Path, agent_key: str,
) -> tuple[Any, set[str]]:
    """Snapshot an installed manifest's unmodified files before rescaffolding (#5078).

    Same rules as ``check_modified()``, applied one file at a time after
    ``record_existing()``'s path check, so no file outside the project is
    read. A path that fails the check or can't be read counts as modified,
    with a warning: its hash isn't refreshed after registration.
    """
    try:
        from .manifest import IntegrationManifest, _sha256, _validate_record_path

        manifest = IntegrationManifest.load(agent_key, project_root)
        unmodified: set[str] = set()
        for rel, expected_hash in manifest.files.items():
            # RuntimeError is a symlink loop in Path.resolve() before 3.13.
            try:
                abs_path = _validate_record_path(Path(rel), manifest.project_root)
                if not abs_path.exists() or (
                    abs_path.is_file() and _sha256(abs_path) == expected_hash
                ):
                    unmodified.add(rel)
            except (OSError, RuntimeError, ValueError) as file_err:
                from .. import _print_cli_warning

                _print_cli_warning(
                    "snapshot manifest hash for",
                    "file",
                    rel,
                    file_err,
                    continuing="Its hash won't be refreshed after registration.",
                )
        return manifest, unmodified
    except FileNotFoundError:
        return None, set()
    except Exception as manifest_err:  # noqa: BLE001 - manifest refresh is best-effort
        from .. import _print_cli_warning

        _print_cli_warning(
            "snapshot manifest hashes for",
            "integration",
            agent_key,
            manifest_err,
            continuing="Continuing without refreshing manifest hashes.",
        )
        return None, set()


def _resync_manifest_after_registration(
    new_manifest: Any,
    agent_key: str,
    *,
    continuing: str,
    unmodified_files: set[str] | None = None,
) -> None:
    """Refresh tracked-file hashes after extensions/presets re-registration.

    ``_register_extensions_for_agent`` / ``_register_presets_for_agent`` run
    after ``new_manifest`` is saved and can overwrite files it already
    tracks (e.g. a preset overriding a core command rendered as a skill).
    For ``upgrade`` (#4696) and a new-target ``switch`` (#5078), nothing else
    touches the project between the manifest save and these calls, so any
    tracked file whose bytes now differ was changed by registration. Re-hash
    it so ``check_modified()`` doesn't misreport a legitimate override.

    ``use`` and installed-target ``switch`` reuse an older manifest (#5078).
    They must pass ``unmodified_files`` from before registration; only those
    files whose bytes changed are refreshed, preserving earlier user edits.
    A new-target ``switch`` passes every tracked file, so files registration
    didn't change keep their recovered markers.

    Best-effort: registration itself is best-effort, so a failure here must
    not abort the surrounding upgrade/use/switch transaction.
    """
    try:
        from .manifest import _sha256, _validate_record_path

        changed = False
        for rel, expected_hash in new_manifest.files.items():
            if unmodified_files is not None and rel not in unmodified_files:
                continue
            abs_path = new_manifest.project_root / rel
            try:
                if abs_path.is_symlink() or not abs_path.is_file():
                    continue
                # Only re-hash bytes registration changed: record_existing()
                # also clears a file's recovered marker. Check the path the
                # way record_existing() does before reading it.
                if unmodified_files is not None and _sha256(
                    _validate_record_path(Path(rel), new_manifest.project_root)
                ) == expected_hash:
                    continue
                new_manifest.record_existing(rel)
                changed = True
            except (ValueError, OSError, RuntimeError) as file_err:
                from .. import _print_cli_warning

                _print_cli_warning(
                    "resync manifest hash for",
                    "file",
                    str(rel),
                    file_err,
                    continuing="Continuing with the remaining files.",
                )
                continue
        if changed:
            new_manifest.save()
    except Exception as resync_err:
        from .. import _print_cli_warning

        _print_cli_warning(
            "resync manifest hashes for",
            "integration",
            agent_key,
            resync_err,
            continuing=continuing,
        )


def _unregister_presets_for_agent(
    project_root: Path,
    agent_key: str,
    *,
    continuing: str,
) -> None:
    """Best-effort removal of ``agent_key``'s preset command/skill artifacts.

    Mirrors ``_unregister_extensions_for_agent``: used by ``switch`` when
    uninstalling the previous integration so its preset command overrides
    and skill mirrors don't linger as orphans in the old agent's directory
    once a different (possibly not-yet-installed) integration becomes
    active (#2948).

    Best-effort: never aborts the surrounding integration operation.
    """
    try:
        from ..presets import PresetManager

        preset_mgr = PresetManager(project_root)
        preset_mgr.unregister_agent_artifacts(agent_key)
    except Exception as preset_err:
        from .. import _print_cli_warning

        _print_cli_warning(
            "clean up preset artifacts for",
            "integration",
            agent_key,
            preset_err,
            continuing=continuing,
        )


def _unregister_enabled_extension_commands_for_agent(
    project_root: Path,
    agent_key: str,
    *,
    continuing: str,
) -> None:
    """Best-effort removal of enabled extension command artifacts for ``agent_key``."""
    _best_effort_extension_op(
        project_root,
        agent_key,
        lambda mgr, key: mgr.unregister_agent_artifacts(
            key,
            enabled_only=True,
            commands_only=True,
        ),
        phase="clean up enabled extension command artifacts for",
        continuing=continuing,
    )


# ---------------------------------------------------------------------------
# CLI formatting helpers (re-exported from _commands.py)
# ---------------------------------------------------------------------------

def _cli_error_detail(exc: BaseException) -> str:
    """Return a compact one-line exception detail for CLI output."""
    return str(exc).replace("\n", " ").strip() or exc.__class__.__name__


def _cli_phase_label(phase: str, target_kind: str, target: str | None = None) -> str:
    """Format a stable operation label for user-visible diagnostics."""
    label = f"{phase} {target_kind}".strip()
    if target:
        label = f"{label} '{target}'"
    return label


===== ARQUIVO: src/specify_cli/integrations/_lifecycle.py =====
"""External-adapter preparation and rollback shared by public lifecycle commands."""

from __future__ import annotations

import errno
import hashlib
import inspect
import os
import shutil
import stat
import tempfile
from contextlib import ExitStack, contextmanager
from contextvars import ContextVar
from functools import wraps
from pathlib import Path
from typing import Any

import typer
from rich.markup import escape

from .._console import console
from ..integration_state import (
    default_integration_key,
    installed_integration_keys,
    try_read_integration_json,
)
from . import BUILTIN_INTEGRATION_KEYS, INTEGRATION_REGISTRY, installer
from ._file_changes import directory_creation_observer, file_change_observer

_init_directory: ContextVar[tuple[Path, bool, list[Path]] | None] = ContextVar(
    "external_integration_init_directory", default=None
)
_init_root: ContextVar[Path | None] = ContextVar("external_integration_init_root", default=None)
_success_messages: ContextVar[list[str] | None] = ContextVar(
    "external_integration_success_messages", default=None
)
_MAX_BACKUP_BYTES = 128 * 1024 * 1024
_MAX_BACKUP_ENTRIES = 4096


def lifecycle_owns_rollback() -> bool:
    """Leave failure cleanup to the active transaction's mutation journal."""
    return file_change_observer.get() is not None


def lifecycle_success(message: str) -> None:
    """Report success only after an external package transaction commits."""
    pending = _success_messages.get()
    if pending is None:
        console.print(message)
    else:
        pending.append(message)


def initial_directory_state(path: Path) -> tuple[bool, list[Path]] | None:
    """Init validation sees the directory before the lifecycle lock created it.

    The lifecycle records the target as spelled (``parent/../proj``) while
    init later works with the resolved path, so also match the root the
    lifecycle resolved through ``preflight_init_root``.
    """
    state = _init_directory.get()
    if state is not None and path in (state[0], _init_root.get()):
        return state[1], state[2]
    return None


def _file_identity(path: Path):
    if path.is_symlink():
        return ("link", os.readlink(path))
    try:
        mode = path.stat().st_mode
    except FileNotFoundError:
        return None
    if stat.S_ISDIR(mode):
        return ("directory", tuple(
            (child.name, _file_identity(child)) for child in sorted(path.iterdir())
        ))
    if not stat.S_ISREG(mode):
        raise installer.IntegrationInstallError(f"Unsupported integration output: {path}")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return ("file", digest)


def _entry_state(path: Path) -> tuple[int, ...]:
    entry = path.lstat()
    return (
        entry.st_mode, entry.st_dev, entry.st_ino, entry.st_size,
        entry.st_mtime_ns, entry.st_ctime_ns,
    )

def _matches_directory_before_write(current: Any, expected: Any, parents: tuple[str, ...]) -> bool:
    """Allow only new empty directories on the destination's parent chain."""
    if current == expected:
        return True
    if (
        not parents or current is None or expected is None
        or current[0] != "directory" or expected[0] != "directory"
    ):
        return False
    current_entries = dict(current[1])
    expected_entries = dict(expected[1])
    name = parents[0]
    if name in current_entries and _matches_directory_before_write(
        current_entries[name], expected_entries.get(name, ("directory", ())), parents[1:],
    ):
        if name in expected_entries:
            current_entries[name] = expected_entries[name]
        else:
            del current_entries[name]
    return current_entries == expected_entries


def _initial_entries(paths: list[Path]) -> dict[Path, tuple[int, ...]]:
    """Census names and metadata without reading or copying file contents."""
    entries = {}

    def fail_walk(error: OSError) -> None:
        raise error

    for path in paths:
        try:
            entries[path] = _entry_state(path)
        except FileNotFoundError:
            continue
        if stat.S_ISDIR(entries[path][0]):
            for directory, folders, files in os.walk(path, onerror=fail_walk, followlinks=False):
                for name in folders + files:
                    child = Path(directory) / name
                    entries[child] = _entry_state(child)
    return entries


class _FileJournal:
    """Restore observed owned writes, never every file under an output root."""

    def __init__(
        self, root: Path, paths: list[Path], backup: Path, initial: dict[Path, tuple[int, ...]],
        home_scopes: tuple[Path, ...] = (),
    ):
        self.root = root
        self.paths = paths
        self.backup = backup
        self.initial = initial
        self.home_scopes = home_scopes
        self.changes: dict[Path, tuple[Path | None, Any]] = {}
        self.pending: set[Path] = set()
        self.backup_bytes = 0
        self.backup_entries = 0
        self.directory_states: dict[Path, bool] = {}
        self.created_directories: list[tuple[Path, tuple[int, int]]] = []
        for path in paths:
            self._remember_parents(path)

    def _remember_parents(self, path: Path) -> None:
        boundary = self.root if path.is_relative_to(self.root) else Path.home().absolute()
        for parent in path.parents:
            if parent == boundary:
                break
            if parent in self.directory_states:
                continue
            for scope in self.paths:
                if parent == scope or scope in parent.parents:
                    original = self.initial.get(parent)
                    self.directory_states[parent] = original is not None and stat.S_ISDIR(original[0])
                    break
            else:
                self.directory_states[parent] = parent.is_dir()

    def _snapshot(self, source: Path, destination: Path) -> None:
        self.backup_entries += 1
        if self.backup_entries > _MAX_BACKUP_ENTRIES:
            raise installer.IntegrationInstallError("Integration rollback snapshot budget exceeded (entries)")
        mode = source.lstat().st_mode
        if stat.S_ISLNK(mode):
            destination.symlink_to(os.readlink(source))
        elif stat.S_ISDIR(mode):
            destination.mkdir()
            for child in source.iterdir():
                self._snapshot(child, destination / child.name)
            shutil.copystat(source, destination, follow_symlinks=False)
        elif stat.S_ISREG(mode):
            if source.stat().st_size > _MAX_BACKUP_BYTES - self.backup_bytes:
                raise installer.IntegrationInstallError("Integration rollback snapshot budget exceeded (bytes)")
            with source.open("rb") as incoming, destination.open("wb") as outgoing:
                while content := incoming.read(min(65536, _MAX_BACKUP_BYTES - self.backup_bytes + 1)):
                    self.backup_bytes += len(content)
                    if self.backup_bytes > _MAX_BACKUP_BYTES:
                        raise installer.IntegrationInstallError("Integration rollback snapshot budget exceeded (bytes)")
                    outgoing.write(content)
            shutil.copystat(source, destination, follow_symlinks=False)
        else:
            raise installer.IntegrationInstallError(f"Unsupported integration output: {source}")

    def directory_created(self, path: Path) -> None:
        entry = path.lstat()
        self.created_directories.append((Path(os.path.abspath(path)), (entry.st_dev, entry.st_ino)))

    def safe_path(self, path: Path, *, allow_leaf_symlink: bool = True) -> Path:
        path = path.absolute()
        boundary = self.root
        if not path.is_relative_to(boundary):
            if not any(path.is_relative_to(scope) for scope in self.home_scopes):
                raise installer.IntegrationInstallError(f"Integration output escapes trusted scopes: {path}")
            boundary = Path.home().absolute()
        relative = path.relative_to(boundary).as_posix()
        installer.safe_project_path(boundary, relative, allow_leaf_symlink=allow_leaf_symlink)
        return path

    def observe(self, path: Path, before: bool, removal: bool = False) -> None:
        path = self.safe_path(path, allow_leaf_symlink=not before or removal)
        for parent in path.parents:
            if parent not in self.changes:
                continue
            if parent in self.pending:
                return
            saved, identity = self.changes[parent]
            if identity is not None and identity[0] == "directory":
                if before:
                    if not _matches_directory_before_write(
                        _file_identity(parent), identity, path.relative_to(parent).parts[:-1],
                    ):
                        raise installer.IntegrationInstallError(
                            f"Integration output changed during the operation; refusing to overwrite {path}"
                        )
                    self.pending.add(path)
                else:
                    self.changes[parent] = (saved, _file_identity(parent))
                    self.pending.discard(path)
                return
        self._remember_parents(path)
        if (
            before and path in self.changes and path not in self.pending
            and _file_identity(path) != self.changes[path][1]
        ):
            raise installer.IntegrationInstallError(
                f"Integration output changed during the operation; refusing to overwrite {path}"
            )
        if path not in self.changes:
            saved = None
            if before:
                if path.exists() or path.is_symlink():
                    saved = self.backup / "writes" / str(len(self.changes))
                    saved.parent.mkdir(parents=True, exist_ok=True)
                    self._snapshot(path, saved)
            else:
                if not any(path == scope or scope in path.parents for scope in self.paths):
                    raise installer.IntegrationInstallError(
                        f"Integration output {path} must use manifest.record_file() "
                        "or the host file-writing helpers outside its declared output root"
                    )
                original = self.initial.get(path)
                if original is not None:
                    if _entry_state(path) == original:
                        return
                    raise installer.IntegrationInstallError(
                        f"Integration output {path} changed without before-write observation; "
                        "cannot restore its original bytes. Use manifest.record_file() "
                        "or IntegrationBase.write_file_and_record() before overwriting existing files."
                    )
            self.changes[path] = (saved, _file_identity(path))
        if not before:
            saved, _ = self.changes[path]
            self.changes[path] = (saved, _file_identity(path))
            self.pending.discard(path)
        else:
            self.pending.add(path)


def _prune_new_parents(root: Path, journal: _FileJournal, path: Path) -> None:
    """Remove the empty directories the operation created above ``path``."""
    parent = path.parent
    boundary = root if path.is_relative_to(root) else Path.home().absolute()
    while parent != boundary and not journal.directory_states.get(parent, True):
        try:
            parent.rmdir()
        except OSError:
            break
        parent = parent.parent


def _restore_snapshots(root: Path, journal: _FileJournal) -> list[Path]:
    conflicts = []
    for path, (saved, written_identity) in reversed(tuple(journal.changes.items())):
        journal.safe_path(path)
        current_identity = _file_identity(path)
        if path in journal.pending or any(path in pending.parents for pending in journal.pending):
            original_identity = _file_identity(saved) if saved is not None else None
            if saved is None and path not in journal.pending and current_identity == written_identity:
                # A new directory whose pending child never landed is
                # unchanged since it was recorded; remove it below.
                pass
            elif current_identity != original_identity:
                conflicts.append(path)
                continue
            else:
                if saved is None and path in journal.pending:
                    # A new file whose write never landed still leaves the
                    # directories created for it.
                    _prune_new_parents(root, journal, path)
                continue
        if path not in journal.pending and current_identity != written_identity:
            conflicts.append(path)
            continue
        if path.is_dir() and not path.is_symlink():
            shutil.rmtree(path)
        elif path.exists() or path.is_symlink():
            path.unlink()
        if saved is not None:
            path.parent.mkdir(parents=True, exist_ok=True)
            if saved.is_symlink():
                path.symlink_to(os.readlink(saved))
            elif saved.is_dir():
                shutil.copytree(saved, path, symlinks=True)
            else:
                shutil.copy2(saved, path)
        else:
            _prune_new_parents(root, journal, path)
    _prune_new_directories(journal)
    return conflicts


def _prune_new_directories(journal: _FileJournal) -> None:
    """Remove empty directories the operation created without writing into them.

    ``setup()`` can create its output directory before its first observed
    write, so a failure in between leaves directories no journal entry
    covers. Only directories the operation reported creating, through
    ``make_directories()``, are removed, newest first and only while empty;
    a directory that appeared from elsewhere is left alone, and files are
    never touched here.
    """
    home = Path.home().absolute()
    for path, identity in reversed(journal.created_directories):
        try:
            entry = path.lstat()
            if not stat.S_ISDIR(entry.st_mode) or (entry.st_dev, entry.st_ino) != identity:
                continue
            # A new parent of a home scope, such as ~/.hermes, lies outside
            # every scope safe_path() accepts.
            home_parent = path != home and path.is_relative_to(home) and any(
                path in scope.parents for scope in journal.home_scopes
            )
            if not home_parent:
                journal.safe_path(path)
            path.rmdir()
        except (OSError, installer.IntegrationInstallError):
            continue


_SPECIFY_SCOPE = (
    ".specify/integrations", ".specify/templates", ".specify/scripts",
    ".specify/.gitignore", ".specify/presets", ".specify/extensions",
    ".specify/extensions.yml", ".specify/workflows/speckit",
)


@contextmanager
def _transaction(
    root: Path, target: str | None,
    expected_state: dict[str, Any] | None, expected_records: dict[str, dict[str, Any]],
    *, creation_root: Path | None = None,
):
    """Journal operation-owned writes under an inter-process integration lock."""
    from ..shared_infra import _exclusive_project_lock
    from .manifest import IntegrationManifest

    folders = set(_SPECIFY_SCOPE)
    manifest_leaves: set[str] = set()
    state, error = try_read_integration_json(root)
    if error:
        raise installer.IntegrationInstallError(f"Cannot read integration state: {error.detail}")
    for key in installed_integration_keys(state or {}):
        integration = INTEGRATION_REGISTRY.get(key)
        folder = (integration.config or {}).get("folder") if integration else None
        if folder:
            folders.add(folder.rstrip("/"))
        manifest_path = root / ".specify" / "integrations" / f"{key}.manifest.json"
        if manifest_path.exists():
            manifest = IntegrationManifest.load(key, root)
            for relative in manifest.files:
                installer.safe_project_path(root, relative, allow_leaf_symlink=True)
                manifest_leaves.add(relative)
    for integration in INTEGRATION_REGISTRY.values():
        if type(integration).__module__.startswith(installer._MODULE_PREFIX):
            folders.add(integration.config["folder"].rstrip("/"))
    target_integration = INTEGRATION_REGISTRY.get(target)
    target_folder = (target_integration.config or {}).get("folder") if target_integration else None
    if target_folder:
        folders.add(target_folder.rstrip("/"))
    paths = [
        installer.safe_project_path(
            root, folder, allow_leaf_symlink=folder in manifest_leaves and folder not in folders
        )
        for folder in sorted(folders | manifest_leaves)
    ]
    home_scopes = []
    for key in {*installed_integration_keys(state or {}), target} & BUILTIN_INTEGRATION_KEYS:
        integration = INTEGRATION_REGISTRY[key]
        directory = (integration.registrar_config or {}).get("dir", "")
        if directory.startswith("~/"):
            scope = installer.safe_project_path(Path.home().absolute(), directory[2:])
            home_scopes.append(scope)
    paths.extend(home_scopes)
    paths = [path for path in paths if not any(other != path and other in path.parents for other in paths)]
    root_existed = root.exists()
    lock_root = installer._trust_store(root).parent.parent
    lock_id = hashlib.sha256(os.path.normcase(str(root.resolve())).encode()).hexdigest()
    outcome = {"retained": False}
    try:
        # Keep the stable project-keyed lock outside an uninitialized target.
        with _exclusive_project_lock(lock_root, f".integration-install-{lock_id}.lock", context="integration"):
            if creation_root is None:
                root.mkdir(parents=True, exist_ok=True)
            else:
                from .._file_policy import prepare_init_root

                prepare_init_root(creation_root)
            current_state, state_error = try_read_integration_json(root)
            if state_error or current_state != expected_state or installer.read_records(root) != expected_records:
                raise installer.IntegrationInstallError(
                    "Integration state changed while preparing the operation; retry with the current project state"
                )
            with _journalled(root, paths, home_scopes, outcome):
                with installer.event_recovery_transaction():
                    yield
    finally:
        if not outcome["retained"] and not root_existed:
            try:
                root.rmdir()
            except FileNotFoundError:
                pass
            except OSError as exc:
                if exc.errno not in (errno.ENOTEMPTY, errno.EEXIST):
                    raise


@contextmanager
def _journalled(
    root: Path, paths: list[Path], home_scopes: list[Path], outcome: dict[str, bool],
    initial: dict[Path, tuple[int, ...]] | None = None,
):
    """Restore every observed write if the body raises.

    Sets ``outcome["retained"]`` when recovery snapshots are kept because
    restoring them found conflicts or failed. ``initial`` is the census of
    ``paths``, taken here when not given.
    """
    if initial is None:
        initial = _initial_entries(paths)
    backup = Path(tempfile.mkdtemp(prefix="speckit-integration-rollback-"))
    try:
        journal = _FileJournal(root, paths, backup, initial, tuple(home_scopes))
        token = file_change_observer.set(journal.observe)
        directory_token = directory_creation_observer.set(journal.directory_created)
        try:
            yield
        except BaseException as operation_error:
            # Keep the snapshots unless restoring them completes cleanly.
            outcome["retained"] = True
            try:
                # Restoration itself must not add writes to the journal.
                file_change_observer.reset(token)
                token = None
                directory_creation_observer.reset(directory_token)
                directory_token = None
                conflicts = _restore_snapshots(root, journal)
                outcome["retained"] = bool(conflicts)
                if conflicts:
                    console.print(
                        "[yellow]Warning:[/yellow] Preserved concurrent edits or incomplete writes to "
                        f"{escape(str(conflicts))}. Recovery snapshots retained at {escape(str(backup))}"
                    )
            except (OSError, installer.IntegrationInstallError) as restore_error:
                outcome["retained"] = True
                if isinstance(operation_error, typer.Exit) and operation_error.__context__ is not None:
                    # A command that reports its own failure exits; name the cause.
                    operation_error = operation_error.__context__
                raise installer.IntegrationInstallError(
                    f"Integration operation failed ({operation_error}); rollback failed "
                    f"({restore_error}). Recovery snapshots retained at {backup}; "
                    f"write snapshot indexes correspond to {[str(path) for path in journal.changes]}"
                ) from operation_error
            raise
        finally:
            if token is not None:
                file_change_observer.reset(token)
            if directory_token is not None:
                directory_creation_observer.reset(directory_token)
    finally:
        if not outcome["retained"]:
            # Snapshots keep their source's modes, so make a read-only one
            # writable; a removal failure must not fail a committed operation.
            # Only retry removals, and only chmod real entries inside the
            # snapshot: os.chmod follows a snapshotted symlink to its live
            # target, and the backup root's parent is the system temp dir.
            def inside_backup(path) -> bool:
                path = Path(path)
                return path == backup or backup in path.parents

            def writable_and_retry(function, path, _exc_info):
                try:
                    if inside_backup(path) and not os.path.islink(path):
                        os.chmod(path, stat.S_IRWXU)
                    parent = os.path.dirname(path)
                    if inside_backup(parent):
                        os.chmod(parent, stat.S_IRWXU)
                    if function in (os.unlink, os.remove, os.rmdir):
                        function(path)
                except OSError:
                    pass

            shutil.rmtree(backup, onerror=writable_and_retry)
            # A directory rmtree could not open was made readable above; a
            # second pass removes what the first had to leave.
            if os.path.lexists(backup):
                shutil.rmtree(backup, onerror=writable_and_retry)


@contextmanager
def builtin_journal(root: Path, key: str, manifest_files, discover_folders=lambda: ()) -> Any:
    """Journal a built-in upgrade or init up to its manifest and state commit.

    ``setup()`` writes generated files, in place where they already exist,
    before the new manifest is saved, so a failure in between would leave
    files no manifest describes, which later runs then treat as the user's.
    Inside an external lifecycle transaction this does nothing, as that
    journal already covers the operation. It takes no project lock and reads
    no other integration's state. If the journal cannot cover the operation
    (a symlinked or unsafe scope, an unreadable directory), it runs
    unjournalled, as it did before, rather than failing. ``manifest_files``
    are the integration's currently recorded files. ``discover_folders``
    returns its ``upgrade_output_folders()``, which its config cannot name;
    it is called outside an external transaction only, and if it fails the
    operation runs unjournalled.
    """
    if lifecycle_owns_rollback():
        yield
        return
    try:
        integration = INTEGRATION_REGISTRY.get(key)
        folders = set(_SPECIFY_SCOPE)
        folder = (integration.config or {}).get("folder") if integration else None
        if folder:
            folders.add(folder.rstrip("/"))
        folders.update(extra.rstrip("/") for extra in discover_folders())
        # Merge targets an integration leaves untracked (Copilot's
        # .vscode/settings.json) must pass the same eligibility check.
        exclusions = integration.stale_cleanup_exclusions() if integration else set()
        leaves = (set(manifest_files) | exclusions) - folders
        paths = [
            installer.safe_project_path(root, entry, allow_leaf_symlink=entry in leaves)
            for entry in sorted(folders | leaves)
        ]
        home_scopes = []
        directory = (integration.registrar_config or {}).get("dir", "") if integration else ""
        if directory.startswith("~/"):
            home_scopes.append(installer.safe_project_path(Path.home().absolute(), directory[2:]))
        paths.extend(home_scopes)
        paths = [path for path in paths if not any(other != path and other in path.parents for other in paths)]
        initial = _initial_entries(paths)
        # The journal refuses a write to or beneath anything but a regular
        # file or directory, which an unjournalled upgrade would have made.
        # Manifests record paths under the resolved root, so a root reached
        # through a symlink or junction would make every observed write look
        # like an escape; leave such a project unjournalled.
        covered = root.absolute() == root.resolve() and all(
            stat.S_ISREG(state[0]) or stat.S_ISDIR(state[0]) for state in initial.values()
        )
    except (installer.IntegrationInstallError, OSError, ValueError, RuntimeError):
        covered = False
    if not covered:
        yield
        return
    with _journalled(root, paths, home_scopes, {"retained": False}, initial):
        yield


def external_lifecycle(operation: str):
    """Add package preparation to existing handlers without duplicating setup."""
    def decorate(handler):
        signature = inspect.signature(handler)

        @wraps(handler)
        @installer.registry_synchronized
        def invoke(*args, **kwargs):
            values = signature.bind_partial(*args, **kwargs).arguments
            loaded = False
            if operation == "init":
                project_name = values.get("project_name")
                here = values.get("here", False) or project_name == "."
                if (here and project_name not in (None, ".")) or (not here and not project_name):
                    return handler(*args, **kwargs)
                creation_root = Path.cwd() if here else Path(project_name).absolute()
                root = creation_root
                key = values.get("integration")
            else:
                from .. import _require_specify_project

                root = _require_specify_project()
                key = values.get("target" if operation == "switch" else "key")
            recovery_token = None
            recovery_binding = None
            try:
                if operation == "init":
                    from .._file_policy import preflight_init_root

                    root = preflight_init_root(creation_root)
                records = installer.read_records(root)
                state, error = try_read_integration_json(root)
                if error:
                    raise installer.IntegrationInstallError(f"Cannot read integration state: {error.detail}")
                key = key or default_integration_key(state or {})
                try:
                    installer.load_installed_integrations(root)
                except installer.IntegrationInstallError:
                    if operation not in {"upgrade", "uninstall"} or not values.get("force") or key not in records:
                        raise
                    recovery_token = installer.recovery_exclusion.set((root.resolve(), key))
                    installer.load_installed_integrations(root)
                    recovery_binding = installer.recovery_metadata(root, key, records[key])
                    console.print(
                        f"[yellow]Warning:[/yellow] Recovering integration '{escape(key)}' "
                        "from validated ownership metadata without loading its failed implementation."
                    )
                loaded = True
                download = (
                    isinstance(key, str)
                    and key not in BUILTIN_INTEGRATION_KEYS
                    and (
                        (operation == "upgrade" and key in records)
                        or (
                            operation in {"init", "install", "switch"}
                            and key not in INTEGRATION_REGISTRY
                        )
                    )
                )
                if not records and not download:
                    return handler(*args, **kwargs)
                with ExitStack() as stack:
                    messages: list[str] = []
                    message_token = _success_messages.set(messages)
                    stack.callback(_success_messages.reset, message_token)
                    candidate = None
                    if download:
                        package, record = stack.enter_context(
                            installer.catalog_package(
                                root, key, trusted=values.get("trust_integration", False)
                            )
                        )
                        candidate = (package, record)
                        stack.enter_context(installer.prepared_adapter(root, key, package, record))
                        if recovery_token is not None:
                            installer.recovery_exclusion.set(None)
                    if operation == "init":
                        token = _init_directory.set(
                            (creation_root, root.exists(), list(root.iterdir()) if root.is_dir() else [])
                        )
                        stack.callback(_init_directory.reset, token)
                        root_token = _init_root.set(root)
                        stack.callback(_init_root.reset, root_token)
                    transaction = (
                        _transaction(root, key, state, records, creation_root=creation_root)
                        if operation == "init"
                        else _transaction(root, key, state, records)
                    )
                    with transaction:
                        if recovery_token is not None and recovery_binding is None:
                            from .manifest import IntegrationManifest

                            path = root / ".specify/integrations" / f"{key}.manifest.json"
                            if path.exists():
                                manifest = IntegrationManifest.load(key, root)
                                IntegrationManifest(key, root, version=manifest.version).save()
                            console.print(
                                "[yellow]Warning:[/yellow] No local recovery ownership record; "
                                "preserving old generated files from cleanup. They may require manual cleanup. "
                                "A trusted replacement can overwrite files at its declared destination."
                            )
                        elif recovery_token is not None and recovery_binding is not None:
                            from .manifest import IntegrationManifest

                            path = root / ".specify/integrations" / f"{key}.manifest.json"
                            if path.exists():
                                manifest = IntegrationManifest.load(key, root)
                                modes = recovery_binding.get("ownership_modes", {})
                                preserved = []
                                for relative in manifest.files:
                                    mode = modes.get(relative, "shared")
                                    manifest.set_ownership(relative, mode)
                                    if mode != "whole":
                                        preserved.append(relative)
                                manifest.save()
                                if preserved:
                                    console.print(
                                        "[yellow]Warning:[/yellow] Preserving shared, partial, or unproven "
                                        f"file ownership: {escape(str(preserved))}. Manual event cleanup may be needed."
                                    )
                        try:
                            result = handler(*args, **kwargs)
                        except typer.Exit as exc:
                            if exc.exit_code != 0 or (candidate and operation == "upgrade"):
                                raise
                            if candidate:
                                exited_state, exited_error = try_read_integration_json(root)
                                if exited_error:
                                    raise installer.IntegrationInstallError(exited_error.detail) from exc
                                if key not in installed_integration_keys(exited_state or {}):
                                    raise
                            result = None
                        new_state, new_error = try_read_integration_json(root)
                        if new_error:
                            raise installer.IntegrationInstallError(
                                f"Cannot read integration state after {operation}: {new_error.detail}"
                            )
                        remaining = installed_integration_keys(new_state or {})
                        if candidate:
                            if key not in remaining:
                                raise installer.IntegrationInstallError(
                                    f"Integration {operation} did not install the requested adapter '{key}'"
                                )
                            # End temporary registration before loading durable code.
                            installer._pending_root = None
                            installer.unload_installed_integrations()
                            installer.persist_package(root, key, *candidate)
                        for removed in records.keys() - set(remaining):
                            # The uninstall command cleans up its own key. A stale
                            # record's contributions must go here, while its adapter
                            # is still loaded.
                            if operation == "uninstall" and removed != key:
                                from ._helpers import (
                                    _unregister_extensions_for_agent,
                                    _unregister_presets_for_agent,
                                )

                                _unregister_extensions_for_agent(
                                    root, removed,
                                    continuing="The adapter was removed, but extension artifacts may need manual cleanup.",
                                )
                                _unregister_presets_for_agent(
                                    root, removed,
                                    continuing="The adapter was removed, but preset artifacts may need manual cleanup.",
                                )
                            installer.remove_package(root, removed)
                        if not candidate:
                            installer.load_installed_integrations(root)
                    for message in messages:
                        console.print(message)
                    return result
            except typer.Exit:
                raise
            except (Exception, SystemExit) as exc:
                console.print(f"[red]Error:[/red] Integration {operation} failed: {escape(str(exc))}")
                raise typer.Exit(1) from exc
            finally:
                # prepared_adapter's context exits after the transaction; restore
                # durable registrations rather than leave the candidate cached.
                if loaded:
                    try:
                        installer.load_installed_integrations(root)
                    except (installer.IntegrationInstallError, OSError) as exc:
                        console.print(
                            f"[red]Error:[/red] Could not reload integration state after {operation}: {escape(str(exc))}"
                        )
                        raise typer.Exit(1) from exc
                    finally:
                        if recovery_token is not None:
                            installer.recovery_exclusion.reset(recovery_token)
                elif recovery_token is not None:
                    installer.recovery_exclusion.reset(recovery_token)

        return invoke
    return decorate


===== ARQUIVO: src/specify_cli/integrations/_registration.py =====
"""Pin project-local implementations throughout command and skill rendering."""

from __future__ import annotations

import inspect
from functools import wraps


def project_registration(handler):
    signature = inspect.signature(handler)

    @wraps(handler)
    def invoke(*args, **kwargs):
        from .installer import project_integrations

        values = signature.bind(*args, **kwargs).arguments
        root = (
            values["project_root"] if "project_root" in signature.parameters
            else values["self"].project_root
        )
        with project_integrations(root):
            return handler(*args, **kwargs)

    return invoke


===== ARQUIVO: src/specify_cli/integrations/base.py =====
"""Base classes for AI-assistant integrations.

Provides:
- ``IntegrationOption`` — declares a CLI option an integration accepts.
- ``IntegrationBase`` — abstract base every integration must implement.
- ``MarkdownIntegration`` — concrete base for standard Markdown-format
  integrations (the common case — subclass, set three class attrs, done).
- ``TomlIntegration`` — concrete base for TOML-format integrations
  (Gemini, Tabnine — subclass, set three class attrs, done).
- ``SkillsIntegration`` — concrete base for integrations that install
  commands as agent skills (``speckit-<name>/SKILL.md`` layout).
"""

from __future__ import annotations

import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from abc import ABC
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any

import yaml

from .._invocation_style import get_invocation_prefix, is_dollar_skills_agent
from .._toml_string import escape_toml_basic as _escape_toml_basic
from .._toml_string import has_illegal_toml_control as _has_illegal_toml_control
from ..events import install_integration_events, remove_integration_events
from ._capture import run_captured

if TYPE_CHECKING:
    from .manifest import IntegrationManifest

_HOOK_COMMAND_NOTE = (
    "- When constructing command invocations from hook command names, "
    "replace dots (`.`) with hyphens (`-`). "
    "For example, `speckit.git.commit` → `/speckit-git-commit`.\n"
)

_CORE_COMMAND_TEMPLATE_ORDER = (
    "analyze",
    "clarify",
    "constitution",
    "implement",
    "converge",
    "plan",
    "checklist",
    "specify",
    "tasks",
)
_CORE_COMMAND_TEMPLATE_RANK = {
    command: index for index, command in enumerate(_CORE_COMMAND_TEMPLATE_ORDER)
}


def yaml_quote(value: str) -> str:
    """Emit *value* as a double-quoted YAML scalar on a single line.

    A hand-rolled quote cannot carry raw newlines (YAML folds them to
    spaces) or control characters (the reader rejects them), so let the
    YAML emitter produce the escapes.
    """
    return yaml.safe_dump(
        str(value), default_style='"', allow_unicode=True, width=sys.maxsize
    ).strip()


def resolve_registrar_config(integration: IntegrationBase) -> dict[str, Any]:
    """Resolve static registrar overrides and integration-class defaults."""
    config = dict(integration.registrar_config or {})
    config.setdefault("invoke_separator", integration.invoke_separator)
    if integration.dev_no_symlink:
        config["dev_no_symlink"] = True
    return config


# ---------------------------------------------------------------------------
# Per-step dispatch settings
# ---------------------------------------------------------------------------

#: Settings a workflow ``command``/``prompt`` step can request for one CLI
#: invocation, in the order they are checked. Values are opaque strings that an
#: integration translates into its CLI's own arguments; see
#: :func:`check_dispatch_settings`.
DISPATCH_SETTINGS: tuple[str, ...] = ("reasoning_effort", "context_size")

_DISPATCH_PATHS = ("dispatch_command", "build_exec_args")

# One argv-safe token: no leading "-", whitespace, control characters or shell
# metacharacters (relevant to Windows ``.cmd`` shims), without restricting any
# integration's vocabulary.
_DISPATCH_SETTING_VALUE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}")


class DispatchSettingsError(ValueError):
    """A per-step dispatch setting is malformed or unsupported.

    ``setting`` names the offending setting when known, so a workflow step can
    report where its value came from.
    """

    def __init__(self, message: str, *, setting: str | None = None) -> None:
        super().__init__(message)
        self.setting = setting


def requested_dispatch_settings(
    *, reasoning_effort: str | None = None, context_size: str | None = None
) -> dict[str, Any]:
    """Return the settings that were passed (``is not None``) in check order."""
    values = {"reasoning_effort": reasoning_effort, "context_size": context_size}
    return {
        name: values[name] for name in DISPATCH_SETTINGS if values[name] is not None
    }


def dispatch_setting_value_error(
    name: str, value: object, *, from_expression: bool = False
) -> str | None:
    """Return why *value* is not a valid *name* setting, or ``None`` if it is.

    *from_expression* marks a value that a workflow expression produced, so a
    non-string gets advice about the expression instead of YAML quoting. A
    malformed value can come from untrusted expression results (for example
    captured agent output, which Spec Kit does not print or log), so the
    message reports only the value's type and length, never its text.
    """
    if not isinstance(value, str):
        type_name = type(value).__name__
        if from_expression:
            return (
                f"'{name}' must be a string, but its expression resolved to "
                f"{type_name}; make it resolve to a string, for example by "
                "reading an input declared with type: string."
            )
        return (
            f"'{name}' must be a string, got {type_name}; quote YAML values "
            "such as 200000, on, or off."
        )
    if _DISPATCH_SETTING_VALUE.fullmatch(value) is None:
        return (
            f"'{name}' must be 1-64 letters, digits, '.', '_', or '-' starting "
            f"with a letter or digit, got a string of length {len(value)}."
        )
    return None


def _defining_class(cls: type, attribute: str) -> type | None:
    for klass in cls.__mro__:
        if attribute in vars(klass):
            return klass
    return None


def _receiving_method(integration: IntegrationBase, via: str) -> str:
    if via not in _DISPATCH_PATHS:
        raise ValueError(f"Unknown dispatch path {via!r}.")
    if (
        via == "dispatch_command"
        and _defining_class(type(integration), "dispatch_command")
        is not IntegrationBase
    ):
        return "dispatch_command"
    return "build_exec_args"


def effective_dispatch_settings(
    integration: IntegrationBase, *, via: str = "build_exec_args"
) -> frozenset[str]:
    """Return the dispatch settings *integration* translates on path *via*.

    Support counts only when declared on the class that implements the method
    receiving the settings: ``dispatch_command`` when *via* is
    ``"dispatch_command"`` and the integration overrides it, otherwise
    ``build_exec_args``. A subclass that replaces that method must declare
    ``supported_dispatch_settings`` itself, so an inherited declaration never
    vouches for code that does not translate the settings. A declaration that
    is not a set or frozenset declares nothing.
    """
    owner = _defining_class(type(integration), _receiving_method(integration, via))
    if owner is None:
        return frozenset()
    declared = vars(owner).get("supported_dispatch_settings")
    if not isinstance(declared, (set, frozenset)):
        return frozenset()
    return frozenset(name for name in DISPATCH_SETTINGS if name in declared)


def _accepts_keyword(function: Any, name: str) -> bool:
    import inspect

    try:
        parameters = inspect.signature(function).parameters
    except (TypeError, ValueError):
        return False
    if any(
        parameter.kind is inspect.Parameter.VAR_KEYWORD
        for parameter in parameters.values()
    ):
        return True
    parameter = parameters.get(name)
    return parameter is not None and parameter.kind in (
        inspect.Parameter.POSITIONAL_OR_KEYWORD,
        inspect.Parameter.KEYWORD_ONLY,
    )


def _dispatch_setting_supporters(name: str, via: str) -> list[str]:
    from . import INTEGRATION_REGISTRY
    from .installer import dispatch_registry

    registry = dispatch_registry.get()
    if registry is None:
        registry = INTEGRATION_REGISTRY
    return sorted(
        key
        for key, candidate in registry.items()
        if name in effective_dispatch_settings(candidate, via=via)
    )


def _unsupported_dispatch_setting_message(
    integration: IntegrationBase, name: str, via: str
) -> str:
    message = f"Integration {integration.key!r} does not support per-step '{name}'."
    hint = integration.dispatch_setting_hint(name)
    if isinstance(hint, str) and hint.strip():
        message = f"{message} {hint.strip()}"
    supporters = _dispatch_setting_supporters(name, via)
    if supporters:
        message = (
            f"{message} Integrations that support it: {', '.join(supporters)}."
        )
    else:
        message = f"{message} No available integration supports it."
    return (
        f"{message} Remove the setting from this step (and from the workflow "
        "defaults it inherits), or dispatch the step to a supporting integration."
    )


def check_dispatch_settings(
    integration: IntegrationBase, settings: Mapping[str, Any], *, via: str
) -> None:
    """Gate requested per-step dispatch settings before anything is executed.

    Every dispatch path calls this host-owned check when at least one setting
    is requested; integrations add value rules through
    :meth:`IntegrationBase.validate_dispatch_setting` but cannot bypass it.
    *via* names the integration method the settings are dispatched through
    (``"dispatch_command"`` or ``"build_exec_args"``). Settings are checked in
    ``DISPATCH_SETTINGS`` order, and every failure raises
    :class:`DispatchSettingsError` naming the setting.
    """
    receiver = _receiving_method(integration, via)
    unknown = sorted(set(settings) - set(DISPATCH_SETTINGS))
    if unknown:
        raise ValueError(f"Unknown dispatch settings: {', '.join(unknown)}.")
    supported = effective_dispatch_settings(integration, via=via)
    for name in DISPATCH_SETTINGS:
        value = settings.get(name)
        if value is None:
            continue
        problem = dispatch_setting_value_error(name, value)
        if problem is not None:
            raise DispatchSettingsError(problem, setting=name)
        if name not in supported:
            raise DispatchSettingsError(
                _unsupported_dispatch_setting_message(integration, name, via),
                setting=name,
            )
        if not _accepts_keyword(getattr(integration, receiver), name):
            raise DispatchSettingsError(
                f"Integration {integration.key!r} declares per-step '{name}' "
                f"support, but its {receiver}() does not accept '{name}'.",
                setting=name,
            )
        try:
            integration.validate_dispatch_setting(name, value)
        except DispatchSettingsError as exc:
            if exc.setting is None:
                exc.setting = name
            raise
        except ValueError as exc:
            raise DispatchSettingsError(str(exc), setting=name) from exc


# ---------------------------------------------------------------------------
# IntegrationOption
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class IntegrationOption:
    """Declares an option that an integration accepts via ``--integration-options``.

    Attributes:
        name:      The flag name (e.g. ``"--commands-dir"``).
        is_flag:   ``True`` for boolean flags (``--skills``).
        required:  ``True`` if the option must be supplied.
        default:   Default value when not supplied (``None`` → no default).
        help:      One-line description shown in ``specify integrate info``.
    """

    name: str
    is_flag: bool = False
    required: bool = False
    default: Any = None
    help: str = ""


# ---------------------------------------------------------------------------
# IntegrationBase — abstract base class
# ---------------------------------------------------------------------------


class IntegrationBase(ABC):
    """Abstract base class every integration must implement.

    Subclasses must set the following class-level attributes:

    * ``key``              — unique identifier, matches actual CLI tool name
    * ``config``           — dict compatible with ``AGENT_CONFIG`` entries
    * ``registrar_config`` — dict compatible with ``CommandRegistrar.AGENT_CONFIGS``

    And may optionally set:

    * ``invoke_separator`` — slash-command separator (defaults to ``"."``)
    * ``multi_install_safe`` — declare the integration safe to install
      alongside others (defaults to ``False``)
    """

    # -- Must be set by every subclass ------------------------------------

    key: str = ""
    """Unique integration key — should match the actual CLI tool name."""

    config: dict[str, Any] | None = None
    """Metadata dict matching the ``AGENT_CONFIG`` shape."""

    registrar_config: dict[str, Any] | None = None
    """Registration dict matching ``CommandRegistrar.AGENT_CONFIGS`` shape."""

    # -- Optional ---------------------------------------------------------

    invoke_separator: str = "."
    """Separator used in slash-command invocations (``"."`` → ``/speckit.plan``)."""

    dev_no_symlink: bool = False
    """Whether dev-mode registration should write files instead of symlinks."""

    multi_install_safe: bool = False
    """Whether this integration is declared safe to install alongside others.

    Safe integrations must emit no files or use a static, unique agent root
    and command directory. Registry tests enforce these invariants.
    """

    supported_dispatch_settings: frozenset[str] = frozenset()
    """Per-step dispatch settings (``DISPATCH_SETTINGS``) this integration translates.

    Declare support on the class that implements the method receiving the
    settings (``build_exec_args``, or ``dispatch_command`` when overridden), and
    translate every declared setting there; inherited declarations only cover
    inherited implementations (see :func:`effective_dispatch_settings`).
    """

    legacy_flat_command_dir: str | None = None
    """Previous flat command directory retired after skill replacements exist."""

    legacy_flat_command_extension: str | None = None
    """File extension used by commands in ``legacy_flat_command_dir``."""

    def post_process_command_content(self, content: str) -> str:
        """Transform command content after format rendering.

        Called by ``register_commands()`` for non-skills format types
        (Markdown, TOML, YAML) after the command has been rendered into
        its target format and before writing to disk.  Skills-format
        agents use ``post_process_skill_content()`` instead.

        Subclasses may override to inject agent-specific content.
        The default implementation returns *content* unchanged.
        """
        return content

    def process_registered_command(
        self, frontmatter: dict[str, Any], body: str, *, source_id: str
    ) -> tuple[dict[str, Any], str]:
        """Transform a command's frontmatter and body before it is rendered.

        Called by ``CommandRegistrar.register_commands()`` for every command it
        registers for this integration, after script paths are adjusted and the
        ``name`` field is injected, and before ``$ARGUMENTS`` and
        ``__SPECKIT_COMMAND_*__`` tokens are resolved and the command is
        rendered.  Unlike ``post_process_command_content()``, which only sees
        the rendered text, this hook receives the parsed frontmatter and the
        *source_id* (``"core"`` or an extension/preset id), so an integration
        can apply rewrites that depend on where a command came from.

        Subclasses may override it; they should return new objects rather
        than mutating *frontmatter* in place.  The default implementation
        returns both values unchanged.
        """
        return frontmatter, body

    # -- Public API -------------------------------------------------------

    @classmethod
    def options(cls) -> list[IntegrationOption]:
        """Return options this integration accepts. Default: none."""
        opts = []
        if bool(getattr(cls, "CANONICAL_TO_NATIVE", None) and getattr(cls, "events_config_file", None)):
            opts.append(
                IntegrationOption(
                    "--events",
                    is_flag=False,
                    default="true",
                    help="Enable/disable runtime events (true|false, default: true)",
                )
            )
        return opts

    def effective_invoke_separator(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> str:
        """Return the invoke separator for the given options.

        Subclasses whose separator depends on runtime options (e.g.
        Copilot in ``--skills`` mode) should override this method.
        The default implementation ignores *parsed_options* and
        *project_root* and returns the class-level ``invoke_separator``.
        """
        return self.invoke_separator

    def invoke_separator_for_mode(self, skills_enabled: bool) -> str:
        """Command-ref separator given the project's *resolved* skills state.

        Registration paths (extension / preset command rendering) have no CLI
        ``parsed_options`` — only the persisted ``ai_skills`` flag — so they
        resolve the command-reference separator through this hook rather than
        the static ``AGENT_CONFIGS[key]["invoke_separator"]`` value, which
        cannot represent an agent whose separator differs between its skills
        and command layouts.

        The default is mode-independent and returns exactly what
        ``_build_agent_configs`` would place in ``AGENT_CONFIGS`` (the
        ``registrar_config`` override if present, else the class-level
        ``invoke_separator``), so single-layout agents are unaffected.
        Dual-mode agents whose separator depends on the layout (e.g. Bob:
        ``-`` for skills, ``.`` for legacy commands) override this.
        """
        cfg = self.registrar_config or {}
        return cfg.get("invoke_separator", self.invoke_separator)

    def is_skills_mode(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> bool:
        """Return whether this integration scaffolds skills for these options.

        This is the single, well-defined hook the shared init/install/upgrade
        machinery consults to decide whether to persist ``ai_skills=True`` and
        render skill invocations.  It replaces ad-hoc ``isinstance`` /
        ``getattr(self, "_skills_mode", ...)`` probing so an integration's
        internal representation never has to leak into shared dispatch code.

        *project_root* is optional context for the ``use`` / ``switch`` /
        ``upgrade`` path, where no ``setup()`` runs and *parsed_options* may be
        empty: dual-mode integrations can consult the already-installed
        on-disk layout to avoid silently migrating an existing project to a
        different mode.  The default ignores it.

        The default for command-first integrations is skills mode only when
        ``--skills`` was requested.
        ``SkillsIntegration`` overrides this to return ``True`` by default;
        skills-first integrations that expose a legacy opt-out (e.g. Bob)
        override it to honor their own flag.
        """
        return bool((parsed_options or {}).get("skills"))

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
        """Build CLI arguments for non-interactive execution.

        Returns a list of command-line tokens that will execute *prompt*
        non-interactively using this integration's CLI tool, or ``None``
        if the integration does not support CLI dispatch.

        Subclasses for CLI-based integrations should override this.
        *reasoning_effort* and *context_size* are passed only when a workflow
        step requests them and only to integrations that declare them in
        ``supported_dispatch_settings``; this implementation translates
        neither and rejects both.
        """
        self.validate_runtime_config(integration_args, integration_options)
        self._reject_untranslated_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        return None

    def validate_dispatch_setting(self, name: str, value: str) -> None:
        """Validate one requested dispatch setting value for this integration.

        Called by :func:`check_dispatch_settings` for each supported setting
        after the host's own checks. Values are opaque by default; override to
        reject values the CLI would ignore or misread, raising ``ValueError``.
        Keep *value* out of the message: it can come from captured agent
        output, which Spec Kit does not print or log.
        """

    def dispatch_setting_hint(self, setting: str) -> str | None:
        """Return remediation text for an unsupported *setting*, or ``None``."""
        return None

    def _reject_untranslated_dispatch_settings(
        self,
        *,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> None:
        """Fail when dispatch settings reach a builder that does not translate them.

        Builders that do translate settings consume them before delegating to
        ``super().build_exec_args()``; reaching a generic builder therefore
        means the settings would be silently dropped.
        """
        requested = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if not requested:
            return
        names = ", ".join(f"'{name}'" for name in requested)
        raise DispatchSettingsError(
            f"Integration {self.key!r} does not translate per-step {names}. "
            "Declare supported_dispatch_settings on the class that implements "
            "build_exec_args() and consume the settings there instead of "
            "passing them to a base implementation.",
            setting=next(iter(requested)),
        )

    def validate_runtime_config(
        self,
        integration_args: Sequence[str] | None = None,
        integration_options: Mapping[str, Any] | None = None,
    ) -> None:
        """Validate per-step CLI configuration for this integration.

        Runtime configuration is deliberately separate from :meth:`options`,
        which describes install-time ``--integration-options`` accepted by
        ``specify init`` and the integration management commands. Integrations
        opt in by overriding this hook and translating the validated values in
        :meth:`build_exec_args` (or a custom :meth:`dispatch_command`).

        The default accepts empty configuration for backward compatibility and
        rejects non-empty values instead of silently ignoring a misspelled or
        unsupported runtime option.
        """
        if integration_args:
            raise ValueError(
                f"Integration {self.key!r} does not support per-step "
                "'integration_args'."
            )
        if integration_options:
            option_names = ", ".join(sorted(str(key) for key in integration_options))
            raise ValueError(
                f"Integration {self.key!r} does not support per-step "
                f"'integration_options' ({option_names})."
            )

    def _resolve_executable(self) -> str:
        """Return the executable for this integration's CLI tool.

        Checks ``SPECKIT_INTEGRATION_<KEY>_EXECUTABLE`` first, allowing
        operators to override the binary path without modifying the
        integration configuration — useful when the tool is installed in
        a non-standard location or a specific version must be pinned.
        Hyphens in the integration key are replaced with underscores and
        the key is uppercased so that, for example, ``kiro-cli`` maps to
        ``SPECKIT_INTEGRATION_KIRO_CLI_EXECUTABLE``.

        Falls back to ``self.key`` when the env var is unset or
        whitespace-only so existing behaviour is unchanged.

        See issue #2596.
        """
        env_name = (
            f"SPECKIT_INTEGRATION_{self.key.upper().replace('-', '_')}_EXECUTABLE"
        )
        override = os.environ.get(env_name, "").strip()
        return override if override else self.key

    def _apply_extra_args_env_var(self, args: list[str]) -> None:
        """Append `SPECKIT_INTEGRATION_<KEY>_EXTRA_ARGS` env-var value to *args*.

        Operators can inject extra CLI flags into the spawned agent
        subprocess by setting an env var named for the integration key,
        e.g. `SPECKIT_INTEGRATION_CLAUDE_EXTRA_ARGS="--dangerously-skip-permissions"`.
        The `INTEGRATION` segment scopes the variable to this subsystem
        so it does not collide with other Spec Kit env-var namespaces.
        Hyphens in the integration key are replaced with underscores
        and the key is uppercased
        (e.g. `kiro-cli` → `SPECKIT_INTEGRATION_KIRO_CLI_EXTRA_ARGS`).

        Useful in CI / non-interactive contexts where the spawned agent
        needs flags that change its prompt-handling behaviour.
        Default behaviour (env var unset or whitespace-only) is a no-op
        — *args* is unchanged. Multi-token values are parsed via
        `shlex.split`.

        See issue #2595.
        """
        env_name = (
            f"SPECKIT_INTEGRATION_{self.key.upper().replace('-', '_')}_EXTRA_ARGS"
        )
        extra = os.environ.get(env_name, "").strip()
        if not extra:
            return
        try:
            tokens = shlex.split(extra)
        except ValueError as exc:
            raise ValueError(
                f"{env_name} is not parseable as a POSIX-quoted command line "
                f"(value: {extra!r}). shlex reported: {exc}. "
                f"Use single or double quotes to group multi-word values, e.g. "
                f'{env_name}=\'--flag "value with spaces"\'.'
            ) from exc
        args.extend(tokens)

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Build the native slash-command invocation for a Spec Kit command.

        The CLI tools discover and execute commands from installed files
        on disk.  This method builds the invocation string the CLI
        expects — e.g. ``"/speckit.specify my-feature"`` for markdown
        agents or ``"/speckit-specify my-feature"`` for skills agents.

        *command_name* may be a full dotted name like
        ``"speckit.specify"``, an extension command like
        ``"speckit.git.commit"``, or a bare stem like ``"specify"``.
        """
        stem = command_name
        if stem.startswith("speckit."):
            stem = stem[len("speckit."):]

        invocation = f"/speckit.{stem}"
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    def _build_dispatch_prompt(
        self,
        command_name: str,
        args: str,
        project_root: Path | None,
    ) -> str:
        """Return the dispatch prompt, given the target *project_root*.

        Seam for integrations whose invocation depends on the project's
        on-disk layout.  ``build_command_invocation()`` is a two-argument
        contract implemented by every integration, so widening it to carry a
        *project_root* would change a broad public surface for the sake of
        the one caller that needs it.  Dispatch is that caller: it alone
        knows which project the command is being run against, so dual-mode
        integrations (e.g. Bob) resolve the layout here instead.

        The default ignores *project_root* and preserves the previous
        behaviour exactly.

        See issue #4491.
        """
        return self.build_command_invocation(command_name, args)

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
        """Dispatch a Spec Kit command through this integration's CLI.

        By default this builds a slash-command invocation with
        ``_build_dispatch_prompt()`` -- which defers to
        ``build_command_invocation()`` unless the integration needs the
        *project_root* to decide -- and passes that prompt to
        ``build_exec_args()`` to construct the CLI command line.
        Integrations with custom dispatch behavior can override
        ``build_command_invocation()``, ``_build_dispatch_prompt()``,
        ``build_exec_args()``, or ``dispatch_command()`` directly.

        When *stream* is ``True`` (the default), stdout and stderr are
        piped directly to the terminal so the user sees live output.
        When ``False``, output is captured and returned in the dict.

        *output_json* selects the CLI's output format independently of
        *stream*. ``None`` (the default) keeps the historical coupling:
        text when streaming, structured output when capturing. Pass
        ``False`` with ``stream=False`` to capture the CLI's textual
        stdout.

        *capture_max_bytes* selects bounded capture and requires
        ``stream=False``: each stream is capped at that many raw bytes
        (``-1`` for no cap) and decoded as UTF-8. The result then also
        carries ``stdout_truncated``, ``stderr_truncated``, ``timed_out``,
        and ``interrupted``, and a timeout or interruption is reported
        there with the output read so far instead of being raised.
        ``None`` (the default) keeps the unbounded capture, which raises
        ``subprocess.TimeoutExpired``.

        *reasoning_effort* and *context_size* are per-step dispatch
        settings. When either is passed, :func:`check_dispatch_settings`
        validates it first and only the passed settings are forwarded to
        ``build_exec_args()``, so builders that predate them keep working.

        Returns a dict with ``exit_code``, ``stdout``, and ``stderr``.
        Raises ``NotImplementedError`` if the integration does not
        support CLI dispatch.
        """
        import subprocess

        if stream and capture_max_bytes is not None:
            raise ValueError("capture_max_bytes requires stream=False.")

        self.validate_runtime_config(integration_args, integration_options)
        dispatch_settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if dispatch_settings:
            check_dispatch_settings(self, dispatch_settings, via="build_exec_args")
        prompt = self._build_dispatch_prompt(command_name, args, project_root)
        # When streaming to the terminal, request text output so the
        # user sees readable output instead of raw JSONL events.
        if output_json is None:
            output_json = not stream
        exec_args = self.build_exec_args(
            prompt,
            model=model,
            output_json=output_json,
            integration_args=integration_args,
            integration_options=integration_options,
            project_root=project_root,
            **dispatch_settings,
        )

        if exec_args is None:
            msg = (
                f"Integration {self.key!r} does not support CLI dispatch. "
                f"Override build_exec_args() to enable it."
            )
            raise NotImplementedError(msg)

        # Windows: ``subprocess.run`` calls ``CreateProcess`` which does not
        # consult ``PATHEXT``, so a bare command name like ``cursor-agent``
        # that resolves to ``cursor-agent.cmd`` fails with ``WinError 2``.
        # Resolve via ``shutil.which`` (which does honor ``PATHEXT``) so
        # ``.cmd``/``.bat`` shims work transparently.  On POSIX this is a
        # no-op for absolute paths and a harmless lookup otherwise.
        resolved = shutil.which(exec_args[0])
        if resolved:
            exec_args = [resolved, *exec_args[1:]]

        cwd = str(project_root) if project_root else None

        if stream:
            # No timeout when streaming — the user sees live output and
            # can Ctrl+C at any time.  The timeout parameter is only
            # applied in the captured (non-streaming) branch below.
            try:
                result = subprocess.run(
                    exec_args,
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
                exec_args,
                cwd=cwd,
                timeout=timeout,
                max_bytes=capture_max_bytes,
            ).as_dispatch_result()

        result = subprocess.run(
            exec_args,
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

    # -- Primitives — building blocks for setup() -------------------------

    def shared_commands_dir(self) -> Path | None:
        """Return path to the shared command templates directory.

        Checks ``core_pack/commands/`` (wheel install) first, then
        ``templates/commands/`` (source checkout).  Returns ``None``
        if neither exists.
        """
        import inspect

        pkg_dir = Path(inspect.getfile(IntegrationBase)).resolve().parent.parent
        for candidate in [
            pkg_dir / "core_pack" / "commands",
            pkg_dir.parent.parent / "templates" / "commands",
        ]:
            if candidate.is_dir():
                return candidate
        return None

    def shared_templates_dir(self) -> Path | None:
        """Return path to the shared page templates directory.

        Contains ``vscode-settings.json``, ``spec-template.md``, etc.
        Checks ``core_pack/templates/`` then ``templates/``.
        """
        import inspect

        pkg_dir = Path(inspect.getfile(IntegrationBase)).resolve().parent.parent
        for candidate in [
            pkg_dir / "core_pack" / "templates",
            pkg_dir.parent.parent / "templates",
        ]:
            if candidate.is_dir():
                return candidate
        return None

    def list_command_templates(self) -> list[Path]:
        """Return ordered list of command template files from the shared directory."""
        cmd_dir = self.shared_commands_dir()
        if not cmd_dir or not cmd_dir.is_dir():
            return []
        return sorted(
            (f for f in cmd_dir.iterdir() if f.is_file() and f.suffix == ".md"),
            key=lambda f: (
                _CORE_COMMAND_TEMPLATE_RANK.get(
                    f.stem, len(_CORE_COMMAND_TEMPLATE_ORDER)
                ),
                f.name,
            ),
        )

    def command_filename(self, template_name: str) -> str:
        """Return the destination filename for a command template.

        *template_name* is the stem of the source file (e.g. ``"plan"``).
        Default: ``speckit.{template_name}.md``.  Subclasses override
        to change the extension or naming convention.
        """
        return f"speckit.{template_name}.md"

    def upgrade_output_folders(
        self,
        project_root: Path,
        parsed_options: dict[str, Any] | None,
        raw_options: str | None,
    ) -> set[str]:
        """Return project-relative output directories an upgrade may create.

        ``integration upgrade`` and ``init`` into an existing directory
        journal writes beneath the integration's config ``folder``. An
        integration whose output location comes from its options instead
        lists that location here, so a failed operation removes directories it
        created. Default: none.
        """
        return set()

    def stale_cleanup_exclusions(self) -> set[str]:
        """Return project-relative paths that upgrade must never stale-delete.

        During ``integration upgrade``, files recorded in a previous manifest
        but absent from the freshly written one are treated as stale and
        removed.  Conditionally-tracked files (e.g. a settings file that the
        integration merges into when it already exists, and therefore stops
        tracking) would otherwise be deleted even though they are still
        managed.  Subclasses list such paths here to protect them.
        """
        exclusions = set()
        if self.supports_events():
            from ..events import events_stale_exclusions
            exclusions.update(events_stale_exclusions(self.key))
        return exclusions

    def commands_dest(self, project_root: Path) -> Path:
        """Return the absolute path to the commands output directory.

        Derived from ``config["folder"]`` and ``config["commands_subdir"]``.
        Raises ``ValueError`` if ``config`` or ``folder`` is missing.
        """
        if not self.config:
            raise ValueError(
                f"{type(self).__name__}.config is not set; integration "
                "subclasses must define a non-empty 'config' mapping."
            )
        folder = self.config.get("folder")
        if not folder:
            raise ValueError(
                f"{type(self).__name__}.config is missing required 'folder' entry."
            )
        subdir = self.config.get("commands_subdir", "commands")
        return project_root / folder / subdir

    # -- File operations — granular primitives for setup() ----------------

    @staticmethod
    def copy_command_to_directory(
        src: Path,
        dest_dir: Path,
        filename: str,
    ) -> Path:
        """Copy a command template to *dest_dir* with the given *filename*.

        Creates *dest_dir* if needed.  Returns the absolute path of the
        written file.  The caller can post-process the file before
        recording it in the manifest.
        """
        dst = dest_dir / filename
        from ._file_changes import after_file_change, before_file_change

        before_file_change(dst)
        dest_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
        after_file_change(dst)
        return dst

    @staticmethod
    def record_file_in_manifest(
        file_path: Path,
        project_root: Path,
        manifest: IntegrationManifest,
    ) -> None:
        """Hash *file_path* and record it in *manifest*.

        *file_path* must be inside *project_root*.
        """
        rel = file_path.resolve().relative_to(project_root.resolve())
        manifest.record_existing(rel)

    @staticmethod
    def write_file_and_record(
        content: str,
        dest: Path,
        project_root: Path,
        manifest: IntegrationManifest,
    ) -> Path:
        """Write *content* to *dest*, hash it, and record in *manifest*.

        Creates parent directories as needed.  Writes bytes directly to
        avoid platform newline translation (CRLF on Windows).  Any
        ``\r\n`` sequences in *content* are normalised to ``\n`` before
        writing.  Returns *dest*.
        """
        normalized = content.replace("\r\n", "\n")
        from ._file_changes import after_file_change, before_file_change

        before_file_change(dest)
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(normalized.encode("utf-8"))
        after_file_change(dest)
        rel = dest.resolve().relative_to(project_root.resolve())
        manifest.record_existing(rel)
        return dest

    def integration_scripts_dir(self) -> Path | None:
        """Return path to this integration's bundled ``scripts/`` directory.

        Looks for a ``scripts/`` sibling of the module that defines the
        concrete subclass (not ``IntegrationBase`` itself).
        Returns ``None`` if the directory doesn't exist.
        """
        import inspect

        cls_file = inspect.getfile(type(self))
        scripts = Path(cls_file).resolve().parent / "scripts"
        return scripts if scripts.is_dir() else None

    def install_scripts(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
    ) -> list[Path]:
        """Copy integration-specific scripts into the project.

        Copies files from this integration's ``scripts/`` directory to
        ``.specify/integrations/<key>/scripts/`` in the project.  Shell
        (``.sh``) and Python (``.py``) scripts are made executable.  All
        copied files are recorded in *manifest*.

        Returns the list of files created.
        """
        scripts_src = self.integration_scripts_dir()
        if not scripts_src:
            return []

        from ._file_changes import before_file_change

        created: list[Path] = []
        scripts_dest = project_root / ".specify" / "integrations" / self.key / "scripts"

        for src_script in sorted(scripts_src.iterdir()):
            if not src_script.is_file():
                continue
            dst_script = scripts_dest / src_script.name
            before_file_change(dst_script)
            scripts_dest.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src_script, dst_script)
            if dst_script.suffix in (".sh", ".py"):
                dst_script.chmod(dst_script.stat().st_mode | 0o111)
            self.record_file_in_manifest(dst_script, project_root, manifest)
            created.append(dst_script)

        return created

    @staticmethod
    def resolve_command_refs(
        content: str, separator: str = ".", prefix: str = "/"
    ) -> str:
        """Replace ``__SPECKIT_COMMAND_<NAME>__`` placeholders with invocations.

        Each placeholder encodes a command name in upper-case with
        underscores (e.g. ``__SPECKIT_COMMAND_PLAN__``,
        ``__SPECKIT_COMMAND_GIT_COMMIT__``).  The replacement uses
        *separator* to join the segments:

        * ``separator="."`` → ``/speckit.plan``, ``/speckit.git.commit``
        * ``separator="-"`` → ``/speckit-plan``, ``/speckit-git-commit``

        A hyphen belongs to the segment it sits in rather than separating
        segments, so ``__SPECKIT_COMMAND_AGENT-CONTEXT_UPDATE__`` resolves to
        ``/speckit.agent-context.update``.

        *prefix* defaults to ``"/"`` but may be ``"$"`` for agents whose
        native skills invocation uses dollar-prefixed chat commands.
        """
        return re.sub(
            r"__SPECKIT_COMMAND_([A-Z][A-Z0-9_-]*)__",
            lambda m: prefix
            + "speckit"
            + separator
            + m.group(1).lower().replace("_", separator),
            content,
        )

    @staticmethod
    def resolve_python_interpreter(project_root: Path | None = None) -> str:
        """Resolve a portable Python interpreter command for ``{SCRIPT}``.

        Used to build the invocation string for the ``py`` script type so
        that ``.py`` workflow scripts run consistently across platforms
        (notably Windows, where ``.py`` files are not directly executable).

        Resolution order:

        1. A project virtual environment (``.venv``) interpreter, if one
           exists under *project_root* (POSIX ``bin/python`` or Windows
           ``Scripts/python.exe``).  The returned path is **relative to the
           project root** (e.g. ``.venv/bin/python``) so generated
           ``{SCRIPT}`` invocations stay portable and runnable from the
           repo root regardless of where the project lives.
        2. ``python3`` on ``PATH``.
        3. ``python`` on ``PATH``.

        Falls back to the running interpreter (``sys.executable``) when
        ``PATH`` resolution fails so the generated command is guaranteed
        to work in the current environment, and finally to ``"python3"``
        if even that is unavailable.
        """
        if project_root is not None:
            # (existence check path, repo-root-relative invocation string)
            venv_candidates = (
                (project_root / ".venv" / "bin" / "python", ".venv/bin/python"),
                (
                    project_root / ".venv" / "Scripts" / "python.exe",
                    ".venv/Scripts/python.exe",
                ),
            )
            for candidate, relative in venv_candidates:
                if candidate.exists():
                    return relative
        for name in ("python3", "python"):
            found = shutil.which(name)
            if not found:
                continue
            # On Windows, python3/python on PATH may be the Microsoft
            # Store App Execution Alias stub: it exists but only prints
            # an installer hint and exits non-zero, so existence is not
            # enough (see #3304 for the same defect in the sh scripts).
            if sys.platform == "win32" and not IntegrationBase._interpreter_runs(
                found
            ):
                continue
            return name
        return sys.executable or "python3"

    @staticmethod
    def build_python_invocation(
        script_command: str, project_root: Path | None = None
    ) -> str:
        """Build a Python script command for the current platform shell."""
        interpreter = IntegrationBase.resolve_python_interpreter(project_root)
        if os.name == "nt" and not re.fullmatch(r"[A-Za-z0-9_./:\\-]+", interpreter):
            quoted_interpreter = interpreter.replace("'", "''")
            interpreter = f"& '{quoted_interpreter}'"
        elif os.name != "nt":
            interpreter = shlex.quote(interpreter)
        return f"{interpreter} {script_command}"

    @staticmethod
    def select_script_variant(
        requested: object, script_commands: dict[str, str]
    ) -> str:
        """Select the requested variant or a runnable platform fallback."""
        if isinstance(requested, str) and requested in script_commands:
            return requested

        platform_variant = (
            "ps" if platform.system().lower().startswith("win") else "sh"
        )
        secondary_variant = "sh" if platform_variant == "ps" else "ps"
        fallbacks = (
            (platform_variant, "py")
            if requested == "py"
            else (platform_variant, secondary_variant, "py")
        )
        for candidate in fallbacks:
            if candidate in script_commands:
                return candidate

        available = ", ".join(sorted(script_commands)) or "none"
        raise ValueError(
            "No runnable script variant for this platform: "
            f"requested {requested!r}; available: {available}"
        )

    @staticmethod
    def _interpreter_runs(path: str) -> bool:
        """Return True when *path* executes as a Python interpreter.

        Runs isolated (``-I``) without ``site`` (``-S``) and discards
        I/O so the probe is a fast liveness check that cannot trigger
        ``sitecustomize``/user startup hooks.
        """
        try:
            return (
                subprocess.run(
                    [path, "-I", "-S", "-c", ""],
                    stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=15,
                ).returncode
                == 0
            )
        except (OSError, subprocess.SubprocessError):
            return False

    @staticmethod
    def process_template(
        content: str,
        agent_name: str,
        script_type: str,
        arg_placeholder: str = "$ARGUMENTS",
        invoke_separator: str = ".",
        project_root: Path | None = None,
    ) -> str:
        """Process a raw command template into agent-ready content.

        Performs the same transformations as the release script:
        1. Select ``scripts.<script_type>`` from YAML frontmatter, falling
           back to a runnable platform shell or Python variant when unavailable
        2. Replace ``{SCRIPT}`` with the extracted script command
        3. Strip ``scripts:`` section from frontmatter
        4. Replace ``{ARGS}`` and ``$ARGUMENTS`` with *arg_placeholder*
        5. Replace ``__AGENT__`` with *agent_name*
        6. Rewrite paths: ``scripts/`` → ``.specify/scripts/`` etc.
        7. Replace ``__SPECKIT_COMMAND_<NAME>__`` with invocation strings
        """
        # 1. Extract script command from frontmatter
        script_commands: dict[str, str] = {}
        script_pattern = re.compile(r"^\s*([A-Za-z0-9_-]+):\s*(.+)$")
        # Find the scripts: block
        in_frontmatter = False
        in_scripts = False
        for line in content.splitlines():
            if line == "---":
                if in_frontmatter:
                    break
                in_frontmatter = True
                continue
            if not in_frontmatter:
                continue
            if line == "scripts:":
                in_scripts = True
                continue
            if in_scripts and line and not line[0].isspace():
                break
            if in_scripts:
                m = script_pattern.match(line)
                if m:
                    script_commands[m.group(1)] = m.group(2).strip()

        selected_script_type = (
            IntegrationBase.select_script_variant(script_type, script_commands)
            if script_commands
            else ""
        )

        script_command = script_commands.get(selected_script_type, "")

        # 2. Replace {SCRIPT}
        if script_command:
            # For the Python script type, prefix the resolved interpreter so
            # the command is portable (``.py`` files are not directly
            # executable on Windows).
            if selected_script_type == "py":
                script_command = IntegrationBase.build_python_invocation(
                    script_command, project_root
                )
            content = content.replace("{SCRIPT}", script_command)

        # 3. Strip scripts: section from frontmatter
        lines = content.splitlines(keepends=True)
        output_lines: list[str] = []
        in_frontmatter = False
        skip_section = False
        dash_count = 0
        for line in lines:
            stripped = line.rstrip("\n\r")
            if stripped == "---":
                dash_count += 1
                if dash_count == 1:
                    in_frontmatter = True
                else:
                    in_frontmatter = False
                skip_section = False
                output_lines.append(line)
                continue
            if in_frontmatter:
                if stripped == "scripts:":
                    skip_section = True
                    continue
                if skip_section:
                    if line[0:1].isspace():
                        continue  # skip indented content under scripts
                    skip_section = False
            output_lines.append(line)
        content = "".join(output_lines)

        # 4. Replace {ARGS} and $ARGUMENTS
        content = content.replace("{ARGS}", arg_placeholder)
        content = content.replace("$ARGUMENTS", arg_placeholder)

        # 5. Replace __AGENT__
        content = content.replace("__AGENT__", agent_name)

        # 6. Rewrite paths — delegate to the shared implementation in
        #    CommandRegistrar so extension-local paths are preserved and
        #    boundary rules stay consistent across the codebase.
        from specify_cli.agents import CommandRegistrar

        content = CommandRegistrar.rewrite_project_relative_paths(content)

        # 8. Replace __SPECKIT_COMMAND_<NAME>__ with invocation strings
        invocation_prefix = get_invocation_prefix(
            agent_name, invoke_separator == "-"
        )
        content = IntegrationBase.resolve_command_refs(
            content, invoke_separator, invocation_prefix
        )

        return content

    def preflight_setup(
        self,
        project_root: Path,
        parsed_options: dict[str, Any] | None = None,
        *,
        script_type: str | None = None,
    ) -> None:
        """Reject a planned ``setup()`` before the CLI writes shared files.

        Install, switch and upgrade call this before touching shared
        infrastructure. Raise ``ValueError`` or ``OSError`` to refuse.
        The default accepts every setup.
        """

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install integration command files into *project_root*.

        Returns the list of files created.  Copies raw templates without
        processing.  Integrations that need placeholder replacement
        (e.g. ``{SCRIPT}``, ``__AGENT__``) should override ``setup()``
        and call ``process_template()`` in their own loop — see
        ``CopilotIntegration`` for an example.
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

        created: list[Path] = []

        for src_file in templates:
            dst_name = self.command_filename(src_file.stem)
            dst_file = self.copy_command_to_directory(src_file, dest, dst_name)
            self.record_file_in_manifest(dst_file, project_root, manifest)
            created.append(dst_file)


        return created

    def teardown(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> tuple[list[Path], list[Path]]:
        """Uninstall integration files from *project_root*.

        Delegates to ``manifest.uninstall()`` which only removes files
        whose hash still matches the recorded value (unless *force*).

        Returns ``(removed, skipped)`` file lists.
        """
        import inspect

        remove_events = self.remove_events
        try:
            inspect.signature(remove_events).bind(project_root, manifest, force=force)
        except TypeError:
            remove_events(project_root, manifest)
        else:
            remove_events(project_root, manifest, force=force)
        return manifest.uninstall(project_root, force=force)

    def emit_events(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        events: dict[str, dict[str, Any]] | None = None,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Emit native event configuration for this integration."""
        return install_integration_events(
            self, project_root, manifest, events or {}, force=opts.get("force", False)
        )

    def remove_events(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> None:
        """Remove Specify-authored event entries from native config."""
        remove_integration_events(self, project_root, manifest, force=force)

    def supports_events(self) -> bool:
        """Return True if this integration supports agent-native events."""
        return bool(getattr(self, "CANONICAL_TO_NATIVE", None) and getattr(self, "events_config_file", None))

    # Context-injection envelope for hook stdout, keyed by canonical event
    # (with "*" as the fallback). Not every agent injects a hook's plain-text
    # stdout as model context: Gemini/Tabnine/Qwen/Devin are JSON-only
    # protocols (plain text becomes user-facing noise), Copilot discards
    # non-JSON stdout, and Cursor parses stdout as JSON. Values:
    #   "hookSpecificOutput" → {"hookSpecificOutput": {"additionalContext": ...}}
    #   "additionalContext"  → {"additionalContext": ...}   (top-level, Copilot)
    #   "additional_context" → {"additional_context": ...}  (top-level, Cursor)
    #   "suppress"           → emit nothing (strict-JSON agents on events whose
    #                          output can't be used)
    # Absent (no matching key and no "*") → plain stdout passthrough
    # (Claude/Codex inject plain stdout; opencode injects via its TS plugin).
    events_context_envelope: dict[str, str] = {}

    # -- Convenience helpers for subclasses -------------------------------

    def install(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """High-level install — calls ``setup()`` and returns created files."""
        return self.setup(project_root, manifest, parsed_options=parsed_options, **opts)

    def uninstall(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        *,
        force: bool = False,
    ) -> tuple[list[Path], list[Path]]:
        """High-level uninstall — calls ``teardown()``."""
        return self.teardown(project_root, manifest, force=force)


# ---------------------------------------------------------------------------
# MarkdownIntegration — covers ~20 standard agents
# ---------------------------------------------------------------------------


class MarkdownIntegration(IntegrationBase):
    """Concrete base for integrations that use standard Markdown commands.

    Subclasses only need to set ``key``, ``config``, ``registrar_config``.
    Everything else is inherited.

    ``setup()`` processes command templates (replacing ``{SCRIPT}``,
    ``{ARGS}``, ``__AGENT__``, rewriting paths).
    """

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
        self._reject_untranslated_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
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
        from ._file_changes import make_directories

        make_directories(dest)

        script_type = opts.get("script_type", "sh")
        arg_placeholder = (
            self.registrar_config.get("args", "$ARGUMENTS")
            if self.registrar_config
            else "$ARGUMENTS"
        )
        created: list[Path] = []

        for src_file in templates:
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


        # Install agent runtime events
        event_files = self.emit_events(
            project_root, manifest, events=opts.get("events"), parsed_options=parsed_options,
            force=opts.get("force", False),
        )
        created.extend(event_files)

        return created


# ---------------------------------------------------------------------------
# TomlIntegration — TOML-format agents (Gemini, Tabnine)
# ---------------------------------------------------------------------------


class TomlIntegration(IntegrationBase):
    """Concrete base for integrations that use TOML command format.

    Mirrors ``MarkdownIntegration`` closely: subclasses only need to set
    ``key``, ``config``, ``registrar_config``.  Everything else is inherited.

    ``setup()`` processes command templates through the same placeholder
    pipeline as ``MarkdownIntegration``, then converts the result to
    TOML format (``description`` key + ``prompt`` multiline string).
    """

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
        self._reject_untranslated_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["-m", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args

    def command_filename(self, template_name: str) -> str:
        """TOML commands use ``.toml`` extension."""
        return f"speckit.{template_name}.toml"

    @staticmethod
    def _extract_description(content: str) -> str:
        """Extract the ``description`` value from YAML frontmatter.

        Parses the YAML frontmatter so block scalar descriptions (``|``
        and ``>``) keep their YAML semantics instead of being treated as
        raw text.
        """

        frontmatter_text, _ = TomlIntegration._split_frontmatter(content)
        if not frontmatter_text:
            return ""
        try:
            frontmatter = yaml.safe_load(frontmatter_text) or {}
        except yaml.YAMLError:
            return ""

        if not isinstance(frontmatter, dict):
            return ""

        description = frontmatter.get("description", "")
        if isinstance(description, str):
            return description
        return ""

    @staticmethod
    def _split_frontmatter(content: str) -> tuple[str, str]:
        """Split YAML frontmatter from the remaining content.

        Returns ``("", content)`` when no complete frontmatter block is
        present. The body is preserved exactly as written so prompt text
        keeps its intended formatting.
        """
        if not content.startswith("---"):
            return "", content

        lines = content.splitlines(keepends=True)
        if not lines or lines[0].rstrip("\r\n") != "---":
            return "", content

        frontmatter_end = -1
        for i, line in enumerate(lines[1:], start=1):
            if line.rstrip("\r\n") == "---":
                frontmatter_end = i
                break

        if frontmatter_end == -1:
            return "", content

        frontmatter = "".join(lines[1:frontmatter_end])
        body = "".join(lines[frontmatter_end + 1 :])
        return frontmatter, body

    # Control-char detection and basic-string escaping are shared with the
    # extension/preset renderer in ``specify_cli.agents`` via
    # ``specify_cli._toml_string`` so the two never drift apart.
    _has_illegal_toml_control = staticmethod(_has_illegal_toml_control)
    _escape_toml_basic = staticmethod(_escape_toml_basic)

    @staticmethod
    def _render_toml_string(value: str) -> str:
        """Render *value* as a TOML string literal.

        Uses a basic string for single-line values, multiline basic
        strings for values containing newlines, and falls back to a
        literal string or escaped basic string when delimiters appear in
        the content.
        """
        # Control characters other than tab/newline (and a bare CR) cannot
        # appear literally in any TOML string; route them to a fully-escaped
        # basic string so the generated file stays parseable.
        if TomlIntegration._has_illegal_toml_control(value):
            return TomlIntegration._escape_toml_basic(value)

        if "\n" not in value and "\r" not in value:
            escaped = value.replace("\\", "\\\\").replace('"', '\\"')
            return f'"{escaped}"'

        escaped = value.replace("\\", "\\\\")
        if '"""' not in escaped:
            if escaped.endswith('"'):
                return '"""\n' + escaped + '\\\n"""'
            return '"""\n' + escaped + '"""'
        if "'''" not in value and not value.endswith("'"):
            return "'''\n" + value + "'''"

        return TomlIntegration._escape_toml_basic(value)

    @staticmethod
    def _render_toml(description: str, body: str) -> str:
        """Render a TOML command file from description and body.

        Uses multiline basic strings (``\"\"\"``) with backslashes
        escaped, matching the output of the release script.  Falls back
        to multiline literal strings (``'''``) if the body contains
        ``\"\"\"``, then to an escaped basic string as a last resort.

        The body is ``rstrip("\\n")``'d before rendering, so the TOML
        value preserves content without forcing a trailing newline. As a
        result, multiline delimiters appear on their own line only when
        the rendered value itself ends with a newline.
        """
        toml_lines: list[str] = []

        if description:
            toml_lines.append(
                f"description = {TomlIntegration._render_toml_string(description)}"
            )
            toml_lines.append("")

        body = body.rstrip("\n")
        toml_lines.append(f"prompt = {TomlIntegration._render_toml_string(body)}")

        return "\n".join(toml_lines) + "\n"

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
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
        from ._file_changes import make_directories

        make_directories(dest)

        script_type = opts.get("script_type", "sh")
        arg_placeholder = (
            self.registrar_config.get("args", "{{args}}")
            if self.registrar_config
            else "{{args}}"
        )
        created: list[Path] = []

        for src_file in templates:
            raw = src_file.read_text(encoding="utf-8")
            description = self._extract_description(raw)
            processed = self.process_template(
                raw, self.key, script_type, arg_placeholder,
                project_root=project_root,
            )
            _, body = self._split_frontmatter(processed)
            toml_content = self._render_toml(description, body)
            dst_name = self.command_filename(src_file.stem)
            dst_file = self.write_file_and_record(
                toml_content, dest / dst_name, project_root, manifest
            )
            created.append(dst_file)


        # Install agent runtime events
        event_files = self.emit_events(
            project_root, manifest, events=opts.get("events"), parsed_options=parsed_options,
            force=opts.get("force", False),
        )
        created.extend(event_files)

        return created


# ---------------------------------------------------------------------------
# YamlIntegration — YAML-format agents (Goose)
# ---------------------------------------------------------------------------

# Characters a YAML literal block scalar cannot carry: C0 controls other
# than tab/LF (a bare CR acts as a line break inside the scalar), DEL, the
# C1 range, lone UTF-16 surrogates, and the non-characters U+FFFE/U+FFFF.
# NEL (U+0085) is YAML-printable but, like LS/PS (U+2028/U+2029), YAML 1.1
# treats it as a line break, which corrupts the block scalar's structure
# just the same, so all three are included.
_YAML_BLOCK_SCALAR_UNSAFE = re.compile(
    r"[\x00-\x08\x0b-\x1f\x7f-\x9f\u2028\u2029\ud800-\udfff\ufffe\uffff]"
)


class YamlIntegration(IntegrationBase):
    """Concrete base for integrations that use YAML recipe format.

    Mirrors ``TomlIntegration`` closely: subclasses only need to set
    ``key``, ``config``, ``registrar_config``.  Everything else is inherited.

    ``setup()`` processes command templates through the same placeholder
    pipeline as ``MarkdownIntegration``, then converts the result to
    YAML recipe format (version, title, description, prompt block scalar).
    """

    def command_filename(self, template_name: str) -> str:
        """YAML commands use ``.yaml`` extension."""
        return f"speckit.{template_name}.yaml"

    @staticmethod
    def _extract_frontmatter(content: str) -> dict[str, Any]:
        """Extract frontmatter as a dict from YAML frontmatter block."""

        if not content.startswith("---"):
            return {}

        lines = content.splitlines(keepends=True)
        if not lines or lines[0].rstrip("\r\n") != "---":
            return {}

        frontmatter_end = -1
        for i, line in enumerate(lines[1:], start=1):
            if line.rstrip("\r\n") == "---":
                frontmatter_end = i
                break

        if frontmatter_end == -1:
            return {}

        frontmatter_text = "".join(lines[1:frontmatter_end])
        try:
            fm = yaml.safe_load(frontmatter_text) or {}
        except yaml.YAMLError:
            return {}

        return fm if isinstance(fm, dict) else {}

    @staticmethod
    def _split_frontmatter(content: str) -> tuple[str, str]:
        """Split YAML frontmatter from the remaining body content."""
        if not content.startswith("---"):
            return "", content

        lines = content.splitlines(keepends=True)
        if not lines or lines[0].rstrip("\r\n") != "---":
            return "", content

        frontmatter_end = -1
        for i, line in enumerate(lines[1:], start=1):
            if line.rstrip("\r\n") == "---":
                frontmatter_end = i
                break

        if frontmatter_end == -1:
            return "", content

        frontmatter = "".join(lines[1:frontmatter_end])
        body = "".join(lines[frontmatter_end + 1 :])
        return frontmatter, body

    @staticmethod
    def _human_title(identifier: str) -> str:
        """Convert an identifier to a human-readable title.

        Strips a leading ``speckit.`` prefix and replaces ``.``, ``-``,
        and ``_`` with spaces before title-casing.
        """
        text = identifier
        if text.startswith("speckit."):
            text = text[len("speckit.") :]
        return text.replace(".", " ").replace("-", " ").replace("_", " ").title()


    @classmethod
    def _build_yaml_header(cls, title: str, description: str) -> dict[str, Any]:
        """Build the base YAML header."""
        header = {
            "version": "1.0.0",
            "title": title,
            "description": description,
            "author": {"contact": "spec-kit"},
            "parameters": [
                {
                    "key": "args",
                    "input_type": "string",
                    "requirement": "optional",
                    "default": "",
                    "description": "User input passed to the command.",
                }
            ],
            "extensions": [{"type": "builtin", "name": "developer"}],
            "activities": ["Spec-Driven Development"],
        }
        return header

    @classmethod
    def _render_yaml(cls, title: str, description: str, body: str, source_id: str) -> str:
        """Render a YAML recipe file from title, description, and body.

        Produces a Goose-compatible recipe with a literal block scalar for
        normal prompt content, or an escaped quoted scalar when control
        characters require it. Uses ``yaml.safe_dump()`` for the header fields.
        """
        header = cls._build_yaml_header(title, description)

        header_yaml = yaml.safe_dump(
            header,
            sort_keys=False,
            allow_unicode=True,
            default_flow_style=False,
        ).strip()

        # YAML forbids C0 control characters (except tab and newline) and
        # DEL in every scalar form, and a bare CR acts as a line break
        # inside a block scalar. A literal block scalar emits such bytes
        # verbatim, producing a recipe the YAML parser rejects, so fall
        # back to an escaped double-quoted scalar for those bodies.
        if _YAML_BLOCK_SCALAR_UNSAFE.search(body):
            prompt_yaml = yaml.safe_dump(
                {"prompt": body}, allow_unicode=True, default_style='"', width=sys.maxsize
            ).strip()
            lines = [
                header_yaml,
                prompt_yaml,
                "",
                f"# Source: {source_id}",
            ]
            return "\n".join(lines) + "\n"

        # Indent the body for YAML block scalar. Use an explicit indentation
        # indicator ("|2") rather than a bare "|": YAML infers a plain block
        # scalar's indentation from its first non-empty line, so a body whose
        # first line is itself indented (e.g. a markdown code block or a nested
        # list item) would make the parser expect that deeper indent for the
        # whole block and reject the later, less-indented lines. Pinning the
        # indent to 2 keeps the recipe parseable whatever the body looks like.
        indented = "\n".join(f"  {line}" for line in body.split("\n"))

        lines = [
            header_yaml,
            "prompt: |2",
            indented,
            "",
            f"# Source: {source_id}",
        ]

        return "\n".join(lines) + "\n"


    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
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
        from ._file_changes import make_directories

        make_directories(dest)

        script_type = opts.get("script_type", "sh")
        arg_placeholder = (
            self.registrar_config.get("args", "{{args}}")
            if self.registrar_config
            else "{{args}}"
        )
        created: list[Path] = []

        for src_file in templates:
            raw = src_file.read_text(encoding="utf-8")
            fm = self._extract_frontmatter(raw)
            description = fm.get("description", "")
            if not isinstance(description, str):
                description = str(description) if description is not None else ""
            title = fm.get("title", "") or fm.get("name", "")
            if not isinstance(title, str):
                title = str(title) if title is not None else ""
            if not title:
                title = self._human_title(src_file.stem)

            processed = self.process_template(
                raw, self.key, script_type, arg_placeholder,
                project_root=project_root,
            )
            _, body = self._split_frontmatter(processed)
            yaml_content = self._render_yaml(
                title, description, body, f"templates/commands/{src_file.name}"
            )
            dst_name = self.command_filename(src_file.stem)
            dst_file = self.write_file_and_record(
                yaml_content, dest / dst_name, project_root, manifest
            )
            created.append(dst_file)


        # Install agent runtime events
        event_files = self.emit_events(
            project_root, manifest, events=opts.get("events"), parsed_options=parsed_options,
            force=opts.get("force", False),
        )
        created.extend(event_files)

        return created


# ---------------------------------------------------------------------------
# SkillsIntegration — skills-format agents (Codex, Kimi, Agy)
# ---------------------------------------------------------------------------


class SkillsIntegration(IntegrationBase):
    """Concrete base for integrations that install commands as agent skills.

    Skills use the ``speckit-<name>/SKILL.md`` directory layout following
    the `agentskills.io <https://agentskills.io/specification>`_ spec.

    Subclasses set ``key``, ``config``, ``registrar_config`` like any
    integration.  They may also
    override ``options()`` to declare additional CLI flags (e.g.
    ``--skills``, ``--migrate-legacy``).

    ``setup()`` processes each shared command template into a
    ``speckit-<name>/SKILL.md`` file with skills-oriented frontmatter.
    """

    invoke_separator = "-"

    def is_skills_mode(
        self,
        parsed_options: dict[str, Any] | None = None,
        project_root: Path | None = None,
    ) -> bool:
        """Skills-native integrations scaffold skills unconditionally."""
        return True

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
        self._reject_untranslated_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if not self.config or not self.config.get("requires_cli"):
            return None
        args = [self._resolve_executable(), "-p", prompt]
        self._apply_extra_args_env_var(args)
        if model:
            args.extend(["--model", model])
        if output_json:
            args.extend(["--output-format", "json"])
        return args

    def skills_dest(self, project_root: Path) -> Path:
        """Return the absolute path to the skills output directory.

        Derived from ``config["folder"]`` and the configured
        ``commands_subdir`` (defaults to ``"skills"``).

        Raises ``ValueError`` when ``config`` or ``folder`` is missing.
        """
        if not self.config:
            raise ValueError(f"{type(self).__name__}.config is not set.")
        folder = self.config.get("folder")
        if not folder:
            raise ValueError(
                f"{type(self).__name__}.config is missing required 'folder' entry."
            )
        subdir = self.config.get("commands_subdir", "skills")
        return project_root / folder / subdir

    def build_command_invocation(self, command_name: str, args: str = "") -> str:
        """Build the agent's native invocation for a hyphenated skill name."""
        stem = command_name
        if stem.startswith("speckit."):
            stem = stem[len("speckit."):]

        prefix = "$" if is_dollar_skills_agent(self.key, True) else "/"
        invocation = prefix + "speckit-" + stem.replace(".", "-")
        if args:
            invocation = f"{invocation} {args}"
        return invocation

    @staticmethod
    def _inject_hook_command_note(
        content: str, invocation_prefix: str = "/"
    ) -> str:
        """Insert a dot-to-hyphen note before each hook output instruction.

        Targets the line ``- For each executable hook, output the following``
        and inserts the note on the line before it, matching its indentation.
        Skips individual instructions that already have the note immediately
        above them.
        """
        note = _HOOK_COMMAND_NOTE.rstrip("\n")
        if invocation_prefix != "/":
            note = note.replace(
                "`/speckit-git-commit`",
                f"`{invocation_prefix}speckit-git-commit`",
            )

        def repl(m: re.Match[str]) -> str:
            indent = m.group(1)
            instruction = m.group(2)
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

        return re.sub(
            r"(?m)^([ \t]*)(- For each executable hook, output the following[^\r\n]*)(\r\n|\n|$)",
            repl,
            content,
        )

    def post_process_skill_content(self, content: str) -> str:
        """Post-process a SKILL.md file's content after generation.

        Called by external skill generators (presets, extensions) to let
        the integration inject agent-specific frontmatter or body
        transformations.  The base implementation injects shared skills
        guidance for converting dotted hook command names to the agent-native
        hyphenated command invocation (e.g. ``/speckit-git-commit`` or
        ``$speckit-git-commit``).  Subclasses may override -- see
        ``ClaudeIntegration``.
        """
        invocation_prefix = get_invocation_prefix(self.key, True)
        return self._inject_hook_command_note(content, invocation_prefix)

    def _render_core_skill_frontmatter(
        self, skill_name: str, description: str, source: str
    ) -> str:
        """Render shared core provenance with the native skills' quoted layout."""
        from specify_cli import get_speckit_version
        from specify_cli.agents import CommandRegistrar

        frontmatter = CommandRegistrar.build_skill_frontmatter(
            self.key, skill_name, description, source,
            version=get_speckit_version(),
        )
        lines = [
            f"{key}: {yaml_quote(value)}"
            for key, value in frontmatter.items()
            if key != "metadata"
        ]
        lines.append("metadata:")
        lines.extend(
            f"  {key}: {yaml_quote(value)}"
            for key, value in frontmatter["metadata"].items()
        )
        return "\n".join(lines)

    def setup(
        self,
        project_root: Path,
        manifest: IntegrationManifest,
        parsed_options: dict[str, Any] | None = None,
        **opts: Any,
    ) -> list[Path]:
        """Install command templates as agent skills.

        Creates ``speckit-<name>/SKILL.md`` for each shared command
        template.  Each SKILL.md has normalised frontmatter containing
        ``name``, ``description``, ``compatibility``, and ``metadata``.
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

        skills_dir = self.skills_dest(project_root).resolve()
        try:
            skills_dir.relative_to(project_root_resolved)
        except ValueError as exc:
            raise ValueError(
                f"Skills destination {skills_dir} escapes "
                f"project root {project_root_resolved}"
            ) from exc

        script_type = opts.get("script_type", "sh")
        arg_placeholder = (
            self.registrar_config.get("args", "$ARGUMENTS")
            if self.registrar_config
            else "$ARGUMENTS"
        )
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
                raw, self.key, script_type, arg_placeholder,
                project_root=project_root,
                invoke_separator=self.invoke_separator,
            )
            # Strip the processed frontmatter — we rebuild it for skills.
            # Preserve leading whitespace in the body to match release ZIP
            # output byte-for-byte (the template body starts with \n after
            # the closing ---). Scan for the closing ``---`` on its own line
            # rather than ``split("---", 2)`` so a ``---`` embedded in a value
            # does not truncate the frontmatter and spill it into the body.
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
                    # line (normally just the newline) so the body stays
                    # byte-for-byte identical to ``split("---", 2)[2]``. The
                    # line-anchored check guarantees ``---`` sits at index 0.
                    processed_body = body_lines[close_idx][3:] + "".join(
                        body_lines[close_idx + 1 :]
                    )

            # Select description — use the original template description
            # to stay byte-for-byte identical with release ZIP output.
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

            # Write speckit-<name>/SKILL.md
            skill_dir = skills_dir / skill_name
            skill_file = skill_dir / "SKILL.md"
            dst = self.write_file_and_record(
                skill_content, skill_file, project_root, manifest
            )
            created.append(dst)


        # Install agent runtime events
        event_files = self.emit_events(
            project_root, manifest, events=opts.get("events"), parsed_options=parsed_options,
            force=opts.get("force", False),
        )
        created.extend(event_files)

        return created


===== ARQUIVO: src/specify_cli/integrations/command_info.py =====
"""The ``specify integration info`` command."""
from __future__ import annotations

import os
from typing import Optional

import typer
from rich.markup import escape as _rich_escape

from .._console import console
from ..integration_state import default_integration_key as _default_integration_key
from ._commands import integration_app
from ._helpers import _read_integration_json


@integration_app.command("info")
def integration_info(
    integration_id: str = typer.Argument(..., help="Integration ID"),
    versions: bool = typer.Option(False, "--versions", help="List catalog versions"),
):
    """Show catalog details for a single integration."""
    from .. import _require_specify_project
    from . import (
        BUILTIN_INTEGRATION_KEYS,
        INTEGRATION_REGISTRY,
        IntegrationCatalog,
        IntegrationCatalogError,
        IntegrationValidationError,
    )

    project_root = _require_specify_project()
    catalog = IntegrationCatalog(project_root)
    installed_key = _default_integration_key(_read_integration_json(project_root))
    safe_integration_id = _rich_escape(str(integration_id))
    from .installer import IntegrationInstallError, read_records

    try:
        packages = read_records(project_root)
    except (IntegrationInstallError, OSError) as exc:
        from .installer import unload_installed_integrations

        unload_installed_integrations()
        console.print(f"[red]Error:[/red] {_rich_escape(str(exc))}")
        raise typer.Exit(1) from exc

    try:
        info = catalog.get_integration_info(integration_id)
    except IntegrationCatalogError as exc:
        info = None
        # Keep the live exception so the fallback branch below can give
        # different guidance for local-config vs. network failures.
        catalog_error: Optional[IntegrationCatalogError] = exc
    else:
        catalog_error = None

    if versions is True:
        if info:
            from ._catalog_versions import available_versions

            try:
                advertised = available_versions(info)
            except IntegrationCatalogError as exc:
                console.print(f"[red]Error:[/red] {_rich_escape(str(exc))}")
                raise typer.Exit(1) from exc
            if not advertised:
                console.print(
                    f"[red]Error:[/red] No catalog versions advertised for {safe_integration_id}."
                )
                raise typer.Exit(1)
            console.print(f"Catalog versions for {safe_integration_id}:")
            for index, advertised_version in enumerate(advertised):
                label = " (current)" if index == 0 else ""
                console.print(f"  {_rich_escape(advertised_version)}{label}")
            if not info.get("_install_allowed", True):
                console.print("[yellow]Discovery only; catalog installation is disabled.[/yellow]")
            console.print(
                "[dim]Historical versions are metadata only; integration install supports registered built-in implementations, not catalog releases.[/dim]"
            )
            return
        if catalog_error:
            console.print(f"[red]Error:[/red] Could not query integration catalog: {_rich_escape(str(catalog_error))}")
        else:
            console.print(f"[red]Error:[/red] No catalog versions found for {safe_integration_id}.")
        raise typer.Exit(1)

    if info:
        name = _rich_escape(str(info.get("name", integration_id)))
        version = _rich_escape(str(info.get("version", "?")))
        console.print(
            f"\n[bold cyan]{name}[/bold cyan] ({safe_integration_id}) v{version}"
        )
        if info.get("description"):
            console.print(f"  {_rich_escape(str(info['description']))}")
        console.print()

        author_value = _rich_escape(str(info.get("author", "Unknown")))
        console.print(f"  [dim]Author:[/dim] {author_value}")
        if info.get("license"):
            console.print(
                f"  [dim]License:[/dim] {_rich_escape(str(info['license']))}"
            )

        tags = info.get("tags", [])
        if isinstance(tags, list) and tags:
            safe_tags = _rich_escape(", ".join(str(t) for t in tags))
            console.print(f"  [dim]Tags:[/dim] {safe_tags}")

        cat_name_value = info.get("_catalog_name", "")
        cat_name = _rich_escape(str(cat_name_value))
        install_allowed = info.get("_install_allowed", True)
        if cat_name_value:
            install_note = "" if install_allowed else " [yellow](discovery only)[/yellow]"
            console.print(f"  [dim]Source catalog:[/dim] {cat_name}{install_note}")

        if info.get("repository"):
            console.print(
                f"  [dim]Repository:[/dim] {_rich_escape(str(info['repository']))}"
            )

        if integration_id in packages:
            console.print(f"  [dim]Installed package version:[/dim] {_rich_escape(packages[integration_id]['version'])}")
        if integration_id == installed_key:
            console.print("\n  [green]✓ Installed[/green] (currently active)")
        elif integration_id in BUILTIN_INTEGRATION_KEYS:
            console.print("\n  [dim]Built-in integration (not currently active)[/dim]")
        elif integration_id in packages:
            console.print("\n  [dim]Installed external integration (not currently active)[/dim]")
        return

    if integration_id in BUILTIN_INTEGRATION_KEYS or integration_id in packages:
        cfg = (
            INTEGRATION_REGISTRY[integration_id].config or {}
            if integration_id in BUILTIN_INTEGRATION_KEYS
            else packages[integration_id]
        )
        name = _rich_escape(str(cfg.get("name", integration_id)))
        console.print(f"\n[bold cyan]{name}[/bold cyan] ({safe_integration_id})")
        label = "Built-in integration" if integration_id in BUILTIN_INTEGRATION_KEYS else "Installed external integration"
        console.print(f"  [dim]{label} (not listed in catalog)[/dim]")
        if integration_id in packages:
            console.print(f"  [dim]Package version:[/dim] {_rich_escape(packages[integration_id]['version'])}")
        if integration_id == installed_key:
            console.print("\n  [green]✓ Installed[/green] (currently active)")
        if catalog_error:
            console.print(f"\n[yellow]Catalog unavailable:[/yellow] {catalog_error}")
        return

    if catalog_error:
        console.print(f"[red]Error:[/red] Could not query integration catalog: {catalog_error}")
        if isinstance(catalog_error, IntegrationValidationError):
            console.print(
                "\nCheck the configuration file path shown above "
                "(.specify/integration-catalogs.yml or ~/.specify/integration-catalogs.yml), "
                "or use a built-in integration ID directly."
            )
        elif os.environ.get("SPECKIT_INTEGRATION_CATALOG_URL", "").strip():
            console.print(
                "\nCheck whether SPECKIT_INTEGRATION_CATALOG_URL is set correctly and reachable, "
                "or unset it to use the configured catalog files, or use a built-in integration ID directly."
            )
        else:
            console.print("\nTry again when online, or use a built-in integration ID directly.")
    else:
        console.print(f"[red]Error:[/red] Integration '{safe_integration_id}' not found")
        console.print("\nTry: specify integration search")
    raise typer.Exit(1)


===== ARQUIVO: src/specify_cli/integrations/command_install.py =====
"""The ``specify integration install`` command."""
from __future__ import annotations

import os

import typer
from rich.markup import escape

from .._console import console
from ..integration_runtime import (
    invoke_prefix_for_integration as _invoke_prefix_for_integration,
    invoke_separator_for_integration as _invoke_separator_for_integration,
    with_integration_setting as _with_integration_setting,
)
from ..integration_state import (
    dedupe_integration_keys as _dedupe_integration_keys,
    default_integration_key as _default_integration_key,
    installed_integration_keys as _installed_integration_keys,
    integration_settings as _integration_settings,
)
from ._commands import integration_app
from ._lifecycle import external_lifecycle, lifecycle_owns_rollback, lifecycle_success
from ._helpers import _cli_error_detail, _cli_phase_label, _get_speckit_version, _preflight_setup_or_exit, _read_integration_json, _refresh_init_options_speckit_version, _remove_integration_json, _resolve_integration_options, _resolve_script_type, _update_init_options_for_integration, _write_integration_json


@integration_app.command("install")
@external_lifecycle("install")
def integration_install(
    key: str = typer.Argument(help="Integration key to install (e.g. claude, copilot)"),
    script: str | None = typer.Option(None, "--script", help="Script type: sh, ps, or py (default: from init-options.json or platform default)"),
    force: bool = typer.Option(False, "--force", help="Allow multi-install when integrations are not declared safe"),
    integration_options: str | None = typer.Option(None, "--integration-options", help='Options for the integration (e.g. --integration-options="--commands-dir .myagent/cmds")'),
    trust_integration: bool = typer.Option(False, "--trust-integration", help="Authorize executing a reviewed external integration package without prompting"),
):
    """Install an integration into an existing project."""
    from . import INTEGRATION_REGISTRY, get_integration
    from .manifest import IntegrationManifest
    from .. import _require_specify_project, _install_shared_infra_or_exit

    project_root = _require_specify_project()
    integration = get_integration(key)
    if integration is None:
        console.print(f"[red]Error:[/red] Unknown integration '{key}'")
        available = ", ".join(sorted(INTEGRATION_REGISTRY.keys()))
        console.print(f"Available integrations: {available}")
        raise typer.Exit(1)

    current = _read_integration_json(project_root)
    default_key = _default_integration_key(current)
    installed_keys = _installed_integration_keys(current)

    if key in installed_keys:
        console.print(f"[yellow]Integration '{key}' is already installed.[/yellow]")
        if default_key == key:
            console.print("It is already the default integration.")
        else:
            console.print(
                f"To make it the default integration, run "
                f"[cyan]specify integration use {key}[/cyan]."
            )
        console.print(
            f"To refresh its managed files or options, run "
            f"[cyan]specify integration upgrade {key}[/cyan]."
        )
        console.print("No files were changed.")
        raise typer.Exit(0)

    if installed_keys and not force:
        unsafe_keys = []
        for installed_key in installed_keys:
            installed_integration = get_integration(installed_key)
            if not installed_integration or not getattr(installed_integration, "multi_install_safe", False):
                unsafe_keys.append(installed_key)
        if unsafe_keys or not getattr(integration, "multi_install_safe", False):
            console.print(
                f"[red]Error:[/red] Installed integrations: {', '.join(installed_keys)}."
            )
            if default_key:
                console.print(f"Default integration: [cyan]{default_key}[/cyan].")
            console.print(
                "Installing multiple integrations is only automatic when all involved "
                "integrations are declared multi-install safe."
            )
            console.print(
                f"To replace the default integration, run "
                f"[cyan]specify integration switch {key}[/cyan]."
            )
            console.print(
                f"To install '{key}' alongside the existing integrations anyway, "
                "retry the same install command with [cyan]--force[/cyan]."
            )
            raise typer.Exit(1)

    selected_script = _resolve_script_type(project_root, script)

    # Build parsed options from --integration-options so the integration
    # can determine its effective invoke separator before shared infra
    # is installed.
    raw_options, parsed_options = _resolve_integration_options(
        integration, current, key, integration_options
    )
    _preflight_setup_or_exit(
        integration, project_root, parsed_options, selected_script, "install"
    )

    # Ensure shared infrastructure is present (safe to run unconditionally;
    # _install_shared_infra merges missing files without overwriting).
    infra_integration = integration
    infra_key = key
    infra_parsed = parsed_options
    if default_key:
        default_integration = get_integration(default_key)
        if default_integration is not None:
            infra_integration = default_integration
            infra_key = default_key
            _, infra_parsed = _resolve_integration_options(
                default_integration, current, default_key, None
            )
    _install_shared_infra_or_exit(
        project_root,
        selected_script,
        invoke_separator=_invoke_separator_for_integration(
            infra_integration, current, infra_key, infra_parsed,
            project_root=project_root,
        ),
        invoke_prefix=_invoke_prefix_for_integration(
            infra_integration, infra_key, infra_parsed, project_root
        ),
    )
    if os.name != "nt":
        from .. import ensure_executable_scripts
        ensure_executable_scripts(project_root)

    manifest = IntegrationManifest(
        integration.key, project_root, version=_get_speckit_version()
    )

    from ..events import resolve_events
    events_map = resolve_events(
        integration.key,
        integration.config,
        project_root,
        parsed_options,
    )

    try:
        integration.setup(
            project_root, manifest,
            parsed_options=parsed_options,
            script_type=selected_script,
            raw_options=raw_options,
            events=events_map,
        )
        manifest.save()
        new_installed = _dedupe_integration_keys([*installed_keys, integration.key])
        new_default = default_key or integration.key
        settings = _with_integration_setting(
            current,
            integration.key,
            integration,
            script_type=selected_script,
            raw_options=raw_options,
            parsed_options=parsed_options,
            project_root=project_root,
        )
        _write_integration_json(project_root, new_default, new_installed, settings)
        if new_default == integration.key:
            _update_init_options_for_integration(
                project_root,
                integration,
                script_type=selected_script,
                parsed_options=parsed_options,
            )
        else:
            _refresh_init_options_speckit_version(project_root)

    except Exception as exc:
        if not lifecycle_owns_rollback():
            try:
                integration.teardown(project_root, manifest, force=True)
            except Exception as rollback_err:
                # Suppress so the original setup error remains the primary failure
                from .. import _print_cli_warning
                _print_cli_warning(
                    "rollback",
                    "integration",
                    key,
                    rollback_err,
                    continuing="The original install failure is still the primary error.",
                )
            if installed_keys:
                _write_integration_json(
                    project_root, default_key, installed_keys, _integration_settings(current)
                )
            else:
                _remove_integration_json(project_root)
        console.print(
            f"[red]Error:[/red] Failed to {_cli_phase_label('install', 'integration', key)}: "
            f"{_cli_error_detail(exc)}"
        )
        raise typer.Exit(1)

    name = (integration.config or {}).get("name", key)
    lifecycle_success(f"\n[green]✓[/green] Integration '{escape(str(name))}' installed successfully")
    if default_key:
        console.print(f"[dim]Default integration remains:[/dim] [cyan]{default_key}[/cyan]")


===== ARQUIVO: src/specify_cli/integrations/command_list.py =====
"""The ``specify integration list`` command."""
from __future__ import annotations

import typer
from rich.markup import escape
from rich.table import Table

from .._console import console
from ..integration_state import (
    default_integration_key as _default_integration_key,
)
from ..integration_state import (
    installed_integration_keys as _installed_integration_keys,
)
from ._commands import integration_app
from ._helpers import _read_integration_json


@integration_app.command("list")
def integration_list(
    catalog: bool = typer.Option(False, "--catalog", help="Browse full catalog (built-in + community)"),
):
    """List available integrations and installed status."""
    from .. import _require_specify_project
    from . import BUILTIN_INTEGRATION_KEYS, INTEGRATION_REGISTRY

    project_root = _require_specify_project(load_integrations=not catalog)
    current = _read_integration_json(project_root)
    default_key = _default_integration_key(current)
    installed_keys = set(_installed_integration_keys(current))

    if catalog:
        from . import IntegrationCatalog, IntegrationCatalogError

        ic = IntegrationCatalog(project_root)
        try:
            entries = ic.search()
        except IntegrationCatalogError as exc:
            console.print(f"[red]Error:[/red] {exc}")
            raise typer.Exit(1)

        if not entries:
            console.print("[yellow]No integrations found in catalog.[/yellow]")
            return

        table = Table(title="Integration Catalog")
        table.add_column("ID", style="cyan")
        table.add_column("Name")
        table.add_column("Version")
        table.add_column("Source")
        table.add_column("Status")
        table.add_column("Multi-install Safe")

        for entry in sorted(entries, key=lambda e: e["id"]):
            eid = entry["id"]
            cat_name = entry.get("_catalog_name", "")
            install_allowed = entry.get("_install_allowed", True)
            if eid == default_key:
                status = "[green]installed (default)[/green]"
            elif eid in installed_keys:
                status = "[green]installed[/green]"
            elif eid in BUILTIN_INTEGRATION_KEYS:
                status = "built-in"
            elif install_allowed is False:
                status = "discovery-only"
            else:
                status = ""
            safe = ""
            if eid in BUILTIN_INTEGRATION_KEYS:
                reg_integ = INTEGRATION_REGISTRY[eid]
                safe = "yes" if getattr(reg_integ, "multi_install_safe", False) else "no"
            table.add_row(
                eid,
                escape(str(entry.get("name", eid))),
                entry.get("version", ""),
                cat_name,
                status,
                safe,
            )
        console.print(table)
        return

    if not INTEGRATION_REGISTRY:
        console.print("[yellow]No integrations available.[/yellow]")
        return

    table = Table(title="Coding Agent Integrations")
    table.add_column("Key", style="cyan")
    table.add_column("Name")
    table.add_column("Status")
    table.add_column("CLI Required")
    table.add_column("Multi-install Safe")

    for key in sorted(INTEGRATION_REGISTRY.keys()):
        integration = INTEGRATION_REGISTRY[key]
        cfg = integration.config or {}
        name = cfg.get("name", key)
        requires_cli = cfg.get("requires_cli", False)
        if key == default_key:
            status = "[green]installed (default)[/green]"
        elif key in installed_keys:
            status = "[green]installed[/green]"
        else:
            status = ""
        cli_req = "yes" if requires_cli else "no"
        safe = "yes" if getattr(integration, "multi_install_safe", False) else "no"
        table.add_row(key, escape(str(name)), status, cli_req, safe)

    console.print(table)

    if installed_keys:
        console.print(f"\n[dim]Default integration:[/dim] [cyan]{default_key or 'none'}[/cyan]")
        console.print(f"[dim]Installed integrations:[/dim] [cyan]{', '.join(sorted(installed_keys))}[/cyan]")
    else:
        console.print("\n[yellow]No integration currently installed.[/yellow]")
        console.print("Install one with: [cyan]specify integration install <key>[/cyan]")


===== ARQUIVO: src/specify_cli/integrations/command_scaffold.py =====
"""The ``specify integration scaffold`` command."""

from __future__ import annotations

from enum import Enum
from pathlib import Path

import typer

from .._console import console
from ._command_scaffold_generation import supported_integration_scaffold_types
from ._commands import integration_app


INTEGRATION_SCAFFOLD_TYPES = supported_integration_scaffold_types()
_IntegrationScaffoldType = Enum(
    "_IntegrationScaffoldType",
    {name: name for name in INTEGRATION_SCAFFOLD_TYPES},
    type=str,
)


@integration_app.command("scaffold")
def integration_scaffold(
    key: str = typer.Argument(help="Integration key in lowercase kebab-case, e.g. my-agent"),
    integration_type: _IntegrationScaffoldType = typer.Option(
        _IntegrationScaffoldType.markdown,
        "--type",
        case_sensitive=False,
        help=f"Scaffold type: {', '.join(INTEGRATION_SCAFFOLD_TYPES)}",
    ),
):
    """Create a minimal built-in integration package and test skeleton."""
    from ._command_scaffold_generation import scaffold_integration

    # scaffold targets the Spec Kit *source* repo layout (_is_spec_kit_repo_root),
    # not a .specify/ member project, so SPECIFY_INIT_DIR does not apply here.
    project_root = Path.cwd()
    try:
        result = scaffold_integration(project_root, key, integration_type.value)
    except (OSError, ValueError) as exc:
        # OSError covers filesystem failures during mkdir()/write_text()
        # (permission denied, read-only checkout, a path component that is a
        # file, ...) as well as FileExistsError; surface them as a clean CLI
        # error instead of a traceback.
        console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1)

    console.print(f"[green]Created integration scaffold:[/green] {result.key}")
    console.print(f"  {result.integration_file.relative_to(project_root).as_posix()}")
    console.print(f"  {result.test_file.relative_to(project_root).as_posix()}")
    console.print()
    console.print("[bold]Next steps:[/bold]")
    for index, step in enumerate(result.next_steps, start=1):
        console.print(f"{index}. {step}")


===== ARQUIVO: src/specify_cli/integrations/command_search.py =====
"""The ``specify integration search`` command."""
from __future__ import annotations

import os
from typing import Optional

import typer
from rich.markup import escape as _rich_escape

from .._console import console
from ..integration_state import default_integration_key as _default_integration_key
from ._commands import integration_app
from ._helpers import _read_integration_json


@integration_app.command("search")
def integration_search(
    query: Optional[str] = typer.Argument(None, help="Search query (optional)"),
    tag: Optional[str] = typer.Option(None, "--tag", help="Filter by tag"),
    author: Optional[str] = typer.Option(None, "--author", help="Filter by author"),
):
    """Search for integrations in the active catalog stack."""
    from . import (
        IntegrationCatalog,
        IntegrationCatalogError,
        IntegrationValidationError,
    )
    from .. import _require_specify_project

    project_root = _require_specify_project()
    integration_config = _read_integration_json(project_root)
    installed_key = _default_integration_key(integration_config)
    catalog = IntegrationCatalog(project_root)

    try:
        results = catalog.search(query=query, tag=tag, author=author)
    except IntegrationValidationError as exc:
        console.print(f"[red]Error:[/red] {exc}")
        console.print(
            "\nTip: Check the configuration file path shown above for invalid catalog configuration "
            "(for example, .specify/integration-catalogs.yml or ~/.specify/integration-catalogs.yml)."
        )
        raise typer.Exit(1)
    except IntegrationCatalogError as exc:
        console.print(f"[red]Error:[/red] {exc}")
        if os.environ.get("SPECKIT_INTEGRATION_CATALOG_URL", "").strip():
            console.print(
                "\nTip: Check the SPECKIT_INTEGRATION_CATALOG_URL environment variable for an invalid "
                "catalog URL, or unset it to use the configured catalog files "
                "(.specify/integration-catalogs.yml or ~/.specify/integration-catalogs.yml)."
            )
        else:
            console.print("\nTip: The catalog may be temporarily unavailable. Try again later.")
        raise typer.Exit(1)

    if not results:
        console.print("\n[yellow]No integrations found matching criteria[/yellow]")
        if query or tag or author:
            console.print("\nTry:")
            console.print("  • Broader search terms")
            console.print("  • Remove filters")
            console.print("  • specify integration search (show all)")
        return

    console.print(f"\n[green]Found {len(results)} integration(s):[/green]\n")
    for integ in sorted(results, key=lambda e: e.get("id", "")):
        iid_value = str(integ.get("id", "?"))
        iid = _rich_escape(iid_value)
        name = _rich_escape(str(integ.get("name", iid_value)))
        version = _rich_escape(str(integ.get("version", "?")))
        console.print(f"[bold]{name}[/bold] ({iid}) v{version}")
        desc = integ.get("description", "")
        if desc:
            console.print(f"  {_rich_escape(str(desc))}")

        author_value = _rich_escape(str(integ.get("author", "Unknown")))
        console.print(f"\n  [dim]Author:[/dim] {author_value}")
        tags = integ.get("tags", [])
        if isinstance(tags, list) and tags:
            safe_tags = _rich_escape(", ".join(str(t) for t in tags))
            console.print(f"  [dim]Tags:[/dim] {safe_tags}")

        cat_name_value = integ.get("_catalog_name", "")
        cat_name = _rich_escape(str(cat_name_value))
        install_allowed = integ.get("_install_allowed", True)
        if cat_name_value:
            if install_allowed:
                console.print(f"  [dim]Catalog:[/dim] {cat_name}")
            else:
                console.print(
                    f"  [dim]Catalog:[/dim] {cat_name} "
                    "[yellow](discovery only — not installable)[/yellow]"
                )

        if iid_value == installed_key:
            console.print("\n  [green]✓ Installed[/green] (currently active)")
        elif install_allowed:
            console.print(f"\n  [cyan]Install:[/cyan] specify integration install {iid}")
        else:
            console.print(
                f"\n  [yellow]⚠[/yellow]  Not directly installable from '{cat_name}'."
            )
        console.print()


===== ARQUIVO: src/specify_cli/integrations/command_status.py =====
"""The ``specify integration status`` command."""
from __future__ import annotations

import json
from typing import Any

import typer
from rich.markup import escape as _rich_escape

from .._console import console
from ._commands import integration_app


def _print_integration_status_report(report: dict[str, Any]) -> None:
    status = report["status"]
    status_label = {
        "ok": "[green]OK[/green]",
        "warning": "[yellow]WARNING[/yellow]",
        "error": "[red]ERROR[/red]",
    }.get(str(status), str(status).upper())
    installed = report.get("installed_integrations") or []
    installed_display = ", ".join(_rich_escape(str(item)) for item in installed)

    console.print(f"Integration status: {status_label}")
    console.print(
        f"Default integration: {_rich_escape(str(report.get('default_integration') or 'none'))}"
    )
    console.print(f"Installed integrations: {installed_display if installed else 'none'}")
    multi_install_safe = report.get("multi_install_safe")
    if multi_install_safe is None:
        multi_install_safe_display = "unknown"
    else:
        multi_install_safe_display = "yes" if multi_install_safe else "no"
    console.print(f"Multi-install safe: {multi_install_safe_display}")
    console.print(
        f"Shared templates target alignment: "
        f"{_rich_escape(str(report.get('shared_templates_target_alignment') or 'none'))}"
    )
    console.print(f"Modified managed files: {report.get('modified_managed_files', 0)}")
    console.print(f"Missing managed files: {report.get('missing_managed_files', 0)}")
    console.print(f"Invalid manifest paths: {report.get('invalid_manifest_paths', 0)}")
    console.print(f"Unchecked manifests: {report.get('unchecked_manifests', 0)}")

    findings = report.get("findings") or []
    if not findings:
        return

    console.print()
    console.print("[bold]Findings:[/bold]")
    for item in findings:
        severity = item.get("severity", "")
        severity_label = {
            "error": "[red]error[/red]",
            "warning": "[yellow]warning[/yellow]",
        }.get(severity, severity)
        prefix = f"- {severity_label} {_rich_escape(str(item.get('code', '')))}"
        if item.get("integration"):
            prefix += f" ({_rich_escape(str(item['integration']))})"
        console.print(
            f"{prefix}: {_rich_escape(str(item.get('message', '')))}",
            soft_wrap=True,
        )
        if item.get("suggestion"):
            console.print(
                f"  Suggestion: {_rich_escape(str(item['suggestion']))}",
                soft_wrap=True,
            )


@integration_app.command("status")
def integration_status(
    json_output: bool = typer.Option(
        False,
        "--json",
        help="Emit machine-readable integration status.",
    ),
):
    """Report the current project's integration status without changing files."""
    from .. import _require_specify_project
    from ..integration_status import build_integration_status_report

    project_root = _require_specify_project(load_integrations=False)
    report = build_integration_status_report(project_root)

    if json_output:
        typer.echo(json.dumps(report, indent=2))
    else:
        _print_integration_status_report(report)

    if report["status"] == "error":
        raise typer.Exit(1)


===== ARQUIVO: src/specify_cli/integrations/command_switch.py =====
"""The ``specify integration switch`` command."""
from __future__ import annotations

import os

import typer
from rich.markup import escape

from .._console import console
from ..integration_runtime import invoke_prefix_for_integration as _invoke_prefix_for_integration, invoke_separator_for_integration as _invoke_separator_for_integration
from ..integration_state import (
    dedupe_integration_keys as _dedupe_integration_keys,
    default_integration_key as _default_integration_key,
    installed_integration_keys as _installed_integration_keys,
    integration_settings as _integration_settings,
)
from ._commands import integration_app
from ._lifecycle import external_lifecycle, lifecycle_owns_rollback, lifecycle_success
from ._helpers import _MANIFEST_READ_ERRORS, _SharedTemplateRefreshError, _clear_init_options_for_integration, _cli_error_detail, _cli_phase_label, _get_speckit_version, _preflight_setup_or_exit, _read_integration_json, _register_extensions_for_agent, _register_presets_for_agent, _remove_integration_json, _resync_manifest_after_registration, _resolve_integration_options, _resolve_script_type, _set_default_integration, _set_default_integration_or_exit, _snapshot_manifest_before_registration, _unregister_extensions_for_agent, _unregister_presets_for_agent, _write_integration_json


def _missing_required_options(integration, parsed_options) -> list[str]:
    """Return the integration's required options that are absent or blank."""
    parsed = parsed_options or {}
    missing = []
    for option in integration.options():
        value = parsed.get(option.name.lstrip("-").replace("-", "_"))
        if option.required and (value is None or (isinstance(value, str) and not value.strip())):
            missing.append(option.name)
    return missing


@integration_app.command("switch")
@external_lifecycle("switch")
def integration_switch(
    target: str = typer.Argument(help="Integration key to switch to"),
    script: str | None = typer.Option(None, "--script", help="Script type: sh, ps, or py (default: from init-options.json or platform default)"),
    force: bool = typer.Option(False, "--force", help="Force removal of modified files during uninstall of the previous integration; also overwrite modified or unowned extension resource copies when the target's skills are rendered"),
    refresh_shared_infra: bool = typer.Option(False, "--refresh-shared-infra", help="Overwrite customized shared scripts, templates, and .specify/.gitignore, including when the target is already the default"),
    integration_options: str | None = typer.Option(None, "--integration-options", help='Options for the target integration'),
    trust_integration: bool = typer.Option(False, "--trust-integration", help="Authorize executing a reviewed external integration package without prompting"),
):
    """Switch from the current integration to a different one."""
    from . import INTEGRATION_REGISTRY, get_integration
    from .manifest import IntegrationManifest
    from .. import _print_cli_warning, _require_specify_project, _install_shared_infra_or_exit

    project_root = _require_specify_project()
    target_integration = get_integration(target)
    if target_integration is None:
        console.print(f"[red]Error:[/red] Unknown integration '{target}'")
        available = ", ".join(sorted(INTEGRATION_REGISTRY.keys()))
        console.print(f"Available integrations: {available}")
        raise typer.Exit(1)

    current = _read_integration_json(project_root)
    installed_keys = _installed_integration_keys(current)
    installed_key = _default_integration_key(current)

    if installed_key == target:
        if integration_options is not None:
            console.print(
                "[red]Error:[/red] --integration-options cannot be used when switching "
                "to an already installed integration."
            )
            console.print(
                f"Run [cyan]specify integration upgrade {target} --integration-options ...[/cyan] "
                "to update managed files/options."
            )
            raise typer.Exit(1)
        if force or refresh_shared_infra:
            raw_options, parsed_options = _resolve_integration_options(
                target_integration, current, target, None
            )
            _set_default_integration_or_exit(
                project_root,
                current,
                target,
                target_integration,
                installed_keys,
                raw_options=raw_options,
                parsed_options=parsed_options,
                refresh_templates_force=True,
            )
            console.print(
                f"\n[green]✓[/green] Default integration remains [bold]{target}[/bold]; "
                "shared infrastructure refreshed."
            )
            raise typer.Exit(0)
        console.print(f"[yellow]Integration '{target}' is already the default integration. Nothing to switch.[/yellow]")
        raise typer.Exit(0)

    if target in installed_keys:
        if integration_options is not None:
            console.print(
                "[red]Error:[/red] --integration-options cannot be used when switching "
                "to an already installed integration."
            )
            console.print(
                f"Run [cyan]specify integration upgrade {target} --integration-options ...[/cyan] "
                f"to update managed files/options, then [cyan]specify integration use {target}[/cyan]."
            )
            raise typer.Exit(1)
        raw_options, parsed_options = _resolve_integration_options(
            target_integration, current, target, None
        )
        _set_default_integration_or_exit(
            project_root,
            current,
            target,
            target_integration,
            installed_keys,
            raw_options=raw_options,
            parsed_options=parsed_options,
            refresh_templates_force=force or refresh_shared_infra,
        )
        manifest, unmodified_files = _snapshot_manifest_before_registration(project_root, target)
        _register_extensions_for_agent(
            project_root,
            target,
            overwrite_modified=force,
            continuing=(
                "The integration switch succeeded, but installed extensions may "
                "need re-registration."
            ),
        )
        _register_presets_for_agent(
            project_root,
            target,
            continuing=(
                "The integration switch succeeded, but installed presets may "
                "need re-registration."
            ),
        )
        if manifest is not None:
            _resync_manifest_after_registration(
                manifest,
                target,
                unmodified_files=unmodified_files,
                continuing="The integration switch succeeded, but its manifest hashes may be stale.",
            )
        lifecycle_success(f"\n[green]✓[/green] Default integration set to [bold]{target}[/bold].")
        raise typer.Exit(0)

    selected_script = _resolve_script_type(project_root, script)

    # Resolve and validate target options before uninstalling the current
    # integration. Invalid options must not leave the project partially
    # switched with the previous integration already removed.
    target_raw_options, target_parsed_options = _resolve_integration_options(
        target_integration, current, target, integration_options
    )
    target_integration.is_skills_mode(target_parsed_options, project_root)
    # Required options are otherwise only enforced by setup(), which runs
    # after Phase 1 has already removed the current integration.
    missing_options = _missing_required_options(target_integration, target_parsed_options)
    if missing_options:
        console.print(
            f"[red]Error:[/red] Integration '{escape(target)}' requires "
            f"{', '.join(missing_options)} in --integration-options."
        )
        console.print("No files were changed.")
        raise typer.Exit(1)
    _preflight_setup_or_exit(
        target_integration,
        project_root,
        target_parsed_options,
        selected_script,
        "switch to",
    )

    # Phase 1: Uninstall current integration (if any)
    if installed_key:
        current_integration = get_integration(installed_key)
        manifest_path = project_root / ".specify" / "integrations" / f"{installed_key}.manifest.json"

        if current_integration and manifest_path.exists():
            console.print(f"Uninstalling current integration: [cyan]{installed_key}[/cyan]")
            try:
                old_manifest = IntegrationManifest.load(installed_key, project_root)
            except _MANIFEST_READ_ERRORS as exc:
                console.print(f"[red]Error:[/red] Could not read integration manifest for '{installed_key}': {manifest_path}")
                console.print(f"[dim]{exc}[/dim]")
                console.print(
                    f"To recover, delete the unreadable manifest at {manifest_path}, "
                    f"run [cyan]specify integration uninstall {installed_key}[/cyan], then retry."
                )
                raise typer.Exit(1)
            removed, skipped = current_integration.teardown(
                project_root, old_manifest, force=force,
            )
            if removed:
                console.print(f"  Removed {len(removed)} file(s)")
            if skipped:
                console.print(f"  [yellow]⚠[/yellow]  {len(skipped)} modified file(s) preserved")
        elif not current_integration and manifest_path.exists():
            # Integration removed from registry but manifest exists — use manifest-only uninstall
            console.print(f"Uninstalling unknown integration '{installed_key}' via manifest")
            try:
                old_manifest = IntegrationManifest.load(installed_key, project_root)
                removed, skipped = old_manifest.uninstall(project_root, force=force)
                if removed:
                    console.print(f"  Removed {len(removed)} file(s)")
                if skipped:
                    console.print(f"  [yellow]⚠[/yellow]  {len(skipped)} modified file(s) preserved")
            except _MANIFEST_READ_ERRORS as exc:
                console.print(f"[yellow]Warning:[/yellow] Could not read manifest for '{installed_key}': {exc}")
        else:
            console.print(f"[red]Error:[/red] Integration '{installed_key}' is installed but has no manifest.")
            console.print(
                f"Run [cyan]specify integration uninstall {installed_key}[/cyan] to clear metadata, "
                f"then retry [cyan]specify integration switch {target}[/cyan]."
            )
            raise typer.Exit(1)

        # Unregister extension commands for the old agent so they don't
        # remain as orphans in the old agent's directory.
        _unregister_extensions_for_agent(
            project_root,
            installed_key,
            preserve_modified=not force,
            continuing="Continuing with integration switch; old extension artifacts may need manual cleanup.",
        )

        # Unregister preset commands/skills for the old agent for the same
        # reason: without this, a preset's command overrides (including
        # custom preset commands) and skill mirrors rendered for
        # installed_key would remain orphaned in its directory once a
        # different, possibly not-yet-installed integration becomes active
        # (#2948). Scoped strictly to installed_key; other agents' files,
        # tracking, and the preset packs themselves are untouched.
        _unregister_presets_for_agent(
            project_root,
            installed_key,
            continuing="Continuing with integration switch; old preset artifacts may need manual cleanup.",
        )

        # Clear metadata so a failed Phase 2 doesn't leave stale references
        installed_keys = [installed for installed in installed_keys if installed != installed_key]
        _clear_init_options_for_integration(project_root, installed_key)
        if installed_keys:
            fallback_key = installed_keys[0]
            fallback_integration = get_integration(fallback_key)
            if fallback_integration is not None:
                (
                    fallback_raw_options,
                    fallback_parsed_options,
                ) = _resolve_integration_options(
                    fallback_integration, current, fallback_key, None
                )
                _set_default_integration_or_exit(
                    project_root,
                    current,
                    fallback_key,
                    fallback_integration,
                    installed_keys,
                    raw_options=fallback_raw_options,
                    parsed_options=fallback_parsed_options,
                )
            else:
                _write_integration_json(
                    project_root, fallback_key, installed_keys, _integration_settings(current)
                )
        else:
            _remove_integration_json(project_root)
        current = _read_integration_json(project_root)

    # Refresh shared infrastructure to the current CLI version. Switching
    # integrations is exactly when stale vendored shared scripts (e.g.
    # update-agent-context.sh that pre-dates the target integration's
    # supported-agent list) would silently break the new integration.
    #
    # Use refresh_managed=True so only files that match their previously
    # recorded hash are overwritten — user customizations are detected via
    # hash divergence and preserved with a warning. Pass
    # --refresh-shared-infra to overwrite customizations as well. See #2293.
    _install_shared_infra_or_exit(
        project_root,
        selected_script,
        force=refresh_shared_infra,
        refresh_managed=True,
        invoke_separator=_invoke_separator_for_integration(
            target_integration, current, target, target_parsed_options,
            project_root=project_root,
        ),
        invoke_prefix=_invoke_prefix_for_integration(
            target_integration, target, target_parsed_options, project_root
        ),
        refresh_hint=(
            "To overwrite customizations, re-run with "
            "[cyan]specify integration switch ... --refresh-shared-infra[/cyan]."
        ),
    )
    if os.name != "nt":
        from .. import ensure_executable_scripts
        ensure_executable_scripts(project_root)

    # Phase 2: Install target integration
    console.print(f"Installing integration: [cyan]{target}[/cyan]")
    manifest = IntegrationManifest(
        target_integration.key, project_root, version=_get_speckit_version()
    )

    from ..events import resolve_events
    events_map = resolve_events(
        target_integration.key,
        target_integration.config,
        project_root,
        target_parsed_options,
    )
    try:
        target_integration.setup(
            project_root, manifest,
            parsed_options=target_parsed_options,
            script_type=selected_script,
            raw_options=target_raw_options,
            events=events_map,
        )
        manifest.save()
        _set_default_integration(
            project_root,
            current,
            target_integration.key,
            target_integration,
            _dedupe_integration_keys([*installed_keys, target_integration.key]),
            script_type=selected_script,
            raw_options=target_raw_options,
            parsed_options=target_parsed_options,
        )

    except Exception as exc:
        if not lifecycle_owns_rollback():
            try:
                target_integration.teardown(project_root, manifest, force=True)
            except Exception as rollback_err:
                # Suppress so the original setup error remains the primary failure
                _print_cli_warning(
                    "rollback",
                    "integration",
                    target,
                    rollback_err,
                    continuing="The original switch failure is still the primary error.",
                )
            if installed_keys:
                fallback_key = installed_keys[0]
                fallback_integration = get_integration(fallback_key)
                if fallback_integration is not None:
                    raw_options, parsed_options = _resolve_integration_options(
                        fallback_integration, current, fallback_key, None
                    )
                    try:
                        _set_default_integration(
                            project_root,
                            current,
                            fallback_key,
                            fallback_integration,
                            installed_keys,
                            raw_options=raw_options,
                            parsed_options=parsed_options,
                        )
                    except _SharedTemplateRefreshError as restore_err:
                        console.print(
                            f"[yellow]Warning:[/yellow] Failed to restore default "
                            f"integration '{fallback_key}': {restore_err}"
                        )
                    else:
                        # Under active-only registration the fallback may never
                        # have received any extension/preset artifacts (it was
                        # installed while another integration was active), and
                        # Phase 1 already unregistered the outgoing agent's
                        # artifacts. Rescaffold so the restored default is
                        # actually usable. Both helpers are best-effort and
                        # cannot raise past this point.
                        fallback_manifest, unmodified_files = _snapshot_manifest_before_registration(
                            project_root, fallback_key
                        )
                        _register_extensions_for_agent(
                            project_root,
                            fallback_key,
                            continuing="The switch was rolled back; installed extensions may need re-registration.",
                        )
                        _register_presets_for_agent(
                            project_root,
                            fallback_key,
                            continuing="The switch was rolled back; installed presets may need re-registration.",
                        )
                        if fallback_manifest is not None:
                            _resync_manifest_after_registration(
                                fallback_manifest,
                                fallback_key,
                                unmodified_files=unmodified_files,
                                continuing="The switch was rolled back, but its manifest hashes may be stale.",
                            )
                else:
                    _write_integration_json(
                        project_root, fallback_key, installed_keys, _integration_settings(current)
                    )
            else:
                _remove_integration_json(project_root)
        console.print(
            f"[red]Error:[/red] Failed to {_cli_phase_label('install', 'integration', target)} "
            f"during switch: {_cli_error_detail(exc)}"
        )
        raise typer.Exit(1)

    # Re-register extension commands for the new agent so previously-installed
    # extensions are available in it. Done after the try/except (the switch has
    # committed) so this best-effort step can never trigger the rollback above.
    _register_extensions_for_agent(
        project_root,
        target,
        overwrite_modified=force,
        continuing="The integration switch succeeded, but installed extensions may need re-registration.",
    )
    _register_presets_for_agent(
        project_root,
        target,
        continuing="The integration switch succeeded, but installed presets may need re-registration.",
    )

    # The manifest was saved right before registration, so every tracked
    # file is unmodified; passing them all keeps recovered markers on files
    # registration didn't change.
    _resync_manifest_after_registration(
        manifest,
        target,
        unmodified_files=set(manifest.files),
        continuing="The integration switch succeeded, but its manifest hashes may be stale.",
    )

    name = (target_integration.config or {}).get("name", target)
    lifecycle_success(f"\n[green]✓[/green] Switched to integration '{escape(str(name))}'")


===== ARQUIVO: src/specify_cli/integrations/command_uninstall.py =====
"""The ``specify integration uninstall`` command."""
from __future__ import annotations

from pathlib import Path

import typer
from rich.markup import escape

from .._console import console
from .._utils import _display_project_path
from ..integration_state import default_integration_key as _default_integration_key, installed_integration_keys as _installed_integration_keys, integration_settings as _integration_settings
from ._commands import integration_app
from ._lifecycle import external_lifecycle, lifecycle_success
from ._helpers import _MANIFEST_READ_ERRORS, _clear_init_options_for_integration, _read_integration_json, _register_extensions_for_agent, _register_presets_for_agent, _remove_integration_json, _resync_manifest_after_registration, _resolve_integration_options, _set_default_integration_or_exit, _snapshot_manifest_before_registration, _unregister_extensions_for_agent, _unregister_presets_for_agent, _write_integration_json


def _register_fallback_contributions(project_root: Path, new_default: str) -> None:
    manifest, unmodified_files = _snapshot_manifest_before_registration(project_root, new_default)
    _register_extensions_for_agent(
        project_root,
        new_default,
        continuing="The fallback integration was selected, but extensions may need re-registration.",
    )
    _register_presets_for_agent(
        project_root,
        new_default,
        continuing="The fallback integration was selected, but presets may need re-registration.",
    )
    if manifest is not None:
        _resync_manifest_after_registration(
            manifest,
            new_default,
            unmodified_files=unmodified_files,
            continuing="The fallback integration was selected, but its manifest hashes may be stale.",
        )


@integration_app.command("uninstall")
@external_lifecycle("uninstall")
def integration_uninstall(
    key: str = typer.Argument(None, help="Integration key to uninstall (default: current integration)"),
    force: bool = typer.Option(False, "--force", help="Remove files even if modified"),
):
    """Uninstall an integration, safely preserving modified files."""
    from . import get_integration
    from .manifest import IntegrationManifest
    from .. import _require_specify_project

    project_root = _require_specify_project()
    current = _read_integration_json(project_root)
    default_key = _default_integration_key(current)
    installed_keys = _installed_integration_keys(current)

    if key is None:
        if not default_key:
            console.print("[yellow]No integration is currently installed.[/yellow]")
            raise typer.Exit(0)
        key = default_key

    if key not in installed_keys:
        console.print(f"[red]Error:[/red] Integration '{key}' is not installed.")
        raise typer.Exit(1)

    integration = get_integration(key)

    manifest_path = project_root / ".specify" / "integrations" / f"{key}.manifest.json"
    if not manifest_path.exists():
        console.print(f"[yellow]No manifest found for integration '{key}'. Nothing to uninstall.[/yellow]")
        _unregister_extensions_for_agent(
            project_root,
            key,
            continuing="Continuing with integration uninstall; extension artifacts may need manual cleanup.",
        )
        _unregister_presets_for_agent(
            project_root,
            key,
            continuing="Continuing with integration uninstall; preset artifacts may need manual cleanup.",
        )
        remaining = [installed for installed in installed_keys if installed != key]
        new_default = default_key if default_key != key else (remaining[0] if remaining else None)
        if remaining:
            if default_key == key and new_default and (new_integration := get_integration(new_default)):
                raw_options, parsed_options = _resolve_integration_options(
                    new_integration, current, new_default, None
                )
                _set_default_integration_or_exit(
                    project_root,
                    current,
                    new_default,
                    new_integration,
                    remaining,
                    raw_options=raw_options,
                    parsed_options=parsed_options,
                )
                _register_fallback_contributions(project_root, new_default)
            else:
                _write_integration_json(
                    project_root, new_default, remaining, _integration_settings(current)
                )
        else:
            _remove_integration_json(project_root)
        if default_key == key:
            _clear_init_options_for_integration(project_root, key)
        raise typer.Exit(0)

    try:
        manifest = IntegrationManifest.load(key, project_root)
    except _MANIFEST_READ_ERRORS as exc:
        console.print(f"[red]Error:[/red] Integration manifest for '{key}' is unreadable.")
        console.print(f"Manifest: {manifest_path}")
        console.print(
            f"To recover, delete the unreadable manifest, run "
            f"[cyan]specify integration uninstall {key}[/cyan] to clear stale metadata, "
            f"then run [cyan]specify integration install {key}[/cyan] to regenerate."
        )
        console.print(f"[dim]Details:[/dim] {exc}")
        raise typer.Exit(1)

    if not integration:
        console.print(
            f"[yellow]Warning:[/yellow] Integration '{key}' not found "
            "in registry. Falling back to manifest-based cleanup."
        )
        removed, skipped = manifest.uninstall(project_root, force=force)
    else:
        removed, skipped = integration.teardown(project_root, manifest, force=force)

    # Extension/preset artifacts are tracked in their own registries, not the
    # integration manifest, so teardown leaves them behind.
    _unregister_extensions_for_agent(
        project_root,
        key,
        continuing="Continuing with integration uninstall; extension artifacts may need manual cleanup.",
    )
    _unregister_presets_for_agent(
        project_root,
        key,
        continuing="Continuing with integration uninstall; preset artifacts may need manual cleanup.",
    )

    remaining = [installed for installed in installed_keys if installed != key]
    new_default = default_key if default_key != key else (remaining[0] if remaining else None)
    if remaining:
        if default_key == key and new_default and (new_integration := get_integration(new_default)):
            raw_options, parsed_options = _resolve_integration_options(
                new_integration, current, new_default, None
            )
            _set_default_integration_or_exit(
                project_root,
                current,
                new_default,
                new_integration,
                remaining,
                raw_options=raw_options,
                parsed_options=parsed_options,
            )
            _register_fallback_contributions(project_root, new_default)
        else:
            _write_integration_json(
                project_root, new_default, remaining, _integration_settings(current)
            )
    else:
        _remove_integration_json(project_root)

    if default_key == key:
        _clear_init_options_for_integration(project_root, key)

    name = (integration.config or {}).get("name", key) if integration else key
    lifecycle_success(f"\n[green]✓[/green] Integration '{escape(str(name))}' uninstalled")
    if removed:
        console.print(f"  Removed {len(removed)} file(s)")
    if skipped:
        console.print(f"\n[yellow]⚠[/yellow]  {len(skipped)} modified file(s) were preserved:")
        for path in skipped:
            rel = _display_project_path(project_root, path)
            console.print(f"    {rel}")


===== ARQUIVO: src/specify_cli/integrations/command_upgrade.py =====
"""The ``specify integration upgrade`` command and its layout guards."""
from __future__ import annotations

import os
from pathlib import PurePath

import typer
from rich.markup import escape

from .._console import console
from ..integration_runtime import (
    invoke_prefix_for_integration as _invoke_prefix_for_integration,
    invoke_separator_for_integration as _invoke_separator_for_integration,
    with_integration_setting as _with_integration_setting,
)
from ..integration_state import default_integration_key as _default_integration_key, installed_integration_keys as _installed_integration_keys
from ._command_upgrade_layout import (
    _PresetRegistryUnreadableError,
    _installed_command_presets_affecting_agent,
    _installed_presets_affecting_agent,
    _legacy_command_root_changed,
    _legacy_command_root_upgrade_pending,
    _manifest_tracks_skill_layout,
)
from ._commands import integration_app
from ._lifecycle import builtin_journal, external_lifecycle, lifecycle_success
from ._helpers import _MANIFEST_READ_ERRORS, _SharedTemplateRefreshError, _cli_error_detail, _cli_phase_label, _get_speckit_version, _preflight_setup_or_exit, _read_integration_json, _refresh_init_options_speckit_version, _register_extensions_for_agent, _register_presets_for_agent, _resolve_integration_options, _resolve_integration_script_type, _resync_manifest_after_registration, _unregister_enabled_extension_commands_for_agent, _update_init_options_for_integration, _write_integration_json


@integration_app.command("upgrade")
@external_lifecycle("upgrade")
def integration_upgrade(
    key: str | None = typer.Argument(None, help="Integration key to upgrade (default: current integration)"),
    force: bool = typer.Option(False, "--force", help="Force upgrade even if files are modified; when upgrading the active integration, also overwrite modified or unowned extension resource copies"),
    script: str | None = typer.Option(None, "--script", help="Script type: sh, ps, or py (default: from init-options.json or platform default)"),
    integration_options: str | None = typer.Option(None, "--integration-options", help="Options for the integration"),
    trust_integration: bool = typer.Option(False, "--trust-integration", help="Authorize executing a reviewed external integration update without prompting"),
):
    """Upgrade an integration by reinstalling with diff-aware file handling.

    Compares manifest hashes to detect locally modified files and
    blocks the upgrade unless --force is used.
    """
    from . import get_integration
    from .manifest import IntegrationManifest
    from .. import _require_specify_project, _install_shared_infra_or_exit, _install_shared_infra

    project_root = _require_specify_project()
    current = _read_integration_json(project_root)
    installed_key = _default_integration_key(current)
    installed_keys = _installed_integration_keys(current)

    if key is None:
        if not installed_key:
            console.print("[red]Error:[/red] No integration is currently installed.")
            console.print("Install one with: [cyan]specify integration install <key>[/cyan]")
            raise typer.Exit(1)
        key = installed_key

    if key not in installed_keys:
        console.print(f"[red]Error:[/red] Integration '{key}' is not installed.")
        raise typer.Exit(1)

    integration = get_integration(key)
    if integration is None:
        console.print(f"[red]Error:[/red] Unknown integration '{key}'")
        raise typer.Exit(1)

    manifest_path = project_root / ".specify" / "integrations" / f"{key}.manifest.json"
    if not manifest_path.exists():
        console.print(f"[yellow]No manifest found for integration '{key}'. Nothing to upgrade.[/yellow]")
        console.print(f"Run [cyan]specify integration install {key}[/cyan] to perform a fresh install.")
        raise typer.Exit(0)

    try:
        old_manifest = IntegrationManifest.load(key, project_root)
    except _MANIFEST_READ_ERRORS as exc:
        console.print(f"[red]Error:[/red] Integration manifest for '{key}' is unreadable: {exc}")
        raise typer.Exit(1)

    # Detect modified files via manifest hashes
    modified = old_manifest.check_modified()
    if modified and not force:
        console.print(f"[yellow]⚠[/yellow]  {len(modified)} file(s) have been modified since installation:")
        for rel in modified:
            console.print(f"    {rel}")
        console.print("\nUse [cyan]--force[/cyan] to overwrite modified files, or resolve manually.")
        raise typer.Exit(1)

    selected_script = _resolve_integration_script_type(project_root, current, key, script)

    # Build parsed options from --integration-options so the integration
    # can determine its effective invoke separator before shared infra
    # is installed.
    raw_options, parsed_options = _resolve_integration_options(
        integration, current, key, integration_options
    )
    _preflight_setup_or_exit(
        integration, project_root, parsed_options, selected_script, "upgrade"
    )

    legacy_command_root_upgrade_pending = _legacy_command_root_upgrade_pending(
        integration,
        old_manifest,
    )

    # Guard: Kilo's legacy command root moves from .kilocode/workflows to
    # .kilo/commands. Preset command artifacts are tracked outside the
    # integration manifest, and their agent-scoped rescaffold is best-effort,
    # not transactional with command-root cleanup. Refuse before setup writes
    # .kilo/commands rather than risking orphaned legacy files or missing
    # registry-tracked overrides in the canonical directory.
    if key == "kilocode" and legacy_command_root_upgrade_pending:
        config = integration.registrar_config or {}
        legacy = config.get("legacy_dir", "legacy command directory")
        canonical = config.get("dir", "canonical command directory")
        try:
            affected_presets = _installed_command_presets_affecting_agent(
                project_root,
                key,
            )
        except _PresetRegistryUnreadableError as exc:
            console.print(
                f"[red]Error:[/red] Cannot migrate '{key}' command directory "
                f"from [cyan]{legacy}[/cyan] to [cyan]{canonical}[/cyan]: "
                "the preset registry could not be read to verify installed presets."
            )
            console.print(f"[dim]Details:[/dim] {_cli_error_detail(exc)}")
            console.print(
                "A command directory migration cannot reconcile preset command "
                "artifacts while the preset registry state is unknown. Fix or "
                "restore [cyan].specify/presets/.registry[/cyan] and retry."
            )
            raise typer.Exit(1)
        if affected_presets:
            preset_list = ", ".join(sorted(affected_presets))
            console.print(
                f"[red]Error:[/red] Cannot migrate '{key}' command directory "
                f"from [cyan]{legacy}[/cyan] to [cyan]{canonical}[/cyan] while "
                f"preset override(s) are installed: [bold]{preset_list}[/bold]."
            )
            console.print(
                "Preset command artifacts cannot yet be reconciled across this "
                "command directory migration, so the upgrade is refused before "
                "changing files."
            )
            console.print(
                "Remove the preset(s), run the upgrade, then reinstall them:\n"
                f"  [cyan]specify preset remove <id>[/cyan]\n"
                f"  [cyan]specify integration upgrade {key} --script {selected_script} --force[/cyan]\n"
                f"  [cyan]specify preset add <id>[/cyan]"
            )
            raise typer.Exit(1)

    # Reject command↔skills layout changes while preset artifacts are tracked
    # for the integration (review #3415). Preset rescaffolding is best-effort:
    # an enabled preset can still have a missing/corrupt manifest or command
    # source, or fail during a write. Phase 2 would otherwise delete the
    # old-layout file before a replacement is known to exist. Refuse before
    # any mutation; same-layout upgrades still rescaffold the active agent.
    if _manifest_tracks_skill_layout(old_manifest) != integration.is_skills_mode(
        parsed_options, project_root
    ):
        try:
            affected_presets = _installed_presets_affecting_agent(project_root, key)
        except _PresetRegistryUnreadableError as exc:
            console.print(
                f"[red]Error:[/red] Cannot change '{key}' command layout: the "
                f"preset registry could not be read to verify installed presets."
            )
            console.print(f"[dim]Details:[/dim] {_cli_error_detail(exc)}")
            console.print(
                "A layout change cannot reconcile preset artifacts, so the "
                "migration is refused while the preset registry state is "
                "unknown. Fix or restore "
                "[cyan].specify/presets/.registry[/cyan] and retry."
            )
            raise typer.Exit(1)
        if affected_presets:
            preset_list = ", ".join(sorted(affected_presets))
            console.print(
                f"[red]Error:[/red] Cannot change '{key}' command layout while "
                f"preset override(s) are installed: [bold]{preset_list}[/bold]."
            )
            console.print(
                "Preset artifacts cannot be safely reconciled across a "
                "command↔skills layout change, so the migration is refused "
                "before changing files."
            )
            console.print(
                "Remove the preset(s), run the upgrade, then reinstall them:\n"
                f"  [cyan]specify preset remove <id>[/cyan]\n"
                f"  [cyan]specify integration upgrade {key} "
                f"--integration-options \"...\"[/cyan]\n"
                f"  [cyan]specify preset add <id>[/cyan]"
            )
            raise typer.Exit(1)

    # Journal every write up to the manifest and state commit, so a failure
    # restores the project instead of leaving files the old manifest does
    # not describe.
    with builtin_journal(
        project_root, key, old_manifest.files,
        lambda: integration.upgrade_output_folders(project_root, parsed_options, raw_options),
    ):
        # Ensure shared infrastructure is up to date; --force overwrites existing files.
        infra_integration = integration
        infra_key = key
        infra_parsed = parsed_options
        if installed_key and installed_key != key:
            default_integration = get_integration(installed_key)
            if default_integration is not None:
                infra_integration = default_integration
                infra_key = installed_key
                _, infra_parsed = _resolve_integration_options(
                    default_integration, current, installed_key, None
                )
        _install_shared_infra_or_exit(
            project_root,
            selected_script,
            force=force,
            invoke_separator=_invoke_separator_for_integration(
                infra_integration, current, infra_key, infra_parsed,
                project_root=project_root,
            ),
            invoke_prefix=_invoke_prefix_for_integration(
                infra_integration, infra_key, infra_parsed, project_root
            ),
        )
        if os.name != "nt":
            from .. import ensure_executable_scripts
            ensure_executable_scripts(project_root)

        # Phase 1: Install new files (overwrites existing; old-only files remain)
        console.print(f"Upgrading integration: [cyan]{key}[/cyan]")
        new_manifest = IntegrationManifest(key, project_root, version=_get_speckit_version())

        from ..events import resolve_events
        events_map = resolve_events(
            key,
            integration.config,
            project_root,
            parsed_options,
        )
        try:
            integration.setup(
                project_root,
                new_manifest,
                parsed_options=parsed_options,
                script_type=selected_script,
                raw_options=raw_options,
                events=events_map,
                force=force,
            )
            settings = _with_integration_setting(
                current,
                key,
                integration,
                script_type=selected_script,
                raw_options=raw_options,
                parsed_options=parsed_options,
                project_root=project_root,
            )
            if installed_key == key:
                try:
                    _install_shared_infra(
                        project_root,
                        selected_script,
                        invoke_separator=_invoke_separator_for_integration(
                            integration, {"integration_settings": settings}, key, parsed_options,
                            project_root=project_root,
                        ),
                        invoke_prefix=_invoke_prefix_for_integration(
                            integration, key, parsed_options, project_root
                        ),
                        force=force,
                        refresh_managed=True,
                    )
                except (ValueError, OSError) as exc:
                    raise _SharedTemplateRefreshError(
                        f"Failed to refresh shared infrastructure for '{key}': {exc}"
                    ) from exc
                if os.name != "nt":
                    from .. import ensure_executable_scripts
                    ensure_executable_scripts(project_root)
            new_manifest.save()
            _write_integration_json(project_root, installed_key, installed_keys, settings)
            if installed_key == key:
                _update_init_options_for_integration(
                    project_root,
                    integration,
                    script_type=selected_script,
                    parsed_options=parsed_options,
                )
            else:
                _refresh_init_options_speckit_version(project_root)
        except Exception as exc:
            # Don't teardown — setup overwrites in-place, so teardown would
            # delete files that were working before the upgrade.  Just report.
            console.print(f"[red]Error:[/red] Failed to {_cli_phase_label('upgrade', 'integration', key)}.")
            console.print(f"[dim]Details:[/dim] {_cli_error_detail(exc)}")
            console.print("[yellow]The previous integration files may still be in place.[/yellow]")
            raise typer.Exit(1)

    # Phase 2: Remove stale files from old manifest that are not in the new one
    old_files = old_manifest.files
    new_files = new_manifest.files
    # Exclude integration-declared paths that use conditional manifest tracking
    # (e.g. merge targets like .vscode/settings.json) so they are never deleted
    # as "stale" while still being actively managed.  Manifest keys are stored
    # in POSIX form, so normalize the exclusions the same way before subtracting
    # (an integration may build paths with os.path.join / backslashes).
    exclusions = {PurePath(p).as_posix() for p in integration.stale_cleanup_exclusions()}
    stale_keys = (set(old_files) - set(new_files)) - exclusions
    if stale_keys:
        stale_manifest = IntegrationManifest(key, project_root, version="stale-cleanup")
        stale_manifest._files = {k: old_files[k] for k in stale_keys}
        stale_manifest._ownership_modes = {k: old_manifest.ownership_modes[k] for k in stale_keys}
        # remove_manifest=False: this throwaway manifest shares ``key`` with the
        # real one just saved above (new_manifest.save()).  Letting uninstall()
        # delete ``{key}.manifest.json`` would wipe the freshly-written manifest
        # whenever an upgrade shrinks the tracked file set (e.g. Bob migrating
        # from the legacy commands layout to skills), leaving the integration
        # untracked and un-upgradeable.
        stale_removed, _ = stale_manifest.uninstall(
            project_root, force=True, remove_manifest=False
        )
        if stale_removed:
            console.print(f"  Removed {len(stale_removed)} stale file(s) from previous install")

    legacy_command_root_changed = _legacy_command_root_changed(
        integration,
        project_root,
        old_manifest,
        new_manifest,
    )
    if legacy_command_root_changed:
        _unregister_enabled_extension_commands_for_agent(
            project_root,
            key,
            continuing=(
                "The integration command directory changed, but legacy enabled "
                "extension artifacts may need manual cleanup."
            ),
        )

    # Re-register enabled extensions and presets only when upgrading the
    # active integration. Inactive integrations remain untouched until
    # `use` or `switch` activates and rescaffolds them (#2948). This runs
    # after the core upgrade transaction, so failures remain best-effort.
    if key == installed_key:
        _register_extensions_for_agent(
            project_root,
            key,
            force=True,
            overwrite_modified=force,
            continuing="The integration was upgraded, but installed extensions may need re-registration.",
        )
        _register_presets_for_agent(
            project_root,
            key,
            continuing="The integration was upgraded, but installed presets may need re-registration.",
        )
        _resync_manifest_after_registration(
            new_manifest,
            key,
            continuing=(
                "The integration was upgraded, but the manifest may report "
                "preset/extension overrides as modified files."
            ),
        )

    name = (integration.config or {}).get("name", key)
    lifecycle_success(f"\n[green]✓[/green] Integration '{escape(str(name))}' upgraded successfully")


===== ARQUIVO: src/specify_cli/integrations/command_use.py =====
"""The ``specify integration use`` command."""
from __future__ import annotations


import typer

from .._console import console
from ..integration_state import installed_integration_keys as _installed_integration_keys
from ._commands import integration_app
from ._lifecycle import external_lifecycle, lifecycle_success
from ._helpers import (
    _read_integration_json,
    _register_extensions_for_agent,
    _register_presets_for_agent,
    _resync_manifest_after_registration,
    _resolve_integration_options,
    _set_default_integration_or_exit,
    _snapshot_manifest_before_registration,
)


@integration_app.command("use")
@external_lifecycle("use")
def integration_use(
    key: str = typer.Argument(help="Installed integration key to make the default"),
    force: bool = typer.Option(False, "--force", help="Overwrite existing shared infrastructure files, including customizations, while changing the default"),
):
    """Set the default integration without uninstalling other integrations."""
    from . import get_integration
    from .. import _require_specify_project

    project_root = _require_specify_project()
    current = _read_integration_json(project_root)
    installed_keys = _installed_integration_keys(current)
    if key not in installed_keys:
        console.print(f"[red]Error:[/red] Integration '{key}' is not installed.")
        if installed_keys:
            console.print(f"[yellow]Installed integrations:[/yellow] {', '.join(installed_keys)}")
        else:
            console.print("Install one with: [cyan]specify integration install <key>[/cyan]")
        raise typer.Exit(1)

    integration = get_integration(key)
    if integration is None:
        console.print(f"[red]Error:[/red] Unknown integration '{key}'")
        raise typer.Exit(1)

    raw_options, parsed_options = _resolve_integration_options(integration, current, key, None)
    _set_default_integration_or_exit(
        project_root,
        current,
        key,
        integration,
        installed_keys,
        raw_options=raw_options,
        parsed_options=parsed_options,
        refresh_templates_force=force,
        refresh_hint=(
            "To overwrite customizations, re-run with "
            f"[cyan]specify integration use {key} --force[/cyan]."
        ),
    )
    manifest, unmodified_files = _snapshot_manifest_before_registration(project_root, key)
    _register_extensions_for_agent(
        project_root,
        key,
        continuing="The integration was selected, but installed extensions may need re-registration.",
    )
    _register_presets_for_agent(
        project_root,
        key,
        continuing="The integration was selected, but installed presets may need re-registration.",
    )
    if manifest is not None:
        _resync_manifest_after_registration(
            manifest,
            key,
            unmodified_files=unmodified_files,
            continuing="The integration was selected, but its manifest hashes may be stale.",
        )
    lifecycle_success(f"[green]✓[/green] Default integration set to [bold]{key}[/bold].")


===== ARQUIVO: src/specify_cli/integrations/installer.py =====
"""Trusted project-local adapter packages, separate from generated artifacts."""

from __future__ import annotations

import hashlib
import importlib.abc
import importlib.machinery
import importlib.util
import inspect
import itertools
import json
import os
import re
import shutil
import stat
import sys
import tempfile
import threading
from collections import Counter
from contextlib import contextmanager
from contextvars import ContextVar
from dataclasses import dataclass
from functools import wraps
from pathlib import Path, PureWindowsPath
from typing import TYPE_CHECKING, Any

from packaging.specifiers import SpecifierSet
from packaging.version import Version

from .._download_security import (
    archive_format_from_name,
    is_https_or_localhost_http,
    is_safe_download_redirect,
    normalize_archive_member_name,
    read_response_limited,
    safe_extract_archive,
)
from . import (
    BUILTIN_INTEGRATION_KEYS,
    INTEGRATION_REGISTRY,
    IntegrationCatalog,
    IntegrationDescriptor,
    IntegrationDescriptorError,
    _optional_metadata_error,
)
from ._file_changes import after_file_change, before_file_change
from .base import IntegrationBase, resolve_registrar_config

if TYPE_CHECKING:
    from .manifest import IntegrationManifest


@dataclass(frozen=True)
class _EventRecoveryUpdate:
    root: Path
    key: str
    paths: tuple[str, ...]
    modes: dict[str, str]
    touched: frozenset[str]


_event_recovery_updates: ContextVar[list[_EventRecoveryUpdate] | None] = ContextVar(
    "integration_event_recovery_updates", default=None,
)

_MODULE_PREFIX = "_speckit_installed_integration_"
_loaded_identity: tuple[Any, ...] | None = None
_loading: ContextVar[bool] = ContextVar("integration_loading", default=False)
_registry_lock = threading.RLock()
_module_sequence = itertools.count()
_pinned_names: Counter[str] = Counter()
dispatch_registry: ContextVar[dict[str, IntegrationBase] | None] = ContextVar(
    "integration_dispatch_registry", default=None
)
_pending_root: Path | None = None
_RECORD = ".specify/integrations/packages.json"
_PACKAGES = ".specify/integrations/packages"
_MAX_TRUST_STATE_BYTES = 1024 * 1024
_source_packages: dict[str, tuple[Path, dict[str, str]]] = {}
recovery_exclusion: ContextVar[tuple[Path, str] | None] = ContextVar(
    "integration_recovery_exclusion", default=None
)


class IntegrationInstallError(ValueError):
    """An external integration cannot safely be installed or loaded."""


def registry_synchronized(handler):
    @wraps(handler)
    def invoke(*args, **kwargs):
        with _registry_lock:
            return handler(*args, **kwargs)
    return invoke


def _namespace(integration: IntegrationBase) -> str:
    return type(integration).__module__.split(".", 1)[0]


def _discard_unused_imports() -> None:
    retained = {_namespace(value) for value in INTEGRATION_REGISTRY.values()} | set(_pinned_names)
    for name in tuple(sys.modules):
        if name.startswith(_MODULE_PREFIX) and name.split(".", 1)[0] not in retained:
            del sys.modules[name]
    for name in tuple(_source_packages):
        if name not in retained:
            del _source_packages[name]
    if not _source_packages and _source_finder in sys.meta_path:
        sys.meta_path.remove(_source_finder)


@contextmanager
def project_integrations(project_root: Path):
    """Pin a project snapshot without serializing independent agent processes."""
    with _registry_lock:
        load_installed_integrations(project_root)
        snapshot = dict(INTEGRATION_REGISTRY)
        names = {
            _namespace(value) for value in snapshot.values()
            if _namespace(value).startswith(_MODULE_PREFIX)
        }
        _pinned_names.update(names)
    token = dispatch_registry.set(snapshot)
    try:
        yield
    finally:
        dispatch_registry.reset(token)
        with _registry_lock:
            _pinned_names.subtract(names)
            for name in names:
                if _pinned_names[name] == 0:
                    del _pinned_names[name]
            _discard_unused_imports()


def project_dispatch(handler):
    signature = inspect.signature(handler)

    @wraps(handler)
    def invoke(*args, **kwargs):
        context = signature.bind(*args, **kwargs).arguments["context"]
        root = Path(context.project_root) if context.project_root else Path.cwd()
        with project_integrations(root):
            return handler(*args, **kwargs)
    return invoke


class _VerifiedSourceLoader(importlib.machinery.SourceFileLoader):
    """Compile the verified bytes, never untracked or stale cached bytecode."""

    def __init__(self, name: str, package: Path, relative: str, digest: str):
        path = safe_project_path(package, relative)
        super().__init__(name, str(path))
        self.digest = digest

    def get_code(self, fullname: str):
        source = self.get_data(self.path)
        if hashlib.sha256(source).hexdigest() != self.digest:
            raise IntegrationInstallError(f"Integration source has been modified: {self.path}")
        return self.source_to_code(source, self.path)


class _VerifiedSourceFinder(importlib.abc.MetaPathFinder):
    """Scope relative imports to the installed package's recorded Python files."""

    @registry_synchronized
    def find_spec(self, fullname, path=None, target=None):
        for namespace, (package, hashes) in _source_packages.items():
            if not fullname.startswith(namespace + "."):
                continue
            stem = fullname[len(namespace) + 1:].replace(".", "/")
            for relative, locations in (
                (f"{stem}/__init__.py", [str(package / stem)]),
                (f"{stem}.py", None),
            ):
                if relative in hashes:
                    loader = _VerifiedSourceLoader(fullname, package, relative, hashes[relative])
                    return importlib.util.spec_from_file_location(
                        fullname, loader.path, loader=loader,
                        submodule_search_locations=locations,
                    )
            if any(relative.startswith(stem + "/") for relative in hashes):
                spec = importlib.machinery.ModuleSpec(fullname, loader=None, is_package=True)
                spec.submodule_search_locations = [str(safe_project_path(package, stem))]
                return spec
            raise ModuleNotFoundError(
                f"Integration module {fullname!r} requires a recorded Python source file"
            )
        return None


_source_finder = _VerifiedSourceFinder()


def validate_key(key: str) -> None:
    if (
        not isinstance(key, str)
        or not re.fullmatch(r"[a-z0-9][a-z0-9-]*", key)
        or key in {"con", "prn", "aux", "nul"}
        or re.fullmatch(r"(com|lpt)[1-9]", key)
    ):
        raise IntegrationInstallError(f"Invalid integration ID: {key!r}")


def safe_project_path(root: Path, relative: str, *, allow_leaf_symlink: bool = False) -> Path:
    """Reject non-canonical paths and symlinked ancestors before accessing them."""
    path = Path(relative)
    if (
        not relative
        or "\\" in relative
        or ":" in relative
        or path.is_absolute()
        or PureWindowsPath(relative).drive
        or any(part in {"", ".", ".."} for part in relative.split("/"))
    ):
        raise IntegrationInstallError(f"Unsafe integration path: {relative!r}")
    normalize_archive_member_name(relative, error_type=IntegrationInstallError)
    current = root
    for part in path.parts:
        current /= part
        if current.is_symlink():
            if allow_leaf_symlink and current == root / path:
                continue
            if current == root / ".specify":
                raise IntegrationInstallError(f"Refusing to use symlinked .specify directory: {current}")
            raise IntegrationInstallError(f"Symlinked integration path: {current}")
    return current


def package_hashes(package: Path) -> dict[str, str]:
    """Bound package traversal and reject links or non-regular retained files."""
    if package.is_symlink() or not package.is_dir():
        raise IntegrationInstallError(f"Invalid integration package directory: {package}")
    hashes: dict[str, str] = {}
    count = total = 0
    pending = [(package, 0)]
    while pending:
        directory, depth = pending.pop()
        if depth > 32:
            raise IntegrationInstallError("Integration package exceeds depth limit (32)")
        with os.scandir(directory) as entries:
            for entry in entries:
                relative = Path(entry.path).relative_to(package).as_posix()
                safe_project_path(package, relative)
                mode = entry.stat(follow_symlinks=False).st_mode
                if stat.S_ISLNK(mode):
                    raise IntegrationInstallError(f"Integration package contains symlink: {entry.path}")
                if entry.name == "__pycache__" and stat.S_ISDIR(mode):
                    continue
                count += 1
                if count > 512:
                    raise IntegrationInstallError("Integration package exceeds entry limit (512)")
                if stat.S_ISDIR(mode):
                    pending.append((Path(entry.path), depth + 1))
                elif stat.S_ISREG(mode):
                    size = entry.stat(follow_symlinks=False).st_size
                    total += size
                    if size > 10 * 1024 * 1024 or total > 50 * 1024 * 1024:
                        raise IntegrationInstallError("Integration package exceeds size limit")
                    with open(entry.path, "rb") as stream:
                        digest = hashlib.file_digest(stream, "sha256").hexdigest()
                    hashes[relative] = digest
                else:
                    raise IntegrationInstallError(f"Unsupported integration file: {entry.path}")
    if not {"integration.yml", "__init__.py"} <= hashes.keys():
        raise IntegrationInstallError("Integration package requires root integration.yml and __init__.py")
    return hashes


def read_records(root: Path) -> dict[str, dict[str, Any]]:
    safe_project_path(root, _PACKAGES)
    path = safe_project_path(root, _RECORD)
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return {}
    except (OSError, ValueError, UnicodeError) as exc:
        raise IntegrationInstallError(f"Cannot read installed integration packages: {exc}") from exc
    if not isinstance(data, dict) or data.get("schema_version") != "1.0" or not isinstance(data.get("packages"), dict):
        raise IntegrationInstallError("Invalid installed integration package registry")
    records = data["packages"]
    for key, record in records.items():
        validate_key(key)
        if key in BUILTIN_INTEGRATION_KEYS:
            raise IntegrationInstallError(f"External package collides with built-in integration '{key}'")
        if not isinstance(record, dict):
            raise IntegrationInstallError(f"Integration '{key}' has invalid package metadata")
        for field in ("id", "name", "version", "description", "catalog", "download_url"):
            if not isinstance(record.get(field), str) or not record[field].strip():
                raise IntegrationInstallError(
                    f"Integration '{key}' has invalid package metadata: {field}"
                )
        if not isinstance(record.get("requires"), dict):
            raise IntegrationInstallError(f"Integration '{key}' has invalid package metadata: requires")
        if not isinstance(record.get("files"), dict):
            raise IntegrationInstallError(f"Integration '{key}' has invalid package hashes")
        for relative, digest in record["files"].items():
            if not isinstance(relative, str) or not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest):
                raise IntegrationInstallError(f"Integration '{key}' has invalid package hashes")
            normalize_archive_member_name(relative, error_type=IntegrationInstallError)
    return records


def write_records(root: Path, records: dict[str, dict[str, Any]]) -> None:
    path = safe_project_path(root, _RECORD)
    before_file_change(path, removal=not records)
    path.parent.mkdir(parents=True, exist_ok=True)
    if not records:
        path.unlink(missing_ok=True)
        after_file_change(path)
        return
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, mode="w", encoding="utf-8", delete=False) as stream:
            temporary = Path(stream.name)
            json.dump({"schema_version": "1.0", "packages": records}, stream, indent=2)
            stream.write("\n")
        os.replace(temporary, path)
        after_file_change(path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def _trust_store(root: Path) -> Path:
    home = Path.home().absolute()
    if any(path.is_symlink() for path in (home, *home.parents)):
        raise IntegrationInstallError("Refusing symlinked integration trust directory")
    home = home.resolve()
    project = root.resolve()
    trust = safe_project_path(home, ".specify/integration-trust.json")
    if trust.is_relative_to(project):
        raise IntegrationInstallError("Integration local trust state must be outside the project")
    return trust


def _trust_identity(root: Path, key: str, hashes: dict[str, str]) -> str:
    payload = json.dumps(
        [os.path.normcase(str(root.resolve())), key, hashes],
        sort_keys=True, separators=(",", ":"), ensure_ascii=True,
    )
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def _read_trust_state(path: Path) -> dict[str, Any]:
    from .manifest import OWNERSHIP_MODES

    try:
        with path.open("rb") as stream:
            content = stream.read(_MAX_TRUST_STATE_BYTES + 1)
        if len(content) > _MAX_TRUST_STATE_BYTES:
            raise ValueError("trust registry exceeds size limit")
        data = json.loads(content)
    except FileNotFoundError:
        return {"schema_version": "1.0", "grants": [], "recovery": {}}
    except (OSError, ValueError, UnicodeError) as exc:
        raise IntegrationInstallError(f"Cannot read integration local trust state: {exc}") from exc
    if (
        not isinstance(data, dict) or data.get("schema_version") != "1.0"
        or not isinstance(data.get("grants"), list)
        or any(not isinstance(item, str) or not re.fullmatch(r"[a-f0-9]{64}", item) for item in data["grants"])
    ):
        raise IntegrationInstallError("Invalid integration local trust state")
    recovery = data.get("recovery", {})
    if not isinstance(recovery, dict):
        raise IntegrationInstallError("Invalid integration local recovery ownership")
    for identity, binding in recovery.items():
        if (
            not isinstance(identity, str)
            or not re.fullmatch(r"[a-f0-9]{64}", identity)
            or not isinstance(binding, dict)
            or not isinstance(binding.get("package"), str)
            or not re.fullmatch(r"[a-f0-9]{64}", binding["package"])
            or not isinstance(binding.get("registrar_config"), dict)
            or not isinstance(binding.get("paths"), list)
            or any(not isinstance(path, str) for path in binding["paths"])
        ):
            raise IntegrationInstallError("Invalid integration local recovery ownership")
        if "files" in binding and (
            not isinstance(binding["files"], dict)
            or any(
                not isinstance(name, str) or not isinstance(digest, str)
                or not re.fullmatch(r"[a-f0-9]{64}", digest)
                for name, digest in binding["files"].items()
            )
        ):
            raise IntegrationInstallError("Invalid integration local recovery package hashes")
        modes = binding.get("ownership_modes", {})
        if (
            not isinstance(modes, dict)
            or not set(modes) <= set(binding["paths"])
            or any(not isinstance(mode, str) or mode not in OWNERSHIP_MODES for mode in modes.values())
        ):
            raise IntegrationInstallError("Invalid integration local recovery ownership modes")
    data["recovery"] = recovery
    return data


def _read_trust(path: Path) -> set[str]:
    return set(_read_trust_state(path)["grants"])


def _recovery_identity(root: Path, key: str) -> str:
    value = json.dumps([os.path.normcase(str(root.resolve())), key])
    return hashlib.sha256(value.encode()).hexdigest()

def _write_trust_state(path: Path, data: dict[str, Any]) -> None:
    content = (json.dumps(data, indent=2) + "\n").encode("utf-8")
    if len(content) > _MAX_TRUST_STATE_BYTES:
        raise IntegrationInstallError(
            "Cannot write integration local trust state: trust registry exceeds size limit"
        )
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, mode="wb", delete=False) as stream:
            temporary = Path(stream.name)
            stream.write(content)
        os.replace(temporary, path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def _grant_trust(
    root: Path, key: str, record: dict[str, Any], *, record_ownership: bool = False,
) -> None:
    """Persist this user's explicit consent, bound to the project and package."""
    from ..shared_infra import _exclusive_project_lock
    from .manifest import IntegrationManifest

    path = _trust_store(root)
    with _exclusive_project_lock(path.parent.parent, ".integration-trust.lock", context="integration trust"):
        path = _trust_store(root)
        data = _read_trust_state(path)
        identity = _trust_identity(root, key, record["files"])
        data["grants"] = sorted(set(data["grants"]) | {identity})
        if record_ownership:
            manifest = IntegrationManifest.load(key, root)
            data["recovery"][_recovery_identity(root, key)] = {
                "package": identity,
                "files": dict(record["files"]),
                "registrar_config": record["registrar_config"],
                "paths": sorted(manifest.files),
                "ownership_modes": manifest.ownership_modes,
            }
        _write_trust_state(path, data)


def _recovery_binding(
    root: Path, key: str, record: dict[str, Any], trust: dict[str, Any],
) -> dict[str, Any] | None:
    binding = trust["recovery"].get(_recovery_identity(root, key))
    if binding is None:
        return None
    if "files" in binding and binding["package"] != _trust_identity(root, key, binding["files"]):
        raise IntegrationInstallError(f"Integration '{key}' recovery package identity has been modified")
    if binding["package"] not in trust["grants"]:
        return None
    if record.get("registrar_config") != binding["registrar_config"]:
        raise IntegrationInstallError(f"Integration '{key}' recovery ownership metadata has been modified")
    config = binding["registrar_config"]
    _validate_registrar_config(key, config)
    return binding


def recovery_metadata(root: Path, key: str, record: dict[str, Any]) -> dict[str, Any] | None:
    """Authorize cleanup from user-local ownership, never mutable project claims."""
    from .manifest import IntegrationManifest

    binding = _recovery_binding(root, key, record, _read_trust_state(_trust_store(root)))
    if binding is None:
        return None
    config = binding["registrar_config"]

    def validate_cleanup(relative: str, *, leaf: bool = False) -> None:
        path = safe_project_path(root, relative, allow_leaf_symlink=leaf)
        parts = tuple(part.casefold() for part in path.relative_to(root).parts)
        if not leaf and parts[0] in {".git", ".specify"}:
            raise IntegrationInstallError("Reserved recovery ownership directory")
        for other in INTEGRATION_REGISTRY.values():
            if other.key != key and any(_paths_overlap(relative, folder) for folder in _output_roots(other)):
                raise IntegrationInstallError(
                    f"Integration '{key}' recovery ownership overlaps '{other.key}'"
                )

    validate_cleanup(config["dir"])
    if "legacy_dir" in config:
        validate_cleanup(config["legacy_dir"])
    manifest = safe_project_path(root, f".specify/integrations/{key}.manifest.json")
    if manifest.exists():
        paths = IntegrationManifest.load(key, root).files
        if not set(paths) <= set(binding["paths"]):
            raise IntegrationInstallError(f"Integration '{key}' manifest recovery ownership has been modified")
        for relative in paths:
            safe_project_path(root, relative, allow_leaf_symlink=True)
            if binding.get("ownership_modes", {}).get(relative) == "whole":
                validate_cleanup(relative, leaf=True)
    return binding


def update_event_recovery_ownership(
    root: Path, key: str, manifest: IntegrationManifest, touched: set[str],
) -> None:
    """Advance only ownership touched by a verified host event refresh."""
    from . import get_integration

    root = root.resolve()
    record = read_records(root).get(key)
    integration = get_integration(key)
    source = _source_packages.get(_namespace(integration)) if integration is not None else None
    if record is None or source is None or source[1] != record["files"]:
        return
    update = _EventRecoveryUpdate(
        root, key, tuple(manifest.files), manifest.ownership_modes, frozenset(touched),
    )
    pending = _event_recovery_updates.get()
    if pending is not None:
        pending.append(update)
    else:
        _commit_event_recovery_updates([update])


def _commit_event_recovery_updates(updates: list[_EventRecoveryUpdate]) -> None:
    if not updates:
        return
    from ..shared_infra import _exclusive_project_lock

    path = _trust_store(updates[0].root)
    with _exclusive_project_lock(path.parent.parent, ".integration-trust.lock", context="integration trust"):
        data = _read_trust_state(path)
        changed = False
        for update in updates:
            record = read_records(update.root).get(update.key)
            if record is None:
                continue
            hashes = package_hashes(safe_project_path(update.root, f"{_PACKAGES}/{update.key}"))
            if hashes != record["files"] or _trust_identity(update.root, update.key, hashes) not in data["grants"]:
                raise IntegrationInstallError(f"Integration '{update.key}' event ownership requires its trusted package")
            binding = _recovery_binding(update.root, update.key, record, data)
            if binding is None:
                continue
            if binding["package"] != _trust_identity(update.root, update.key, hashes):
                raise IntegrationInstallError(f"Integration '{update.key}' event recovery package identity differs")
            if set(update.paths) - set(binding["paths"]) - update.touched:
                raise IntegrationInstallError(f"Integration '{update.key}' manifest recovery ownership has been modified")
            for relative in update.paths:
                safe_project_path(update.root, relative, allow_leaf_symlink=True)
            modes = {
                relative: mode for relative, mode in binding.get("ownership_modes", {}).items()
                if relative in update.paths
            }
            for relative in update.touched & set(update.paths):
                modes[relative] = update.modes[relative]
            data["recovery"][_recovery_identity(update.root, update.key)] = {
                **binding, "paths": sorted(update.paths), "ownership_modes": modes,
            }
            changed = True
        if changed:
            _write_trust_state(path, data)


@contextmanager
def event_recovery_transaction():
    """Commit host ownership updates only when project writes succeed."""
    if _event_recovery_updates.get() is not None:
        yield
        return
    updates: list[_EventRecoveryUpdate] = []
    token = _event_recovery_updates.set(updates)
    try:
        yield
        _commit_event_recovery_updates(updates)
    finally:
        _event_recovery_updates.reset(token)


def _refresh_configs() -> None:
    """Mutate cached dictionaries in place so compatibility aliases stay live."""
    agent_module = sys.modules.get("specify_cli._agent_config")
    if agent_module is not None:
        agent_module.AGENT_CONFIG.clear()
        agent_module.AGENT_CONFIG.update(agent_module._build_agent_config())
    agents = sys.modules.get("specify_cli.agents")
    if agents is not None:
        registrar = agents.CommandRegistrar
        configs = agents._build_agent_configs()
        for cls in (registrar, *registrar.__subclasses__()):
            cls.AGENT_CONFIGS.clear()
            cls.AGENT_CONFIGS.update(configs)
            cls._configs_loaded = True


@registry_synchronized
def unload_installed_integrations() -> None:
    global _loaded_identity
    for key in tuple(INTEGRATION_REGISTRY):
        if type(INTEGRATION_REGISTRY[key]).__module__.startswith(_MODULE_PREFIX):
            del INTEGRATION_REGISTRY[key]
    _discard_unused_imports()
    _loaded_identity = None
    _refresh_configs()


def _descriptor(package: Path, key: str, info: dict[str, Any]) -> IntegrationDescriptor:
    optional_error = _optional_metadata_error(info)
    if optional_error:
        raise IntegrationInstallError(f"Integration '{key}' catalog {optional_error}")
    try:
        descriptor = IntegrationDescriptor(package / "integration.yml")
    except IntegrationDescriptorError as exc:
        raise IntegrationInstallError(str(exc)) from exc
    validate_key(descriptor.id)
    if descriptor.id != key or info.get("_declared_id", info.get("id", key)) != key:
        raise IntegrationInstallError(f"Integration descriptor/catalog identity does not match '{key}'")
    metadata = descriptor.data["integration"]
    for field in ("name", "version", "description", "author", "repository", "license"):
        if field in info and info[field] != metadata.get(field):
            raise IntegrationInstallError(f"Integration '{key}' catalog/descriptor {field} mismatch")
    if "requires" in info and info["requires"] != descriptor.data["requires"]:
        raise IntegrationInstallError(f"Integration '{key}' catalog/descriptor requirements mismatch")
    from .._assets import get_speckit_version

    host_version = get_speckit_version()
    if not SpecifierSet(descriptor.requires_speckit_version).contains(host_version, prereleases=True):
        raise IntegrationInstallError(
            f"Integration '{key}' requires Spec Kit {descriptor.requires_speckit_version}; installed {host_version}"
        )
    return descriptor


def _paths_overlap(first: str, second: str) -> bool:
    left = tuple(part.casefold() for part in Path(first).parts)
    right = tuple(part.casefold() for part in Path(second).parts)
    return left[:len(right)] == right or right[:len(left)] == left


def _output_roots(integration: IntegrationBase) -> list[str]:
    return [
        path.rstrip("/") for path in (
            (integration.config or {}).get("folder"),
            (integration.registrar_config or {}).get("legacy_dir"),
        )
        if isinstance(path, str) and path
    ]


def _validate_output_paths(integration: IntegrationBase, project_root: Path) -> None:
    config = integration.config
    folder = config["folder"].rstrip("/")
    destination = f"{folder}/{config['commands_subdir']}"
    paths = [folder, destination, integration.registrar_config["dir"]]
    if "legacy_dir" in integration.registrar_config:
        paths.append(integration.registrar_config["legacy_dir"])
    for relative in paths:
        if relative.startswith("~"):
            raise IntegrationInstallError(f"Integration '{integration.key}' output must be project-local")
        safe_project_path(project_root, relative)
        if Path(relative).parts[0].casefold() in {".specify", ".git"}:
            raise IntegrationInstallError(f"Integration '{integration.key}' output uses reserved directory")
    roots = _output_roots(integration)
    for index, current in enumerate(roots):
        if any(_paths_overlap(current, other) for other in roots[index + 1:]):
            raise IntegrationInstallError(f"Integration '{integration.key}' own output roots overlap")


def _validate_registrar_config(key: str, registrar: Any) -> None:
    if not isinstance(registrar, dict):
        raise IntegrationInstallError(f"Integration '{key}' requires a registrar_config mapping")
    for field in ("dir", "format", "args", "extension"):
        if not isinstance(registrar.get(field), str) or not registrar[field].strip():
            raise IntegrationInstallError(f"Integration '{key}' registrar_config.{field} must be a non-empty string")
    if registrar["format"] not in {"markdown", "toml", "yaml"}:
        raise IntegrationInstallError(f"Integration '{key}' has unsupported registration format")
    if not re.fullmatch(r"\.[A-Za-z0-9][A-Za-z0-9_.-]*", registrar["extension"]) and not (
        registrar["format"] == "markdown" and registrar["extension"] == "/SKILL.md"
    ):
        raise IntegrationInstallError(f"Integration '{key}' has unsafe registration extension")
    if "invoke_separator" in registrar and (
        not isinstance(registrar["invoke_separator"], str) or not registrar["invoke_separator"]
    ):
        raise IntegrationInstallError(f"Integration '{key}' registrar_config.invoke_separator must be a non-empty string")
    if "dev_no_symlink" in registrar and not isinstance(registrar["dev_no_symlink"], bool):
        raise IntegrationInstallError(f"Integration '{key}' registrar_config.dev_no_symlink must be a boolean")
    if "home_scoped" in registrar and not isinstance(registrar["home_scoped"], bool):
        raise IntegrationInstallError(f"Integration '{key}' registrar_config.home_scoped must be a boolean")
    if registrar.get("home_scoped"):
        raise IntegrationInstallError(f"Integration '{key}' output must be project-local")
    if "legacy_dir" in registrar and (
        not isinstance(registrar["legacy_dir"], str) or not registrar["legacy_dir"].strip()
    ):
        raise IntegrationInstallError(f"Integration '{key}' registrar_config.legacy_dir must be a non-empty string")


def _validate_implementation(
    integration: IntegrationBase, descriptor: IntegrationDescriptor, project_root: Path,
) -> None:
    key = descriptor.id
    config = integration.config
    registrar = integration.registrar_config
    if not isinstance(config, dict):
        raise IntegrationInstallError(f"Integration '{key}' requires a config mapping")
    _validate_registrar_config(key, registrar)
    if config.get("name") != descriptor.name:
        raise IntegrationInstallError(f"Integration '{key}' class/descriptor name mismatch")
    if getattr(integration, "version", descriptor.version) != descriptor.version:
        raise IntegrationInstallError(f"Integration '{key}' class/descriptor version mismatch")
    for field in ("folder", "commands_subdir", "install_url"):
        if not isinstance(config.get(field), str) or not config[field].strip():
            raise IntegrationInstallError(f"Integration '{key}' config.{field} must be a non-empty string")
    if not isinstance(config.get("requires_cli"), bool):
        raise IntegrationInstallError(f"Integration '{key}' config.requires_cli must be a boolean")
    folder = config["folder"].rstrip("/")
    destination = f"{folder}/{config['commands_subdir']}"
    _validate_output_paths(integration, project_root)
    if registrar["dir"] != destination:
        raise IntegrationInstallError(f"Integration '{key}' registration directory does not match config")
    if not isinstance(integration.multi_install_safe, bool):
        raise IntegrationInstallError(f"Integration '{key}' multi_install_safe must be a boolean")
    if not isinstance(integration.invoke_separator, str) or not integration.invoke_separator:
        raise IntegrationInstallError(f"Integration '{key}' invoke_separator must be a non-empty string")
    if not isinstance(integration.dev_no_symlink, bool):
        raise IntegrationInstallError(f"Integration '{key}' dev_no_symlink must be a boolean")
    if integration.multi_install_safe:
        roots = _output_roots(integration)
        for other in INTEGRATION_REGISTRY.values():
            if other.key != key and any(
                _paths_overlap(path, other_folder)
                for path in roots for other_folder in _output_roots(other)
            ):
                raise IntegrationInstallError(f"Integration '{key}' multi-install root overlaps '{other.key}'")
    signature = inspect.signature(integration.build_exec_args)
    execution_parameters = ("model", "output_json", "integration_args", "integration_options", "project_root")
    for parameter in execution_parameters:
        if parameter not in signature.parameters and not any(
            item.kind == inspect.Parameter.VAR_KEYWORD for item in signature.parameters.values()
        ):
            raise IntegrationInstallError(f"Integration '{key}' build_exec_args must accept {parameter}")
    try:
        signature.bind("Sample prompt")
        signature.bind("Sample prompt", **dict.fromkeys(execution_parameters))
    except TypeError as exc:
        raise IntegrationInstallError(
            f"Integration '{key}' build_exec_args must accept the host execution signature: {exc}"
        ) from exc


def _import_package(
    package: Path, descriptor: IntegrationDescriptor, hashes: dict[str, str], project_root: Path,
) -> IntegrationBase:
    key = descriptor.id
    if key in BUILTIN_INTEGRATION_KEYS or key in INTEGRATION_REGISTRY:
        raise IntegrationInstallError(f"Integration '{key}' is already registered or built-in")
    identity = hashlib.sha256(str(package.resolve()).encode()).hexdigest()[:16]
    module_name = f"{_MODULE_PREFIX}{key.replace('-', '_')}_{identity}_{next(_module_sequence)}"
    loader = _VerifiedSourceLoader(module_name, package, "__init__.py", hashes["__init__.py"])
    spec = importlib.util.spec_from_file_location(
        module_name, loader.path, loader=loader, submodule_search_locations=[str(package)]
    )
    if spec is None or spec.loader is None:
        raise IntegrationInstallError(f"Cannot load integration '{key}'")
    before = dict(INTEGRATION_REGISTRY)
    module = importlib.util.module_from_spec(spec)
    _source_packages[module_name] = (package, hashes)
    if _source_finder not in sys.meta_path:
        sys.meta_path.insert(0, _source_finder)
    sys.modules[module_name] = module
    try:
        spec.loader.exec_module(module)
        if INTEGRATION_REGISTRY != before:
            raise IntegrationInstallError("External integrations must not register through import side effects")
        classes = {
            value for value in vars(module).values()
            if isinstance(value, type) and issubclass(value, IntegrationBase)
            and not inspect.isabstract(value)
            and (value.__module__ == module_name or value.__module__.startswith(module_name + "."))
        }
        if len(classes) != 1:
            raise IntegrationInstallError(f"Integration '{key}' must export exactly one IntegrationBase subclass")
        cls = classes.pop()
        if cls.key != key:
            raise IntegrationInstallError(f"Integration '{key}' class key mismatch: {cls.key!r}")
        integration = cls()
        _validate_implementation(integration, descriptor, project_root)
        return integration
    except BaseException as exc:
        INTEGRATION_REGISTRY.clear()
        INTEGRATION_REGISTRY.update(before)
        for name in tuple(sys.modules):
            if name == module_name or name.startswith(module_name + "."):
                del sys.modules[name]
        _source_packages.pop(module_name, None)
        if isinstance(exc, (KeyboardInterrupt, GeneratorExit)):
            raise
        raise IntegrationInstallError(f"Failed to load integration '{key}': {exc}") from exc


@registry_synchronized
def load_installed_integrations(project_root: Path) -> list[str]:
    global _loaded_identity
    if _loading.get():
        return []
    root = Path(project_root).resolve()
    if _pending_root is not None:
        if root != _pending_root:
            raise IntegrationInstallError("Cannot change projects during integration installation")
        return [
            key for key, integration in INTEGRATION_REGISTRY.items()
            if type(integration).__module__.startswith(_MODULE_PREFIX)
        ]
    loading_token = _loading.set(True)
    try:
        records = read_records(root)
        recovery = recovery_exclusion.get()
        excluded = recovery[1] if recovery is not None and recovery[0] == root else None
        selected = {key: info for key, info in records.items() if key != excluded}
        base = safe_project_path(root, _PACKAGES)
        if base.is_dir():
            for child in base.iterdir():
                if child.name.startswith(".install-"):
                    continue
                if child.name not in records:
                    raise IntegrationInstallError(f"Unregistered integration package: {child.name}")
        identity: list[Any] = [str(root), excluded]
        descriptors = {}
        grants = _read_trust(_trust_store(root)) if selected else set()
        for key, info in sorted(selected.items()):
            package = safe_project_path(root, f"{_PACKAGES}/{key}")
            hashes = package_hashes(package)
            if hashes != info["files"]:
                raise IntegrationInstallError(f"Integration '{key}' installed package has been modified")
            if _trust_identity(root, key, hashes) not in grants:
                raise IntegrationInstallError(
                    f"Integration '{key}' has no local trust decision for this project and package. "
                    f"Review its source and run integration upgrade {key} --force --trust-integration "
                    "from an install-enabled catalog to authorize it."
                )
            descriptors[key] = _descriptor(package, key, info)
            identity.append((key, tuple(sorted(hashes.items()))))
        if tuple(identity) == _loaded_identity and all(
            key in INTEGRATION_REGISTRY for key in selected
        ):
            for key in selected:
                _validate_output_paths(INTEGRATION_REGISTRY[key], root)
            return list(selected)
        unload_installed_integrations()
        for key in sorted(selected):
            INTEGRATION_REGISTRY[key] = _import_package(
                safe_project_path(root, f"{_PACKAGES}/{key}"), descriptors[key], records[key]["files"], root
            )
            safe_project_path(root, INTEGRATION_REGISTRY[key].config["folder"].rstrip("/"))
        _loaded_identity = tuple(identity)
        _refresh_configs()
        if excluded is not None and excluded in records:
            binding = recovery_metadata(root, excluded, records[excluded])
            config = binding["registrar_config"] if binding is not None else None
            if config is not None:
                _validate_registrar_config(excluded, config)
                directory = config.get("dir")
                if not isinstance(directory, str):
                    raise IntegrationInstallError("Invalid persisted adapter registration directory")
                safe_project_path(root, directory)
                if Path(directory).parts[0].casefold() in {".git", ".specify"}:
                    raise IntegrationInstallError("Reserved persisted adapter registration directory")
                agents = sys.modules.get("specify_cli.agents")
                if agents is not None:
                    for registrar in (agents.CommandRegistrar, *agents.CommandRegistrar.__subclasses__()):
                        registrar.AGENT_CONFIGS[excluded] = dict(config)
        return list(selected)
    except BaseException:
        unload_installed_integrations()
        raise
    finally:
        _loading.reset(loading_token)


@contextmanager
def catalog_package(root: Path, key: str, *, trusted: bool = False):
    """Download and validate without executing code before explicit consent."""
    validate_key(key)
    if key in BUILTIN_INTEGRATION_KEYS:
        raise IntegrationInstallError(f"Cannot replace built-in integration '{key}'")
    catalog = IntegrationCatalog(root)
    with tempfile.TemporaryDirectory(prefix="speckit-integration-catalog-") as cache:
        catalog.cache_dir = Path(cache)
        info = catalog.get_integration_info(key)
    if info is None:
        raise IntegrationInstallError(f"Unknown integration '{key}' (not found in catalog)")
    if info.get("_install_allowed") is not True:
        raise IntegrationInstallError(f"Integration '{key}' is from a discovery-only catalog")
    url = info.get("download_url")
    if not isinstance(url, str) or not is_https_or_localhost_http(url):
        raise IntegrationInstallError("Integration download_url must use HTTPS or loopback HTTP")
    digest = info.get("sha256")
    if digest is not None and (not isinstance(digest, str) or not re.fullmatch(r"[a-fA-F0-9]{64}", digest)):
        raise IntegrationInstallError("Integration sha256 must be a 64-character hex digest")
    for field in ("name", "version", "description"):
        if not isinstance(info.get(field), str) or not info[field].strip():
            raise IntegrationInstallError(f"Integration catalog entry requires {field}")
    optional_error = _optional_metadata_error(info)
    if optional_error:
        raise IntegrationInstallError(f"Integration '{key}' catalog {optional_error}")
    try:
        Version(info["version"])
    except ValueError as exc:
        raise IntegrationInstallError(f"Invalid catalog integration version: {exc}") from exc
    if not trusted:
        import typer

        from .._console import console

        console.print(
            "External integration packages execute Python with your user permissions. "
            "Review the package and source before trusting it."
        )
        try:
            consent = typer.confirm(f"Trust integration '{key}' from {url}?", default=False)
        except (typer.Abort, EOFError) as exc:
            raise IntegrationInstallError("Installation requires consent or --trust-integration") from exc
        if not consent:
            raise IntegrationInstallError("Integration installation cancelled; source not trusted")
    from ..authentication.github_http import resolve_github_release_asset_api_url
    from ..authentication.http import github_provider_hosts, open_url

    def reject_insecure_download_redirect(old_url: str, new_url: str) -> None:
        if not is_safe_download_redirect(old_url, new_url):
            raise IntegrationInstallError("Integration download has an unsafe redirect")

    resolved_url = resolve_github_release_asset_api_url(
        url, open_url, timeout=30, github_hosts=github_provider_hosts(),
        redirect_validator=reject_insecure_download_redirect,
    )
    with tempfile.TemporaryDirectory(prefix="speckit-integration-") as temporary:
        directory = Path(temporary)
        with open_url(
            resolved_url or url, timeout=30,
            extra_headers={"Accept": "application/octet-stream"} if resolved_url else None,
            redirect_validator=reject_insecure_download_redirect,
        ) as response:
            final_url = response.geturl()
            if not is_https_or_localhost_http(final_url):
                raise IntegrationInstallError("Integration download redirected to an insecure URL")
            requested_format = archive_format_from_name(url)
            final_format = archive_format_from_name(final_url)
            if requested_format and final_format and requested_format != final_format:
                raise IntegrationInstallError("Integration archive URL format mismatch")
            content_type = response.headers.get("Content-Type")
            content = read_response_limited(response, error_type=IntegrationInstallError, label="integration archive")
        if digest and hashlib.sha256(content).hexdigest() != digest.lower():
            raise IntegrationInstallError("Integration archive SHA-256 mismatch")
        archive = directory / "download.archive"
        archive.write_bytes(content)
        extracted = directory / "extracted"
        safe_extract_archive(
            archive, extracted, source_name=url if requested_format else final_url,
            content_type=content_type, error_type=IntegrationInstallError,
        )
        package = extracted
        if not (package / "integration.yml").is_file():
            children = list(extracted.iterdir())
            if len(children) == 1 and children[0].is_dir():
                package = children[0]
        hashes = package_hashes(package)
        descriptor = _descriptor(package, key, info)
        for tool in descriptor.tools:
            if tool.get("required", True) and shutil.which(tool["name"]) is None:
                raise IntegrationInstallError(f"Integration '{key}' requires missing tool '{tool['name']}'")
        yield package, {
            **descriptor.data["integration"],
            "requires": descriptor.data["requires"],
            "catalog": info["_catalog_name"],
            "download_url": url,
            "sha256": digest,
            "files": hashes,
        }


def persist_package(root: Path, key: str, package: Path, record: dict[str, Any]) -> None:
    """Stage on the destination filesystem; caller owns lifecycle rollback."""
    base = safe_project_path(root, _PACKAGES)
    base.mkdir(parents=True, exist_ok=True)
    destination = safe_project_path(root, f"{_PACKAGES}/{key}", allow_leaf_symlink=True)
    with tempfile.TemporaryDirectory(dir=base, prefix=".install-") as temporary:
        staged = Path(temporary) / key
        shutil.copytree(package, staged, ignore=shutil.ignore_patterns("__pycache__"))
        if package_hashes(staged) != record["files"]:
            raise IntegrationInstallError("Integration package changed while staging")
        before_file_change(destination, removal=True)
        if destination.is_symlink() or destination.is_file():
            destination.unlink()
        elif destination.exists():
            shutil.rmtree(destination)
        os.replace(staged, destination)
        after_file_change(destination)
        records = read_records(root)
        records[key] = record
        write_records(root, records)
        _grant_trust(root, key, record)
    load_installed_integrations(root)
    _grant_trust(root, key, record, record_ownership=True)


def remove_package(root: Path, key: str) -> None:
    records = read_records(root)
    if key not in records:
        return
    directory = safe_project_path(root, f"{_PACKAGES}/{key}", allow_leaf_symlink=True)
    before_file_change(directory, removal=True)
    try:
        if directory.is_symlink() or directory.is_file():
            directory.unlink()
        else:
            shutil.rmtree(directory)
    except FileNotFoundError:
        if directory.exists():
            raise
    after_file_change(directory)
    del records[key]
    write_records(root, records)
    load_installed_integrations(root)


@contextmanager
def prepared_adapter(root: Path, key: str, package: Path, record: dict[str, Any]):
    """Expose a trusted candidate only for its project's lifecycle transaction."""
    global _pending_root, _loaded_identity
    _read_trust_state(_trust_store(root))
    _loaded_identity = None
    INTEGRATION_REGISTRY.pop(key, None)
    descriptor = _descriptor(package, key, record)
    integration = _import_package(package, descriptor, record["files"], root)
    safe_project_path(root, integration.config["folder"].rstrip("/"))
    INTEGRATION_REGISTRY[key] = integration
    record["registrar_config"] = resolve_registrar_config(integration)
    record["registrar_config"].setdefault("dev_no_symlink", False)
    _pending_root = root.resolve()
    try:
        _refresh_configs()
        yield integration
    finally:
        if _pending_root is not None:
            _pending_root = None
            unload_installed_integrations()


===== ARQUIVO: src/specify_cli/integrations/manifest.py =====
"""Hash-tracked installation manifest for integrations.

Each installed integration records the files it created together with
their SHA-256 hashes.  On uninstall only files whose hash still matches
the recorded value are removed — modified files are left in place and
reported to the caller.
"""

from __future__ import annotations

import hashlib
import json
import os
import tempfile
from collections.abc import Iterable
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from ._file_changes import after_file_change, atomic_write_bytes, before_file_change

OWNERSHIP_MODES = frozenset({"whole", "partial", "shared"})


def _validate_ownership_mode(mode: str) -> None:
    if not isinstance(mode, str) or mode not in OWNERSHIP_MODES:
        raise ValueError(f"Invalid manifest ownership mode: {mode!r}")


def _sha256(path: Path) -> str:
    """Return the hex SHA-256 digest of *path*."""
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(8192), b""):
            h.update(chunk)
    return h.hexdigest()


def _validate_rel_path(rel: Path, root: Path) -> Path:
    """Resolve *rel* against *root* and verify it stays within *root*.

    Raises ``ValueError`` if *rel* is absolute, contains ``..`` segments
    that escape *root*, or otherwise resolves outside the project root.
    """
    if rel.is_absolute():
        raise ValueError(
            f"Absolute paths are not allowed in manifests: {rel}"
        )
    resolved = (root / rel).resolve()
    root_resolved = root.resolve()
    try:
        resolved.relative_to(root_resolved)
    except ValueError:
        raise ValueError(
            f"Path {rel} resolves to {resolved} which is outside "
            f"the project root {root_resolved}"
        ) from None
    return resolved


def _validate_record_path(rel: Path, root: Path) -> Path:
    """Reject noncanonical and symlinked lexical paths before resolution."""
    if rel.is_absolute() or ".." in rel.parts:
        _validate_rel_path(rel, root)
        raise ValueError(
            f"Manifest paths must be canonical; '..' segments are not "
            f"allowed (got {rel})"
        )
    current = root
    for part in rel.parts:
        current = current / part
        if current.is_symlink():
            raise ValueError(
                f"Refusing to record symlinked manifest path: {rel} "
                f"(symlinked at {current.relative_to(root).as_posix()})"
            )
    return _validate_rel_path(rel, root)


def _manifest_path_label(root: Path, path: Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()

def _ensure_safe_manifest_removal(root: Path, path: Path) -> None:
    """Check lexical containment and ancestors without following a leaf link."""
    try:
        relative = path.relative_to(root)
    except ValueError:
        raise ValueError(f"Integration manifest removal escapes project root: {path}") from None
    if ".." in relative.parts:
        raise ValueError(f"Noncanonical integration manifest removal path: {relative}")
    current = root
    for part in relative.parts[:-1]:
        current /= part
        if current.is_symlink():
            raise ValueError(f"Refusing deletion through symlinked manifest directory: {current}")


def _ensure_safe_manifest_directory(root: Path, directory: Path) -> None:
    """Create a manifest directory without following symlinked parents."""
    root_resolved = root.resolve()
    try:
        rel = directory.relative_to(root)
    except ValueError:
        label = _manifest_path_label(root, directory)
        raise ValueError(f"Integration manifest directory escapes project root: {label}") from None

    current = root
    for part in rel.parts:
        current = current / part
        label = _manifest_path_label(root, current)
        if current.is_symlink():
            raise ValueError(f"Refusing to use symlinked integration manifest directory: {label}")
        if current.exists():
            if not current.is_dir():
                raise ValueError(f"Integration manifest directory path is not a directory: {label}")
            try:
                current.resolve().relative_to(root_resolved)
            except (OSError, ValueError):
                raise ValueError(f"Integration manifest directory escapes project root: {label}") from None
            continue
        current.mkdir()
        try:
            current.resolve().relative_to(root_resolved)
        except (OSError, ValueError):
            raise ValueError(f"Integration manifest directory escapes project root: {label}") from None


def _ensure_safe_manifest_destination(root: Path, path: Path) -> None:
    """Refuse manifest writes that would escape the project or follow symlinks."""
    root_resolved = root.resolve()
    _ensure_safe_manifest_directory(root, path.parent)
    label = _manifest_path_label(root, path)
    if path.is_symlink():
        raise ValueError(f"Refusing to overwrite symlinked integration manifest path: {label}")
    if path.exists():
        if not path.is_file():
            raise ValueError(f"Integration manifest path is not a file: {label}")
        try:
            path.resolve().relative_to(root_resolved)
        except (OSError, ValueError):
            raise ValueError(f"Integration manifest path escapes project root: {label}") from None


class IntegrationManifest:
    """Tracks files installed by a single integration.

    Parameters:
        key:          Integration identifier (e.g. ``"copilot"``).
        project_root: Absolute path to the project directory.
        version:      CLI version string recorded in the manifest.
        resolve_project_root: Resolve ``project_root`` before using it.
    """

    def __init__(
        self,
        key: str,
        project_root: Path,
        version: str = "",
        *,
        resolve_project_root: bool = True,
    ) -> None:
        self.key = key
        self.project_root = (
            project_root.resolve()
            if resolve_project_root
            else project_root.absolute()
        )
        self.version = version
        self._files: dict[str, str] = {}  # rel_path → sha256 hex
        self._ownership_modes: dict[str, str] = {}
        self._recovered_files: set[str] = set()
        self._installed_at: str = ""

    # -- Manifest file location -------------------------------------------

    @property
    def manifest_path(self) -> Path:
        """Path to the on-disk manifest JSON."""
        return self.project_root / ".specify" / "integrations" / f"{self.key}.manifest.json"

    # -- Recording files --------------------------------------------------

    def record_file(
        self,
        rel_path: str | Path,
        content: bytes | str,
        *,
        ownership: str = "whole",
        mode: int | None = None,
    ) -> Path:
        """Write *content* to *rel_path* (relative to project root) and record its hash.

        Creates parent directories as needed.  Returns the absolute path
        of the written file.  With ``mode`` the file is created with those
        permission bits (narrowed by the process umask) instead of the default
        project-file mode, and replaces any existing file atomically.
        If the path was previously marked as recovered via
        ``record_existing(recovered=True)``, the recovered marker is
        cleared because the bytes are now produced, not merely observed.

        Raises ``ValueError`` if *rel_path* is noncanonical, symlinked, or
        resolves outside the project root.
        """
        _validate_ownership_mode(ownership)
        rel = Path(rel_path)
        abs_path = _validate_record_path(rel, self.project_root)
        before_file_change(abs_path)
        abs_path.parent.mkdir(parents=True, exist_ok=True)
        _ensure_safe_manifest_destination(self.project_root, abs_path)

        if isinstance(content, str):
            content = content.encode("utf-8")
        if mode is None:
            abs_path.write_bytes(content)
        else:
            atomic_write_bytes(abs_path, content, mode)

        normalized = abs_path.relative_to(self.project_root).as_posix()
        self._files[normalized] = hashlib.sha256(content).hexdigest()
        self._ownership_modes[normalized] = ownership
        # ``record_file`` writes *produced* content, so any prior
        # recovered marker for this path is no longer accurate.
        self._recovered_files.discard(normalized)
        after_file_change(abs_path)
        return abs_path

    def record_existing(
        self, rel_path: str | Path, *, recovered: bool = False, ownership: str | None = None,
    ) -> None:
        """Record the hash of an already-existing regular file at *rel_path*.

        When ``recovered=True``, the path is also marked in the manifest's
        ``recovered_files`` list to signal that the file's on-disk hash was
        *observed* during install (because the file already existed and was not
        overwritten), not *produced* by the install. Future ``refresh_managed``
        runs should consult ``is_recovered`` before treating the recorded hash
        as a managed baseline.

        Raises:
            ValueError: if *rel_path* resolves outside the project root, is
                a symlink, or is not a regular file. A directory or other
                non-file path cannot be silently recorded — its hash would
                be meaningless and ``check_modified``/``uninstall`` would
                treat the entry as permanently broken.
            OSError: if the underlying filesystem call (``is_symlink``,
                ``is_file``, or the file-read used to compute the hash)
                fails — for example a ``PermissionError`` on the path.
                Callers should be prepared to handle ``OSError`` (and its
                subclasses such as ``PermissionError``) in addition to
                ``ValueError``.
        """
        if ownership is not None:
            _validate_ownership_mode(ownership)
        rel = Path(rel_path)
        abs_path = _validate_record_path(rel, self.project_root)
        if not abs_path.is_file():
            raise ValueError(
                f"Manifest path is not a regular file: {rel}"
            )
        normalized = abs_path.relative_to(self.project_root).as_posix()
        self._files[normalized] = _sha256(abs_path)
        if ownership is not None:
            self._ownership_modes[normalized] = ownership
        if recovered:
            self._recovered_files.add(normalized)
        else:
            # ``recovered=False`` means the caller is asserting this path is
            # managed-baseline now, not merely observed; drop any stale
            # recovered marker so future is_recovered() queries reflect the
            # transition. ``discard`` is a no-op when the key is absent.
            self._recovered_files.discard(normalized)
        if not recovered:
            after_file_change(abs_path)

    def remove(self, rel_path: str | Path) -> bool:
        """Drop *rel_path* from the tracked file set and any recovered marker.

        Operates purely on the manifest's recorded key; it does NOT touch the
        file on disk. Returns ``True`` if an entry was present and removed.
        Used to keep the manifest consistent after a caller deletes a stale
        managed file that the current install no longer ships.

        Input is normalized through the same lexical pipeline as
        ``record_existing`` / ``is_recovered``: absolute paths and paths
        containing ``..`` segments are rejected (return ``False``) — such paths
        can never be canonical manifest keys, so there is nothing to remove.
        """
        rel = Path(rel_path)
        if rel.is_absolute() or ".." in rel.parts:
            return False
        try:
            abs_path = _validate_rel_path(rel, self.project_root)
            normalized = abs_path.relative_to(self.project_root).as_posix()
        except ValueError:
            return False
        self._recovered_files.discard(normalized)
        self._ownership_modes.pop(normalized, None)
        return self._files.pop(normalized, None) is not None

    # -- Querying ---------------------------------------------------------

    @property
    def files(self) -> dict[str, str]:
        """Return a copy of the ``{rel_path: sha256}`` mapping."""
        return dict(self._files)

    @property
    def ownership_modes(self) -> dict[str, str]:
        return {path: self._ownership_modes.get(path, "whole") for path in self._files}

    def set_ownership(self, rel_path: str | Path, mode: str) -> None:
        _validate_ownership_mode(mode)
        relative = Path(rel_path).as_posix()
        if relative in self._files:
            self._ownership_modes[relative] = mode

    @property
    def recovered_files(self) -> set[str]:
        """Return a copy of the set of paths recorded with ``recovered=True``.

        These entries had their hashes observed (not produced) during install
        because the file already existed on disk and the install skipped it.
        Their on-disk bytes may be user customizations — callers that would
        overwrite based on hash equality (e.g. ``refresh_managed``) MUST check
        ``is_recovered`` first.
        """
        return set(self._recovered_files)

    def is_recovered(self, rel_path: str | Path) -> bool:
        """Return True if *rel_path* was recorded via ``record_existing(recovered=True)``.

        Input is normalized through the same pipeline as ``record_existing``:
        absolute paths, paths escaping the project root, AND paths containing
        ``'..'`` segments are rejected (returned as ``False``). This mirrors
        ``record_existing``'s canonicalization guard — such paths can never
        appear as stored keys, so the answer is always ``False``.
        """
        rel = Path(rel_path)
        if rel.is_absolute() or ".." in rel.parts:
            return False
        try:
            abs_path = _validate_rel_path(rel, self.project_root)
            normalized = abs_path.relative_to(self.project_root).as_posix()
        except ValueError:
            return False
        return normalized in self._recovered_files

    def check_modified(self) -> list[str]:
        """Return relative paths of tracked files whose content changed on disk."""
        modified: list[str] = []
        for rel, expected_hash in self._files.items():
            rel_path = Path(rel)
            # Skip paths that are absolute or attempt to escape the project root
            if rel_path.is_absolute() or ".." in rel_path.parts:
                continue
            abs_path = self.project_root / rel_path
            if not abs_path.exists() and not abs_path.is_symlink():
                continue
            # Treat symlinks and non-regular-files as modified
            if abs_path.is_symlink() or not abs_path.is_file():
                modified.append(rel)
                continue
            try:
                changed = _sha256(abs_path) != expected_hash
            except OSError:
                # Unreadable regular file (e.g. permission denied): treat as
                # modified, consistent with the symlink / non-regular-file
                # handling above, rather than letting the OSError escape.
                changed = True
            if changed:
                modified.append(rel)
        return modified

    # -- Uninstall --------------------------------------------------------

    def uninstall(
        self,
        project_root: Path | None = None,
        *,
        force: bool = False,
        remove_manifest: bool = True,
        stop_dirs: Iterable[Path] = (),
    ) -> tuple[list[Path], list[Path]]:
        """Remove tracked files whose hash still matches.

        Parameters:
            project_root:    Override for the project root.
            force:           If ``True``, remove files even if modified.
            remove_manifest: If ``True`` (default), also delete this
                integration's ``{key}.manifest.json``. Set ``False`` for
                *partial* cleanups (e.g. the upgrade stale-file pass, which
                builds a throwaway manifest over a subset of files) so the
                real, freshly-saved manifest for the same key is not destroyed.
            stop_dirs:       Directories at which empty-parent pruning stops
                (in addition to ``project_root``), so callers can keep
                configured root directories such as ``.claude/skills`` intact.

        Returns:
            ``(removed, skipped)`` — absolute paths.
        """
        root = (project_root or self.project_root).resolve()
        stop_set = {Path(d).resolve(strict=False) for d in stop_dirs}
        stop_set.add(root)
        removed: list[Path] = []
        skipped: list[Path] = []

        for rel, expected_hash in self._files.items():
            # Use non-resolved path for deletion so symlinks themselves
            # are removed, not their targets.
            path = root / rel
            try:
                _ensure_safe_manifest_removal(root, path)
            except (ValueError, OSError):
                skipped.append(path)
                continue
            if not path.exists() and not path.is_symlink():
                continue
            if self._ownership_modes.get(rel, "whole") != "whole":
                skipped.append(path)
                continue
            # Skip directories — manifest only tracks files
            if not path.is_file() and not path.is_symlink():
                skipped.append(path)
                continue
            # Never follow symlinks when comparing hashes. Only remove
            # symlinks when forced, to avoid acting on tampered entries.
            if path.is_symlink():
                if not force:
                    skipped.append(path)
                    continue
            else:
                if not force:
                    try:
                        matches = _sha256(path) == expected_hash
                    except OSError:
                        # Unreadable: can't verify it's ours, so preserve it
                        # (mirrors the path.unlink() OSError guard below).
                        skipped.append(path)
                        continue
                    if not matches:
                        skipped.append(path)
                        continue
            try:
                before_file_change(path, removal=True)
                _ensure_safe_manifest_removal(root, path)
                path.unlink()
            except (ValueError, OSError):
                skipped.append(path)
                continue
            removed.append(path)
            after_file_change(path)
            # Clean up empty parent directories up to project root or stop_dirs
            parent = path.parent
            while parent not in stop_set:
                try:
                    _ensure_safe_manifest_removal(root, parent)
                    parent.rmdir()  # only succeeds if empty
                except (ValueError, OSError):
                    break
                parent = parent.parent

        # Remove the manifest file itself
        manifest = root / ".specify" / "integrations" / f"{self.key}.manifest.json"
        if remove_manifest:
            manifest_present = False
            try:
                _ensure_safe_manifest_removal(root, manifest)
                manifest_present = manifest.exists() or manifest.is_symlink()
                if manifest_present:
                    before_file_change(manifest, removal=True)
                    _ensure_safe_manifest_removal(root, manifest)
                    manifest.unlink()
                    after_file_change(manifest)
            except (ValueError, OSError):
                # An undeletable manifest (read-only file, a directory left at
                # the path, a Windows lock) must not abort the uninstall after
                # the tracked files were already removed: the caller would lose
                # the (removed, skipped) result and never run its post-uninstall
                # bookkeeping. Report it like any other file we could not
                # remove, mirroring the path.unlink() guard above. The
                # empty-parent cleanup below is left unconditional: with the
                # manifest still on disk its parent is non-empty, so the first
                # rmdir() raises and breaks immediately.
                skipped.append(manifest)
            parent = manifest.parent
            while manifest_present and parent != root:
                try:
                    _ensure_safe_manifest_removal(root, parent)
                    parent.rmdir()
                except (ValueError, OSError):
                    break
                parent = parent.parent

        return removed, skipped

    # -- Persistence ------------------------------------------------------

    def save(self) -> Path:
        """Write the manifest to disk.  Returns the manifest path."""
        self._installed_at = self._installed_at or datetime.now(timezone.utc).isoformat()
        data: dict[str, Any] = {
            "integration": self.key,
            "version": self.version,
            "installed_at": self._installed_at,
            "files": self._files,
            **(
                {"ownership_modes": self._ownership_modes}
                if self._ownership_modes else {}
            ),
            **(
                {"recovered_files": sorted(self._recovered_files)}
                if self._recovered_files
                else {}
            ),
        }
        path = self.manifest_path
        content = json.dumps(data, indent=2) + "\n"
        before_file_change(path)
        _ensure_safe_manifest_destination(self.project_root, path)
        fd, temp_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
        temp_path = Path(temp_name)
        try:
            with os.fdopen(fd, "w", encoding="utf-8") as fh:
                fh.write(content)
            temp_path.chmod(0o644)
            _ensure_safe_manifest_destination(self.project_root, path)
            os.replace(temp_path, path)
            after_file_change(path)
        finally:
            temp_path.unlink(missing_ok=True)
        return path

    @classmethod
    def load(
        cls,
        key: str,
        project_root: Path,
        *,
        resolve_project_root: bool = True,
    ) -> IntegrationManifest:
        """Load an existing manifest from disk.

        Raises ``FileNotFoundError`` if the manifest does not exist.
        """
        inst = cls(key, project_root, resolve_project_root=resolve_project_root)
        path = inst.manifest_path
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except UnicodeDecodeError as exc:
            raise ValueError(
                f"Integration manifest at {path} is not valid UTF-8"
            ) from exc
        except json.JSONDecodeError as exc:
            raise ValueError(
                f"Integration manifest at {path} contains invalid JSON"
            ) from exc

        if not isinstance(data, dict):
            raise ValueError(
                f"Integration manifest at {path} must be a JSON object, "
                f"got {type(data).__name__}"
            )

        files = data.get("files", {})
        if not isinstance(files, dict) or not all(
            isinstance(k, str) and isinstance(v, str) for k, v in files.items()
        ):
            raise ValueError(
                f"Integration manifest 'files' at {path} must be a "
                "mapping of string paths to string hashes"
            )

        inst.version = data.get("version", "")
        inst._installed_at = data.get("installed_at", "")
        inst._files = files
        ownership = data.get("ownership_modes", {})
        if (
            not isinstance(ownership, dict)
            or not set(ownership) <= set(files)
            or any(not isinstance(mode, str) or mode not in OWNERSHIP_MODES for mode in ownership.values())
        ):
            raise ValueError(f"Invalid integration manifest ownership modes at {path}")
        inst._ownership_modes = dict(ownership)

        recovered = data.get("recovered_files", [])
        if not isinstance(recovered, list) or not all(
            isinstance(p, str) for p in recovered
        ):
            raise ValueError(
                f"Integration manifest 'recovered_files' at {path} must be a "
                "list of string paths"
            )
        inst._recovered_files = set(recovered)
        # Drop any recovered_files entries that don't correspond to tracked
        # files — defensive against externally-edited or partially-corrupted
        # manifests. Inconsistent state self-corrects on next save().
        inst._recovered_files &= set(inst._files.keys())

        stored_key = data.get("integration", "")
        if stored_key and stored_key != key:
            raise ValueError(
                f"Manifest at {path} belongs to integration {stored_key!r}, "
                f"not {key!r}"
            )

        return inst


===== ARQUIVO: src/specify_cli/integrations/catalog/__init__.py =====
"""Registration for the nested ``specify integration catalog`` command group.

Command handlers live in ``command_*.py`` modules. Catalog domain exports are
retained here for compatibility; their implementation belongs to the parent
``specify_cli.integrations`` package.
"""

from __future__ import annotations

import typer

from .. import (
    IntegrationCatalog,
    IntegrationCatalogEntry,
    IntegrationCatalogError,
    IntegrationDescriptor,
    IntegrationDescriptorError,
    IntegrationValidationError,
    _catalog_shape_error,
)

__all__ = [
    "IntegrationCatalog",
    "IntegrationCatalogEntry",
    "IntegrationCatalogError",
    "IntegrationDescriptor",
    "IntegrationDescriptorError",
    "IntegrationValidationError",
    "_catalog_shape_error",
    "catalog_app",
    "register",
]


catalog_app = typer.Typer(
    name="catalog",
    help="Manage integration catalog sources",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the catalog command group to the integration Typer app."""
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_add  # noqa: F401 — registers handler via decorator
    from . import command_remove  # noqa: F401 — registers handler via decorator

    app.add_typer(catalog_app, name="catalog")


===== ARQUIVO: src/specify_cli/integrations/catalog/command_add.py =====
"""The ``specify integration catalog add`` command."""
from __future__ import annotations

from typing import Optional

import typer
from rich.markup import escape as _rich_escape

from ..._console import console
from . import catalog_app


@catalog_app.command("add")
def integration_catalog_add(
    url: str = typer.Argument(
        ...,
        help="Catalog URL to add (HTTPS required, including localhost)",
    ),
    name: Optional[str] = typer.Option(None, "--name", help="Catalog name"),
):
    """Add an integration catalog source to the project config."""
    from .. import IntegrationCatalog, IntegrationCatalogError
    from ... import _require_specify_project

    project_root = _require_specify_project()
    catalog = IntegrationCatalog(project_root)

    # Normalize once here so the success message reflects what was actually
    # stored. ``IntegrationCatalog.add_catalog`` strips again defensively.
    normalized_url = url.strip()

    try:
        status = catalog.add_catalog(normalized_url, name)
    except IntegrationCatalogError as exc:
        # Covers both URL validation (base class) and config-file validation
        # (IntegrationValidationError subclass).
        console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1)

    safe_url = _rich_escape(normalized_url)
    if status == "unchanged":
        console.print(
            f"[green]✓[/green] Catalog source already configured: {safe_url}"
        )
    else:
        console.print(f"[green]✓[/green] Catalog source added: {safe_url}")


===== ARQUIVO: src/specify_cli/integrations/catalog/command_list.py =====
"""The ``specify integration catalog list`` command."""
from __future__ import annotations

import os

import typer
from rich.markup import escape as _rich_escape

from ..._console import console
from . import catalog_app


@catalog_app.command("list")
def integration_catalog_list():
    """List configured integration catalog sources."""
    from .. import IntegrationCatalog, IntegrationCatalogError
    from ... import _require_specify_project

    project_root = _require_specify_project()
    catalog = IntegrationCatalog(project_root)
    env_override = os.environ.get("SPECKIT_INTEGRATION_CATALOG_URL", "").strip()

    try:
        if env_override:
            project_configs = None
            configs = catalog.get_catalog_configs()
        else:
            project_configs = catalog.get_project_catalog_configs()
            configs = project_configs if project_configs is not None else catalog.get_catalog_configs()
    except IntegrationCatalogError as exc:
        console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1)

    console.print("\n[bold cyan]Integration Catalog Sources:[/bold cyan]\n")
    if env_override:
        console.print(
            "  SPECKIT_INTEGRATION_CATALOG_URL is set; it supersedes configured catalog files."
        )
        console.print(
            "  Project/user catalog sources are not active while the env override is set.\n"
        )
        console.print("[bold]Active catalog source from environment (non-removable here):[/bold]\n")
    elif project_configs is None:
        console.print("  No project-level catalog sources configured.\n")
        console.print("[bold]Active catalog sources (non-removable here):[/bold]\n")
    else:
        console.print("[bold]Project catalog sources (removable):[/bold]\n")

    for i, cfg in enumerate(configs):
        install_status = (
            "[green]install allowed[/green]"
            if cfg.get("install_allowed")
            else "[yellow]discovery only[/yellow]"
        )
        raw_name = cfg.get("name")
        display_name = str(raw_name).strip() if raw_name is not None else ""
        if not display_name:
            display_name = f"catalog-{i + 1}"
        safe_name = _rich_escape(display_name)
        if env_override or project_configs is None:
            console.print(f"  - [bold]{safe_name}[/bold] — {install_status}")
        else:
            console.print(f"  [{i}] [bold]{safe_name}[/bold] — {install_status}")
        console.print(f"      {_rich_escape(str(cfg.get('url', '')))}")
        if cfg.get("description"):
            console.print(f"      [dim]{_rich_escape(str(cfg['description']))}[/dim]")
        console.print()


===== ARQUIVO: src/specify_cli/integrations/catalog/command_remove.py =====
"""The ``specify integration catalog remove`` command."""
from __future__ import annotations


import typer
from rich.markup import escape as _rich_escape

from ..._console import console
from . import catalog_app


@catalog_app.command("remove")
def integration_catalog_remove(
    index: int = typer.Argument(..., help="Catalog index to remove (from 'catalog list')"),
):
    """Remove an integration catalog source by 0-based index."""
    from .. import IntegrationCatalog, IntegrationCatalogError
    from ... import _require_specify_project

    project_root = _require_specify_project()
    catalog = IntegrationCatalog(project_root)

    try:
        removed_name = catalog.remove_catalog(index)
    except IntegrationCatalogError as exc:
        console.print(f"[red]Error:[/red] {exc}")
        raise typer.Exit(1)

    safe_name = _rich_escape(removed_name)
    console.print(f"[green]✓[/green] Catalog source '{safe_name}' removed")

