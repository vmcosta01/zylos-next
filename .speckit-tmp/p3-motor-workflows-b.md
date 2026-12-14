# PACOTE: Motor de workflows (parte B: steps, expressions, overlay, function)
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/workflows/catalog/__init__.py
src/specify_cli/workflows/catalog/_domain.py
src/specify_cli/workflows/catalog/_versions.py
src/specify_cli/workflows/catalog/command_add.py
src/specify_cli/workflows/catalog/command_list.py
src/specify_cli/workflows/catalog/command_remove.py
src/specify_cli/workflows/expressions/__init__.py
src/specify_cli/workflows/expressions/api.py
src/specify_cli/workflows/expressions/diagnostics.py
src/specify_cli/workflows/expressions/engine.py
src/specify_cli/workflows/expressions/filters.py
src/specify_cli/workflows/expressions/namespace.py
src/specify_cli/workflows/expressions/operators.py
src/specify_cli/workflows/expressions/template.py
src/specify_cli/workflows/function/__init__.py
src/specify_cli/workflows/function/_domain.py
src/specify_cli/workflows/function/command_add.py
src/specify_cli/workflows/function/command_list.py
src/specify_cli/workflows/function/command_remove.py
src/specify_cli/workflows/function/installer.py
src/specify_cli/workflows/function/loader.py
src/specify_cli/workflows/overlay/__init__.py
src/specify_cli/workflows/overlay/command_add.py
src/specify_cli/workflows/overlay/command_disable.py
src/specify_cli/workflows/overlay/command_enable.py
src/specify_cli/workflows/overlay/command_list.py
src/specify_cli/workflows/overlay/command_remove.py
src/specify_cli/workflows/overlay/command_set_priority.py
src/specify_cli/workflows/overlay/composer.py
src/specify_cli/workflows/overlay/layer_sources.py
src/specify_cli/workflows/overlay/merge.py
src/specify_cli/workflows/overlay/operations.py
src/specify_cli/workflows/overlay/resolver.py
src/specify_cli/workflows/overlay/schema.py
src/specify_cli/workflows/step/__init__.py
src/specify_cli/workflows/step/_capture.py
src/specify_cli/workflows/step/_dispatch_settings.py
src/specify_cli/workflows/step/_helpers.py
src/specify_cli/workflows/step/catalog/__init__.py
src/specify_cli/workflows/step/catalog/_domain.py
src/specify_cli/workflows/step/catalog/_versions.py
src/specify_cli/workflows/step/catalog/command_add.py
src/specify_cli/workflows/step/catalog/command_list.py
src/specify_cli/workflows/step/catalog/command_remove.py
src/specify_cli/workflows/step/command/__init__.py
src/specify_cli/workflows/step/command_add.py
src/specify_cli/workflows/step/command_info.py
src/specify_cli/workflows/step/command_list.py
src/specify_cli/workflows/step/command_remove.py
src/specify_cli/workflows/step/command_search.py
src/specify_cli/workflows/step/do_while/__init__.py
src/specify_cli/workflows/step/fan_in/__init__.py
src/specify_cli/workflows/step/fan_out/__init__.py
src/specify_cli/workflows/step/gate/__init__.py
src/specify_cli/workflows/step/github/__init__.py
src/specify_cli/workflows/step/if_then/__init__.py
src/specify_cli/workflows/step/init/__init__.py
src/specify_cli/workflows/step/installer.py
src/specify_cli/workflows/step/prompt/__init__.py
src/specify_cli/workflows/step/shell/__init__.py
src/specify_cli/workflows/step/slot/__init__.py
src/specify_cli/workflows/step/switch/__init__.py
src/specify_cli/workflows/step/while_loop/__init__.py
src/specify_cli/workflows/step/workflow/__init__.py

===== ARQUIVO: src/specify_cli/workflows/catalog/__init__.py =====
"""Workflow catalog domain API and nested CLI registration."""

from __future__ import annotations

from importlib import import_module
from typing import Any

import typer

from ..._download_security import MAX_JSON_CATALOG_BYTES as MAX_JSON_CATALOG_BYTES

catalog_app = typer.Typer(
    name="catalog",
    help="Manage workflow catalogs",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the workflow catalog group to the workflow app."""
    from . import command_list  # noqa: F401 -- registers handler
    from . import command_add  # noqa: F401 -- registers handler
    from . import command_remove  # noqa: F401 -- registers handler

    app.add_typer(catalog_app, name="catalog")


_DOMAIN_EXPORTS = {
    "WorkflowCatalog",
    "WorkflowCatalogEntry",
    "WorkflowCatalogError",
    "WorkflowRegistry",
    "WorkflowValidationError",
}
_STEP_COMPATIBILITY_EXPORTS = {
    "StepCatalog",
    "StepCatalogEntry",
    "StepCatalogError",
    "StepRegistry",
    "StepValidationError",
}
_COMPATIBILITY_EXPORTS = {"json", "os", "tempfile"}


def __getattr__(name: str) -> Any:
    """Load catalog domain symbols only when a consumer requests them."""
    if name in _STEP_COMPATIBILITY_EXPORTS:
        step_catalog = import_module("..step.catalog", __name__)
        value = getattr(step_catalog, name)
        globals()[name] = value
        return value
    if name not in _DOMAIN_EXPORTS | _COMPATIBILITY_EXPORTS:
        raise AttributeError(name)
    domain = import_module(f"{__name__}._domain")
    value = getattr(domain, name)
    globals()[name] = value
    return value


__all__ = sorted(_DOMAIN_EXPORTS | _STEP_COMPATIBILITY_EXPORTS)


===== ARQUIVO: src/specify_cli/workflows/catalog/_domain.py =====
"""Workflow catalog discovery, installation, and registry domain API.

Mirrors the existing extension/preset catalog pattern with:
- Multi-catalog stack (env var → project → user → built-in)
- SHA256-hashed per-URL caching with 1-hour TTL
- Workflow registry for installed workflow tracking
- Search across all configured catalog sources
"""

from __future__ import annotations

import hashlib
import json
import logging
import os
import stat
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import yaml

from ..._download_security import (
    MAX_JSON_CATALOG_BYTES as MAX_JSON_CATALOG_BYTES,
    read_response_limited,
)
from ...file_helper import FileHelper, FileHelperError
from .._catalog_cache import read_cache_json, write_cache_json

logger = logging.getLogger(__name__)


def _max_json_catalog_bytes() -> int:
    """Read the compatibility-exposed size limit at call time."""
    from . import MAX_JSON_CATALOG_BYTES as configured_limit

    return configured_limit


# ---------------------------------------------------------------------------
# Errors
# ---------------------------------------------------------------------------


class WorkflowCatalogError(Exception):
    """Base error for workflow catalog operations."""


class WorkflowValidationError(WorkflowCatalogError):
    """Validation error for catalog config or workflow data."""


# ---------------------------------------------------------------------------
# CatalogEntry
# ---------------------------------------------------------------------------


@dataclass
class WorkflowCatalogEntry:
    """Represents a single catalog source in the catalog stack."""

    url: str
    name: str
    priority: int
    install_allowed: bool
    description: str = ""


# ---------------------------------------------------------------------------
# WorkflowRegistry
# ---------------------------------------------------------------------------


class WorkflowRegistry:
    """Manages the registry of installed workflows.

    Tracks installed workflows and their metadata in
    ``.specify/workflows/workflow-registry.json``.
    """

    REGISTRY_FILE = "workflow-registry.json"
    SCHEMA_VERSION = "1.0"

    def __init__(
        self, project_root: Path, *, read_files: FileHelper | None = None
    ) -> None:
        self.project_root = project_root
        self.workflows_dir = project_root / ".specify" / "workflows"
        self.registry_path = self.workflows_dir / self.REGISTRY_FILE
        # Optional read-policy handoff for workflow.list. Existing callers and
        # all mutation paths retain their established behavior.
        self._read_files = read_files
        self.data = self._load()

    def _has_symlinked_parent(self) -> bool:
        """Return True if any directory under .specify/workflows is a symlink."""
        current = self.project_root
        for part in (".specify", "workflows"):
            current = current / part
            if current.is_symlink():
                return True
        return False

    def _load(self) -> dict[str, Any]:
        """Load registry from disk or create default."""
        default_registry: dict[str, Any] = {
            "schema_version": self.SCHEMA_VERSION,
            "workflows": {},
        }
        # Defense-in-depth: refuse to read through symlinked parents or a
        # symlinked registry file. Unlike StepRegistry (read-only best-effort
        # elsewhere), a fabricated empty registry here is not safe: read-only
        # callers (notably the bundler's remove path) query is_installed()
        # before ever writing, and would otherwise conclude an installed
        # workflow is absent, skip removing it, then delete the bundle
        # record -- leaving the workflow untracked but still on disk. Fail
        # closed here just like the unreadable-file case below.
        if self._has_symlinked_parent() or self.registry_path.is_symlink():
            raise OSError(
                f"Refusing to read workflow registry at {self.registry_path}: "
                "a parent directory or the registry file itself is a symlink"
            )
        if self._read_files is not None or self.registry_path.exists():
            try:
                if self._read_files is None:
                    with open(self.registry_path, encoding="utf-8") as f:
                        data = json.load(f)
                else:
                    try:
                        text = self._read_files.read_text(self.registry_path)
                    except FileNotFoundError:
                        return default_registry
                    # Match the legacy text stream's universal-newline handling,
                    # including JSON error offsets for malformed CRLF files.
                    text = text.replace("\r\n", "\n").replace("\r", "\n")
                    data = json.loads(text)
            except (OSError, FileHelperError) as exc:
                # Do not fabricate an empty registry on access/policy failures.
                raise OSError(
                    f"Failed to read workflow registry at {self.registry_path}: {exc}"
                ) from exc
            except (
                json.JSONDecodeError,
                ValueError,
                UnicodeError,
            ) as exc:
                raise OSError(
                    f"Workflow registry at {self.registry_path} is corrupted: "
                    f"{exc}"
                ) from exc
            # Validate shape: must be a dict with a dict "workflows" field.
            if not isinstance(data, dict):
                raise OSError(
                    f"Workflow registry at {self.registry_path} is corrupted: "
                    "top-level value must be an object"
                )
            if not isinstance(data.get("workflows"), dict):
                raise OSError(
                    f"Workflow registry at {self.registry_path} is corrupted: "
                    "'workflows' must be an object"
                )
            return data
        return default_registry

    def save(self) -> None:
        """Persist registry to disk atomically."""
        from ...integrations._file_changes import after_file_change, before_file_change

        before_file_change(self.registry_path)
        # Refuse to write through symlinked parents (mirrors StepRegistry.save
        # and the CLI-level _reject_unsafe_dir guard).
        if self._has_symlinked_parent() or self.registry_path.is_symlink():
            raise OSError(
                "Refusing to write workflow registry through a symlinked path."
            )
        self.workflows_dir.mkdir(parents=True, exist_ok=True)
        # Unique, exclusive temp then replace: a failed dump cannot truncate
        # the registry, a pre-created symlink cannot redirect the write, and
        # concurrent CLI processes cannot collide on the same temp path.
        fd, tmp = tempfile.mkstemp(
            dir=str(self.registry_path.parent),
            prefix=f".{self.registry_path.name}.",
            suffix=".tmp",
        )
        try:
            # Write through a duplicate so the exclusive mkstemp descriptor
            # stays open for fd-based metadata updates and inode verification.
            with os.fdopen(os.dup(fd), "w", encoding="utf-8") as f:
                json.dump(self.data, f, indent=2)
            # mkstemp creates the temp file at 0600. A pre-existing registry
            # may be shared more permissively (e.g. 0640/0644); preserve its
            # mode across the replace so a save doesn't silently lock other
            # project users out. A brand-new registry has no prior mode to
            # preserve, so mkstemp's secure 0600 default stands. Mirrors
            # _utils.py's atomic_write_json (best-effort; data safety over
            # metadata preservation).
            try:
                if self.registry_path.exists():
                    existing_stat = self.registry_path.stat(
                        follow_symlinks=False
                    )
                    if stat.S_ISREG(existing_stat.st_mode) and hasattr(
                        os, "fchmod"
                    ):
                        os.fchmod(fd, stat.S_IMODE(existing_stat.st_mode))
                    if stat.S_ISREG(existing_stat.st_mode) and hasattr(
                        os, "fchown"
                    ):
                        try:
                            os.fchown(
                                fd, existing_stat.st_uid, existing_stat.st_gid
                            )
                        except PermissionError:
                            pass
            except OSError:
                pass
            staged_stat = os.stat(tmp, follow_symlinks=False)
            open_stat = os.fstat(fd)
            if (
                not stat.S_ISREG(staged_stat.st_mode)
                or staged_stat.st_dev != open_stat.st_dev
                or staged_stat.st_ino != open_stat.st_ino
            ):
                raise OSError(
                    "Refusing to replace workflow registry: "
                    "staged file changed before commit"
                )
            os.close(fd)
            fd = -1
            os.replace(tmp, self.registry_path)
            after_file_change(self.registry_path)
        except BaseException:
            if fd >= 0:
                try:
                    os.close(fd)
                except OSError:
                    pass
            try:
                os.unlink(tmp)
            except OSError:
                pass
            raise

    def add(self, workflow_id: str, metadata: dict[str, Any]) -> None:
        """Add or update an installed workflow entry."""
        from datetime import datetime, timezone

        raw_existing = self.data["workflows"].get(workflow_id)
        had_entry = workflow_id in self.data["workflows"]
        # Corrupted-but-parseable registries may hold non-dict entries.
        existing = raw_existing if isinstance(raw_existing, dict) else {}
        metadata["installed_at"] = existing.get(
            "installed_at", datetime.now(timezone.utc).isoformat()
        )
        metadata["updated_at"] = datetime.now(timezone.utc).isoformat()
        self.data["workflows"][workflow_id] = metadata
        try:
            self.save()
        except (OSError, TypeError, ValueError):
            # Roll back the in-memory mutation so a later successful save
            # cannot persist metadata for a write that failed.
            if had_entry:
                self.data["workflows"][workflow_id] = raw_existing
            else:
                del self.data["workflows"][workflow_id]
            raise

    def remove(self, workflow_id: str) -> bool:
        """Remove an installed workflow entry. Returns True if found."""
        if workflow_id in self.data["workflows"]:
            removed_entry = self.data["workflows"][workflow_id]
            del self.data["workflows"][workflow_id]
            try:
                self.save()
            except (OSError, TypeError, ValueError):
                # Roll back the in-memory deletion so a save failure can't
                # desync this instance from the untouched file on disk,
                # mirroring add()'s rollback-on-save-failure.
                self.data["workflows"][workflow_id] = removed_entry
                raise
            return True
        return False

    def get(self, workflow_id: str) -> dict[str, Any] | None:
        """Get metadata for an installed workflow."""
        return self.data["workflows"].get(workflow_id)

    def list(self) -> dict[str, dict[str, Any]]:
        """Return all installed workflows."""
        return dict(self.data["workflows"])

    def is_installed(self, workflow_id: str) -> bool:
        """Check if a workflow is installed."""
        return workflow_id in self.data["workflows"]


# ---------------------------------------------------------------------------
# WorkflowCatalog
# ---------------------------------------------------------------------------


class WorkflowCatalog:
    """Manages workflow catalog fetching, caching, and searching.

    Resolution order for catalog sources:
    1. ``SPECKIT_WORKFLOW_CATALOG_URL`` env var (overrides all)
    2. Project-level ``.specify/workflow-catalogs.yml``
    3. User-level ``~/.specify/workflow-catalogs.yml``
    4. Built-in defaults (official + community)
    """

    DEFAULT_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/"
        "workflows/catalog.json"
    )
    COMMUNITY_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/"
        "workflows/catalog.community.json"
    )
    CACHE_DURATION = 3600  # 1 hour

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.workflows_dir = project_root / ".specify" / "workflows"
        self.cache_dir = self.workflows_dir / ".cache"

    # -- Catalog resolution -----------------------------------------------

    def _validate_catalog_url(self, url: str) -> None:
        """Validate that a catalog URL uses HTTPS, including local hosts."""
        from urllib.parse import urlparse

        # A malformed authority (e.g. an unterminated IPv6 bracket
        # "https://[::1") makes urlparse / hostname access raise ValueError.
        # This validator's contract is to raise WorkflowValidationError for a
        # bad URL, so surface that rather than leaking a raw ValueError past the
        # command handler (which only catches WorkflowValidationError). Mirrors
        # specify_cli.catalogs (#3435).
        try:
            parsed = urlparse(url)
            hostname = parsed.hostname
            _ = parsed.port
        except (TypeError, ValueError):
            raise WorkflowValidationError(
                f"Catalog URL is malformed: {url}"
            ) from None
        if parsed.scheme != "https":
            # A scheme-less value (``example.com/catalog.json``) would otherwise read
            # "got ://". The value itself is not echoed: callers render errors as Rich markup.
            got = f"{parsed.scheme}://" if parsed.scheme else "a URL with no scheme"
            raise WorkflowValidationError(
                f"Catalog URL must use HTTPS (got {got})."
            )
        if not hostname:
            raise WorkflowValidationError(
                "Catalog URL must be a valid URL with a host."
            )

    def _load_catalog_config(
        self, config_path: Path
    ) -> list[WorkflowCatalogEntry] | None:
        """Load catalog stack configuration from a YAML file."""
        if not config_path.exists():
            return None
        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError) as exc:
            raise WorkflowValidationError(
                f"Failed to read catalog config {config_path}: {exc}"
            ) from exc
        indexed_entries = self._parse_catalog_config(data, config_path)
        if indexed_entries is None:
            return None
        return [entry for _, entry in indexed_entries]

    def _parse_catalog_config(
        self, data: Any, config_path: Path, *, validate_urls: bool = True
    ) -> list[tuple[int, WorkflowCatalogEntry]] | None:
        """Validate and order sources, retaining their original YAML positions."""
        # An empty document (or explicit ``null``) parses to None -> this config
        # layer contributes nothing, so ``get_active_catalogs`` moves on to the
        # next layer (this loader serves both the project and user configs;
        # the built-in defaults apply only once every layer has returned None).
        # Do NOT coerce with ``or {}`` here: that also turns a FALSY non-mapping
        # (top-level ``[]``, ``false``, ``0``, ``''``) into ``{}`` and silently
        # swallows it, while a TRUTHY non-mapping (``5``, a bare list) correctly
        # raises below -- an inconsistency. Only None means "no document".
        if data is None:
            return None
        if not isinstance(data, dict):
            raise WorkflowValidationError(
                f"Invalid catalog config: expected a mapping, "
                f"got {type(data).__name__}"
            )
        # Same asymmetry as the top level above, one nesting level down: the
        # shape check has to run BEFORE the emptiness check, or a FALSY non-list
        # (``catalogs: {}``/``''``/``0``/``false``) is silently swallowed as
        # "no catalogs" while a TRUTHY non-list (``catalogs: 5``) correctly
        # raises. An absent key, an explicit ``catalogs:`` null, and an empty
        # list all keep their existing "nothing configured here" behavior --
        # only the misreported shapes change.
        catalogs_data = data.get("catalogs")
        if catalogs_data is None:
            return None
        if not isinstance(catalogs_data, list):
            raise WorkflowValidationError(
                f"Invalid catalog config: 'catalogs' must be a list, "
                f"got {type(catalogs_data).__name__}"
            )
        if not catalogs_data:
            # Empty catalogs list (e.g. after removing last entry)
            # is valid — fall back to built-in defaults.
            return None

        entries: list[tuple[int, WorkflowCatalogEntry]] = []
        for idx, item in enumerate(catalogs_data):
            if not isinstance(item, dict):
                raise WorkflowValidationError(
                    f"Invalid catalog entry at index {idx}: "
                    f"expected a mapping, got {type(item).__name__}"
                )
            url = str(item.get("url", "")).strip()
            if not url:
                continue
            if validate_urls:
                self._validate_catalog_url(url)
            raw_priority = item.get("priority", idx + 1)
            # bool is an int subclass: int(True) == 1 would silently accept a
            # ``priority: true`` as priority 1. Reject it explicitly, mirroring
            # the base CatalogStackBase loader.
            if isinstance(raw_priority, bool):
                raise WorkflowValidationError(
                    f"Invalid priority for catalog "
                    f"'{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            try:
                priority = int(raw_priority)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — a ``priority: .inf``.
                raise WorkflowValidationError(
                    f"Invalid priority for catalog "
                    f"'{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            raw_install = item.get("install_allowed", False)
            if isinstance(raw_install, str):
                install_allowed = raw_install.strip().lower() in (
                    "true",
                    "yes",
                    "1",
                )
            else:
                install_allowed = bool(raw_install)
            entries.append(
                (
                    idx,
                    WorkflowCatalogEntry(
                        url=url,
                        name=str(item.get("name", f"catalog-{idx + 1}")),
                        priority=priority,
                        install_allowed=install_allowed,
                        description=str(item.get("description", "")),
                    ),
                )
            )
        entries.sort(key=lambda item: item[1].priority)
        if not entries:
            raise WorkflowValidationError(
                f"Catalog config {config_path} contains {len(catalogs_data)} "
                f"entries but none have valid URLs."
            )
        return entries

    def get_active_catalogs(self) -> list[WorkflowCatalogEntry]:
        """Get the ordered list of active catalogs."""
        # 1. Environment variable override
        env_url = os.environ.get("SPECKIT_WORKFLOW_CATALOG_URL", "").strip()
        if env_url:
            self._validate_catalog_url(env_url)
            return [
                WorkflowCatalogEntry(
                    url=env_url,
                    name="env-override",
                    priority=1,
                    install_allowed=True,
                    description="From SPECKIT_WORKFLOW_CATALOG_URL",
                )
            ]

        # 2. Project-level config
        project_config = self.project_root / ".specify" / "workflow-catalogs.yml"
        project_entries = self._load_catalog_config(project_config)
        if project_entries is not None:
            return project_entries

        # 3. User-level config
        home = Path.home()
        user_config = home / ".specify" / "workflow-catalogs.yml"
        user_entries = self._load_catalog_config(user_config)
        if user_entries is not None:
            return user_entries

        # 4. Built-in defaults
        return [
            WorkflowCatalogEntry(
                url=self.DEFAULT_CATALOG_URL,
                name="default",
                priority=1,
                install_allowed=True,
                description="Official workflows",
            ),
            WorkflowCatalogEntry(
                url=self.COMMUNITY_CATALOG_URL,
                name="community",
                priority=2,
                install_allowed=False,
                description="Community-contributed workflows (discovery only)",
            ),
        ]

    # -- Caching ----------------------------------------------------------

    def _get_cache_paths(self, url: str) -> tuple[Path, Path]:
        """Get cache file paths for a URL (hash-based)."""
        url_hash = hashlib.sha256(url.encode()).hexdigest()[:16]
        cache_file = self.cache_dir / f"workflow-catalog-{url_hash}.json"
        meta_file = self.cache_dir / f"workflow-catalog-{url_hash}-meta.json"
        return cache_file, meta_file

    def _is_url_cache_valid(self, url: str) -> bool:
        """Check if cached data for a URL is still fresh."""
        _, meta_file = self._get_cache_paths(url)
        try:
            meta = read_cache_json(self.project_root, meta_file)
            if not isinstance(meta, dict):
                return False
            fetched_at = float(meta.get("fetched_at", 0))
            return (time.time() - fetched_at) < self.CACHE_DURATION
        except (UnicodeError, json.JSONDecodeError, OSError, TypeError, ValueError):
            return False

    def _fetch_single_catalog(
        self, entry: WorkflowCatalogEntry, force_refresh: bool = False
    ) -> dict[str, Any]:
        """Fetch a single catalog, using cache when possible."""
        cache_file, meta_file = self._get_cache_paths(entry.url)

        if not force_refresh and self._is_url_cache_valid(entry.url):
            try:
                cached = read_cache_json(self.project_root, cache_file)
                if isinstance(cached, dict):
                    return cached
            except (UnicodeDecodeError, json.JSONDecodeError, OSError):
                # Ignore invalid/unreadable cache and fall back to fetching from source.
                pass

        # Fetch from URL — validate scheme before opening and after redirects
        from urllib.parse import urlparse
        from specify_cli.authentication.http import URLPolicyError, open_url as _open_url

        def _validate_catalog_url(url: str) -> None:
            # A malformed authority (e.g. "https://[::1") makes urlparse /
            # hostname access raise ValueError; treat it as a refused fetch
            # rather than leaking a raw ValueError (this also validates the
            # post-redirect resp.geturl(), so a hostile redirect target cannot
            # crash the fetch either).
            try:
                parsed = urlparse(url)
                hostname = parsed.hostname
                _ = parsed.port
            except (TypeError, ValueError):
                raise URLPolicyError(
                    f"Refusing to fetch catalog from malformed URL: {url}"
                ) from None
            if parsed.scheme != "https":
                raise URLPolicyError(
                    f"Refusing to fetch catalog from non-HTTPS URL: {url}"
                )
            if not hostname:
                raise URLPolicyError(
                    f"Refusing to fetch catalog from URL with no hostname: {url}"
                )

        # Validate EVERY redirect hop, not just the final URL: _open_url follows
        # redirects, so an https:// entry that 30x-redirects through http:// (or
        # to a non-HTTPS host mid-chain) could otherwise let a network attacker
        # rewrite the next hop and slip a payload past a final-URL-only check.
        # redirect_validator runs before each hop; the geturl() check below is
        # retained as a defense-in-depth backstop. Mirrors the presets/extensions
        # catalog fix (#3523 / #3524).
        def _validate_redirect(_old_url: str, new_url: str) -> None:
            _validate_catalog_url(new_url)

        try:
            _validate_catalog_url(entry.url)
            with _open_url(
                entry.url, timeout=30, redirect_validator=_validate_redirect
            ) as resp:
                _validate_catalog_url(resp.geturl())
                data = json.loads(
                    read_response_limited(
                        resp,
                        max_bytes=_max_json_catalog_bytes(),
                        error_type=WorkflowCatalogError,
                        label="workflow catalog",
                    ).decode("utf-8")
                )
        except URLPolicyError as exc:
            raise WorkflowCatalogError(
                f"Failed to fetch catalog from {entry.url}: {exc.reason}"
            ) from exc
        except Exception as exc:
            # Fall back to cache if available
            try:
                cached = read_cache_json(self.project_root, cache_file)
                if isinstance(cached, dict):
                    return cached
            except (UnicodeError, json.JSONDecodeError, ValueError, OSError):
                # Stale-cache read failed; let the original fetch error propagate.
                pass
            raise WorkflowCatalogError(
                f"Failed to fetch catalog from {entry.url}: {exc}"
            ) from exc

        if not isinstance(data, dict):
            raise WorkflowCatalogError(
                f"Catalog from {entry.url} is not a valid JSON object."
            )

        # Write cache
        try:
            write_cache_json(self.project_root, cache_file, data, indent=2)
            write_cache_json(
                self.project_root, meta_file,
                {"url": entry.url, "fetched_at": time.time()},
            )
        except OSError as exc:
            logger.warning("Could not safely cache workflow catalog %s: %s", entry.url, exc)

        return data

    def _get_merged_workflows(
        self, force_refresh: bool = False
    ) -> dict[str, dict[str, Any]]:
        """Merge workflows from all active catalogs (lower priority number wins)."""
        catalogs = self.get_active_catalogs()
        merged: dict[str, dict[str, Any]] = {}
        fetch_errors = 0

        # Process later/higher-numbered entries first so earlier/lower-numbered
        # entries overwrite them on workflow ID conflicts.
        for entry in reversed(catalogs):
            try:
                data = self._fetch_single_catalog(entry, force_refresh)
            except WorkflowCatalogError:
                fetch_errors += 1
                continue
            workflows = data.get("workflows", {})
            # Handle both dict and list formats
            if isinstance(workflows, dict):
                for wf_id, wf_data in workflows.items():
                    if not isinstance(wf_data, dict):
                        continue
                    wf_data["_catalog_name"] = entry.name
                    wf_data["_install_allowed"] = entry.install_allowed
                    merged[wf_id] = wf_data
            elif isinstance(workflows, list):
                for wf_data in workflows:
                    if not isinstance(wf_data, dict):
                        continue
                    wf_id = wf_data.get("id", "")
                    if wf_id:
                        wf_data["_catalog_name"] = entry.name
                        wf_data["_install_allowed"] = entry.install_allowed
                        merged[wf_id] = wf_data
        if fetch_errors == len(catalogs) and catalogs:
            raise WorkflowCatalogError(
                "All configured catalogs failed to fetch."
            )
        return merged

    # -- Public API -------------------------------------------------------

    def search(
        self,
        query: str | None = None,
        tag: str | None = None,
        author: str | None = None,
    ) -> list[dict[str, Any]]:
        """Search workflows across all configured catalogs."""
        merged = self._get_merged_workflows()
        results: list[dict[str, Any]] = []

        for wf_id, wf_data in merged.items():
            wf_data.setdefault("id", wf_id)
            if query:
                q = query.lower()
                searchable = " ".join(
                    [
                        str(wf_data.get("name") or ""),
                        str(wf_data.get("description") or ""),
                        str(wf_data.get("id") or ""),
                    ]
                ).lower()
                if q not in searchable:
                    continue
            if tag:
                raw_tags = wf_data.get("tags", [])
                tags = raw_tags if isinstance(raw_tags, list) else []
                normalized_tags = [t.lower() for t in tags if isinstance(t, str)]
                if tag.lower() not in normalized_tags:
                    continue
            if author:
                wf_author = wf_data.get("author", "")
                if not isinstance(wf_author, str) or wf_author.lower() != author.lower():
                    continue
            results.append(wf_data)
        return results

    def get_workflow_info(
        self, workflow_id: str, version: str | None = None
    ) -> dict[str, Any] | None:
        """Get the current or an exact advertised release from the winning source."""
        from ._versions import select_release

        merged = self._get_merged_workflows()
        wf = merged.get(workflow_id)
        if wf is None:
            return None
        wf.setdefault("id", workflow_id)
        return select_release(wf, version)

    def get_workflow_versions(self, workflow_id: str) -> list[str]:
        """List versions advertised by the winning catalog entry."""
        details = self.get_workflow_version_details(workflow_id)
        return details[0] if details is not None else []

    def get_workflow_version_details(
        self, workflow_id: str
    ) -> tuple[list[str], bool] | None:
        """Return advertised versions and whether their source allows installation."""
        from ._versions import available_versions

        merged = self._get_merged_workflows()
        wf = merged.get(workflow_id)
        if wf is None:
            return None
        wf.setdefault("id", workflow_id)
        return available_versions(wf), bool(wf.get("_install_allowed", True))

    def get_catalog_configs(self) -> list[dict[str, Any]]:
        """Return current catalog configuration as a list of dicts."""
        entries = self.get_active_catalogs()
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

    def add_catalog(self, url: str, name: str | None = None) -> str:
        """Add a catalog source to the project-level config."""
        url = url.strip()
        self._validate_catalog_url(url)
        config_path = self.project_root / ".specify" / "workflow-catalogs.yml"
        normalized_name = str(name).strip() if name is not None else ""

        data: dict[str, Any] = {"catalogs": []}
        if config_path.exists():
            try:
                raw = yaml.safe_load(config_path.read_text(encoding="utf-8"))
            except (yaml.YAMLError, OSError, UnicodeDecodeError) as exc:
                raise WorkflowValidationError(
                    f"Catalog config file is unreadable or malformed: {exc}"
                ) from exc
            if raw is None:
                raw = {"catalogs": []}
            if not isinstance(raw, dict):
                raise WorkflowValidationError(
                    "Catalog config file is corrupted (expected a mapping)."
                )
            data = raw

        catalogs = data.get("catalogs", [])
        if not isinstance(catalogs, list):
            raise WorkflowValidationError(
                "Catalog config 'catalogs' must be a list."
            )
        # Check for duplicate URL (guard against non-dict entries)
        for idx, cat in enumerate(catalogs):
            if (
                isinstance(cat, dict)
                and str(cat.get("url", "")).strip() == url
            ):
                generated_name = f"catalog-{idx + 1}"
                existing_name = str(cat.get("name") or generated_name).strip()
                if not normalized_name or existing_name == normalized_name:
                    self._load_catalog_config(config_path)
                    return "unchanged"
                raise WorkflowValidationError(
                    f"Catalog URL already configured: {url}"
                )

        # Derive priority from the highest existing priority + 1.
        # Coerce existing priorities to int with a safe fallback so a user-edited
        # workflow-catalogs.yml with a non-integer priority (e.g. "1") doesn't blow up.
        def _coerce_priority(value: Any) -> int:
            try:
                return int(value)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — treat an uncoercible
                # existing priority as 0 rather than crashing 'catalog add'.
                return 0

        max_priority = max(
            (
                _coerce_priority(cat.get("priority", 0))
                for cat in catalogs
                if isinstance(cat, dict)
            ),
            default=0,
        )
        catalogs.append(
            {
                "name": normalized_name or f"catalog-{len(catalogs) + 1}",
                "url": url,
                "priority": max_priority + 1,
                "install_allowed": True,
                "description": "",
            }
        )
        data["catalogs"] = catalogs

        try:
            config_path.parent.mkdir(parents=True, exist_ok=True)
            with open(config_path, "w", encoding="utf-8") as f:
                yaml.dump(data, f, default_flow_style=False, sort_keys=False, allow_unicode=True)
        except OSError as exc:
            raise WorkflowValidationError(
                f"Failed to write catalog config {config_path}: {exc}"
            ) from exc
        return "added"

    def remove_catalog(self, index: int) -> str:
        """Remove a project source by its index in the active catalog list."""
        if os.environ.get("SPECKIT_WORKFLOW_CATALOG_URL", "").strip():
            raise WorkflowValidationError(
                "The active catalog comes from SPECKIT_WORKFLOW_CATALOG_URL. "
                "Unset that variable to remove a project catalog source."
            )
        config_path = self.project_root / ".specify" / "workflow-catalogs.yml"
        if not config_path.exists():
            raise WorkflowValidationError("No catalog config file found.")

        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeDecodeError) as exc:
            raise WorkflowValidationError(
                f"Catalog config file is unreadable or malformed: {exc}"
            ) from exc
        entries = self._parse_catalog_config(
            data, config_path, validate_urls=False
        ) or []

        if index < 0 or index >= len(entries):
            raise WorkflowValidationError(
                f"Catalog index {index} out of range (0-{len(entries) - 1})."
            )

        source_index, entry = entries[index]
        data["catalogs"].pop(source_index)

        try:
            with open(config_path, "w", encoding="utf-8") as f:
                yaml.dump(data, f, default_flow_style=False, sort_keys=False, allow_unicode=True)
        except OSError as exc:
            raise WorkflowValidationError(
                f"Failed to write catalog config {config_path}: {exc}"
            ) from exc

        return entry.name


===== ARQUIVO: src/specify_cli/workflows/catalog/_versions.py =====
"""Version selection for workflow catalog entries."""

from __future__ import annotations

import re
from typing import Any

from packaging.version import InvalidVersion, Version

from ..._download_security import is_https_or_localhost_http
from ..engine import _is_valid_workflow_version
from ._domain import WorkflowValidationError

_SHA256 = re.compile(r"^(?:sha256:)?[0-9a-fA-F]{64}$", re.IGNORECASE)
_CURRENT_ONLY = frozenset(
    {"version", "url", "sha256", "requires", "bundled", "releases"}
)
_RESERVED = frozenset(
    {"id", "version", "releases", "_catalog_name", "_install_allowed"}
)


def _validated_releases(entry: dict[str, Any]) -> dict[str, dict[str, Any]]:
    if "releases" not in entry:
        return {}
    releases = entry["releases"]
    workflow_id = entry.get("id", "<unknown>")
    if not isinstance(releases, dict):
        raise WorkflowValidationError(
            f"Workflow '{workflow_id}' has an invalid releases mapping."
        )

    current = entry.get("version")
    if not isinstance(current, str) or not current.strip():
        raise WorkflowValidationError(
            f"Workflow '{workflow_id}' has releases but no current version."
        )
    if not _is_valid_workflow_version(current):
        raise WorkflowValidationError(
            f"Workflow '{workflow_id}' has an invalid current version '{current}'."
        )
    try:
        seen = {Version(current)}
    except InvalidVersion:
        raise WorkflowValidationError(
            f"Workflow '{workflow_id}' has an invalid current version '{current}'."
        ) from None

    for release_version, record in releases.items():
        if not isinstance(release_version, str) or not release_version.strip():
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' has an invalid release version key."
            )
        if not _is_valid_workflow_version(release_version):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' has invalid release version '{release_version}'."
            )
        try:
            normalized = Version(release_version)
        except InvalidVersion:
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' has invalid release version '{release_version}'."
            ) from None
        if normalized in seen:
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' repeats release version '{release_version}'."
            )
        seen.add(normalized)
        if not isinstance(record, dict):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' must be an object."
            )
        if _RESERVED.intersection(record):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' contains reserved fields."
            )
        if not isinstance(record.get("url"), str) or not record["url"].strip():
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' needs a url."
            )
        if not is_https_or_localhost_http(record["url"]):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' has an invalid URL."
            )
        if not isinstance(record.get("sha256"), str) or not _SHA256.fullmatch(
            record["sha256"]
        ):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' needs a SHA-256 digest."
            )
        if "requires" in record and not isinstance(record["requires"], dict):
            raise WorkflowValidationError(
                f"Workflow '{workflow_id}' release '{release_version}' has invalid requires."
            )
    return releases


def select_release(entry: dict[str, Any], version: str | None) -> dict[str, Any] | None:
    """Select from the winning source, preserving the advertised version."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if version is None or version == current:
        return entry
    try:
        requested = Version(version)
    except InvalidVersion:
        return None
    if isinstance(current, str):
        try:
            if requested == Version(current):
                return entry
        except InvalidVersion:
            pass  # Legacy entries without history can use non-PEP-440 versions.
    for advertised, record in releases.items():
        if requested == Version(advertised):
            common = {
                key: value for key, value in entry.items() if key not in _CURRENT_ONLY
            }
            return {**common, **record, "version": advertised}
    return None


def available_versions(entry: dict[str, Any]) -> list[str]:
    """Current first, followed by historical versions newest to oldest."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if not isinstance(current, str) or not current:
        return []
    return [current, *sorted(releases, key=Version, reverse=True)]


===== ARQUIVO: src/specify_cli/workflows/catalog/command_add.py =====
"""Command handler for ``specify workflow catalog add``."""

from __future__ import annotations

from .. import _commands as cli
from . import catalog_app


@catalog_app.command("add")
def workflow_catalog_add(
    url: str = cli.typer.Argument(..., help="Catalog URL to add"),
    name: str | None = cli.typer.Option(None, "--name", help="Catalog name"),
):
    """Add a workflow catalog source."""
    from . import WorkflowCatalog, WorkflowValidationError

    project_root = cli._require_specify_project()
    catalog = WorkflowCatalog(project_root)
    try:
        status = catalog.add_catalog(url, name)
    except WorkflowValidationError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    safe_url = cli._escape_markup(url.strip())
    if status == "unchanged":
        cli.console.print(
            f"[green]✓[/green] Catalog source already configured: {safe_url}"
        )
    else:
        cli.console.print(f"[green]✓[/green] Catalog source added: {safe_url}")


===== ARQUIVO: src/specify_cli/workflows/catalog/command_list.py =====
"""Command handler for ``specify workflow catalog list``."""

from __future__ import annotations

from .. import _commands as cli
from . import catalog_app


@catalog_app.command("list")
def workflow_catalog_list():
    """List configured workflow catalog sources."""
    from . import WorkflowCatalog, WorkflowCatalogError

    project_root = cli._require_specify_project()
    catalog = WorkflowCatalog(project_root)

    try:
        configs = catalog.get_catalog_configs()
    except WorkflowCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {exc}")
        raise cli.typer.Exit(1)

    cli.console.print("\n[bold cyan]Workflow Catalog Sources:[/bold cyan]\n")
    for i, cfg in enumerate(configs):
        install_status = (
            "[green]install allowed[/green]"
            if cfg["install_allowed"]
            else "[yellow]discovery only[/yellow]"
        )
        cli.console.print(
            f"  [{i}] [bold]{cli._escape_markup(str(cfg['name']))}[/bold] — {install_status}"
        )
        cli.console.print(f"      {cli._escape_markup(str(cfg['url']))}")
        if cfg.get("description"):
            cli.console.print(
                f"      [dim]{cli._escape_markup(str(cfg['description']))}[/dim]"
            )
        cli.console.print()


===== ARQUIVO: src/specify_cli/workflows/catalog/command_remove.py =====
"""Command handler for ``specify workflow catalog remove``."""

from __future__ import annotations

from .. import _commands as cli
from . import catalog_app


@catalog_app.command("remove")
def workflow_catalog_remove(
    index: int = cli.typer.Argument(
        ..., help="Catalog index to remove (from 'catalog list')"
    ),
):
    """Remove a workflow catalog source by index."""
    from . import WorkflowCatalog, WorkflowValidationError

    project_root = cli._require_specify_project()
    catalog = WorkflowCatalog(project_root)
    try:
        removed_name = catalog.remove_catalog(index)
    except WorkflowValidationError as exc:
        cli.console.print(f"[red]Error:[/red] {exc}")
        raise cli.typer.Exit(1)

    safe_name = cli._escape_markup(removed_name)
    cli.console.print(f"[green]✓[/green] Catalog source '{safe_name}' removed")


===== ARQUIVO: src/specify_cli/workflows/expressions/__init__.py =====
"""Sandboxed expression evaluator for workflow templates.

Provides a safe Jinja2 subset for evaluating expressions in workflow YAML.
Templates cannot perform file I/O, import modules, or run arbitrary code —
the evaluator only walks the namespace and applies a fixed set of filters.

This package is split by responsibility:

- ``namespace``/``filters``/``operators``/``template`` — shared leaves;
- ``engine`` — the Lark (LALR) expression parser and evaluator;
- ``api`` — the public evaluation entry points;
- ``diagnostics`` — condition validation and remediation.

This ``__init__`` is a logic-free facade that keeps the historical
``specify_cli.workflows.expressions`` surface — including the private names the
tests import — working unchanged.
"""

from __future__ import annotations

from .api import evaluate_condition, evaluate_expression
from .diagnostics import (
    condition_has_malformed_expression_block,
    condition_is_interpolated_to_text,
    condition_is_never_evaluated,
    format_condition_correction,
    format_condition_remediation,
    _has_unbalanced_bracket,
    _has_unbalanced_quote,
    _unresolvable_term,
)
from .engine import (
    _COMPARISON_OPERATORS,
    _WORD_OPERATORS,
    _collect_leaves,
    _evaluator_rejects,
    _has_incomplete_operand,
)
from .filters import (
    BUILTIN_FILTERS,
    FILTER_TABLE,
    _REGISTERED_FILTERS,
    format_filter_usage,
    register_custom_filter,
    unregister_custom_filter,
    unregister_custom_filters,
)
from .template import _strip_stray_delimiters

__all__ = [
    "condition_has_malformed_expression_block",
    "condition_is_interpolated_to_text",
    "condition_is_never_evaluated",
    "evaluate_condition",
    "evaluate_expression",
    "format_condition_correction",
    "format_condition_remediation",
    "_COMPARISON_OPERATORS",
    "_REGISTERED_FILTERS",
    "BUILTIN_FILTERS",
    "FILTER_TABLE",
    "format_filter_usage",
    "register_custom_filter",
    "unregister_custom_filter",
    "unregister_custom_filters",
    "_WORD_OPERATORS",
    "_collect_leaves",
    "_evaluator_rejects",
    "_has_incomplete_operand",
    "_has_unbalanced_bracket",
    "_has_unbalanced_quote",
    "_strip_stray_delimiters",
    "_unresolvable_term",
]


===== ARQUIVO: src/specify_cli/workflows/expressions/api.py =====
"""Public evaluation API for workflow expression templates.

The API layer owns namespace construction and nothing else: the whole
single-expression-vs-interpolation decision lives in the engine contract
(``_evaluate_template``), reached only through ``engine.py``.
"""

from __future__ import annotations

from typing import Any

from .engine import _evaluate_template
from .namespace import _build_namespace


def evaluate_expression(template: str, context: Any) -> Any:
    """Evaluate a template string with ``{{ ... }}`` expressions.

    If the entire string is a single expression, returns the raw value
    (preserving type).  Otherwise, substitutes each expression inline
    and returns a string.

    Parameters
    ----------
    template:
        The template string (e.g., ``"{{ steps.plan.output.task_count }}"``
        or ``"Processed {{ inputs.spec }}"``.
    context:
        A ``StepContext`` or compatible object.

    Returns
    -------
    The resolved value (any type for single-expression templates,
    string for multi-expression or mixed templates).
    """
    if not isinstance(template, str):
        return template

    namespace = _build_namespace(context)
    return _evaluate_template(template, namespace)


def evaluate_condition(condition: str, context: Any) -> bool:
    """Evaluate a condition expression and return a boolean.

    Convenience wrapper around ``evaluate_expression`` that coerces
    the result to bool.
    """
    result = evaluate_expression(condition, context)
    # Treat plain "false"/"true" strings as booleans so that
    # condition: "false" (without {{ }}) behaves as expected.
    #
    # Strip before matching: the string a condition resolves to is most often
    # captured command output, and a ``shell`` step stores ``proc.stdout``
    # verbatim, so ``run: echo false`` resolves to ``"false\n"``. Without the
    # strip that trailing newline matches neither branch and falls through to
    # ``bool("false\n")`` -> True, silently taking an ``if`` step's ``then``
    # branch (and keeping a ``while``/``do-while`` looping) on a step that
    # printed "false". A workflow cannot strip it itself -- no registered
    # filter trims whitespace (there is no ``trim``).
    # ``InitStep._resolve_bool`` and the catalog readers already strip before
    # matching boolean text. ``bool(result)`` below still sees the raw string,
    # so no non-boolean text changes truthiness.
    if isinstance(result, str):
        lower = result.strip().lower()
        if lower == "false":
            return False
        if lower == "true":
            return True
    return bool(result)


===== ARQUIVO: src/specify_cli/workflows/expressions/diagnostics.py =====
"""Condition validation and remediation for workflow expressions.

These checks run at validation time and predict what the runtime evaluator will
do. They read the evaluator's own definitions through the ``engine`` contract
(and the shared scanners in ``template``), never a second copy of the grammar,
so a widened engine reaches the gate for free.
"""

from __future__ import annotations

import json
from typing import Any

from . import namespace
from .engine import (
    _collect_leaves,
    _evaluator_rejects,
    _first_unclosable_block,
    _has_incomplete_operand,
    _is_single_expression,
    _syntax_error,
)
from .template import _split_top_level, _strip_stray_delimiters


def condition_is_never_evaluated(condition: Any) -> bool:
    """True when a string *condition* is silently treated as always-true text.

    ``evaluate_condition`` resolves its argument through
    ``evaluate_expression``, which only substitutes ``{{ ... }}`` blocks. A
    string with no such block comes back unchanged, and — unless it reads
    ``true``/``false`` — is then coerced by ``bool()``. So an expression
    authored without the braces, e.g. ``condition: inputs.count > 100``, is
    never evaluated at all: it is a non-empty string, so the ``if`` step always
    takes ``then`` and a ``while``/``do-while`` step always runs to
    ``max_iterations``.

    That is the same silent-truthiness authoring mistake the step validators
    already reject for a list/dict/number condition, and it is easy to write:
    GitHub Actions accepts a bare expression in ``if:``.

    The empty string is excluded — it coerces to ``False``, which is a definite
    answer rather than a silent always-true. Non-empty whitespace is *not*
    excluded: ``bool("   ")`` is true, and ``evaluate_condition`` strips only
    while testing the ``true``/``false`` keywords before falling through to
    ``bool()`` on the raw string. That runtime behaviour is pinned deliberately
    by ``test_condition_whitespace_only_string_stays_truthy``, so the authoring
    mistake has to be caught here instead: ``condition: "   "`` always takes
    ``then``.
    """
    if not isinstance(condition, str):
        return False
    if condition == "":
        return False
    stripped = condition.strip()
    if not stripped:
        return True
    if stripped.lower() in ("true", "false"):
        return False
    if "{{" not in stripped:
        return True
    # An opening ``{{`` the substituter cannot close is no better than a missing
    # one -- but only when the substituter really does leave it alone.
    # ``_interpolate_expressions`` has two sub-cases when its quote-aware scan
    # fails, and they do not behave alike: with no raw ``}}`` in the tail the
    # block is emitted verbatim (never evaluated, so ``bool()`` makes it true),
    # while a raw ``}}`` further along is used as the close and the truncated
    # body *is* evaluated. Only the first is "never evaluated"; see
    # ``condition_has_malformed_expression_block`` for the second.
    return _first_unclosable_block(stripped) == "verbatim"


def condition_is_interpolated_to_text(condition: Any) -> bool:
    """True when *condition* holds ``{{ }}`` blocks but is spliced into text, not evaluated.

    ``evaluate_expression`` takes its typed fast path only when the whole string is
    exactly one ``{{ ... }}`` block (``_is_single_expression``). Anything else — two
    blocks, or one block with any text around it — goes to ``_interpolate_expressions``,
    which substitutes each block into the surrounding string and returns a *string*.
    ``evaluate_condition`` then coerces that with ``bool()``, so the result is true for
    every rendering except ``""``, ``"true"`` and ``"false"``::

        {{ inputs.ready }} and {{ inputs.count > 100 }}   ->  "False and False"  ->  True
        not {{ inputs.ready }}                            ->  "not False"        ->  True
        {{ inputs.count }} > 100                          ->  "0 > 100"          ->  True

    Each of those reads as a real expression and is always true, which is the same
    silent-truthiness fault ``condition_is_never_evaluated`` reports one layer out: there
    the braces are missing, here they are present but do not cover the whole condition.
    The operators belong *inside* one block, and the validators already tell authors the
    condition must be "a single complete '{{ }}' block" -- this is the check behind that
    sentence.

    Deliberately derived from ``_is_single_expression`` rather than restated, so this
    cannot drift from the fast path it is predicting.
    """
    if not isinstance(condition, str):
        return False
    stripped = condition.strip()
    if not stripped or "{{" not in stripped:
        return False
    # Leave both of the faults that already have their own message and advice: a block
    # the substituter cannot close is not an interpolation problem.
    if condition_is_never_evaluated(condition) or condition_has_malformed_expression_block(condition):
        return False
    return not _is_single_expression(stripped)


def condition_has_malformed_expression_block(condition: Any) -> bool:
    """True when *condition* holds a ``{{`` block the quote-aware scan cannot close,
    but which ``_interpolate_expressions`` still evaluates through its raw-close
    fallback.

    This is a different fault from the one
    ``condition_is_never_evaluated`` reports, and it deserves a different message.
    The block is not skipped: the interpolator takes the first raw ``}}`` after the
    opener and evaluates whatever it truncated, so

        {{ inputs.missing | default('oops }}

    reaches ``_apply_filter`` and raises ``ValueError`` at run time. The truncation does
    not always raise -- ``{{ inputs.x == '}}'`` evaluates to the residual ``"False'"`` --
    but either way what runs is not what was written, so "never evaluated and always
    true" is the wrong report.

    Kept separate from the never-evaluated check rather than folded in, because the
    two need opposite advice: one says "you forgot the braces", this one says "your
    delimiters or quotes do not balance".
    """
    if not isinstance(condition, str):
        return False
    stripped = condition.strip()
    if not stripped or stripped.lower() in ("true", "false"):
        return False
    return _first_unclosable_block(stripped) == "evaluated"


def format_condition_correction(condition: Any) -> str:
    """Render *condition* wrapped in ``{{ }}`` as a quoted, paste-ready YAML scalar.

    The validators hand this back as the corrected form, so it has to survive a
    round trip through a YAML parser. A plain ``"{{ ... }}"`` does not: a
    condition holding a double quote (``inputs.name == "zzz"``) closes the
    scalar early and the workflow file no longer loads. Quoting is therefore
    chosen from the content. That enumeration was incomplete: a condition loaded
    from a YAML literal block can carry a newline, which a double-quoted scalar
    folds, so the correction did not round-trip.

    ``json.dumps`` decides it instead. Every JSON string is a valid YAML
    double-quoted scalar, and it escapes the quotes, backslashes, newlines and
    other control characters that hand-rolled quoting has to enumerate.
    ``ensure_ascii=False`` keeps non-ASCII operands readable rather than
    expanding them into numeric escapes.

    A stray delimiter is dropped rather than nested: ``{{ inputs.count > 100``
    corrects to ``"{{ inputs.count > 100 }}"``, not to a doubled ``{{ {{ ... }} }}``.
    Every stray delimiter goes, not only the ones sitting at the edges. Trimming
    just the edges left ``prefix {{ inputs.ready`` reading
    ``"{{ prefix {{ inputs.ready }}"`` -- an unclosed inner block, and one whose
    complete *outer* block then carried the correction straight back through
    ``condition_is_never_evaluated`` as if it were valid.
    """
    core = _strip_stray_delimiters(str(condition)).strip()
    # A blank core has nothing to wrap; render the empty block rather than the
    # double-spaced "{{  }}" that string concatenation would otherwise produce.
    body = "{{ " + core + " }}" if core else "{{ }}"
    return json.dumps(body, ensure_ascii=False)


def _has_unbalanced_quote(text: str) -> bool:
    """True when a quote opened in *text* is never closed.

    Same left-to-right, first-quote-wins scan the rest of this module uses, so the
    answer agrees with what ``_find_block_close`` and ``_strip_stray_delimiters``
    consider "inside a string".
    """
    quote: str | None = None
    for ch in text:
        if quote is not None:
            if ch == quote:
                quote = None
        elif ch in ("'", '"'):
            quote = ch
    return quote is not None


_BRACKET_PAIRS = {")": "(", "]": "[", "}": "{"}


def _has_unbalanced_bracket(text: str) -> bool:
    """True when brackets outside a quoted operand do not nest and match.

    A depth counter is not enough: it calls ``inputs.f(]`` balanced, because the
    ``]`` cancels the ``(``. The evaluator then resolves that body to ``None`` and
    the comparison is false, which is the inversion this module is trying to keep
    out of the suggested correction. Track the opener types instead.
    """
    stack: list[str] = []
    quote: str | None = None
    for ch in text:
        if quote is not None:
            if ch == quote:
                quote = None
        elif ch in ("'", '"'):
            quote = ch
        elif ch in "([{":
            stack.append(ch)
        elif ch in _BRACKET_PAIRS and (not stack or stack.pop() != _BRACKET_PAIRS[ch]):
            return True
    return bool(stack)


def _unresolvable_leaf(leaf: str) -> str | None:
    """Why the evaluator cannot resolve the name *leaf*, or ``None``.

    Namespace knowledge only. Everything about where operands live now comes from
    the evaluator itself, so nothing here restates the grammar.
    """
    segments = _split_top_level(leaf, ".")
    if not namespace._is_path_segment(segments[0].strip()):
        return f"{leaf!r} is not a name the evaluator can resolve"
    # `item` is the only root that is not always a mapping: `StepContext.item` is
    # `Any` and a fan-out assigns the item value itself, so when that value is a
    # list `_resolve_dot_path` indexes it and `item[0] == 'x'` resolves. Every
    # other root comes back from `_build_namespace` as a mapping, and the index
    # branch returns None for those however it is written -- so the index is
    # stripped for `item` alone rather than for roots in general.
    root = segments[0].strip()
    # Read the module attribute, not an imported copy: the wiring test widens
    # `namespace._INDEXED_SEGMENT` and expects this check to follow.
    indexed_root = namespace._INDEXED_SEGMENT.match(root)
    if indexed_root is not None and indexed_root.group(1) == "item":
        root = indexed_root.group(1)
    if root not in namespace._NAMESPACE_ROOTS:
        return (
            f"{segments[0].strip()!r} is not one of the namespace roots "
            f"({', '.join(namespace._NAMESPACE_ROOTS)})"
        )
    for segment in segments[1:]:
        if not namespace._is_path_segment(segment.strip()):
            return f"{segment.strip()!r} is not a valid path segment"
    return None


def _unresolvable_term(text: str) -> str | None:
    """The first name in *text* the evaluator cannot resolve, or ``None``.

    Asks the evaluator which names it will look up, then applies the namespace
    rules to those. The previous implementation derived the names itself by
    re-walking the grammar -- filters, then ``or``/``and``/``not``, then
    comparisons, then list literals -- and had to be kept in step with
    ``_evaluate_simple_expression`` by hand.

    That is what made this take several rounds: each round fixed one shape the
    walk disagreed about (``inputs.a === inputs.b``, ``bogus == 'x'``, list
    elements, filter arguments, a newline before ``and``) and nothing stopped the
    next one. Reading the leaves off the evaluator removes the class rather than
    another instance of it: the two cannot disagree about where the operands are
    when only one of them decides.
    """
    stripped = text.strip()
    if not stripped:
        return "an operand is empty"

    # A grammar-based engine can name the parse fault directly, position and
    # character included. Prefer that over the leaf walk: text that does not
    # parse has no leaves, and reporting "no unresolvable term" for it would
    # tell the author their expression is fine. ``None`` for the hand-written
    # engine, which resolves unknown shapes to ``None`` instead.
    syntax = _syntax_error(stripped)
    if syntax is not None:
        return syntax

    for leaf in _collect_leaves(stripped):
        reason = _unresolvable_leaf(leaf)
        if reason is not None:
            return reason
    return None


def _wrapping_would_not_repair(core: str) -> str | None:
    """Why wrapping *core* in ``{{ }}`` would not yield the expression intended.

    ``None`` when it would. Each branch names something observable about the text
    itself, deliberately not the interpolator path it will take: two earlier
    versions of this message asserted an internal route -- the raw-close fallback --
    and were wrong, because ``_is_single_expression`` accepts the wrapped form and
    sends it down the typed fast path instead.
    """
    if not core:
        return "there is no expression here to wrap"
    if _has_unbalanced_quote(core):
        return "the quote opened in it is never closed"
    if _has_unbalanced_bracket(core):
        return "its brackets do not balance"
    if _has_incomplete_operand(core):
        return "an operator in it is missing an operand"
    # After the incomplete-operand check, not before: the four "missing an
    # operand" shapes are also parse failures, and the specific message is the
    # better one for them. Everything left that does not parse (arithmetic,
    # stray characters, a second literal) gets the engine's own message.
    syntax = _syntax_error(core)
    if syntax is not None:
        return syntax
    unresolvable = _unresolvable_term(core)
    if unresolvable is not None:
        return unresolvable
    rejected = _evaluator_rejects(core)
    if rejected is not None:
        return f"the evaluator rejects it ({rejected})"
    return None


def format_condition_remediation(condition: Any) -> str:
    """The advice sentence for a condition that is never evaluated.

    ``format_condition_correction`` wraps whatever it is handed, which is right for a
    formatter but wrong to advertise as paste-ready when wrapping cannot repair the
    input. Measured, each of these was being offered as the fix and each **inverts**
    the condition instead:

        "   "                    -> "{{ }}"                      True  -> False
        {{ inputs.name == 'abc   -> "{{ inputs.name == 'abc }}"  True  -> False
        inputs.name ==           -> "{{ inputs.name == }}"       True  -> False

    The author is told the condition is always true, pastes the suggestion, and now
    has an always-false one. Naming the fault beats handing back something that looks
    authoritative and is not -- the same call already made for
    ``condition_has_malformed_expression_block``, which offers no suggestion at all.
    """
    core = _strip_stray_delimiters(str(condition)).strip()
    reason = _wrapping_would_not_repair(core)
    if reason is None:
        return "Wrap the expression: " + format_condition_correction(condition) + "."
    return (
        f"No correction is offered because {reason}: wrapping it as written would "
        "produce a different expression from the one intended, and its result can "
        "silently invert the condition rather than repair it. Complete the "
        "expression, or use the literal true or false."
    )


===== ARQUIVO: src/specify_cli/workflows/expressions/engine.py =====
"""Lark (LALR) engine for workflow expressions.

The grammar replaces the former hand-written parser. Only the block body is
parsed here. The language is the same with these deliberate differences, all
documented in https://github.github.io/spec-kit/workflows/expressions.html:

* All comparison operators share one precedence level and chain like Python
  and Jinja2 (``0 <= n <= 10`` is ``0 <= n and n <= 10``, with ``n`` evaluated
  once and evaluation stopping at the first false pair). The former engine's
  operator scan order gave them accidental priorities and compared a boolean
  to the next operand; explicit parentheses still end a chain, so
  ``(0 <= n) <= 10`` compares the grouped result, exactly as in Python.
* Text that is not an expression -- prose inside ``{{ }}``, path keys with
  characters outside ``[\\w-]`` -- is a syntax error instead of a path lookup,
  which could resolve an existing key.

The rest of this docstring describes how the engine is built:

* **The grammar models filter chains everywhere; ``_parse`` rejects the
  misplaced ones.** ``|`` is a postfix operator that binds tighter than any
  other, so ``count > limit | default(5)``, ``not x | default(1)`` and
  ``x | default(0) > 5`` all parse, and the tree shows exactly which operator
  has a filter chain as its operand. ``_parse`` refuses such a tree before
  anyone sees it, naming the operator, so the message comes from the tree's
  structure and not from guessing at the parser's failure state. A chain is
  valid as a whole expression, in parentheses, as a list element or as a
  filter argument.
* **The path terminal is derived from ``namespace``.** ``_PLAIN_SEGMENT`` and
  ``_INDEXED_SEGMENT`` are the one definition of a path segment; widening
  either rebuilds the parser (the cache is keyed on the patterns) and reaches
  evaluation and validation together. No second copy to drift.
* **The contract primitives are static.** ``_collect_leaves`` walks the parse
  tree for ``path`` nodes -- there is no probe run, no context variable, no
  placeholder namespace. ``_evaluator_rejects`` checks filter nodes against
  ``FILTER_TABLE``. ``_has_incomplete_operand`` classifies the parse failure:
  end of text or an operator token means a missing operand, anything else is a
  syntax error and reported with its position through ``_syntax_error``.
* **Template level unchanged.** The shared quote-aware scanner still decides
  what is one block and what is text; only the block body is parsed here.

Everything else -- namespace, filters, comparison semantics, diagnostics --
is the shared package, unchanged.
"""

from __future__ import annotations

from functools import lru_cache
from typing import Any

from lark import Lark, Token, Transformer_NonRecursive, Tree, v_args
from lark.exceptions import UnexpectedCharacters, UnexpectedInput, UnexpectedToken, VisitError

from . import namespace
from .filters import FILTER_TABLE, _expected_filters, call_form_ok
from .namespace import _resolve_dot_path
from .operators import _safe_compare, _safe_equals, _safe_membership
from .template import (
    _collapse_whitespace,
    _find_block_close,
    _first_unclosable_block,
    _is_single_expression,
)


__all__ = [
    "_COMPARISON_OPERATORS",
    "_WORD_OPERATORS",
    "_collect_leaves",
    "_evaluate_template",
    "_evaluator_rejects",
    "_first_unclosable_block",
    "_has_incomplete_operand",
    "_is_single_expression",
    "_syntax_error",
]


# Order matters -- multi-char operators first. The contract constant the
# diagnostics and the tests read; the grammar below implements the same set
# (``CMP_OP`` and the word terminals), so a new operator needs both lines.
_COMPARISON_OPERATORS = ("!=", "==", ">=", "<=", ">", "<", " not in ", " in ")

_WORD_OPERATORS = tuple(
    op for op in (" or ", " and ") + _COMPARISON_OPERATORS if op.startswith(" ")
)


def _path_terminal_pattern(plain_pattern: str, indexed_pattern: str) -> str:
    """The ``PATH`` regex, built from the namespace's own segment definitions.

    ``_PLAIN_SEGMENT`` (``^[\\w-]+$``) and ``_INDEXED_SEGMENT``
    (``^([\\w-]+)\\[(-?\\d+)\\]$``) are stripped of their anchors and combined:
    every segment is a plain or an indexed one. The *first* segment excludes a
    leading digit (so ``123`` keeps lexing as a number) and the reserved word
    operators (``and``, ``or``, ``not``, ``in``, so they never lex as a path
    where an operand is expected); that is the only difference from the
    namespace pattern, and it is why this derivation reads the pattern instead
    of re-describing the shape.

    ``_INDEXED_SEGMENT`` is read through ``namespace`` at call time, so the
    parser cache below rebuilds when it is widened -- the drift guard
    ``test_gate_reads_the_shared_indexed_segment_definition`` rests on that.
    """
    plain = plain_pattern.strip("^$")
    indexed = indexed_pattern.strip("^$")
    later = f"(?:{indexed}|{plain})"
    first = f"(?:{indexed}|(?!(?:and|or|not|in)(?![\\w-]))[^\\W\\d]{plain[:-1]}*)"
    return f"{first}(?:\\.{later})*"


def _grammar(path_pattern: str) -> str:
    return r"""
?start: expr

?expr: or_expr

?or_expr: and_expr
        | or_expr OR and_expr      -> or_op

?and_expr: not_expr
         | and_expr AND not_expr   -> and_op

?not_expr: NOT not_expr            -> not_op
         | comparison

?comparison: postfix
           | comparison CMP_OP cmp_rhs  -> cmp

?cmp_rhs: postfix
        | NOT cmp_rhs              -> not_op

?postfix: operand
        | postfix "|" filter       -> filtered

?operand: string
        | number
        | list_lit
        | path
        | group

group: "(" start ")"

string: STRING
number: NUMBER
path: PATH

list_lit: "[" list_body? "]"
list_body: [start] ("," [start])*

?filter: filter_bare
       | filter_call

filter_bare: FILTER_NAME
filter_call: FILTER_NAME "(" [start ("," start)*] ")"

CMP_OP.2: "!=" | "==" | ">=" | "<=" | ">" | "<" | /(?<![\w-])not\s+in(?![\w-])/ | /(?<![\w-])in(?![\w-])/
NOT.2: /(?<![\w-])not(?![\w-])/
AND.2: /(?<![\w-])and(?![\w-])/
OR.2: /(?<![\w-])or(?![\w-])/
FILTER_NAME: /[A-Za-z_][\w-]*/
PATH: /""" + path_pattern + r"""/
STRING: /'[^']*'/ | /"[^"]*"/
NUMBER: /[+-]?(?:\d(?:_?\d)*(?:\.(?:\d(?:_?\d)*)?)?|\.\d(?:_?\d)*)(?:[eE][+-]?\d(?:_?\d)*)?/
%import common.WS
%ignore WS
"""


@lru_cache(maxsize=None)
def _parser_for(plain_pattern: str, indexed_pattern: str) -> Lark:
    """Build the parser for one pair of namespace patterns, once.

    Keyed on the patterns (not a single cached instance) so widening
    ``namespace._INDEXED_SEGMENT`` builds a parser that accepts the wider form
    instead of serving a stale one.
    """
    return Lark(
        _grammar(_path_terminal_pattern(plain_pattern, indexed_pattern)),
        parser="lalr",
        maybe_placeholders=False,
    )


def _parser() -> Lark:
    return _parser_for(
        namespace._PLAIN_SEGMENT.pattern, namespace._INDEXED_SEGMENT.pattern
    )


@v_args(inline=True)
class _BuildAst(Transformer_NonRecursive):
    """Turn the parse tree into the tuple AST that ``_eval`` and ``_visit`` walk.

    Non-recursive, and each ``and``/``or`` chain becomes one node, so a long
    chain or deep parentheses do not exhaust Python's call stack while the tree
    is built, evaluated or validated. One small method per grammar rule;
    aliases (``-> cmp``, ``-> filter_call``) name the shape, and anonymous
    terminals (``"|"``, ``"("``, ``","``) are filtered out by Lark, so the
    children are exactly the operands.
    """

    def string(self, token: Token) -> tuple[str, str]:
        return ("lit", str(token)[1:-1])

    def number(self, token: Token) -> tuple[str, Any]:
        text = str(token)
        return ("lit", float(text) if "." in text or "e" in text.lower() else int(text))

    def path(self, token: Token) -> tuple[str, str]:
        return ("path", str(token))

    def group(self, inner: Any) -> Any:
        # Parentheses end a comparison chain: ``(0 <= n) <= 10`` compares the
        # grouped result instead of extending the chain, as in Python. The
        # marker is unwrapped by ``_eval`` and ``_visit``; every other node is
        # safe to splice in directly (re-grouping ``and``/``or`` operands does
        # not change their result).
        if inner[0] == "chain":
            return ("group", inner)
        return inner

    def list_body(self, *items: Any) -> tuple[Any, ...]:
        return items

    def list_lit(self, body: tuple[Any, ...] | None = None) -> tuple[str, tuple[Any, ...]]:
        return ("list", body or ())

    def filter_bare(self, name: Token) -> tuple[str, str, tuple[Any, ...], bool]:
        return ("filter", str(name), (), False)

    def filter_call(self, name: Token, *args: Any) -> tuple[str, str, tuple[Any, ...], bool]:
        return ("filter", str(name), args, True)

    def filtered(self, head: Any, filt: Any) -> tuple[str, Any, tuple[Any, ...]]:
        # The grammar nests a chain to the left; flatten it into one pipe.
        if head[0] == "pipe":
            return ("pipe", head[1], head[2] + (filt,))
        return ("pipe", head, (filt,))

    def cmp(self, left: Any, op: Token, right: Any) -> tuple[str, ...]:
        # As for ``filtered`` and ``and_op``/``or_op``: the grammar nests a
        # chain to the left; flatten it into one node so ``a < b < c`` keeps
        # all its operands and operators side by side. ``("group", chain)``
        # does not flatten, so a parenthesized comparison is one operand.
        op_text = " ".join(str(op).split())
        if left[0] == "chain":
            return ("chain", left[1] + (right,), left[2] + (op_text,))
        return ("chain", (left, right), (op_text,))

    def or_op(self, left: Any, _op: Token, right: Any) -> tuple[str, tuple[Any, ...]]:
        # As for ``filtered``: the grammar nests a chain to the left; flatten it
        # so ``_eval`` loops over the operands instead of recursing per operator.
        operands = left[1] if left[0] == "or" else (left,)
        return ("or", operands + (right,))

    def and_op(self, left: Any, _op: Token, right: Any) -> tuple[str, tuple[Any, ...]]:
        operands = left[1] if left[0] == "and" else (left,)
        return ("and", operands + (right,))

    def not_op(self, _op: Token, inner: Any) -> tuple[str, Any]:
        return ("not", inner)


class _FilterPrecedenceError(Exception):
    """A filter chain is the operand of an operator.

    ``operator`` is the operator token. ``chain_first`` is true when the chain
    comes before the operator (``items | length > 0``) and false when the
    operator comes first (``count > limit | default(5)``, ``not x | f``).
    """

    def __init__(self, operator: Token, chain_first: bool) -> None:
        super().__init__(str(operator))
        self.operator = operator
        self.chain_first = chain_first


_OPERATOR_NODES = frozenset({"cmp", "and_op", "or_op", "not_op"})


def _misplaced_filter_chains(tree: Tree) -> list[_FilterPrecedenceError]:
    """Every operator in *tree* that has a filter chain as a direct operand.

    Parentheses keep their ``group`` node, so ``(items | length) > 0`` has a
    group operand, not a chain.
    """
    found: list[_FilterPrecedenceError] = []
    for node in tree.iter_subtrees():
        if node.data not in _OPERATOR_NODES:
            continue
        operator = node.children[0] if node.data == "not_op" else node.children[1]
        for index, child in enumerate(node.children):
            if isinstance(child, Tree) and child.data == "filtered":
                chain_first = node.data != "not_op" and index == 0
                found.append(_FilterPrecedenceError(operator, chain_first))
    return found


def _parse(text: str) -> Any:
    """Parse one block body into the tuple AST.

    Raises ``lark`` errors for text the grammar does not accept, and
    ``_FilterPrecedenceError`` for the leftmost operator that has a filter
    chain as an operand. Every caller parses through here, so no caller sees
    such a tree.
    """
    tree = _parser().parse(text)
    misplaced = _misplaced_filter_chains(tree)
    if misplaced:
        raise min(misplaced, key=lambda err: err.operator.start_pos)
    return _BuildAst().transform(tree)


# What a failed ``_parse`` raises. ``VisitError`` wraps ``ValueError`` from
# ``int()``/``float()`` inside ``_BuildAst.number`` (e.g. an integer exceeding
# Python's 4300-digit string conversion limit).
_PARSE_ERRORS = (UnexpectedInput, _FilterPrecedenceError, VisitError)


def _parse_error_message(
    text: str, exc: UnexpectedInput | _FilterPrecedenceError | VisitError
) -> str:
    """The author-facing message for a parse failure of *text*.

    Filter precedence is the one carried-over semantic. A filter chain cannot
    be an operand of an operator, in either direction: a ``|`` on an
    operator's operand (``count > limit | default(5)``), or an operator after a
    filter chain (``items | length > 0``). Everything else names the offending
    character and column.
    """
    if isinstance(exc, VisitError):
        return f"invalid expression '{text}': {exc.orig_exc}"
    if isinstance(exc, _FilterPrecedenceError):
        operator = " ".join(str(exc.operator).split())
        if not exc.chain_first:
            return (
                f"ambiguous filter precedence in '{text}': a filter cannot be an "
                f"operand of '{operator}'; parenthesize the filtered operand, "
                f"as in '(inputs.limit | default(5))'"
            )
        return (
            f"ambiguous filter precedence in '{text}': '{operator}' follows a "
            f"filter chain, and a filter chain cannot be an operand of an "
            f"operator; parenthesize the filtered operand, as in "
            f"'(inputs.items | length) > 0'"
        )
    token = getattr(exc, "token", None)
    if token is not None and token.type == "$END":
        return f"invalid expression '{text}': unexpected end of text"
    if isinstance(exc, UnexpectedCharacters):
        char = getattr(exc, "char", "?")
        column = getattr(exc, "column", "?")
        return f"invalid expression '{text}': unexpected character '{char}' at column {column}"
    if token is not None and token.value:
        column = getattr(token, "column", "?")
        return f"invalid expression '{text}': unexpected '{token.value}' at column {column}"
    return f"invalid expression '{text}'"


def _syntax_error(text: str) -> str | None:
    """The parser's complaint about *text*, or ``None`` when it parses.

    The diagnostics ask this before walking leaves: text that does not parse
    has no leaves, and "no unresolvable term" would tell the author their
    expression is fine when the evaluator will refuse it.
    """
    collapsed = _collapse_whitespace(text)
    if not collapsed:
        return None
    try:
        _parse(collapsed)
    except _PARSE_ERRORS as exc:
        return _parse_error_message(collapsed, exc)
    return None


# -- Evaluation ---------------------------------------------------------------

def _apply_filter(
    value: Any, filt: tuple[str, str, tuple[Any, ...], bool], namespace_: dict[str, Any]
) -> Any:
    """Apply one ``("filter", name, args, has_parens)`` node to *value*.

    The call form is checked against ``FILTER_TABLE`` before any argument is
    evaluated, so an unknown or misused filter is reported as such even when
    an argument would itself fail. The diagnostics walk the parse tree for
    argument leaves, so they do not need the arguments evaluated first. The
    error wording comes from the live ``FILTER_TABLE`` through
    ``_expected_filters()``: the same table the message lists, so adding a
    filter cannot leave the two disagreeing.
    """
    _, name, arg_nodes, has_parens = filt
    display = f"{name}(...)" if has_parens else name

    spec = FILTER_TABLE.get(name)
    if spec is None:
        raise ValueError(
            f"unknown filter '{name}': {_expected_filters()} (got '| {display}')"
        )
    if has_parens and spec.max_args == 0:
        # A zero-argument filter tolerates no parentheses and no trailing
        # tokens; `from_json()` and `from_json('x')` are the same mistake.
        raise ValueError(
            f"{name}: expected '| {name}' with no arguments or trailing "
            f"tokens, got '| {display}'"
        )
    if not call_form_ok(spec, len(arg_nodes), has_parens):
        raise ValueError(
            f"filter '{name}' used in an unsupported form (got '| {display}'): "
            f"{_expected_filters()}"
        )
    evaluated_args = [_eval(arg, namespace_) for arg in arg_nodes]
    return spec.function(value, *evaluated_args)


def _compare_pair(left: Any, right: Any, op: str) -> bool:
    """One comparison of a chain, with the shared operator semantics."""
    if op == "==":
        return _safe_equals(left, right, negate=False)
    if op == "!=":
        return _safe_equals(left, right, negate=True)
    if op == "in":
        return _safe_membership(left, right, negate=False)
    if op == "not in":
        return _safe_membership(left, right, negate=True)
    return _safe_compare(left, right, op)


def _eval(node: Any, namespace_: dict[str, Any]) -> Any:
    """Evaluate a tuple AST node against *namespace_*."""
    tag = node[0]
    if tag == "lit":
        return node[1]
    if tag == "path":
        text = node[1]
        # A bare word that is a literal keyword is a value, not a name; the
        # dot/bracket guard keeps `inputs.true` a path.
        if _is_literal_path(text):
            lowered = text.lower()
            if lowered == "true":
                return True
            if lowered == "false":
                return False
            return None
        return _resolve_dot_path(namespace_, text)
    if tag == "list":
        return [_eval(item, namespace_) for item in node[1]]
    if tag == "pipe":
        value = _eval(node[1], namespace_)
        for filt in node[2]:
            value = _apply_filter(value, filt, namespace_)
        return value
    if tag == "not":
        return not bool(_eval(node[1], namespace_))

    if tag == "group":
        return _eval(node[1], namespace_)

    if tag == "chain":
        # Python/Jinja2 chained-comparison semantics: ``a < b < c`` is
        # ``a < b and b < c`` with ``b`` evaluated once, left to right,
        # stopping at the first false pair, so a later operand is only
        # evaluated when every pair before it held. Validation walks the
        # parse tree instead, so it still visits every operand.
        operands, ops = node[1], node[2]
        left = _eval(operands[0], namespace_)
        for op, operand in zip(ops, operands[1:]):
            right = _eval(operand, namespace_)
            if not _compare_pair(left, right, op):
                return False
            left = right
        return True

    if tag in ("and", "or"):
        # Left to right, stopping at the first operand that decides the result,
        # so a guard protects the rest: a true operand decides `or`, a false one
        # `and`. Validation walks the parse tree instead, so it still visits
        # every operand.
        decides = tag == "or"
        for operand in node[1]:
            if bool(_eval(operand, namespace_)) is decides:
                return decides
        return not decides
    raise ValueError(f"unsupported expression node {tag!r}")


def _evaluate_simple_expression(expr: str, namespace_: dict[str, Any]) -> Any:
    """Evaluate the body of one ``{{ }}`` block against *namespace_*.

    A syntax error is raised as ``ValueError``, the type the evaluator already
    uses for a malformed expression, rather than leaking the parser's own
    exception. The message names the character and column.
    """
    collapsed = _collapse_whitespace(expr)
    if not collapsed:
        return None
    try:
        ast = _parse(collapsed)
    except _PARSE_ERRORS as exc:
        raise ValueError(_parse_error_message(collapsed, exc)) from exc
    return _eval(ast, namespace_)


def _interpolate_expressions(template: str, namespace_: dict[str, Any]) -> str:
    """Substitute every top-level ``{{ ... }}`` block, quote-aware.

    The template level is the shared scanner, unchanged: only the body handed
    to ``_evaluate_simple_expression`` goes through the parser.
    """
    out: list[str] = []
    i = 0
    n = len(template)
    while i < n:
        start = template.find("{{", i)
        if start == -1:
            out.append(template[i:])
            break
        out.append(template[i:start])
        close = _find_block_close(template, start)
        if close == -1:
            raw_close = template.find("}}", start + 2)
            if raw_close == -1:
                out.append(template[start:])
                break
            close = raw_close
        val = _evaluate_simple_expression(template[start + 2:close].strip(), namespace_)
        out.append(str(val) if val is not None else "")
        i = close + 2
    return "".join(out)


def _evaluate_template(template: str, namespace_: dict[str, Any]) -> Any:
    """Evaluate *template*: a single block stays typed, text is interpolated."""
    stripped = template.strip()
    if _is_single_expression(stripped):
        return _evaluate_simple_expression(stripped[2:-2].strip(), namespace_)
    return _interpolate_expressions(template, namespace_)


# -- Contract primitives --------------------------------------------------------

_LITERAL_WORDS = ("true", "false", "none", "null")


def _is_literal_path(text: str) -> bool:
    """True for a bare literal keyword, which the grammar lexes as a path.

    The evaluator resolves names, not literals; the diagnostics must report the
    same names the evaluator will look up, so both ask this one condition.
    A dot or bracket keeps ``inputs.true`` a path.
    """
    return "." not in text and "[" not in text and text.lower() in _LITERAL_WORDS


def _visit(node: Any, paths: list[str] | None = None, filters: list[Any] | None = None) -> None:
    """Walk *node* in evaluation order, collecting paths and filter nodes.

    One traversal serves both contract primitives: ``_collect_leaves`` asks for
    the names (``paths``), ``_evaluator_rejects`` asks for the filters to check
    against the table (``filters``). Parents are transparent -- every operand of
    ``and``/``or``, every list element and every filter argument is reached.
    Text that does not parse has neither names nor filters; ``_syntax_error``
    explains why separately.
    """
    tag = node[0]
    if tag == "path":
        if paths is not None and not _is_literal_path(node[1]):
            paths.append(node[1])
        return
    if tag == "list":
        for item in node[1]:
            _visit(item, paths, filters)
    elif tag == "pipe":
        _visit(node[1], paths, filters)
        for filt in node[2]:
            if filters is not None:
                filters.append(filt)
            for arg in filt[2]:
                _visit(arg, paths, filters)
    elif tag == "not":
        _visit(node[1], paths, filters)
    elif tag in ("and", "or"):
        for operand in node[1]:
            _visit(operand, paths, filters)
    elif tag == "group":
        _visit(node[1], paths, filters)
    elif tag == "chain":
        for operand in node[1]:
            _visit(operand, paths, filters)


def _collect_leaves(text: str) -> list[str]:
    """Every name *text* hands to the evaluator as a path to resolve.

    Walks the parse tree rather than re-running the evaluation: no probe, no
    placeholder namespace, no state to arm.
    """
    collapsed = _collapse_whitespace(text)
    if not collapsed:
        return []
    try:
        ast = _parse(collapsed)
    except _PARSE_ERRORS:
        return []
    leaves: list[str] = []
    _visit(ast, paths=leaves)
    return leaves


def _check_filter(filt: tuple[str, str, tuple[Any, ...], bool]) -> str | None:
    """Why *filt* would be refused at evaluation time, or ``None``."""
    _, name, args, has_parens = filt
    spec = FILTER_TABLE.get(name)
    if spec is None:
        return f"unknown filter '{name}'"
    if has_parens and spec.max_args == 0:
        # Same wording as the evaluator's zero-argument branch in `_apply_filter`.
        return f"{name}: expected '| {name}' with no arguments or trailing tokens"
    if call_form_ok(spec, len(args), has_parens):
        return None
    return f"filter '{name}' used in an unsupported form"


def _evaluator_rejects(text: str) -> str | None:
    """The evaluator's own complaint about how *text* wires its filters.

    Static: the parse tree is checked against ``FILTER_TABLE`` -- the same
    table the dispatcher uses -- so a filter used under an unknown name or in
    an unsupported form is reported by the code that will run it, without a
    probe evaluation. Text that does not parse is not a filter-wiring fault;
    ``_syntax_error`` covers it.
    """
    collapsed = _collapse_whitespace(text)
    if not collapsed:
        return None
    try:
        ast = _parse(collapsed)
    except _PARSE_ERRORS:
        return None
    filters: list[Any] = []
    _visit(ast, filters=filters)
    for filt in filters:
        problem = _check_filter(filt)
        if problem is not None:
            return problem
    return None


_OPERATOR_TOKENS = frozenset({"CMP_OP", "AND", "OR", "NOT"})

# Terminals the parser expects exactly where an operand (``PATH``) or a filter
# name (``FILTER_NAME``) is missing. An operator token that fails while one of
# these is expected lacks an operand; one that fails elsewhere (``not`` right
# after an operand, as in ``inputs.mode not 'done'``) is a plain syntax error.
_OPERAND_EXPECTED = frozenset({"PATH", "FILTER_NAME"})


def _has_incomplete_operand(text: str) -> bool:
    """True when an operator in *text* is missing an operand on either side.

    Reads the parse failure rather than restating the operator table: text
    that ends where an operand was expected (``inputs.a ==``, ``inputs.a and``,
    ``inputs.x |``) fails at the ``$END`` token; an operator or ``|`` where an
    operand or a filter name was expected (``inputs.a == == inputs.b``,
    ``inputs.a || inputs.b``, ``and inputs.x``, ``inputs.a == and``) fails on
    that token. An operator with a filter chain as an operand
    (``inputs.items | length > 0``) has both operands and is a filter
    precedence mistake, and any other failure (arithmetic, a stray character,
    a second literal) is a syntax error; both are reported by ``_syntax_error``.
    """
    stripped = text.strip()
    if not stripped:
        return True
    try:
        _parse(_collapse_whitespace(stripped))
    except UnexpectedToken as exc:
        token_type = str(exc.token.type)
        if token_type == "$END":
            return True
        if token_type in _OPERATOR_TOKENS or token_type == "VBAR":
            return bool(set(exc.expected) & _OPERAND_EXPECTED)
        return False
    except _PARSE_ERRORS:
        return False
    return False


===== ARQUIVO: src/specify_cli/workflows/expressions/filters.py =====
"""The fixed set of pipe filters the workflow expression evaluator supports.

Leaf module: no dependencies on the evaluator, the namespace, or the
diagnostics. Each filter validates its arguments strictly and raises
``ValueError`` naming the problem rather than letting a cryptic error escape
the evaluator and crash the whole run.
"""

from __future__ import annotations

import json
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from types import MappingProxyType
from typing import Any, NoReturn


# -- Custom filters -------------------------------------------------------

def _filter_default(value: Any, default_value: Any = "") -> Any:
    """Return *default_value* when *value* is ``None`` or empty string."""
    if value is None or value == "":
        return default_value
    return value


def _filter_join(value: Any, separator: str = ", ") -> str:
    """Join a list into a string with *separator*.

    Raises ``ValueError`` when *separator* is not a string. Without the guard a
    non-string separator (an authoring mistake like ``| join(5)``) reaches
    ``str.join`` and raises a cryptic ``AttributeError: 'int' object has no
    attribute 'join'`` that escapes the evaluator and crashes the whole run,
    since the engine wraps neither expression evaluation nor ``execute`` in a
    try/except. Mirrors the strict argument handling in ``from_json``.
    """
    if not isinstance(separator, str):
        raise ValueError(
            f"join: expected a string separator, got {type(separator).__name__}"
        )
    if isinstance(value, list):
        return separator.join(str(v) for v in value)
    return str(value)


def _filter_map(value: Any, attr: str) -> list[Any]:
    """Map a list of dicts to a specific attribute.

    Raises ``ValueError`` when *attr* is not a string. Without the guard a
    non-string attribute (an authoring mistake like ``| map(5)``) reaches
    ``attr.split(".")`` and raises a cryptic ``AttributeError: 'int' object has
    no attribute 'split'`` that escapes the evaluator and crashes the whole run,
    since the engine wraps neither expression evaluation nor ``execute`` in a
    try/except. Mirrors the strict argument handling in ``from_json``.
    """
    if not isinstance(attr, str):
        raise ValueError(
            f"map: expected a string attribute name, got {type(attr).__name__}"
        )
    if isinstance(value, list):
        result = []
        for item in value:
            if isinstance(item, dict):
                # Support dot notation: "result.status" → item["result"]["status"]
                parts = attr.split(".")
                v = item
                for part in parts:
                    if isinstance(v, dict):
                        v = v.get(part)
                    else:
                        v = None
                        break
                result.append(v)
            else:
                result.append(item)
        return result
    return []


def _filter_contains(value: Any, substring: Any) -> bool:
    """Check if a string or list contains *substring*.

    For a string *value*, *substring* must itself be a string: ``x in y`` on a
    string requires a string left operand, so a non-string argument (an
    authoring mistake like ``| contains(5)``) would otherwise raise a cryptic
    ``TypeError`` that escapes the evaluator and crashes the whole run, since
    the engine wraps neither expression evaluation nor ``execute`` in a
    try/except. Raise a ``ValueError`` naming the problem instead, mirroring the
    strict argument handling in ``from_json``. For a list *value*, membership of
    any element type is legitimate (``5 in [1, 2, 5]``), so that branch is left
    unguarded.
    """
    if isinstance(value, str):
        if not isinstance(substring, str):
            raise ValueError(
                "contains: expected a string argument when the value is a "
                f"string, got {type(substring).__name__}"
            )
        return substring in value
    if isinstance(value, list):
        return substring in value
    return False


def _reject_json_constant(value: str) -> NoReturn:
    """Reject the non-JSON numeric constants accepted by Python's decoder."""
    raise ValueError(f"from_json: invalid JSON constant: {value}")


def _filter_from_json(value: Any) -> Any:
    """Parse a JSON string into a typed value (list/dict/scalar).

    Raises ``ValueError`` on non-string input or invalid JSON — a parse
    failure here means the pipeline wiring is wrong, and silently
    passing the unparsed value through would hide it.
    """
    if not isinstance(value, str):
        raise ValueError(
            f"from_json: expected a JSON string, got {type(value).__name__}"
        )
    try:
        return json.loads(value, parse_constant=_reject_json_constant)
    except json.JSONDecodeError as exc:
        raise ValueError(f"from_json: invalid JSON: {exc}") from exc


def _filter_upper(value: Any) -> str:
    """Return *value* uppercased.

    Raises ``ValueError`` on non-string input. Without the guard a non-string
    value (an authoring mistake like ``| upper`` on a shell exit code) would
    reach ``str.upper`` and raise a cryptic ``AttributeError`` that escapes the
    evaluator and crashes the whole run, since the engine wraps neither
    expression evaluation nor ``execute`` in a try/except. Silently coercing
    with ``str(value).upper()`` is rejected for the same reason ``from_json``
    does not coerce: a type mismatch here means the pipeline is wired to the
    wrong variable, and rendering ``"0"`` for an int hides that.
    """
    if not isinstance(value, str):
        raise ValueError(f"upper: expected a string value, got {type(value).__name__}")
    return value.upper()


def _filter_lower(value: Any) -> str:
    """Return *value* lowercased.

    Raises ``ValueError`` on non-string input, for the same reason and with the
    same trade-off as ``upper``: a type mismatch means the pipeline is wired to
    the wrong variable, and coercing would hide it.
    """
    if not isinstance(value, str):
        raise ValueError(f"lower: expected a string value, got {type(value).__name__}")
    return value.lower()


def _filter_split(value: Any, separator: str) -> list[str]:
    """Split *value* on *separator* into a list of strings.

    The single-argument ``split(sep)`` form is the only one supported; there is
    no maxsplit, because a partial split has no obvious meaning in a workflow
    expression and an unused parameter is an authoring mistake worth reporting.

    Raises ``ValueError`` when *value* is not a string, *separator* is not a
    string, or *separator* is empty. Without those guards a non-string argument
    reaches ``str.split`` and raises a cryptic ``TypeError``, and an empty
    separator raises the bare ``ValueError: empty separator`` — neither names
    the filter, and both escape the evaluator and crash the whole run, mirroring
    the strict argument handling in ``join`` and ``map``. An empty separator has
    no meaning anyway: ``str.split("")`` is an error in Python, so it is an
    authoring mistake rather than a valid edge case.
    """
    if not isinstance(value, str):
        raise ValueError(f"split: expected a string value, got {type(value).__name__}")
    if not isinstance(separator, str):
        raise ValueError(
            f"split: expected a string separator, got {type(separator).__name__}"
        )
    if separator == "":
        raise ValueError("split: separator must not be empty")
    return value.split(separator)


def _filter_length(value: Any) -> int:
    """Return the length of a list or string.

    Follows Jinja2's ``length``, which also counts characters in a string. The
    two supported input types are exactly ``list`` and ``str``: dicts are
    excluded even though ``len()`` accepts them, because a mapping's length is
    rarely what a workflow author means by ``length`` and accepting it would
    make ``{{ obj | length }}`` silently return a key count for one shape and a
    value count for another. Other types (notably ``bool`` and ``None``) are
    authoring mistakes and raise rather than coercing to 0.
    """
    if isinstance(value, (list, str)):
        return len(value)
    raise ValueError(
        "length: expected a list or string, got "
        f"{type(value).__name__} (mappings are not supported)"
    )


def _filter_to_json(value: Any) -> str:
    """Serialize *value* to a JSON string — the inverse of ``from_json``.

    Serialization is pinned to ``sort_keys=True`` and ``ensure_ascii=False`` so
    the output is byte-stable across runs, platforms, and dict insertion order.
    It is why these flags are not left to the default: the default key order
    varies with insertion order and escapes non-ASCII as ``\\uXXXX``, so the
    same workflow would emit different bytes on different runs and hand
    downstream tools mangled text. Determinism buys *reproducibility* — the same
    value always serializes identically — and nothing more. It does not make the
    result safe to pass through a shell: expression interpolation adds no
    quoting or escaping, so JSON quotes and metacharacters are still interpreted
    by whatever runs the ``run`` field. Interpolate unconstrained JSON into a
    shell step only when you have constrained what it can contain; see the
    "Interpolation and shell safety" section of
    https://github.github.io/spec-kit/workflows/expressions.html#interpolation-and-shell-safety.

    Raises ``ValueError`` when *value* is not JSON-serializable, chained from
    the underlying error so the offending type stays visible. ``allow_nan=False``
    is what makes that true for non-finite floats: ``json.dumps`` would
    otherwise emit bare ``NaN``/``Infinity``/``-Infinity``, none of which is
    valid JSON, and hand downstream parsers a string they must reject.

    Mapping keys must be strings, which is what JSON objects have anyway.
    ``_check_json_keys`` enforces that before ``json.dumps`` is reached, so a
    non-string key is reported as the authoring mistake it is rather than
    surfacing as an ordering ``TypeError`` from ``sort_keys=True`` (mixed key
    types) or as silent ``1`` → ``"1"`` coercion that collides with an existing
    ``"1"`` key.

    Unpaired surrogates accepted by ``from_json`` cannot be encoded as UTF-8,
    so they are escaped as JSON ``\\uXXXX`` sequences after serialization.
    The result remains valid JSON and round-trips through ``from_json``, while
    every ordinarily UTF-8-encodable non-ASCII character remains readable.
    """
    _check_json_keys(value)
    try:
        text = json.dumps(value, sort_keys=True, ensure_ascii=False, allow_nan=False)
        return text.encode("utf-8", "backslashreplace").decode("utf-8")
    except (TypeError, ValueError) as exc:
        raise ValueError(f"to_json: value is not JSON-serializable: {exc}") from exc


def _check_json_keys(value: Any) -> None:
    """Raise ``ValueError`` if any mapping reachable from *value* has a
    non-string key.

    Walked iteratively with a ``seen`` set: a self-referential structure is
    skipped rather than recursed into, so the circular reference stays for
    ``json.dumps`` to report with its own clearer message instead of the walk
    exhausting the stack first.
    """
    seen: set[int] = set()
    stack: list[Any] = [value]
    while stack:
        item = stack.pop()
        if isinstance(item, dict):
            if id(item) in seen:
                continue
            seen.add(id(item))
            for key, sub_value in item.items():
                if not isinstance(key, str):
                    raise ValueError(
                        "to_json: mapping keys must be strings, got "
                        f"{type(key).__name__}: {key!r}"
                    )
                stack.append(sub_value)
        elif isinstance(item, (list, tuple)):
            if id(item) in seen:
                continue
            seen.add(id(item))
            stack.extend(item)


# -- The filter table ------------------------------------------------------
#
# One entry per filter: the function, the call forms it accepts, and the usage
# text the error messages advertise. ``_REGISTERED_FILTERS`` and the
# "expected one of ..." sentence are derived from this table, so a new
# filter is one row here — not a row here, a branch in the dispatcher and a
# second edit to the message. The table order is the order the message lists.

@dataclass(frozen=True)
class FilterSpec:
    """One pipe filter and the number of explicit arguments it accepts."""

    function: Callable[..., Any]
    min_args: int
    max_args: int
    # Built-in diagnostics historically used hand-written examples. Keep the
    # override so the arity refactor does not alter established messages.
    usage: str = ""


# Largest number of explicit arguments a custom filter may accept. Manifests and
# registry records are untrusted, and usage text is built per argument.
MAX_FILTER_ARGS = 16

ARG_BOUNDS_RULE = f"integers with 0 <= min_args <= max_args <= {MAX_FILTER_ARGS}"


def valid_arg_bounds(min_args: Any, max_args: Any) -> bool:
    """Whether *min_args*/*max_args* are acceptable custom-filter argument bounds."""
    return (
        not isinstance(min_args, bool) and not isinstance(max_args, bool)
        and isinstance(min_args, int) and isinstance(max_args, int)
        and 0 <= min_args <= max_args <= MAX_FILTER_ARGS
    )


def format_filter_usage(name: str, min_args: int, max_args: int) -> str:
    """Return generic usage text for a filter's argument bounds."""
    if min_args == max_args == 0:
        return name
    if min_args == 0 and max_args == 1:
        return f"{name} or {name}('x')"
    if min_args == max_args == 1:
        return f"{name}('arg1')"
    args = ", ".join(f"arg{i}" for i in range(1, max_args + 1))
    call = f"{name}({args})"
    return f"{name} or {call}" if min_args == 0 else call


def call_form_ok(spec: FilterSpec, arg_count: int, has_parens: bool) -> bool:
    """Whether a call with *arg_count* arguments is valid for *spec*.

    The bare form (``| name``) is valid when no argument is required. A
    parenthesized call needs at least one argument, within the filter's bounds,
    so ``| name()`` is never valid. Shared by evaluation and static validation
    so the two cannot disagree.
    """
    if has_parens:
        return max(1, spec.min_args) <= arg_count <= spec.max_args
    return spec.min_args == 0


FILTER_TABLE: dict[str, FilterSpec] = {
    "default": FilterSpec(_filter_default, 0, 1, "default or default('x')"),
    "join": FilterSpec(_filter_join, 1, 1, "join('sep')"),
    "map": FilterSpec(_filter_map, 1, 1, "map('attr')"),
    "contains": FilterSpec(_filter_contains, 1, 1, "contains('s')"),
    "split": FilterSpec(_filter_split, 1, 1, "split('sep')"),
    "from_json": FilterSpec(_filter_from_json, 0, 0, "from_json"),
    "upper": FilterSpec(_filter_upper, 0, 0, "upper"),
    "lower": FilterSpec(_filter_lower, 0, 0, "lower"),
    "length": FilterSpec(_filter_length, 0, 0, "length"),
    "to_json": FilterSpec(_filter_to_json, 0, 0, "to_json"),
}

BUILTIN_FILTERS: Mapping[str, FilterSpec] = MappingProxyType(dict(FILTER_TABLE))
_REGISTERED_FILTERS: tuple[str, ...] = tuple(BUILTIN_FILTERS)


def _expected_filters() -> str:
    """Build the expected-filter diagnostic from the live registry."""
    usages = [
        spec.usage or format_filter_usage(name, spec.min_args, spec.max_args)
        for name, spec in FILTER_TABLE.items()
    ]
    if not usages:
        return "expected one of no filters"
    if len(usages) == 1:
        return f"expected one of {usages[0]}"
    return "expected one of " + ", ".join(usages[:-1]) + ", or " + usages[-1]


def register_custom_filter(
    name: str, function: Callable[..., Any], min_args: int = 0, max_args: int = 0
) -> None:
    """Register a project function in the process-local filter table."""
    import re

    if not isinstance(name, str) or re.fullmatch(r"[a-z_][a-z0-9_]*", name) is None:
        raise ValueError(
            f"Invalid custom filter name {name!r}: expected a lowercase identifier"
        )
    if name in BUILTIN_FILTERS:
        raise KeyError(f"Filter '{name}' is a built-in filter")
    if name in FILTER_TABLE:
        raise KeyError(f"Filter '{name}' is already registered")
    if not callable(function):
        raise TypeError(f"Custom filter '{name}' handler must be callable")
    if not valid_arg_bounds(min_args, max_args):
        raise ValueError(
            f"Invalid argument bounds for custom filter '{name}': expected {ARG_BOUNDS_RULE}"
        )

    def normalized(value: Any, *args: Any) -> Any:
        try:
            return function(value, *args)
        except Exception as exc:  # noqa: BLE001 - custom code boundary
            raise ValueError(f"{name}: {exc}") from exc

    FILTER_TABLE[name] = FilterSpec(
        normalized, min_args, max_args,
        format_filter_usage(name, min_args, max_args),
    )


def unregister_custom_filter(name: str) -> None:
    """Remove one project filter when a package registration is rolled back."""
    if name not in BUILTIN_FILTERS:
        FILTER_TABLE.pop(name, None)


def unregister_custom_filters() -> None:
    """Restore the built-in filter table."""
    for name in tuple(FILTER_TABLE):
        unregister_custom_filter(name)


===== ARQUIVO: src/specify_cli/workflows/expressions/namespace.py =====
"""Namespace construction and dot-path resolution for workflow expressions.

Leaf module: no dependencies on the evaluator, the filters, or the
diagnostics. ``_INDEXED_SEGMENT`` is the one definition of an indexed path
segment; both ``_resolve_dot_path`` and the condition diagnostics read it from
here so widening what indexing accepts cannot leave them disagreeing.
"""

from __future__ import annotations

import re
from typing import Any


# The one definition of an indexed path segment. _resolve_dot_path matches
# against it, and the condition gate below reuses it rather than describing the
# same shape a second time, so widening what indexing accepts cannot leave the
# evaluator and the gate disagreeing.
_INDEXED_SEGMENT = re.compile(r"^([\w-]+)\[(-?\d+(?:\]\[-?\d+)*)\]$")

_PLAIN_SEGMENT = re.compile(r"^[\w-]+$")


def _resolve_dot_path(obj: Any, path: str) -> Any:
    """Resolve a dotted path like ``steps.specify.output.file`` against *obj*.

    Supports dict key access and repeated list indices, including negative
    indices. An invalid single index retains the legacy ``None`` result.
    """
    parts = path.split(".")
    current = obj
    for part in parts:
        idx_match = _INDEXED_SEGMENT.match(part)
        if idx_match:
            key, suffix = idx_match.groups()
            if not isinstance(current, dict):
                return None
            current = current.get(key)
            indexes = suffix.split("][")
            for index in indexes:
                idx = int(index)
                if len(indexes) == 1 and (
                    not isinstance(current, list) or not -len(current) <= idx < len(current)
                ):
                    return None
                if not isinstance(current, list):
                    raise TypeError(f"Cannot index a non-list value in {part!r}")
                current = current[idx]
        elif isinstance(current, dict):
            current = current.get(part)
        else:
            return None
        if current is None:
            return None
    return current


def _build_namespace(context: Any) -> dict[str, Any]:
    """Build the variable namespace from a StepContext."""
    ns: dict[str, Any] = {}
    if hasattr(context, "inputs"):
        ns["inputs"] = context.inputs or {}
    if hasattr(context, "steps"):
        ns["steps"] = context.steps or {}
    if hasattr(context, "item"):
        ns["item"] = context.item
    if hasattr(context, "fan_in"):
        ns["fan_in"] = context.fan_in or {}
    # Engine-managed runtime metadata. Always present (even outside a
    # run) so templates referencing it never error: `run_id` falls back
    # to an empty string when no run is active (dry-run, validation,
    # ad-hoc evaluator usage). The value is the same one Spec Kit
    # prints as `Run ID:` at the end of `workflow run` — auto-generated
    # runs use an 8-character uuid4 hex; operator-supplied ids may be
    # any alphanumeric string with hyphens or underscores.
    run_id = getattr(context, "run_id", None) or ""
    workflow_dir = getattr(context, "workflow_dir", None) or ""
    ns["context"] = {"run_id": run_id, "workflow_dir": workflow_dir}
    return ns


# The roots _build_namespace supplies. A reference to anything else resolves to
# None, so a correction built on one turns a truthy condition false.
_NAMESPACE_ROOTS = ("inputs", "steps", "item", "fan_in", "context")


def _is_path_segment(segment: str) -> bool:
    """Whether _resolve_dot_path can walk *segment*: a name, or a name it indexes."""
    return bool(_PLAIN_SEGMENT.match(segment) or _INDEXED_SEGMENT.match(segment))


===== ARQUIVO: src/specify_cli/workflows/expressions/operators.py =====
"""Comparison and membership semantics for workflow expressions.

Leaf module: no dependencies on the evaluator, the namespace, or the filters,
so an alternative engine can reuse these operators unchanged.
"""

from __future__ import annotations

from typing import Any


def _coerce_number(value: Any) -> Any:
    """Return *value* as int/float if it is a numeric string, else unchanged."""
    if isinstance(value, str):
        try:
            return float(value) if "." in value else int(value)
        except ValueError:
            return value
    return value


def _is_number(value: Any) -> bool:
    """Return True for int/float values, excluding ``bool`` (a subclass of ``int``)."""
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _coerce_numeric_pair(left: Any, right: Any) -> tuple[Any, Any]:
    """Return both operands as numbers if both look numeric, else unchanged.

    Coercing only when *both* convert keeps a numeric string paired with a
    plain string as two strings, rather than an int-vs-str mismatch.
    Leaving ``bool`` values uncoerced keeps boolean comparisons aligned with
    Python's semantics: ``"0" == False`` and ``"1" == True`` are ``False``,
    ``True == 1`` remains ``True``, and ordering a string against a boolean
    (such as ``"2" > True``) raises ``TypeError`` and yields ``False``.
    """
    cl, cr = _coerce_number(left), _coerce_number(right)
    if _is_number(cl) and _is_number(cr):
        return cl, cr
    return left, right


def _safe_equals(left: Any, right: Any, *, negate: bool) -> bool:
    """Evaluate ``left == right`` (or ``!=``) with the same numeric coercion
    as the ordering operators.

    Without it, a numeric string such as captured stdout ``"10"`` was both
    ``>= 10`` and ``<= 10`` but not ``== 10``.
    """
    left, right = _coerce_numeric_pair(left, right)
    equal = left == right
    return not equal if negate else equal


def _safe_membership(left: Any, right: Any, *, negate: bool) -> bool:
    """Safely evaluate ``left in right`` (or ``not in``) without crashing.

    ``left in right`` raises ``TypeError`` whenever the operands don't support
    membership testing — most commonly a non-iterable right operand (``None``,
    an int, a bool), but also cases like an unhashable ``left`` against a set.
    In every such case the membership relation is undefined, so treat it as
    ``False`` (``not in`` as ``True``) rather than leaking the error out of the
    evaluator and crashing the whole workflow. Mirrors the graceful
    ``TypeError`` handling in ``_safe_compare`` for the ordering operators, and
    generalizes the previous ``right is not None`` guard to any operand pair
    that can't be membership-tested.
    """
    try:
        contained = left in right
    except TypeError:
        contained = False
    return not contained if negate else contained


def _safe_compare(left: Any, right: Any, op: str) -> bool:
    """Compare two values for ordering, coercing numeric strings when possible.

    Numeric coercion is applied only when *both* operands look numeric, so a
    pair like ``"10"`` and ``"9"`` compares as numbers (10 > 9). When either
    side is a non-numeric string, both fall back to their original values and
    are compared directly -- so ordinary strings (dates, semver-ish tags,
    names) compare lexicographically the way Python does, instead of every
    such comparison silently returning ``False`` after a failed int()/float()
    coercion. A genuinely incomparable pair (e.g. number vs non-numeric string)
    raises ``TypeError`` and yields ``False``.
    """
    left, right = _coerce_numeric_pair(left, right)
    try:
        if op == ">":
            return left > right  # type: ignore[operator]
        if op == "<":
            return left < right  # type: ignore[operator]
        if op == ">=":
            return left >= right  # type: ignore[operator]
        if op == "<=":
            return left <= right  # type: ignore[operator]
    except TypeError:
        return False
    return False


===== ARQUIVO: src/specify_cli/workflows/expressions/template.py =====
"""Quote- and bracket-aware string scanners used by the expression evaluator.

Leaf module: pure string/token scanning only, no evaluation. The evaluator and
the condition diagnostics share these so a validator cannot disagree with the
substitution it is predicting.
"""

from __future__ import annotations



def _is_single_expression(stripped: str) -> bool:
    """True when *stripped* is exactly one top-level ``{{ ... }}`` block.

    Scans the block body for a ``}}`` that would close it early, ignoring any
    braces inside string literals. This keeps a lone expression whose string
    argument contains a literal ``{{`` or ``}}`` (e.g.
    ``{{ inputs.text | contains('}}') }}``) on the typed fast path, while
    ``{{ a }} {{ b }}`` and ``{{ a }}{{ b }}`` are correctly seen as
    multi-expression.

    A regex span check cannot decide this: the pattern's non-greedy body stops
    at the first ``}}``, so a literal ``}}`` inside a string argument would be
    mistaken for the closing delimiter (issue #3208, follow-up review).
    """
    if not (stripped.startswith("{{") and stripped.endswith("}}")):
        return False
    inner = stripped[2:-2]
    if not inner.strip():
        return False
    quote: str | None = None
    i = 0
    n = len(inner)
    while i < n:
        ch = inner[i]
        if quote is not None:
            if ch == quote:
                quote = None
        elif ch in ("'", '"'):
            quote = ch
        elif ch == "}" and i + 1 < n and inner[i + 1] == "}":
            # A ``}}`` outside quotes closes the first block early.
            return False
        i += 1
    return True


def _find_block_close(text: str, start: int) -> int:
    """Index of the ``}}`` closing the block opened by the ``{{`` at *start*, or -1.

    Quote-aware, so a literal ``}}`` inside a string argument
    (``{{ inputs.text | default('}}') }}``) does not close the block early --
    the same rule ``_is_single_expression`` applies. Shared with
    ``condition_is_never_evaluated`` so the validator cannot disagree with the
    substitution it is predicting.
    """
    quote: str | None = None
    i = start + 2
    n = len(text)
    while i < n:
        ch = text[i]
        if quote is not None:
            if ch == quote:
                quote = None
        elif ch in ("'", '"'):
            quote = ch
        elif ch == "}" and i + 1 < n and text[i + 1] == "}":
            return i
        i += 1
    return -1


def _first_unclosable_block(text: str) -> str | None:
    """How ``_interpolate_expressions`` will fail on the first block it cannot
    close with the quote-aware scan, or ``None`` when every block closes.

    Returns ``"evaluated"`` when a raw ``}}`` still follows the opener -- the
    interpolator falls back to it and evaluates the truncated body, which reaches
    the filter parser and raises ``ValueError``. Returns ``"verbatim"`` when no
    ``}}`` follows at all -- the tail is emitted unchanged, so it survives into the
    result as truthy text.

    Walks blocks exactly the way ``_interpolate_expressions`` does, continuing past
    each block that *does* close. Checking only the first opener let a later
    unterminated block through both validators: ``{{ true }} and {{ inputs.ready``
    closes its first block, so the scan stopped and reported no fault, while
    interpolation leaves ``and {{ inputs.ready`` in the result and ``bool()`` makes
    the condition always true.
    """
    i = 0
    while True:
        start = text.find("{{", i)
        if start == -1:
            return None
        close = _find_block_close(text, start)
        if close == -1:
            return "evaluated" if text.find("}}", start + 2) != -1 else "verbatim"
        i = close + 2


def _split_top_level(text: str, sep: str) -> list[str]:
    """Split *text* on each occurrence of *sep* that lies outside any quoted
    string or nested brackets.

    Used to break a filter chain (``a | map('x') | join(',')``) into its
    individual filter segments without splitting on a ``|`` that appears inside
    a quoted argument. Each returned segment is a slice at a top-level
    boundary, so the quote/bracket scan restarts cleanly on the remainder.
    """
    parts: list[str] = []
    start = 0
    while True:
        idx = _find_top_level(text[start:], sep)
        if idx == -1:
            parts.append(text[start:])
            return parts
        parts.append(text[start:start + idx])
        start += idx + len(sep)


def _find_top_level(text: str, token: str) -> int:
    """Return the index of the first occurrence of *token* in *text* that lies
    outside any quoted string or nested bracket, or ``-1`` if there is none.

    Used so operator/keyword splitting (``and``/``or``/``in``/comparisons) does
    not match a separator that appears *inside* a quoted operand -- e.g. the
    ``and`` in ``mode == 'read and write'`` or the ``or`` in ``'approve or reject'``.
    """
    quote: str | None = None
    depth = 0
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if quote is not None:
            if ch == quote:
                quote = None
        elif ch in ("'", '"'):
            quote = ch
        elif ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth = max(0, depth - 1)
        elif depth == 0 and text.startswith(token, i):
            return i
        i += 1
    return -1


def _collapse_whitespace(text: str) -> str:
    """Strip *text* and turn each run of whitespace outside a quoted string into
    one space.

    The operator scans below match word operators by their surrounding spaces
    (``" or "``, ``" not in "``, ``expr.startswith("not ")``), so an operator
    next to a newline or tab was never found. A condition wrapped across lines
    in YAML keeps those newlines -- a ``|`` block scalar keeps every one, and a
    ``>`` folded scalar keeps the break before a more-indented continuation
    line -- so ``{{ inputs.a or\\n   inputs.b }}`` was resolved as one dot path,
    came back ``None``, and read false with no error. Jinja2 treats any
    whitespace between tokens alike; so does this, while quoted operands keep
    their text exactly.
    """
    out: list[str] = []
    quote: str | None = None
    pending_space = False
    for ch in text.strip():
        if quote is not None:
            out.append(ch)
            if ch == quote:
                quote = None
        elif ch.isspace():
            pending_space = True
        else:
            if pending_space:
                out.append(" ")
                pending_space = False
            if ch in ("'", '"'):
                quote = ch
            out.append(ch)
    return "".join(out)


def _strip_stray_delimiters(text: str) -> str:
    """Remove every ``{{``/``}}`` that lies outside a quoted operand.

    Quote-aware for the same reason the rest of this module is: ``inputs.x == '}}'``
    holds a delimiter as *data*, and a blanket ``re.sub`` would eat it and change
    what the corrected condition compares against. Whitespace orphaned by a removed
    delimiter collapses to one separator so the suggestion still reads as an
    expression; whitespace inside a quoted operand is never touched.

    ``_find_top_level`` cannot serve here: it counts ``{`` and ``}`` as bracket
    depth, so it never reports a ``{{`` as a top-level token at all.
    """
    out: list[str] = []
    quote: str | None = None
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if quote is not None:
            out.append(ch)
            if ch == quote:
                quote = None
            i += 1
            continue
        if ch in ("'", '"'):
            quote = ch
            out.append(ch)
            i += 1
            continue
        if text.startswith("{{", i) or text.startswith("}}", i):
            i += 2
            while i < n and text[i].isspace():
                i += 1
            while out and out[-1].isspace():
                out.pop()
            out.append(" ")
            continue
        out.append(ch)
        i += 1
    return "".join(out)


===== ARQUIVO: src/specify_cli/workflows/function/__init__.py =====
"""Workflow function domain and ``specify workflow function`` commands."""

from __future__ import annotations

import typer

function_app = typer.Typer(
    name="function", help="Manage workflow expression functions", add_completion=False
)


def register(app: typer.Typer) -> None:
    from . import command_add  # noqa: F401
    from . import command_list  # noqa: F401
    from . import command_remove  # noqa: F401

    app.add_typer(function_app, name="function")


from ._domain import (  # noqa: E402
    FunctionExport,
    FunctionManifest,
    FunctionRegistry,
    WorkflowFunctionError,
    parse_function_manifest,
)
from .loader import load_workflow_functions  # noqa: E402

__all__ = [
    "FunctionExport",
    "FunctionManifest",
    "FunctionRegistry",
    "WorkflowFunctionError",
    "function_app",
    "load_workflow_functions",
    "parse_function_manifest",
    "register",
]


===== ARQUIVO: src/specify_cli/workflows/function/_domain.py =====
"""Domain models and persistence for installed workflow functions."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import yaml

from .._package_registry import PackageRegistry
from ..expressions.filters import ARG_BOUNDS_RULE, format_filter_usage, valid_arg_bounds
from ..step.installer import StepInstallError, validate_step_id


class WorkflowFunctionError(ValueError):
    """A user-facing workflow function manifest, loader, or install error."""


@dataclass(frozen=True)
class FunctionExport:
    name: str
    handler: str
    min_args: int = 0
    max_args: int = 0
    description: str = ""

    @property
    def usage(self) -> str:
        return format_filter_usage(self.name, self.min_args, self.max_args)


@dataclass(frozen=True)
class FunctionManifest:
    id: str
    name: str = ""
    version: str = "0.0.0"
    description: str = ""
    exports: tuple[FunctionExport, ...] = ()


_RESERVED_FUNCTION_IDS = frozenset({".cache", "function-registry.json"})
_FUNCTION_NAME_RE = re.compile(r"^[a-z_][a-z0-9_]*$")
_HANDLER_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")


def _validate_function_id(value: str) -> None:
    try:
        validate_step_id(value)
    except StepInstallError as exc:
        raise WorkflowFunctionError(str(exc).replace("step id", "function id")) from exc
    if value.lower() in _RESERVED_FUNCTION_IDS:
        raise WorkflowFunctionError(f"Invalid function id '{value}': reserved name")


def _string(data: dict[str, Any], key: str, default: str = "") -> str:
    value = data.get(key, default)
    if not isinstance(value, str):
        raise WorkflowFunctionError(f"function.yml '{key}' must be a string")
    return value


def _unknown_keys(mapping: dict[Any, Any], allowed: set[str]) -> list[str]:
    """Sorted text of the keys outside *allowed*.

    YAML mapping keys can be any scalar, so they are stringified before they
    are sorted or joined into a message.
    """
    return sorted(str(key) for key in mapping.keys() - allowed)


def parse_function_manifest(text: str, expected_id: str | None = None) -> FunctionManifest:
    """Parse the strict ``function.yml`` schema without importing code."""
    try:
        raw = yaml.safe_load(text)
    except yaml.YAMLError as exc:
        raise WorkflowFunctionError(f"Invalid function.yml: {exc}") from exc
    if not isinstance(raw, dict):
        raise WorkflowFunctionError("function.yml must be a YAML mapping")
    allowed = {"id", "name", "version", "description", "functions"}
    unknown = _unknown_keys(raw, allowed)
    if unknown:
        raise WorkflowFunctionError(f"function.yml contains unknown key(s): {', '.join(unknown)}")
    function_id = raw.get("id")
    if not isinstance(function_id, str) or not function_id:
        raise WorkflowFunctionError("function.yml is missing required 'id'")
    _validate_function_id(function_id)
    if expected_id is not None and function_id != expected_id:
        raise WorkflowFunctionError(
            f"function.yml id ({function_id!r}) does not match function ID ({expected_id!r})"
        )
    functions = raw.get("functions")
    if not isinstance(functions, list) or not functions:
        raise WorkflowFunctionError("function.yml 'functions' must be a non-empty list")
    exports: list[FunctionExport] = []
    seen: set[str] = set()
    for index, item in enumerate(functions):
        if not isinstance(item, dict):
            raise WorkflowFunctionError(f"function.yml function at index {index} must be a mapping")
        allowed_export = {"name", "handler", "min_args", "max_args", "description"}
        unknown_export = _unknown_keys(item, allowed_export)
        if unknown_export:
            raise WorkflowFunctionError(
                f"function.yml function at index {index} contains unknown key(s): {', '.join(unknown_export)}"
            )
        name = item.get("name")
        handler = item.get("handler")
        if not isinstance(name, str) or _FUNCTION_NAME_RE.fullmatch(name) is None:
            raise WorkflowFunctionError(
                f"function.yml function at index {index} has invalid name {name!r}"
            )
        if name in seen:
            raise WorkflowFunctionError(f"function.yml declares function '{name}' more than once")
        seen.add(name)
        if not isinstance(handler, str) or _HANDLER_RE.fullmatch(handler) is None:
            raise WorkflowFunctionError(
                f"function.yml function '{name}' has invalid handler {handler!r}"
            )
        minimum = item.get("min_args", 0)
        maximum = item.get("max_args", 0)
        if not valid_arg_bounds(minimum, maximum):
            raise WorkflowFunctionError(
                f"function.yml function '{name}' has invalid argument bounds: "
                f"expected {ARG_BOUNDS_RULE}"
            )
        description = item.get("description", "")
        if not isinstance(description, str):
            raise WorkflowFunctionError(f"function.yml function '{name}' description must be a string")
        exports.append(FunctionExport(name, handler, minimum, maximum, description))
    return FunctionManifest(
        function_id,
        _string(raw, "name"),
        _string(raw, "version", "0.0.0"),
        _string(raw, "description"),
        tuple(exports),
    )


class FunctionRegistry(PackageRegistry):
    """Persistent metadata for packages under ``workflows/functions``."""

    REGISTRY_FILE = "function-registry.json"
    RECORDS_KEY = "functions"
    DIRECTORY = "functions"
    LABEL = "function"
    ERROR = WorkflowFunctionError

    @property
    def functions_dir(self) -> Path:
        return self.base_dir


===== ARQUIVO: src/specify_cli/workflows/function/command_add.py =====
"""CLI for installing workflow function packages."""

from __future__ import annotations

from pathlib import Path
from typing import Annotated

from .. import _archive_install as archive
from .. import _commands as cli
from . import function_app
from . import installer


def _install_from_url(project_root: Path, function_id: str, url: str, force: bool) -> dict:
    """Install a function package archive from a direct URL."""
    return archive.install_from_archive_url(
        archive.ArchiveRequest(project_root, function_id, url, force),
        installer._function_spec(),
        archive.ArchiveHooks(
            preflight=lambda root, fid, force: installer.check_installable(
                root, fid, force=force
            ),
            resolve_root=lambda extracted: installer.resolve_package_root(extracted),
            install=lambda root, fid, package, force: installer.install_function_package(
                root, fid, package, source="url", force=force
            ),
        ),
    )


@function_app.command("add")
def workflow_function_add(
    function_id: str = cli.typer.Argument(..., help="Function package ID"),
    dev: Annotated[str | None, cli.typer.Option("--dev", help="Install from a local package directory")] = None,
    from_url: Annotated[str | None, cli.typer.Option("--from", help="Install from an archive URL")] = None,
    force: bool = cli.typer.Option(False, "--force", help="Replace an existing installation"),
):
    """Install project workflow expression functions."""
    project_root = cli._require_specify_project()
    if (dev is None) == (from_url is None):
        cli.console.print("[red]Error:[/red] exactly one of --dev or --from is required")
        raise cli.typer.Exit(1)
    try:
        if dev is not None:
            source = Path(dev).expanduser()
            if source.is_symlink() or not source.is_dir():
                raise installer.WorkflowFunctionError(
                    f"--dev source must be a directory: '{source}'"
                )
            installer.install_function_package(
                project_root, function_id, source, source="local", force=force
            )
        else:
            _install_from_url(project_root, function_id, from_url or "", force)
    except installer.WorkflowFunctionError as exc:
        cli._print_package_error(exc)
        raise cli.typer.Exit(1) from exc
    cli.console.print(
        f"[green]✓[/green] Workflow function package '{cli._escape_markup(function_id)}' installed"
    )


===== ARQUIVO: src/specify_cli/workflows/function/command_list.py =====
"""CLI for listing installed workflow function metadata."""

from __future__ import annotations

import json

from .. import _commands as cli
from . import function_app
from ._domain import FunctionRegistry
from ..expressions.filters import format_filter_usage, valid_arg_bounds


@function_app.command("list")
def workflow_function_list(
    json_output: bool = cli.typer.Option(False, "--json", help="Emit machine-readable JSON")
):
    """List installed workflow functions without importing package code."""
    project_root = cli._require_specify_project()
    registry = FunctionRegistry(project_root)
    installed = registry.list()
    rows = []
    for function_id in sorted(installed):
        metadata = installed[function_id]
        if not isinstance(metadata, dict):
            continue
        functions = []
        for item in metadata.get("functions", []):
            if not isinstance(item, dict):
                continue
            name = item.get("name", "")
            minimum = item.get("min_args", 0)
            maximum = item.get("max_args", 0)
            if not valid_arg_bounds(minimum, maximum):
                minimum, maximum = 0, 0
            functions.append({
                "name": name,
                "handler": item.get("handler", ""),
                "min_args": minimum,
                "max_args": maximum,
                "description": item.get("description", ""),
                "usage": format_filter_usage(name, minimum, maximum),
            })
        rows.append({
            "id": function_id,
            "name": metadata.get("name", function_id),
            "version": metadata.get("version", "0.0.0"),
            "source": metadata.get("source", ""),
            "description": metadata.get("description", ""),
            "functions": functions,
        })
    if json_output:
        print(json.dumps(rows, ensure_ascii=False))
        return
    cli.console.print("\n[bold cyan]Installed Workflow Functions:[/bold cyan]\n")
    if not rows:
        cli.console.print("[yellow]No workflow functions installed.[/yellow]")
        return
    for row in rows:
        cli.console.print(
            f"  • [bold]{cli._escape_markup(str(row['name']))}[/bold] "
            f"({cli._escape_markup(str(row['id']))}) v{cli._escape_markup(str(row['version']))}"
        )
        for function in row["functions"]:
            cli.console.print(
                f"    - {cli._escape_markup(str(function['usage']))}: "
                f"{cli._escape_markup(str(function['description']))}"
            )


===== ARQUIVO: src/specify_cli/workflows/function/command_remove.py =====
"""CLI for removing installed workflow function packages."""

from __future__ import annotations

from .. import _commands as cli
from .. import _package_install as package_install
from . import function_app
from ._domain import FunctionRegistry, WorkflowFunctionError, _validate_function_id
from .installer import _function_install_transaction, _function_spec


@function_app.command("remove")
def workflow_function_remove(
    function_id: str = cli.typer.Argument(..., help="Function package ID to remove")
):
    """Remove a project workflow function package and its metadata."""
    project_root = cli._require_specify_project()
    try:
        _validate_function_id(function_id)
        outcome = package_install.remove_package(
            package_install.RemoveRequest(project_root, function_id),
            _function_spec(),
            package_install.RemoveHooks(
                open_registry=FunctionRegistry,
                transaction=lambda root: _function_install_transaction(root),
            ),
        )
    except WorkflowFunctionError as exc:
        cli._print_package_error(exc)
        raise cli.typer.Exit(1) from exc
    if outcome.orphaned:
        cli.console.print(
            "[yellow]Warning:[/yellow] "
            f"{cli._escape_markup(package_install.orphan_warning(function_id))}"
        )
    cli.console.print(
        f"[green]✓[/green] Workflow function package '{cli._escape_markup(function_id)}' uninstalled"
    )


===== ARQUIVO: src/specify_cli/workflows/function/installer.py =====
"""Function-specific installation rules for workflow function packages.

The staged install flow, copy, locking and replacement are shared with step
packages in :mod:`specify_cli.workflows._package_install`. This module supplies
only what is specific to functions: the ``function.yml`` manifest, the export
name checks (D4) and the registry metadata. Installing never imports the
package.
"""

from __future__ import annotations

import contextlib
from pathlib import Path
from typing import Any

from .. import _package_install as _pi
from .._package_install import (
    InstallRequest,
    PackageLimits,
    PackageLocation,
    PackageRules,
    PackageSpec,
)
from ._domain import (
    _RESERVED_FUNCTION_IDS,
    FunctionManifest,
    FunctionRegistry,
    WorkflowFunctionError,
    _validate_function_id,
    parse_function_manifest,
)

_MAX_FUNCTION_PACKAGE_FILES = 512
_MAX_FUNCTION_PACKAGE_BYTES = 50 * 1024 * 1024
_MAX_FUNCTION_PACKAGE_DEPTH = 32

_SOURCES = frozenset({"local", "url"})


def _function_spec() -> PackageSpec:
    """Build the function spec from the module limits at call time."""
    return PackageSpec(
        noun="Function",
        kind_label="Function package",
        error=WorkflowFunctionError,
        limits=PackageLimits(
            _MAX_FUNCTION_PACKAGE_FILES,
            _MAX_FUNCTION_PACKAGE_BYTES,
            _MAX_FUNCTION_PACKAGE_DEPTH,
        ),
    )


@contextlib.contextmanager
def _function_install_transaction(project_root: Path):
    """Serialize function directory and registry mutations (install and remove)."""
    with _pi.install_transaction(project_root, _function_spec()):
        yield


def _resolve_functions_dir(project_root: Path) -> Path:
    """Resolve ``.specify/workflows/functions`` refusing symlinked parents."""
    return _pi.resolve_base_dir(project_root, _function_spec())


def validate_function_package(package_dir: Path, function_id: str) -> FunctionManifest:
    """Validate a materialized package without importing its Python module."""
    package_dir = Path(package_dir)
    _pi.check_package_shape(package_dir, _function_spec(), ("function.yml", "__init__.py"))
    try:
        text = (package_dir / "function.yml").read_text(encoding="utf-8")
    except (OSError, UnicodeError) as exc:
        raise WorkflowFunctionError(f"Invalid function.yml: {exc}") from exc
    return parse_function_manifest(text, function_id)


def resolve_package_root(extracted_root: Path) -> Path:
    """Resolve a root-level or single-nested function package directory."""
    return _pi.resolve_package_root(extracted_root, _function_spec(), "function.yml")


def _locate(project_root: Path, function_id: str) -> PackageLocation:
    spec = _function_spec()
    _validate_function_id(function_id)
    base_dir = _resolve_functions_dir(project_root)
    destination = _pi.resolve_destination(base_dir, function_id, spec)
    _pi.reject_unsafe_destination(destination, spec)
    return PackageLocation(base_dir, destination)


def _check_destination(
    registry: FunctionRegistry,
    function_id: str,
    location: PackageLocation,
    *,
    force: bool,
) -> None:
    _pi.check_duplicate(
        registry, function_id, location.destination, force=force, spec=_function_spec()
    )


def _claimed_names(registry: FunctionRegistry, own_id: str) -> dict[str, tuple[str, bool]]:
    """Map each function name to ``(package id, found only on disk)``.

    The registry is not the whole truth: the loader imports every package
    directory it finds, so a hand-copied package or one whose registry entry was
    lost still claims its names. Directories the loader would skip (symlinks,
    missing files, invalid manifests) claim nothing. *own_id* is the package
    being installed or replaced and never conflicts with itself.
    """
    claimed: dict[str, tuple[str, bool]] = {}
    for package_id, metadata in registry.list().items():
        if package_id == own_id or not isinstance(metadata, dict):
            continue
        for item in metadata.get("functions", []):
            name = item.get("name") if isinstance(item, dict) else item
            if isinstance(name, str):
                claimed.setdefault(name, (package_id, False))

    base_dir = registry.base_dir
    try:
        package_dirs = sorted(base_dir.iterdir(), key=lambda path: path.name)
    except OSError:
        return claimed
    for package_dir in package_dirs:
        if package_dir.name == own_id or package_dir.name in _RESERVED_FUNCTION_IDS:
            continue
        manifest_path = package_dir / "function.yml"
        init_path = package_dir / "__init__.py"
        if (
            package_dir.is_symlink()
            or not package_dir.is_dir()
            or manifest_path.is_symlink()
            or init_path.is_symlink()
            or not manifest_path.is_file()
            or not init_path.is_file()
        ):
            continue
        try:
            manifest = parse_function_manifest(
                manifest_path.read_text(encoding="utf-8"), package_dir.name
            )
        except (OSError, UnicodeError, WorkflowFunctionError):
            continue
        for export in manifest.exports:
            claimed.setdefault(export.name, (package_dir.name, True))
    return claimed


def _check_exports(
    registry: FunctionRegistry,
    function_id: str,
    manifest: FunctionManifest,
    *,
    force: bool,
) -> None:
    """Reject exports that shadow a built-in or a package already installed (D4)."""
    from ..expressions.filters import BUILTIN_FILTERS

    claimed = _claimed_names(registry, manifest.id)
    for export in manifest.exports:
        if export.name in BUILTIN_FILTERS:
            raise WorkflowFunctionError(
                f"Workflow function '{export.name}' conflicts with a built-in filter"
            )
        if export.name in claimed:
            package_id, on_disk_only = claimed[export.name]
            where = " (found on disk, not in the registry)" if on_disk_only else ""
            raise WorkflowFunctionError(
                f"Workflow function '{export.name}' is already provided by "
                f"package '{package_id}'{where}"
            )


def check_installable(project_root: Path, function_id: str, *, force: bool = False) -> Path:
    """Advisory preflight used by the CLI before any download."""
    location = _locate(project_root, function_id)
    _check_destination(FunctionRegistry(project_root), function_id, location, force=force)
    return location.destination


def _metadata(manifest: FunctionManifest, source: str) -> dict[str, Any]:
    if source not in _SOURCES:
        raise WorkflowFunctionError("Function install source must be 'local' or 'url'")
    return {
        "name": manifest.name or manifest.id,
        "version": manifest.version,
        "description": manifest.description,
        "source": source,
        "functions": [
            {
                "name": export.name,
                "handler": export.handler,
                "min_args": export.min_args,
                "max_args": export.max_args,
                "description": export.description,
            }
            for export in manifest.exports
        ],
    }


def install_function_package(
    project_root: Path,
    function_id: str,
    package_dir: Path,
    *,
    source: str,
    force: bool = False,
) -> dict[str, Any]:
    """Validate, copy, and register a function package without importing it."""
    rules = PackageRules(
        locate=_locate,
        open_registry=FunctionRegistry,
        check_destination=_check_destination,
        validate=lambda path, fid: validate_function_package(path, fid),
        build_entry=lambda manifest: _metadata(manifest, source),
        check_contents=lambda registry, fid, manifest, *, force: _check_exports(
            registry, fid, manifest, force=force
        ),
    )
    return _pi.install_package(
        InstallRequest(project_root, function_id, Path(package_dir), force),
        _function_spec(),
        rules,
        _pi.StagingOps(
            copy=lambda src, dst: _pi.copy_package_tree(src, dst, _function_spec()),
            publish=lambda *a, **k: _pi.replace_install(*a, spec=_function_spec(), **k),
            transaction=lambda root: _function_install_transaction(root),
        ),
    )


===== ARQUIVO: src/specify_cli/workflows/function/loader.py =====
"""Load project-installed workflow function packages."""

from __future__ import annotations

import hashlib
import re
from pathlib import Path
from typing import Any

from .. import _drop_modules, _import_package
from ..expressions.filters import (
    BUILTIN_FILTERS,
    register_custom_filter,
    unregister_custom_filter,
    unregister_custom_filters,
)
from ._domain import FunctionManifest, WorkflowFunctionError, parse_function_manifest

_CUSTOM_FUNCTION_MODULES: set[str] = set()


def _unload_custom_functions() -> None:
    unregister_custom_filters()
    _drop_modules(_CUSTOM_FUNCTION_MODULES)
    _CUSTOM_FUNCTION_MODULES.clear()


def _function_paths(project_root: Path) -> tuple[Path, Path]:
    root = Path(project_root)
    current = root
    for part in (".specify", "workflows", "functions"):
        current /= part
        if current.is_symlink():
            raise WorkflowFunctionError(f"Refusing to load symlinked function directory '{current}'")
    return current, root


def _collision_error(collisions: list[tuple[str, str, str]]) -> WorkflowFunctionError:
    """Describe every collision as ``(name, existing owner, new owner)``."""
    if len(collisions) == 1:
        name, other, source = collisions[0]
        return WorkflowFunctionError(
            f"Workflow function '{name}' collides between {other} and {source}; "
            "rename or remove the package."
        )
    details = "; ".join(
        f"'{name}' between {other} and {source}" for name, other, source in collisions
    )
    return WorkflowFunctionError(
        f"Workflow functions collide: {details}; rename or remove the packages."
    )


def load_workflow_functions(project_root: Path) -> list[str]:
    """Load every valid function package for *project_root*.

    Discovery and validation happen before importing any package, so a manifest
    collision cannot execute package code. A package is registered atomically:
    a bad export does not leave its earlier exports or synthetic modules behind.
    """
    _unload_custom_functions()
    functions_dir, _ = _function_paths(Path(project_root))
    if not functions_dir.exists():
        return []
    if not functions_dir.is_dir():
        raise WorkflowFunctionError(f"Function directory is not a directory: '{functions_dir}'")

    manifests: list[tuple[Path, FunctionManifest]] = []
    owners: dict[str, str] = {name: "built-in filters" for name in BUILTIN_FILTERS}
    collisions: list[tuple[str, str, str]] = []
    for package_dir in sorted(functions_dir.iterdir(), key=lambda p: p.name):
        if package_dir.name in {"function-registry.json", ".cache"}:
            continue
        if package_dir.is_symlink():
            continue
        if not package_dir.is_dir():
            continue
        manifest_path = package_dir / "function.yml"
        init_path = package_dir / "__init__.py"
        if manifest_path.is_symlink() or init_path.is_symlink():
            continue
        if not manifest_path.is_file() or not init_path.is_file():
            continue
        try:
            manifest = parse_function_manifest(
                manifest_path.read_text(encoding="utf-8"), package_dir.name
            )
        except (OSError, UnicodeError):
            continue
        except WorkflowFunctionError:
            # Runtime loading follows custom-step behavior for malformed or
            # broken packages: ignore that package, but never hide collisions
            # among manifests that were successfully parsed.
            continue
        for export in manifest.exports:
            if export.name in owners:
                collisions.append((export.name, owners[export.name], f"package '{manifest.id}'"))
            else:
                owners[export.name] = f"package '{manifest.id}'"
        manifests.append((package_dir, manifest))
    if collisions:
        raise _collision_error(collisions)

    loaded: list[str] = []
    for package_dir, manifest in manifests:
        safe_id = re.sub(r"[^A-Za-z0-9_]", "_", manifest.id)
        module_name = (
            f"_speckit_workflow_function_{safe_id}_"
            f"{hashlib.sha256(str(package_dir).encode()).hexdigest()[:8]}"
        )
        added: list[str] = []
        successful = False
        try:
            module = _import_package(module_name, package_dir)
            handlers: list[tuple[Any, Any]] = []
            for export in manifest.exports:
                handler = getattr(module, export.handler, None)
                if not callable(handler):
                    raise WorkflowFunctionError(
                        f"Workflow function '{export.name}' handler '{export.handler}' "
                        f"in package '{manifest.id}' is not callable"
                    )
                handlers.append((export, handler))
            for export, handler in handlers:
                register_custom_filter(
                    export.name, handler, export.min_args, export.max_args
                )
                added.append(export.name)
            _CUSTOM_FUNCTION_MODULES.add(module_name)
            loaded.extend(export.name for export in manifest.exports)
            successful = True
        except WorkflowFunctionError:
            # A package is an all-or-nothing registration unit.  Broken package
            # code follows the installed-step loader's skip behavior; only the
            # collision pre-pass above is intentionally fatal.
            pass
        except Exception:
            pass
        finally:
            if not successful:
                for name in added:
                    unregister_custom_filter(name)
                _drop_modules({module_name})
    return loaded


===== ARQUIVO: src/specify_cli/workflows/overlay/__init__.py =====
"""Workflow overlay domain API and nested CLI registration."""

from __future__ import annotations

from importlib import import_module
from typing import Any

import typer

overlay_app = typer.Typer(
    name="overlay",
    help="Manage workflow overlays",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the overlay command group to the workflow app."""
    from . import command_add  # noqa: F401 -- registers handler
    from . import command_set_priority  # noqa: F401 -- registers handler
    from . import command_enable  # noqa: F401 -- registers handler
    from . import command_disable  # noqa: F401 -- registers handler
    from . import command_remove  # noqa: F401 -- registers handler
    from . import command_list  # noqa: F401 -- registers handler

    app.add_typer(overlay_app, name="overlay")


def __getattr__(name: str) -> Any:
    """Load the resolver only when the domain API is requested."""
    if name != "WorkflowResolver":
        raise AttributeError(name)
    resolver = import_module(f"{__name__}.resolver")
    value = resolver.WorkflowResolver
    globals()[name] = value
    return value


__all__ = ["WorkflowResolver"]


===== ARQUIVO: src/specify_cli/workflows/overlay/command_add.py =====
"""Command handler for ``specify workflow overlay add``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("add")
def workflow_overlay_add_cmd(
    source: cli.Path = cli.typer.Argument(..., help="Path to overlay YAML file"),
    priority: int = cli.typer.Option(
        10,
        "--priority",
        help="Resolution priority (lower = higher precedence, default 10)",
    ),
):
    """Add a project-local overlay for a workflow."""
    from .operations import workflow_overlay_add

    project_root = cli._require_specify_project()
    if workflow_overlay_add(project_root, source, priority) is None:
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/command_disable.py =====
"""Command handler for ``specify workflow overlay disable``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("disable")
def workflow_overlay_disable_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID the overlay extends"),
    overlay_id: str = cli.typer.Argument(..., help="Overlay ID"),
):
    """Disable a project-local overlay."""
    from .operations import workflow_overlay_disable

    project_root = cli._require_specify_project()
    if not workflow_overlay_disable(project_root, workflow_id, overlay_id):
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/command_enable.py =====
"""Command handler for ``specify workflow overlay enable``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("enable")
def workflow_overlay_enable_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID the overlay extends"),
    overlay_id: str = cli.typer.Argument(..., help="Overlay ID"),
):
    """Enable a project-local overlay."""
    from .operations import workflow_overlay_enable

    project_root = cli._require_specify_project()
    if not workflow_overlay_enable(project_root, workflow_id, overlay_id):
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/command_list.py =====
"""Command handler for ``specify workflow overlay list``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("list")
def workflow_overlay_list_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID"),
):
    """List overlays for a workflow."""
    from .operations import workflow_overlay_list

    project_root = cli._require_specify_project()
    if workflow_overlay_list(project_root, workflow_id) is None:
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/command_remove.py =====
"""Command handler for ``specify workflow overlay remove``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("remove")
def workflow_overlay_remove_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID the overlay extends"),
    overlay_id: str = cli.typer.Argument(..., help="Overlay ID"),
):
    """Remove a project-local overlay."""
    from .operations import workflow_overlay_remove

    project_root = cli._require_specify_project()
    if not workflow_overlay_remove(project_root, workflow_id, overlay_id):
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/command_set_priority.py =====
"""Command handler for ``specify workflow overlay set-priority``."""

from __future__ import annotations

from .. import _commands as cli
from . import overlay_app


@overlay_app.command("set-priority")
def workflow_overlay_set_priority_cmd(
    workflow_id: str = cli.typer.Argument(..., help="Workflow ID the overlay extends"),
    overlay_id: str = cli.typer.Argument(..., help="Overlay ID"),
    priority: int = cli.typer.Argument(
        ..., help="New priority (lower = higher precedence)"
    ),
):
    """Set the priority of a project-local overlay."""
    from .operations import workflow_overlay_set_priority

    project_root = cli._require_specify_project()
    if not workflow_overlay_set_priority(
        project_root, workflow_id, overlay_id, priority
    ):
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/overlay/composer.py =====
"""Workflow overlay composer — builds a WorkflowDefinition from layers."""

from __future__ import annotations

from typing import Any

from ..engine import WorkflowDefinition
from .layer_sources import Layer
from .merge import OverlayLayer, merge_steps, validate_edits


class StepListComposer:
    """Compose a workflow from a base layer and overlay layers.

    - The base layer (tier="base") provides the full step list.
    - Overlay layers provide edit operations.
    - Overlays are applied in merge order: highest priority number first,
      lowest last, so lower priority numbers win. Ties are applied by overlay
      ID, with the alphabetically last ID winning.
    - Returns a parsed WorkflowDefinition; callers must validate separately.
    """

    def compose(
        self, layers: list[Layer]
    ) -> tuple[WorkflowDefinition | None, list]:
        """Compose a ``WorkflowDefinition`` from the given layers.

        Returns ``(None, [])`` when no base layer is present.
        """
        base_layer: Layer | None = None
        overlay_layers: list[Layer] = []
        for layer in layers:
            if layer.tier == "base":
                base_layer = layer
            else:
                overlay_layers.append(layer)

        if base_layer is None or base_layer.path is None:
            return None, []

        # Read the base workflow definition from disk.
        base_definition = WorkflowDefinition.from_yaml(base_layer.path)
        base_steps = base_definition.data.get("steps", [])
        if not isinstance(base_steps, list):
            # Preserve the invalid definition intact so validate_workflow can
            # report "'steps' must be a list." to the caller; coercing to []
            # here would mask that error.
            return base_definition, []

        # Last applied wins, so apply lower priority numbers last.
        merge_order = sorted(
            overlay_layers,
            key=lambda layer: (-layer.priority, layer.content.id),
        )

        # Validate edits against base anchors before mutation.
        base_step_ids = self._collect_base_step_ids(base_steps)
        for layer in merge_order:
            edit_errors = validate_edits(layer.content.edits, base_step_ids)
            if edit_errors:
                raise ValueError(
                    f"Overlay '{layer.content.id}' has invalid edits:\n  - "
                    + "\n  - ".join(edit_errors)
                )

        composed_steps, attribution = merge_steps(
            base_steps,
            [OverlayLayer(layer.content, layer.source) for layer in merge_order],
        )

        # Build composed data while preserving all non-step fields from base.
        composed_data: dict[str, Any] = dict(base_definition.data)
        composed_data["steps"] = composed_steps

        composed_definition = WorkflowDefinition(composed_data, source_path=base_layer.path)

        return composed_definition, attribution

    def _collect_base_step_ids(self, steps: list[dict[str, Any]]) -> set[str]:
        """Collect all base step IDs reachable in the step tree."""
        ids: set[str] = set()
        for step in steps:
            if not isinstance(step, dict):
                continue
            step_id = step.get("id")
            if isinstance(step_id, str):
                ids.add(step_id)
            for key in ("then", "else", "steps", "default"):
                nested = step.get(key)
                if isinstance(nested, list):
                    ids.update(self._collect_base_step_ids(nested))
            cases = step.get("cases")
            if isinstance(cases, dict):
                for case_steps in cases.values():
                    if isinstance(case_steps, list):
                        ids.update(self._collect_base_step_ids(case_steps))
        return ids


===== ARQUIVO: src/specify_cli/workflows/overlay/layer_sources.py =====
"""Workflow overlay layer sources."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

import yaml

from .schema import Overlay, _RESERVED_WORKFLOW_IDS, _SAFE_ID_PATTERN, validate_overlay_yaml


@dataclass
class Layer:
    """A single layer in the workflow overlay stack."""

    content: Overlay
    source: str
    tier: str
    priority: int
    path: Path | None = None


class OverlayLoadError(ValueError):
    """Raised when an overlay file cannot be loaded or validated."""

    def __init__(self, path: Path, errors: list[str]) -> None:
        self.path = path
        self.errors = errors
        super().__init__(f"Invalid overlay {path}:\n  - " + "\n  - ".join(errors))


def _validate_workflow_id(workflow_id: str, context_path: Path) -> None:
    """Raise OverlayLoadError if workflow_id is not a safe path-segment identifier.

    Mirrors the same check performed by WorkflowResolver so layer sources are
    safe to call directly, without going through the resolver.
    """
    if (
        not isinstance(workflow_id, str)
        or not _SAFE_ID_PATTERN.fullmatch(workflow_id)
        or workflow_id in _RESERVED_WORKFLOW_IDS
    ):
        raise OverlayLoadError(
            context_path,
            [f"Invalid workflow ID: {workflow_id!r}"],
        )


def _ensure_contained_dir(path: Path, root: Path) -> None:
    """Raise OverlayLoadError if *path* is a symlink, a non-directory, or escapes *root*.

    Mirrors the logic of ``_ensure_contained_dir`` in ``overlays/_commands.py``
    but raises ``OverlayLoadError`` instead of ``typer.Exit`` so layer sources
    can enforce the same invariants without a CLI dependency.

    The caller is responsible for ensuring *root* itself is already validated
    (e.g. via ``_resolve_project_overlay_root``).
    """
    if path.is_symlink():
        raise OverlayLoadError(path, ["Symlinked overlay directories are not allowed"])
    if path.exists() and not path.is_dir():
        raise OverlayLoadError(path, ["Overlay directory path is not a directory"])
    try:
        path.resolve().relative_to(root.resolve())
    except ValueError:
        raise OverlayLoadError(
            path, ["Path traversal detected: directory escapes allowed root"]
        ) from None


def _resolve_workflows_root(project_root: Path) -> Path:
    """Return the workflow storage root after rejecting unsafe ancestors."""
    project_root_resolved = project_root.resolve()
    workflows_root = project_root / ".specify" / "workflows"

    current = project_root
    for part in (".specify", "workflows"):
        current = current / part
        if current.is_symlink():
            raise OverlayLoadError(
                current,
                [f"Symlinked workflow directories are not allowed ({current})"],
            )
        if current.exists() and not current.is_dir():
            raise OverlayLoadError(
                current,
                [f"Workflow directory path is not a directory ({current})"],
            )

    try:
        workflows_root.resolve().relative_to(project_root_resolved)
    except ValueError:
        raise OverlayLoadError(
            workflows_root,
            ["Workflow directory escapes the project root"],
        ) from None
    return workflows_root


def _resolve_project_overlay_root(project_root: Path) -> Path:
    """Return the unresolved overlay root after rejecting unsafe ancestors."""
    workflows_root = _resolve_workflows_root(project_root)
    overlays_root = workflows_root / "overlays"
    if overlays_root.is_symlink():
        raise OverlayLoadError(
            overlays_root,
            [f"Symlinked overlay directories are not allowed ({overlays_root})"],
        )
    if overlays_root.exists() and not overlays_root.is_dir():
        raise OverlayLoadError(
            overlays_root,
            [f"Overlay directory path is not a directory ({overlays_root})"],
        )
    return overlays_root


class ProjectOverlaySource:
    """Project-local overlays: ``.specify/workflows/overlays/<id>/*.yml``."""

    tier = "project-overlay"

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.overlays_dir = project_root / ".specify" / "workflows" / "overlays"

    def collect(self, workflow_id: str, *, include_disabled: bool = False) -> list[Layer]:
        """Collect project-local overlays for the given workflow id.

        Args:
            workflow_id: Workflow identifier whose overlay directory to scan.
            include_disabled: When True, return disabled overlays for
                management/list views. Resolution paths keep the default False.
        """
        self.overlays_dir = _resolve_project_overlay_root(self.project_root)
        _validate_workflow_id(workflow_id, self.overlays_dir)
        workflow_overlay_dir = self.overlays_dir / workflow_id
        _ensure_contained_dir(workflow_overlay_dir, self.overlays_dir)
        if not workflow_overlay_dir.is_dir():
            return []
        layers: list[Layer] = []
        overlay_paths_by_id: dict[str, Path] = {}
        try:
            entries = sorted(workflow_overlay_dir.iterdir())
        except OSError as exc:
            raise OverlayLoadError(
                workflow_overlay_dir, [f"Cannot enumerate overlays: {exc}"]
            ) from exc
        for path in entries:
            if not path.is_file() or path.suffix not in (".yml", ".yaml"):
                continue
            if path.is_symlink():
                raise OverlayLoadError(path, ["Symlinked overlay files are not allowed"])
            try:
                text = path.read_text(encoding="utf-8")
                # ``safe_load`` returns None for BOTH an empty document and an
                # explicit null scalar (``null``, ``~``, ``Null``, ``NULL``), so
                # it cannot tell them apart on its own. ``compose`` yields no
                # node only for a genuinely empty document.
                is_empty_document = yaml.compose(text) is None
                data = yaml.safe_load(text)
            except yaml.YAMLError as exc:
                raise OverlayLoadError(path, [f"Invalid YAML: {exc}"]) from exc
            except (OSError, UnicodeDecodeError) as exc:
                raise OverlayLoadError(path, [f"Cannot load overlay: {exc}"]) from exc
            # Only a genuinely EMPTY document becomes an empty mapping, so its
            # missing-field errors are reported. Every non-mapping document --
            # including an explicit ``null``/``~`` and the falsy shapes ``[]``,
            # ``false``, ``0``, ``''`` that the previous ``or {}`` masked -- must
            # reach ``validate_overlay_yaml`` unchanged so it reports the wrong
            # manifest shape, like the truthy twins (``- a``, ``hello``) already
            # do. The sibling reader for these same files, ``_read_overlay`` in
            # overlays/_commands.py, does not coerce either.
            if is_empty_document:
                data = {}
            if (
                not include_disabled
                and isinstance(data, dict)
                and data.get("enabled", True) is False
            ):
                continue
            overlay, errors = validate_overlay_yaml(data)
            if overlay is None or errors:
                raise OverlayLoadError(path, errors)
            if overlay.extends != workflow_id:
                raise OverlayLoadError(
                    path,
                    [
                        f"Overlay extends {overlay.extends!r}, but is stored under "
                        f"workflow {workflow_id!r}."
                    ],
                )
            first_path = overlay_paths_by_id.get(overlay.id)
            if first_path is not None:
                raise OverlayLoadError(
                    path,
                    [
                        f"Duplicate overlay id {overlay.id!r}; also declared in "
                        f"{first_path}."
                    ],
                )
            overlay_paths_by_id[overlay.id] = path
            layers.append(
                Layer(
                    content=overlay,
                    source=f"project:{overlay.id}",
                    tier=self.tier,
                    priority=overlay.priority,
                    path=path,
                )
            )
        return layers


class BaseWorkflowSource:
    """Base workflow layer: ``.specify/workflows/<id>/workflow.yml``."""

    tier = "base"

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.workflows_dir = project_root / ".specify" / "workflows"

    def collect(self, workflow_id: str, *, include_disabled: bool = False) -> list[Layer]:
        """Return the base workflow as a single layer if it exists."""
        self.workflows_dir = _resolve_workflows_root(self.project_root)
        _validate_workflow_id(workflow_id, self.workflows_dir)
        workflow_dir = self.workflows_dir / workflow_id
        _ensure_contained_dir(workflow_dir, self.workflows_dir)
        path = workflow_dir / "workflow.yml"
        if path.is_symlink():
            raise OverlayLoadError(path, ["Symlinked workflow files are not allowed"])
        if not path.is_file():
            return []
        # The base layer is represented by an Overlay with empty edits.
        overlay = Overlay(
            id=workflow_id,
            extends=workflow_id,
            priority=0,
            edits=[],
        )
        return [
            Layer(
                content=overlay,
                source="base",
                tier=self.tier,
                priority=0,
                path=path,
            )
        ]


===== ARQUIVO: src/specify_cli/workflows/overlay/merge.py =====
"""Pure-function merge engine for workflow step lists."""

from __future__ import annotations

import copy
from dataclasses import dataclass
from typing import Any

from .schema import VALID_OPERATIONS, Overlay, OverlayEdit


@dataclass(frozen=True)
class ComposedStep:
    """Attribution tracking for a single composed step."""

    step_id: str
    source: str


@dataclass(frozen=True)
class OverlayLayer:
    """An overlay together with its layer source for attribution."""

    overlay: Overlay
    source: str


# Nested step keys that may contain a list of steps.
_NESTED_LIST_KEYS = ("then", "else", "steps", "default")


def find_step(
    steps: list[dict[str, Any]], step_id: str
) -> tuple[list[dict[str, Any]], int] | None:
    """Recursively locate a step by ID and return its (parent_list, index).

    Searches flat lists and nested lists inside ``then``, ``else``, ``steps``,
    ``default``, and ``cases.*``.  Does *not* descend into ``fan-out`` template
    steps because those are runtime-multiplied stamps, not uniquely-addressable
    nodes.
    """
    for i, step in enumerate(steps):
        if not isinstance(step, dict):
            continue
        if step.get("id") == step_id:
            return (steps, i)
        for key in _NESTED_LIST_KEYS:
            nested = step.get(key)
            if isinstance(nested, list):
                result = find_step(nested, step_id)
                if result is not None:
                    return result
        cases = step.get("cases")
        if isinstance(cases, dict):
            for case_steps in cases.values():
                if isinstance(case_steps, list):
                    result = find_step(case_steps, step_id)
                    if result is not None:
                        return result
    return None


def _all_base_step_ids(steps: list[dict[str, Any]]) -> set[str]:
    """Collect all step IDs reachable in a step tree (excluding fan-out templates)."""
    ids: set[str] = set()
    for step in steps:
        if not isinstance(step, dict):
            continue
        step_id = step.get("id")
        if isinstance(step_id, str):
            ids.add(step_id)
        for key in _NESTED_LIST_KEYS:
            nested = step.get(key)
            if isinstance(nested, list):
                ids.update(_all_base_step_ids(nested))
        cases = step.get("cases")
        if isinstance(cases, dict):
            for case_steps in cases.values():
                if isinstance(case_steps, list):
                    ids.update(_all_base_step_ids(case_steps))
    return ids


def _descendant_ids(step: dict[str, Any]) -> set[str]:
    """Return all step IDs nested inside *step* (not including *step* itself)."""
    ids: set[str] = set()
    for key in _NESTED_LIST_KEYS:
        nested = step.get(key)
        if isinstance(nested, list):
            ids.update(_all_base_step_ids(nested))
    cases = step.get("cases")
    if isinstance(cases, dict):
        for case_steps in cases.values():
            if isinstance(case_steps, list):
                ids.update(_all_base_step_ids(case_steps))
    return ids


def _check_anchor_conflicts(
    anchor_operations: dict[str, str],
    base_steps: list[dict[str, Any]],
) -> list[str]:
    """Return error messages for anchor pairs where one is an ancestor of the other.

    Only flags conflicts where the ancestor's winning edit is ``replace`` or
    ``remove`` — operations that destroy the subtree and make any descendant
    anchor unresolvable.  Pure insert operations on an ancestor leave it intact,
    so its descendants remain reachable regardless of processing order.

    Callers should raise on any returned errors before mutating the step tree.
    """
    errors: list[str] = []
    for anchor, operation in sorted(anchor_operations.items()):
        if operation in ("insert_after", "insert_before"):
            # Inserts leave the ancestor step intact; descendants are unaffected.
            continue
        location = find_step(base_steps, anchor)
        if location is None:
            continue  # missing anchors are reported by validate_edits
        parent_list, idx = location
        step = parent_list[idx]
        conflicting = set(anchor_operations.keys()) & _descendant_ids(step)
        for child_anchor in sorted(conflicting):
            errors.append(
                f"Anchor conflict: '{anchor}' is an ancestor of '{child_anchor}'. "
                "Targeting both anchors in the same overlay set produces "
                "order-dependent results; restructure edits to avoid nesting."
            )
    return errors


def _init_sources_recursively(
    steps: list[dict[str, Any]], sources: dict[str, str]
) -> None:
    """Initialize attribution sources for all base steps, recursively."""
    for step in steps:
        if not isinstance(step, dict):
            continue
        step_id = step.get("id")
        if isinstance(step_id, str):
            sources[step_id] = "base"
        for key in _NESTED_LIST_KEYS:
            nested = step.get(key)
            if isinstance(nested, list):
                _init_sources_recursively(nested, sources)
        cases = step.get("cases")
        if isinstance(cases, dict):
            for case_steps in cases.values():
                if isinstance(case_steps, list):
                    _init_sources_recursively(case_steps, sources)


def _record_sources_recursively(
    step: dict[str, Any],
    source: str,
    sources: dict[str, str],
) -> None:
    """Record *source* for a step and all its nested child steps.

    Traverses ``then``, ``else``, ``steps``, ``default``, and ``cases.*``
    so that ``workflow resolve`` attributes every step inside a composite
    insert or replacement to the correct overlay layer.
    """
    step_id = step.get("id")
    if isinstance(step_id, str):
        sources[step_id] = source
    for key in _NESTED_LIST_KEYS:
        nested = step.get(key)
        if isinstance(nested, list):
            for child in nested:
                if isinstance(child, dict):
                    _record_sources_recursively(child, source, sources)
    cases = step.get("cases")
    if isinstance(cases, dict):
        for case_steps in cases.values():
            if isinstance(case_steps, list):
                for child in case_steps:
                    if isinstance(child, dict):
                        _record_sources_recursively(child, source, sources)


def _remove_sources_recursively(
    step: dict[str, Any],
    sources: dict[str, str],
) -> None:
    """Remove source entries for a step and all its nested child steps.

    Traverses the same nesting keys as ``_record_sources_recursively``.
    """
    step_id = step.get("id")
    if isinstance(step_id, str) and sources.get(step_id) == "base":
        sources.pop(step_id, None)
    for key in _NESTED_LIST_KEYS:
        nested = step.get(key)
        if isinstance(nested, list):
            for child in nested:
                if isinstance(child, dict):
                    _remove_sources_recursively(child, sources)
    cases = step.get("cases")
    if isinstance(cases, dict):
        for case_steps in cases.values():
            if isinstance(case_steps, list):
                for child in case_steps:
                    if isinstance(child, dict):
                        _remove_sources_recursively(child, sources)



def _build_attribution(
    steps: list[dict[str, Any]],
    sources: dict[str, str],
) -> list[ComposedStep]:
    """Build an ordered attribution list from the composed step tree."""
    result: list[ComposedStep] = []
    for step in steps:
        if not isinstance(step, dict):
            continue
        step_id = step.get("id")
        if isinstance(step_id, str):
            result.append(ComposedStep(step_id, sources.get(step_id, "unknown")))
        for key in _NESTED_LIST_KEYS:
            nested = step.get(key)
            if isinstance(nested, list):
                result.extend(_build_attribution(nested, sources))
        cases = step.get("cases")
        if isinstance(cases, dict):
            for case_steps in cases.values():
                if isinstance(case_steps, list):
                    result.extend(_build_attribution(case_steps, sources))
    return result


def _winning_fate_edit(
    edits: list[tuple[OverlayLayer, OverlayEdit]],
) -> tuple[OverlayLayer, OverlayEdit] | None:
    """Return the edit that decides an anchor's fate.

    Normally that is simply the last edit in merge order. The exception this
    helper exists for: when the last edit is an ``insert_*``, the same overlay
    may *also* have declared a ``replace`` on the anchor earlier in the file.
    Declaration order inside one overlay is not a precedence signal -- priority
    is a per-overlay property -- so the trailing insert must not cancel that
    overlay's own replacement, which previously reverted the anchor to the base
    step and discarded the replacement silently.

    A ``replace`` leaves the anchor in place, so both edits can be honoured.
    ``remove`` is deliberately NOT rescued here: it destroys the anchor, so an
    insert relative to it cannot also apply, and choosing between them is a
    separate question. That combination keeps its existing behaviour.

    For the same reason the rescue applies only to an *unambiguous*
    replace-plus-insert layer. If the winning layer also declared a ``remove``
    on this anchor, the layer is asking for two incompatible fates and picking
    one is that same separate question -- so the previous trailing-insert
    outcome is preserved and such layers stay byte-identical to their
    pre-rescue behaviour.

    Returns ``None`` only when there are no edits.
    """
    if not edits:
        return None
    winning_layer, last_edit = edits[-1]
    if last_edit.operation not in ("insert_after", "insert_before"):
        return edits[-1]
    replacement: tuple[OverlayLayer, OverlayEdit] | None = None
    for layer, edit in edits:
        if layer is not winning_layer:
            continue
        if edit.operation == "remove":
            # Ambiguous layer (replace *and* remove on one anchor): leave the
            # pre-existing trailing-insert fate untouched.
            return edits[-1]
        if edit.operation == "replace":
            replacement = (layer, edit)
    return replacement if replacement is not None else edits[-1]


def _traverse_and_apply(
    steps: list[dict[str, Any]],
    edits_by_anchor: dict[str, list[tuple[OverlayLayer, OverlayEdit]]],
    sources: dict[str, str],
) -> list[dict[str, Any]]:
    """Walk the original step tree and apply overlay edits as each step is encountered.

    Edits are always resolved against the *original* structure — this function
    traverses the unmodified list passed in, so a replacement step's new ID can
    never be mistaken for a base anchor.  Nested lists (``then``, ``else``, etc.)
    are recursed into only for steps that survive the edit (not for replaced
    steps).

    *edits* are expected to be in merge order (lowest priority first, highest
    priority last). The winning edit for each anchor is chosen by
    ``_winning_fate_edit`` -- normally ``edits[-1]``, except that a trailing
    ``insert_*`` does not cancel a ``replace`` declared earlier by that same
    overlay. Go through that helper rather than reading ``edits[-1]`` directly.
    """
    result: list[dict[str, Any]] = []

    for step in steps:
        if not isinstance(step, dict):
            result.append(step)
            continue

        step_id = step.get("id")
        edits = edits_by_anchor.get(step_id, []) if isinstance(step_id, str) else []
        fate = _winning_fate_edit(edits)
        winning_edit = fate[1] if fate is not None else None

        if winning_edit is not None and winning_edit.operation == "remove":
            # Winning edit removes this step; ignore all other edits on this anchor.
            # Do NOT call _remove_sources_recursively here: _build_attribution only
            # traverses the result list, so stale sources entries for removed steps
            # are never read.  Calling it would incorrectly pop the attribution of a
            # *surviving* step that reuses the same ID (e.g. a replacement step
            # introduced by a higher-priority overlay targeting a different anchor).
            continue

        # Insert before (in merge order).
        for layer, edit in edits:
            if edit.operation == "insert_before":
                new_step = copy.deepcopy(edit.step)
                _record_sources_recursively(new_step, layer.source, sources)
                result.append(new_step)

        if winning_edit is not None and winning_edit.operation == "replace":
            winning_layer = fate[0]
            new_step = copy.deepcopy(winning_edit.step)
            _remove_sources_recursively(step, sources)
            _record_sources_recursively(new_step, winning_layer.source, sources)
            result.append(new_step)
        else:
            # No replacement: keep this step and recurse into its nested lists.
            for key in _NESTED_LIST_KEYS:
                nested = step.get(key)
                if isinstance(nested, list):
                    step[key] = _traverse_and_apply(nested, edits_by_anchor, sources)
            cases = step.get("cases")
            if isinstance(cases, dict):
                for case_key, case_steps in cases.items():
                    if isinstance(case_steps, list):
                        cases[case_key] = _traverse_and_apply(case_steps, edits_by_anchor, sources)
            result.append(step)

        # Insert after: higher-priority overlays land closer to the anchor
        # (reversed merge order), but a single overlay's own inserts must keep
        # their declared order — mirroring the forward insert_before loop above.
        # Reversing the whole flat list would also flip an overlay's own edits,
        # so group contiguous same-layer edits and reverse the GROUP order only.
        after_groups: list[list[tuple[OverlayLayer, OverlayEdit]]] = []
        for layer, edit in edits:
            if edit.operation != "insert_after":
                continue
            if after_groups and after_groups[-1][0][0] is layer:
                after_groups[-1].append((layer, edit))
            else:
                after_groups.append([(layer, edit)])
        for group in reversed(after_groups):
            for layer, edit in group:
                new_step = copy.deepcopy(edit.step)
                _record_sources_recursively(new_step, layer.source, sources)
                result.append(new_step)

    return result


def merge_steps(
    base_steps: list[dict[str, Any]],
    overlays: list[OverlayLayer],
) -> tuple[list[dict[str, Any]], list[ComposedStep]]:
    """Apply overlays to base steps in merge order and return composed steps.

    *overlays* is expected to be sorted by merge order (lowest priority first,
    highest priority last).  The returned step list is a deep copy of the base;
    base_steps is never mutated.

    Higher-wins semantics are enforced for edits that target the same base
    anchor: the highest-priority edit (last in *overlays*) decides the fate of
    the anchor.  A lower-priority ``remove`` cannot prevent a higher-priority
    ``replace`` or ``insert_*`` on the same anchor.
    """
    steps = copy.deepcopy(base_steps)
    sources: dict[str, str] = {}
    _init_sources_recursively(steps, sources)

    # Group edits by anchor, preserving merge order.
    edits_by_anchor: dict[str, list[tuple[OverlayLayer, OverlayEdit]]] = {}
    for layer in overlays:
        for edit in layer.overlay.edits:
            edits_by_anchor.setdefault(edit.anchor, []).append((layer, edit))

    # Raise early for non-remove edits that target anchors not present in the base.
    # Overlays always apply to the original tree; they cannot target steps introduced
    # by other overlays.
    base_ids = _all_base_step_ids(base_steps)
    for anchor, anchor_edits in edits_by_anchor.items():
        winning_op = anchor_edits[-1][1].operation
        if winning_op != "remove" and anchor not in base_ids:
            raise ValueError(f"Anchor '{anchor}' not found in workflow steps.")

    # Reject edits that target anchors with a parent/descendant relationship when
    # the ancestor edit replaces or removes its subtree — those produce
    # order-dependent results.  Pure insert edits on an ancestor are safe because
    # the ancestor step (and its descendants) remain intact.
    # Must agree with ``_traverse_and_apply``: use the same fate rule, or the
    # conflict guard stops firing for a subtree that is in fact replaced.
    # Every anchor stays in the mapping even when its fate is a pure insert --
    # ``_check_anchor_conflicts`` reads the key set to find *descendant*
    # anchors, so dropping insert-only anchors would stop conflicts being
    # detected against them.
    anchor_winning_ops = {}
    for anchor, anchor_edits in edits_by_anchor.items():
        anchor_fate = _winning_fate_edit(anchor_edits)
        anchor_winning_ops[anchor] = (
            anchor_fate[1].operation
            if anchor_fate is not None
            else anchor_edits[-1][1].operation
        )
    anchor_conflicts = _check_anchor_conflicts(anchor_winning_ops, base_steps)
    if anchor_conflicts:
        raise ValueError(
            "Overlay anchor conflict(s) detected:\n  - " + "\n  - ".join(anchor_conflicts)
        )

    # Apply all overlay edits via a single-pass traversal of the original tree.
    # Each edit is resolved against the original step structure, so a replacement
    # step's new ID can never be mistaken for a base anchor in a later edit group.
    result = _traverse_and_apply(steps, edits_by_anchor, sources)

    attribution = _build_attribution(result, sources)
    return result, attribution


def validate_edits(
    edits: list[OverlayEdit],
    base_step_ids: set[str],
) -> list[str]:
    """Validate overlay edits against a set of known base step IDs.

    Returns a list of human-readable error messages.  Does not raise.
    """
    errors: list[str] = []
    for idx, edit in enumerate(edits):
        if edit.operation not in VALID_OPERATIONS:
            errors.append(f"Edit {idx}: invalid operation {edit.operation!r}.")
            continue
        if edit.anchor not in base_step_ids:
            errors.append(
                f"Edit {idx}: anchor '{edit.anchor}' does not match any base step id."
            )
        if edit.operation == "remove":
            if edit.step is not None:
                errors.append(f"Edit {idx}: 'remove' must not include a step.")
            continue
        if not isinstance(edit.step, dict):
            errors.append(f"Edit {idx}: '{edit.operation}' requires a step mapping.")
            continue
        step_id = edit.step.get("id")
        if not isinstance(step_id, str) or not step_id:
            errors.append(f"Edit {idx}: step is missing required 'id'.")
            continue
        if ":" in step_id:
            errors.append(
                f"Edit {idx}: step id {step_id!r} contains ':' which is reserved "
                "for engine-generated nested IDs."
            )
    return errors


===== ARQUIVO: src/specify_cli/workflows/overlay/operations.py =====
"""Domain operations used by workflow overlay and resolve commands."""

from __future__ import annotations

import os
from pathlib import Path
from typing import Any

import typer
import yaml
from rich.markup import escape as _escape_markup

from ..._console import console, err_console
from ...extensions import normalize_priority
from .. import _commands as cli
from . import WorkflowResolver
from .schema import _RESERVED_WORKFLOW_IDS, _SAFE_ID_PATTERN, validate_overlay_yaml


def _validate_overlay_id_or_exit(id_value: str, label: str) -> None:
    """Validate a single-segment overlay/workflow id from CLI arguments."""
    if not isinstance(id_value, str) or not id_value:
        err_console.print(f"[red]Error:[/red] {label} is required and must be a non-empty string.")
        raise typer.Exit(1)
    if not _SAFE_ID_PATTERN.fullmatch(id_value):
        err_console.print(
            f"[red]Error:[/red] Invalid {label} {id_value!r}: "
            "only lowercase letters, digits, and hyphens are allowed."
        )
        raise typer.Exit(1)


def _validate_workflow_id_or_exit(workflow_id: str) -> None:
    """Validate a workflow id, treating the overlay root as reserved."""
    _validate_overlay_id_or_exit(workflow_id, "workflow ID")
    if workflow_id in _RESERVED_WORKFLOW_IDS:
        err_console.print(
            f"[red]Error:[/red] Invalid workflow ID {workflow_id!r}: "
            "reserved name."
        )
        raise typer.Exit(1)


def _overlay_root(project_root: Path) -> Path:
    """Return the project-local overlay root after rejecting unsafe ancestors."""
    cli._reject_unsafe_workflow_storage(project_root)
    root = project_root / ".specify" / "workflows" / "overlays"
    cli._reject_unsafe_dir(root, ".specify/workflows/overlays")
    return root


def _project_overlay_dir(project_root: Path, workflow_id: str) -> Path:
    """Return the project-local overlay directory for a workflow id.

    Raises typer.Exit if the resolved path escapes the overlay root.
    """
    _validate_workflow_id_or_exit(workflow_id)
    root = _overlay_root(project_root)
    target = root / workflow_id
    return _ensure_contained_dir(target, root)


def _ensure_contained_dir(path: Path, root: Path) -> Path:
    """Ensure *path* resolves inside *root* and is not a symlink.

    Returns *path* if safe. Raises typer.Exit on traversal or symlink.
    """
    cli._reject_unsafe_dir(root, ".specify/workflows/overlays")
    if path.is_symlink():
        err_console.print(
            f"[red]Error:[/red] Refusing to use symlinked path {path}."
        )
        raise typer.Exit(1)
    if path.exists() and not path.is_dir():
        err_console.print(
            f"[red]Error:[/red] Overlay directory path is not a directory: {path}."
        )
        raise typer.Exit(1)
    try:
        resolved = path.resolve()
        root_resolved = root.resolve()
        resolved.relative_to(root_resolved)
    except ValueError:
        err_console.print(
            f"[red]Error:[/red] Path traversal detected: {path} is outside the allowed directory."
        )
        raise typer.Exit(1)
    return path


def _find_overlay_file(project_root: Path, workflow_id: str, overlay_id: str) -> Path | None:
    """Locate a project-local overlay file by its manifest ID, not filename.

    Scans all YAML files in the overlay directory and matches on the ``id``
    field inside each manifest. This aligns with ``ProjectOverlaySource.collect()``
    which also derives identity from the manifest, not the filename.
    """
    _validate_workflow_id_or_exit(workflow_id)
    _validate_overlay_id_or_exit(overlay_id, "overlay ID")
    overlay_dir = _project_overlay_dir(project_root, workflow_id)
    if not overlay_dir.is_dir():
        return None
    try:
        entries = sorted(overlay_dir.iterdir())
    except OSError:
        return None
    matches: list[Path] = []
    for path in entries:
        if not path.is_file() or path.suffix not in (".yml", ".yaml"):
            continue
        if path.is_symlink():
            continue
        data, _ = _read_overlay(path)
        if data is None:
            continue
        if data.get("id") == overlay_id:
            matches.append(path)
    if len(matches) > 1:
        paths = ", ".join(str(path) for path in matches)
        err_console.print(
            f"[red]Error:[/red] Duplicate overlay ID '{overlay_id}' in {paths}. "
            "Resolve the duplicate manifest IDs before continuing."
        )
        raise typer.Exit(1)
    return matches[0] if matches else None


def _ensure_contained_path(path: Path, root: Path) -> Path:
    """Return *path* only if it resolves inside *root*; otherwise raise typer.Exit."""
    cli._reject_unsafe_dir(root, ".specify/workflows/overlays")
    if path.is_symlink():
        err_console.print(
            f"[red]Error:[/red] Refusing to use symlinked path {path}."
        )
        raise typer.Exit(1)
    try:
        resolved = path.resolve()
        root_resolved = root.resolve()
        resolved.relative_to(root_resolved)
    except ValueError:
        err_console.print(
            f"[red]Error:[/red] Path traversal detected: {path} is outside the allowed directory."
        )
        raise typer.Exit(1)
    return path


def _read_overlay(path: Path) -> tuple[dict[str, Any] | None, list[str]]:
    """Read and parse an overlay YAML file, returning (data, errors)."""
    try:
        content = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        return None, [f"Failed to read {path}: {exc}"]
    try:
        data = yaml.safe_load(content)
    except yaml.YAMLError as exc:
        return None, [f"Invalid YAML in {path}: {exc}"]
    if not isinstance(data, dict):
        return None, [f"Overlay {path} must be a YAML mapping."]
    return data, []


def workflow_overlay_add(
    project_root: Path,
    source: Path,
    priority: int | None = None,
) -> Path | None:
    """Add a project-local overlay from a YAML file.

    Returns the path of the installed overlay file, or None on failure.
    """
    cli._reject_unsafe_workflow_storage(project_root)
    data, errors = _read_overlay(source)
    if data is None:
        for err in errors:
            err_console.print(f"[red]Error:[/red] {err}")
        return None

    # Apply --priority override before validation so a valid CLI priority
    # can fix a missing or invalid priority in the file.
    if priority is not None:
        if isinstance(priority, bool) or not isinstance(priority, int) or priority < 1:
            err_console.print("[red]Error:[/red] Priority must be >= 1.")
            return None
        data["priority"] = normalize_priority(priority)

    overlay, validation_errors = validate_overlay_yaml(data)
    if overlay is None:
        err_console.print("[red]Error:[/red] Overlay validation failed:")
        for err in validation_errors:
            err_console.print(f"  \u2022 {err}")
        return None
    data["priority"] = overlay.priority

    target_dir = _project_overlay_dir(project_root, overlay.extends)
    # Reuse an existing .yaml file so we don't create a duplicate .yml layer.
    existing = _find_overlay_file(project_root, overlay.extends, overlay.id)
    if existing is not None:
        target_path = existing
    else:
        target_path = _ensure_contained_path(
            target_dir / f"{overlay.id}.yml", _overlay_root(project_root)
        )
        # Overlay identity is the manifest ``id``, not the filename (see
        # ``_find_overlay_file``), so ``<id>.yml`` can legitimately already hold
        # a DIFFERENT overlay. Committing onto it would destroy that overlay
        # permanently -- the commit renames the victim to a ``.bak`` and the
        # success path then discards that backup -- while reporting success.
        # ``lexists`` rather than ``is_file``: the latter is False for a
        # directory, FIFO or socket, so those bypassed this guard entirely and
        # reached ``_commit_workflow_file``, which renames whatever is there to
        # a ``.bak`` sibling and then discards it on the success path. A
        # directory occupant was moved aside and the command still reported
        # success -- it survived only because unlinking a directory happens to
        # fail. A FIFO or socket has no such accident and is simply gone.
        if os.path.lexists(target_path):
            if target_path.is_symlink() or not target_path.is_file():
                err_console.print(
                    f"[red]Error:[/red] {_escape_markup(str(target_path))} exists "
                    f"and is not a regular file. Rename or remove it before "
                    f"adding overlay {_escape_markup(repr(overlay.id))}."
                )
                return None
            # Fail closed: refuse unless the occupant is provably this same
            # overlay. Reaching here means ``_find_overlay_file`` did not match
            # this path, and it skips exactly the files whose identity cannot be
            # established -- unreadable, malformed, non-mapping, or missing a
            # usable ``id``. Letting those through would destroy the user's file
            # just as permanently as overwriting a valid one, only without even
            # being able to name what was lost.
            occupant, read_errors = _read_overlay(target_path)
            occupant_id = occupant.get("id") if isinstance(occupant, dict) else None
            if not (isinstance(occupant_id, str) and occupant_id == overlay.id):
                if isinstance(occupant_id, str) and occupant_id:
                    detail = f"already holds overlay {_escape_markup(repr(occupant_id))}"
                elif read_errors:
                    detail = (
                        "could not be parsed as an overlay "
                        f"({_escape_markup('; '.join(read_errors))})"
                    )
                else:
                    detail = "is not a readable overlay manifest (no usable 'id')"
                err_console.print(
                    f"[red]Error:[/red] {_escape_markup(str(target_path))} {detail}. "
                    f"Rename or remove it before adding overlay "
                    f"{_escape_markup(repr(overlay.id))}."
                )
                return None

    backup: Path | None = None
    try:
        target_dir.mkdir(parents=True, exist_ok=True)
        existed_before = target_path.exists()
        staged = cli._stage_workflow_file(target_path.parent)
        try:
            # ``allow_unicode=True`` matches every other YAML writer in the
            # repo. Without it every non-ASCII character in a hand-authored
            # overlay is rewritten as a ``\uXXXX`` escape, so merely toggling
            # an overlay makes the user's own file unreadable.
            staged.write_bytes(
                yaml.safe_dump(data, sort_keys=False, allow_unicode=True).encode(
                    "utf-8"
                )
            )
            backup = cli._commit_workflow_file(staged, target_path, existed_before)
        except BaseException:
            cli._safe_discard_staged_workflow_file(
                staged, target_path.parent, existed_before
            )
            raise
    except OSError as exc:
        err_console.print(f"[red]Error:[/red] Failed to write overlay: {exc}")
        return None
    cli._discard_committed_backup_file(backup)

    console.print(
        f"[green]\u2713[/green] Overlay '{overlay.id}' added for workflow '{overlay.extends}'"
    )
    return target_path


def _update_overlay_field(
    project_root: Path,
    workflow_id: str,
    overlay_id: str,
    field: str,
    value: Any,
) -> bool:
    """Update a single field in a project-local overlay file."""
    cli._reject_unsafe_workflow_storage(project_root)
    path = _find_overlay_file(project_root, workflow_id, overlay_id)
    if path is None:
        err_console.print(
            f"[red]Error:[/red] Overlay '{overlay_id}' not found for workflow '{workflow_id}'"
        )
        return False

    data, errors = _read_overlay(path)
    if data is None:
        for err in errors:
            err_console.print(f"[red]Error:[/red] {err}")
        return False

    data[field] = value
    overlay, validation_errors = validate_overlay_yaml(data)
    if overlay is None:
        err_console.print("[red]Error:[/red] Overlay validation failed:")
        for err in validation_errors:
            err_console.print(f"  \u2022 {err}")
        return False

    backup: Path | None = None
    try:
        existed_before = path.exists()
        staged = cli._stage_workflow_file(path.parent)
        try:
            # ``allow_unicode=True`` matches every other YAML writer in the
            # repo. Without it every non-ASCII character in a hand-authored
            # overlay is rewritten as a ``\uXXXX`` escape, so merely toggling
            # an overlay makes the user's own file unreadable.
            staged.write_bytes(
                yaml.safe_dump(data, sort_keys=False, allow_unicode=True).encode(
                    "utf-8"
                )
            )
            backup = cli._commit_workflow_file(staged, path, existed_before)
        except BaseException:
            cli._safe_discard_staged_workflow_file(
                staged, path.parent, existed_before
            )
            raise
    except OSError as exc:
        err_console.print(f"[red]Error:[/red] Failed to write overlay: {exc}")
        return False
    cli._discard_committed_backup_file(backup)

    return True


def workflow_overlay_set_priority(
    project_root: Path,
    workflow_id: str,
    overlay_id: str,
    priority: int,
) -> bool:
    """Set the priority of a project-local overlay."""
    if isinstance(priority, bool) or not isinstance(priority, int) or priority < 1:
        err_console.print("[red]Error:[/red] Priority must be >= 1.")
        raise typer.Exit(1)
    normalized_priority = normalize_priority(priority)
    if _update_overlay_field(
        project_root, workflow_id, overlay_id, "priority", normalized_priority
    ):
        console.print(
            f"[green]\u2713[/green] Priority of overlay '{overlay_id}' set to {normalized_priority}"
        )
        return True
    return False


def workflow_overlay_enable(
    project_root: Path,
    workflow_id: str,
    overlay_id: str,
) -> bool:
    """Enable a project-local overlay."""
    if _update_overlay_field(project_root, workflow_id, overlay_id, "enabled", True):
        console.print(f"[green]\u2713[/green] Overlay '{overlay_id}' enabled")
        return True
    return False


def workflow_overlay_disable(
    project_root: Path,
    workflow_id: str,
    overlay_id: str,
) -> bool:
    """Disable a project-local overlay."""
    if _update_overlay_field(project_root, workflow_id, overlay_id, "enabled", False):
        console.print(f"[green]\u2713[/green] Overlay '{overlay_id}' disabled")
        return True
    return False


def workflow_overlay_remove(
    project_root: Path,
    workflow_id: str,
    overlay_id: str,
) -> bool:
    """Remove a project-local overlay file."""
    cli._reject_unsafe_workflow_storage(project_root)
    path = _find_overlay_file(project_root, workflow_id, overlay_id)
    if path is None:
        err_console.print(
            f"[red]Error:[/red] Overlay '{overlay_id}' not found for workflow '{workflow_id}'"
        )
        return False

    try:
        path.unlink()
    except OSError as exc:
        err_console.print(f"[red]Error:[/red] Failed to remove overlay: {exc}")
        return False

    console.print(f"[green]\u2713[/green] Overlay '{overlay_id}' removed")
    return True


def workflow_overlay_list(project_root: Path, workflow_id: str) -> list[dict[str, Any]] | None:
    """List all overlays for a workflow and print a summary table.

    Returns the raw list data for machine-readable callers, or None on error.
    """
    cli._reject_unsafe_workflow_storage(project_root)
    _validate_workflow_id_or_exit(workflow_id)
    resolver = WorkflowResolver(project_root)
    try:
        layers = resolver.collect_all_layers(workflow_id, include_disabled=True)
    except ValueError as exc:
        err_console.print(f"[red]Error:[/red] {exc}")
        return None
    overlays = [layer for layer in layers if layer.tier != "base"]

    if not overlays:
        console.print(f"[yellow]No overlays found for workflow '{workflow_id}'.[/yellow]")
        return []

    console.print(f"Overlays for workflow '{workflow_id}':")
    rows: list[dict[str, Any]] = []
    for layer in overlays:
        overlay = layer.content
        rows.append({
            "id": overlay.id,
            "source": layer.source,
            "tier": layer.tier,
            "priority": normalize_priority(overlay.priority),
            "enabled": overlay.enabled,
            "path": str(layer.path) if layer.path else None,
        })
        enabled_marker = "enabled" if overlay.enabled else "disabled"
        console.print(
            f"  \u2022 {overlay.id} (priority={normalize_priority(overlay.priority)}, "
            f"source={layer.source}, {enabled_marker})"
        )
    return rows


def workflow_resolve(project_root: Path, workflow_id: str) -> dict[str, Any] | None:
    """Print layer attribution for a resolved workflow.

    Returns a serializable attribution payload.
    """
    cli._reject_unsafe_workflow_storage(project_root)
    _validate_workflow_id_or_exit(workflow_id)
    resolver = WorkflowResolver(project_root)
    try:
        definition, layers, attribution = resolver.resolve_with_layers(workflow_id)
    except FileNotFoundError:
        err_console.print(
            f"[red]Error:[/red] Workflow '{workflow_id}' not found"
        )
        return None
    except ValueError as exc:
        err_console.print(f"[red]Error:[/red] {exc}")
        return None

    console.print(f"Resolved workflow '{workflow_id}':")
    # The list is sorted by (priority, source) ascending, which puts the
    # winning layer first only while priorities DIFFER. On a tie the sort is
    # alphabetical by source while the merge gives the conflict to the LAST id
    # (https://github.github.io/spec-kit/workflows/overlays.html), so the plain "highest
    # precedence first" label stated the opposite of the outcome printed
    # directly beneath it in the same output -- in the one command whose job
    # is explaining which overlay won. Spell the tie-break out rather than
    # reorder the list, which
    # `test_workflow_resolve_equal_priority_layers_sort_by_source` pins.
    console.print(
        "Layers (highest precedence first; on equal priority the last ID wins):"
    )
    for layer in layers:
        priority = (
            "n/a" if layer.tier == "base" else str(normalize_priority(layer.priority))
        )
        # ``\[`` keeps the literal bracket: unescaped, Rich parses ``[base]`` /
        # ``[project-overlay]`` as a style tag and swallows the tier label whole.
        console.print(
            f"  \u2022 \\[{_escape_markup(layer.tier)}] "
            f"{_escape_markup(layer.source)} "
            f"(priority={priority})"
        )

    console.print("Step attribution:")
    for composed in attribution:
        # Step IDs come from base-workflow / overlay YAML, which only bans ``:``
        # \u2014 brackets pass validation, so they reach Rich as markup. A balanced
        # ``[stuff]`` is swallowed; an unbalanced ``[/red]`` raises MarkupError.
        console.print(
            f"  \u2022 {_escape_markup(composed.step_id)}: "
            f"{_escape_markup(composed.source)}"
        )

    return {
        "workflow_id": workflow_id,
        "layers": [
            {
                "source": layer.source,
                "tier": layer.tier,
                "priority": (
                    None
                    if layer.tier == "base"
                    else normalize_priority(layer.priority)
                ),
            }
            for layer in layers
        ],
        "attribution": [
            {"step_id": composed.step_id, "source": composed.source}
            for composed in attribution
        ],
    }


===== ARQUIVO: src/specify_cli/workflows/overlay/resolver.py =====
"""Workflow overlay resolver."""

from __future__ import annotations

from pathlib import Path

from ..engine import WorkflowDefinition
from .composer import StepListComposer
from .layer_sources import (
    BaseWorkflowSource,
    Layer,
    ProjectOverlaySource,
)
from .merge import ComposedStep
from .schema import _RESERVED_WORKFLOW_IDS, _SAFE_ID_PATTERN


def _validate_workflow_id(workflow_id: str) -> None:
    """Reject workflow IDs that are unsafe as installed-storage path segments."""
    if (
        not isinstance(workflow_id, str)
        or not _SAFE_ID_PATTERN.fullmatch(workflow_id)
        or workflow_id in _RESERVED_WORKFLOW_IDS
    ):
        raise ValueError(f"Invalid workflow ID: {workflow_id!r}")


class WorkflowResolver:
    """Resolves a workflow ID to its composed ``WorkflowDefinition``.

    Collects layers from two tiers:
    - project-local overlays (``.specify/workflows/overlays/<id>/*.yml``)
    - the base workflow itself (``.specify/workflows/<id>/workflow.yml``)

    Resolution is lower-wins: overlays with lower priority numbers are applied
    later and override earlier edits on the same anchors.
    """

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self._sources = [
            ProjectOverlaySource(project_root),
            BaseWorkflowSource(project_root),
        ]
        self._composer = StepListComposer()

    def collect_all_layers(
        self, workflow_id: str, *, include_disabled: bool = False
    ) -> list[Layer]:
        """Collect overlays sorted by precedence, followed by the base layer.

        Lower priority numbers win. Ties are sorted alphabetically by source,
        matching ``PresetRegistry.list_by_priority()``. The base workflow is a
        foundation rather than a precedence candidate, so it is kept separate.
        """
        _validate_workflow_id(workflow_id)

        all_layers: list[Layer] = []
        for source in self._sources:
            all_layers.extend(
                source.collect(workflow_id, include_disabled=include_disabled)
            )

        overlays = [layer for layer in all_layers if layer.tier != "base"]
        base_layers = [layer for layer in all_layers if layer.tier == "base"]
        return (
            sorted(overlays, key=lambda layer: (layer.priority, layer.source))
            + base_layers
        )

    def resolve(self, workflow_id: str) -> WorkflowDefinition:
        """Resolve a workflow ID to its composed definition.

        This method composes layers but does not validate workflow semantics;
        callers should validate the returned definition when needed.

        Raises:
            FileNotFoundError: if the workflow cannot be found.
            ValueError: if layer collection/composition fails.
        """
        layers = self.collect_all_layers(workflow_id)
        definition, _ = self._composer.compose(layers)
        if definition is None:
            raise FileNotFoundError(f"Workflow not found: {workflow_id}")
        return definition

    def resolve_with_layers(
        self, workflow_id: str
    ) -> tuple[WorkflowDefinition, list[Layer], list[ComposedStep]]:
        """Resolve a workflow and return its definition plus layer attribution."""
        layers = self.collect_all_layers(workflow_id)
        definition, attribution = self._composer.compose(layers)
        if definition is None:
            raise FileNotFoundError(f"Workflow not found: {workflow_id}")
        return definition, layers, attribution


===== ARQUIVO: src/specify_cli/workflows/overlay/schema.py =====
"""Workflow overlay schema — dataclasses and validation for overlay manifests."""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import Any, Literal

from ...extensions import normalize_priority

# Safe single-segment identifiers: no path separators, no traversal, no dots.
_SAFE_ID_PATTERN = re.compile(r"^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$")
_RESERVED_OVERLAY_WORKFLOW_IDS: frozenset[str] = frozenset({"overlays"})
_RESERVED_WORKFLOW_IDS: frozenset[str] = frozenset({"overlays", "runs", "steps", "functions"})

VALID_OPERATIONS = frozenset({"insert_after", "insert_before", "replace", "remove"})

# Map shorthand keys to operation names.
_SHORTHAND_OPERATION_KEYS: frozenset[str] = VALID_OPERATIONS


@dataclass(frozen=True)
class OverlayEdit:
    """A single edit operation on a workflow step list."""

    operation: Literal["insert_after", "insert_before", "replace", "remove"]
    anchor: str
    step: dict[str, Any] | None = None


@dataclass
class Overlay:
    """A declared overlay (one YAML file)."""

    id: str
    extends: str
    edits: list[OverlayEdit]
    priority: int = 10
    enabled: bool = True


def _validate_safe_id(
    value: str,
    field_name: str,
    allow_reserved: bool = False,
    reserved_ids: frozenset[str] = _RESERVED_OVERLAY_WORKFLOW_IDS,
) -> str | None:
    """Return an error message if *value* is not a safe path segment ID."""
    if not isinstance(value, str) or not value:
        return f"Overlay '{field_name}' is required and must be a non-empty string."
    if not _SAFE_ID_PATTERN.fullmatch(value):
        return (
            f"Overlay '{field_name}' {value!r} contains invalid characters; "
            "only lowercase letters, digits, and hyphens are allowed."
        )
    if not allow_reserved and value in reserved_ids:
        return f"Overlay '{field_name}' {value!r} is reserved."
    return None


def _parse_edit(edit_raw: dict[str, Any], idx: int) -> tuple[OverlayEdit | None, str | None]:
    """Parse a single edit dict into an OverlayEdit or an error string."""
    # Iterate ``edit_raw`` rather than ``_SHORTHAND_OPERATION_KEYS``: the latter
    # is a frozenset, whose iteration order varies between processes with
    # string-hash randomization, so the error messages built from this list
    # named the offending keys in a different order on every run for the very
    # same overlay file. Dict keys are always hashable, so the membership test
    # is safe in this direction too.
    shorthand_keys = [key for key in edit_raw if key in _SHORTHAND_OPERATION_KEYS]
    has_operation = "operation" in edit_raw

    operation: str | None = None
    anchor: Any = None

    if shorthand_keys and has_operation:
        return None, (
            f"Edit at index {idx} mixes shorthand operation key "
            f"({shorthand_keys[0]!r}) with explicit 'operation' field."
        )

    if len(shorthand_keys) > 1:
        return None, (
            f"Edit at index {idx} has multiple operation keys: "
            f"{', '.join(repr(k) for k in shorthand_keys)}."
        )

    if shorthand_keys:
        operation = shorthand_keys[0]
        anchor = edit_raw[operation]
    elif has_operation:
        operation = edit_raw.get("operation")
        anchor = edit_raw.get("anchor")
    else:
        return None, f"Edit at index {idx} has no operation; expected one of {sorted(VALID_OPERATIONS)}."

    # ``operation`` comes straight from hand-edited YAML, so it may be an
    # unhashable mapping/sequence (``operation: {insert_after: a}`` when the
    # shorthand form is nested by mistake). Membership-testing an unhashable
    # value against the frozenset raises TypeError, which would escape this
    # never-raising validator; check the type first, like 'anchor' below.
    if not isinstance(operation, str) or operation not in VALID_OPERATIONS:
        return None, f"Edit at index {idx} has invalid operation {operation!r}."

    if not isinstance(anchor, str) or not anchor:
        return None, f"Edit at index {idx} has invalid 'anchor'."

    step = edit_raw.get("step")
    if operation == "remove":
        if step is not None:
            return None, f"Edit at index {idx} ('remove') must not include 'step'."
        return OverlayEdit(operation=operation, anchor=anchor), None

    if not isinstance(step, dict):
        return None, f"Edit at index {idx} ('{operation}') requires 'step' mapping."
    step_id = step.get("id")
    if not isinstance(step_id, str) or not step_id:
        return None, f"Edit at index {idx} step is missing required 'id'."
    if ":" in step_id:
        return None, (
            f"Edit at index {idx} step id {step_id!r} contains ':' "
            "which is reserved for engine-generated nested IDs."
        )
    return OverlayEdit(operation=operation, anchor=anchor, step=step), None


def validate_overlay_yaml(data: dict[str, Any]) -> tuple[Overlay | None, list[str]]:
    """Validate an overlay manifest dict and return (Overlay, errors).

    Errors are returned as a list of strings; validation never raises.
    """
    errors: list[str] = []

    if not isinstance(data, dict):
        return None, ["Overlay manifest must be a mapping."]

    overlay_id = data.get("id")
    if err := _validate_safe_id(overlay_id, "id"):
        errors.append(err)
        overlay_id = ""

    extends = data.get("extends")
    if err := _validate_safe_id(
        extends,
        "extends",
        reserved_ids=_RESERVED_WORKFLOW_IDS,
    ):
        errors.append(err)
        extends = ""

    priority = normalize_priority(data.get("priority", 10))

    edits_raw = data.get("edits")
    edits: list[OverlayEdit] = []
    if not isinstance(edits_raw, list):
        errors.append("Overlay 'edits' is required and must be a list.")
    elif not edits_raw:
        errors.append("Overlay 'edits' must be a non-empty list.")
    else:
        for idx, edit_raw in enumerate(edits_raw):
            if not isinstance(edit_raw, dict):
                errors.append(f"Edit at index {idx} must be a mapping.")
                continue
            edit, err = _parse_edit(edit_raw, idx)
            if err:
                errors.append(err)
                continue
            if edit is not None:
                edits.append(edit)

    enabled = data.get("enabled", True)
    if not isinstance(enabled, bool):
        errors.append("Overlay 'enabled' must be a boolean.")
        enabled = bool(enabled)

    if errors:
        return None, errors

    return (
        Overlay(
            id=overlay_id,
            extends=extends,
            priority=priority,
            edits=edits,
            enabled=enabled,
        ),
        [],
    )


===== ARQUIVO: src/specify_cli/workflows/step/__init__.py =====
"""Registration for the nested ``specify workflow step`` command group."""

from __future__ import annotations

import typer

step_app = typer.Typer(
    name="step",
    help="Manage workflow step types",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the step command group to the workflow app."""
    from .catalog import register as register_catalog

    register_catalog(step_app)

    # isort: off
    from . import command_list  # noqa: F401 -- registers handler
    from . import command_add  # noqa: F401 -- registers handler
    from . import command_remove  # noqa: F401 -- registers handler
    from . import command_search  # noqa: F401 -- registers handler
    from . import command_info  # noqa: F401 -- registers handler
    # isort: on

    app.add_typer(step_app, name="step")


===== ARQUIVO: src/specify_cli/workflows/step/_capture.py =====
"""Shared ``capture`` contract for the ``command`` and ``prompt`` steps.

Both steps stream the integration CLI's output to the terminal by default.
``capture: true`` retains stdout and stderr in the step output instead, capped
per stream by ``capture_max_bytes``. This module holds the parts of that
contract the two steps must agree on: validation, the output fields, and the
failure summary.
"""

from __future__ import annotations

import math
from typing import Any

from specify_cli.integrations._capture import (
    DEFAULT_CAPTURE_MAX_BYTES,
    capture_max_bytes_is_valid,
)


def capture_errors(config: dict[str, Any], label: str) -> list[str]:
    """Return errors for the ``capture``/``capture_max_bytes`` fields.

    Shared by execute() and validate() so both paths reject the same values
    with the same message. *label* names the step kind (``"Command"``).
    """
    step_id = config.get("id", "?")
    errors: list[str] = []
    capture = config.get("capture", False)
    if "capture" in config and not isinstance(capture, bool):
        errors.append(
            f"{label} step {step_id!r}: 'capture' must be true or false, "
            f"got {capture!r}."
        )
    if "capture_max_bytes" in config:
        max_bytes = config["capture_max_bytes"]
        if not capture_max_bytes_is_valid(max_bytes):
            errors.append(
                f"{label} step {step_id!r}: 'capture_max_bytes' must be a "
                f"positive integer or -1 (no limit), got {max_bytes!r}."
            )
        elif capture is not True:
            # A limit on a step that streams would silently do nothing.
            errors.append(
                f"{label} step {step_id!r}: 'capture_max_bytes' requires "
                f"'capture: true'."
            )
    return errors


def capture_limit(config: dict[str, Any]) -> int | None:
    """Return the per-stream byte limit, or ``None`` when the step streams.

    Call only after :func:`capture_errors` returned no errors.
    """
    if config.get("capture", False) is not True:
        return None
    return config.get("capture_max_bytes", DEFAULT_CAPTURE_MAX_BYTES)


def timeout_error(config: dict[str, Any], label: str) -> str | None:
    """Return an error message if ``config['timeout']`` is invalid, else None.

    Mirrors the shell and prompt steps: bool is rejected although it is an int
    subclass, and non-finite or oversized numbers are rejected because they
    would raise inside the subprocess wait.
    """
    if "timeout" not in config:
        return None
    timeout = config["timeout"]
    try:
        valid = (
            not isinstance(timeout, bool)
            and isinstance(timeout, (int, float))
            and math.isfinite(timeout)
            and timeout > 0
        )
    except OverflowError:
        valid = False
    if valid:
        return None
    return (
        f"{label} step {config.get('id', '?')!r}: 'timeout' must be a "
        f"positive number of seconds, got {timeout!r}."
    )


def record_capture(output: dict[str, Any], dispatch_result: dict[str, Any]) -> None:
    """Add the capture-only completeness fields to a step's *output*.

    ``*_truncated`` report the byte limit only; ``timed_out`` and
    ``interrupted`` report a stopped process, whose output is partial even
    without a limit.
    """
    for field in ("stdout_truncated", "stderr_truncated", "timed_out", "interrupted"):
        output[field] = bool(dispatch_result.get(field, False))


def capture_failure(
    dispatch_result: dict[str, Any],
    *,
    subject: str,
    timeout: float,
) -> str:
    """Return the error summary for a failed captured dispatch.

    The step error is written to ``log.jsonl`` and printed, so it never
    carries captured stderr; that text stays in ``output.stderr``.
    """
    if dispatch_result.get("interrupted"):
        return "Interrupted by user"
    if dispatch_result.get("timed_out"):
        return f"{subject} timed out after {timeout} seconds."
    return f"{subject} exited with code {dispatch_result['exit_code']}"


===== ARQUIVO: src/specify_cli/workflows/step/_dispatch_settings.py =====
"""Shared per-step dispatch settings for the ``command`` and ``prompt`` steps.

``reasoning_effort`` and ``context_size`` resolve like ``model``: the step's
value, else the workflow default, evaluated as an expression. A result of
``None`` or ``""`` leaves the setting unset, so a step can opt out of an
inherited default. Set values are passed to the integration, which translates
them into its CLI's own arguments or rejects them; see
:func:`specify_cli.integrations.base.check_dispatch_settings`. This module
holds the parts of that contract the two steps must agree on: validation,
resolution, and naming where a rejected value came from.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from specify_cli.integrations.base import (
    DISPATCH_SETTINGS,
    DispatchSettingsError,
    dispatch_setting_value_error,
)
from specify_cli.workflows.base import StepContext
from specify_cli.workflows.expressions import evaluate_expression


@dataclass(frozen=True)
class ResolvedDispatchSettings:
    """Dispatch settings resolved for one step execution."""

    #: Set values only, in ``DISPATCH_SETTINGS`` order.
    settings: dict[str, str]

    #: Where each set value came from: ``"step"`` or ``"workflow.<name>"``.
    sources: dict[str, str]

    #: Every setting's value, or ``None`` when unset, for the step output.
    outputs: dict[str, str | None]


def _is_unset(value: Any) -> bool:
    return value is None or value == ""


def dispatch_setting_errors(config: dict[str, Any], label: str) -> list[str]:
    """Return validation errors for the step's literal dispatch settings.

    ``None`` and ``""`` inherit the workflow default, and an expression is
    checked once it is resolved. *label* names the step kind (``"Command"``).
    """
    errors: list[str] = []
    for name in DISPATCH_SETTINGS:
        value = config.get(name)
        if _is_unset(value) or (isinstance(value, str) and "{{" in value):
            continue
        problem = dispatch_setting_value_error(name, value)
        if problem is not None:
            errors.append(f"{label} step {config.get('id', '?')!r}: {problem}")
    return errors


def resolve_dispatch_settings(
    config: dict[str, Any], context: StepContext, label: str
) -> ResolvedDispatchSettings | str:
    """Resolve the step's dispatch settings, or return an error message.

    A missing, ``None``, or ``""`` step value inherits the workflow default,
    and a value containing ``{{`` is evaluated. A result of ``None`` or ``""``
    leaves the setting unset without a second fallback; any other result must
    be a valid setting value. An error names the value's source.
    """
    settings: dict[str, str] = {}
    sources: dict[str, str] = {}
    for name in DISPATCH_SETTINGS:
        value = config.get(name)
        source = "step"
        if _is_unset(value):
            value = getattr(context, f"default_{name}", None)
            source = f"workflow.{name}"
        from_expression = isinstance(value, str) and "{{" in value
        if from_expression:
            value = evaluate_expression(value, context)
        if _is_unset(value):
            continue
        problem = dispatch_setting_value_error(
            name, value, from_expression=from_expression
        )
        if problem is not None:
            return (
                f"{label} step {config.get('id', '?')!r}: {problem} "
                f"{dispatch_settings_attribution(name, {name: source})}"
            )
        settings[name] = value
        sources[name] = source
    return ResolvedDispatchSettings(
        settings=settings,
        sources=sources,
        outputs={name: settings.get(name) for name in DISPATCH_SETTINGS},
    )


def dispatch_settings_attribution(
    setting: str | None, sources: Mapping[str, str]
) -> str:
    """Return where a rejected dispatch setting came from, for an error message.

    Names the source of *setting* when it was set. Otherwise, for example for
    an integration's own error that names no setting, lists every set setting
    with its source. Returns ``""`` when no setting was set.
    """
    if setting in sources:
        return f"(set by {sources[setting]})"
    listed = "; ".join(
        f"{name} from {sources[name]}" for name in DISPATCH_SETTINGS if name in sources
    )
    return f"(settings: {listed})" if listed else ""


def dispatch_settings_failure(
    label: str,
    config: dict[str, Any],
    error: DispatchSettingsError,
    sources: Mapping[str, str],
) -> str:
    """Return the step error for a dispatch setting the integration rejected."""
    message = f"{label} step {config.get('id', '?')!r}: {error}"
    attribution = dispatch_settings_attribution(error.setting, sources)
    return f"{message} {attribution}" if attribution else message


===== ARQUIVO: src/specify_cli/workflows/step/_helpers.py =====
"""Shared validation helpers for workflow step commands.

This module preserves the CLI-coupled ``*_or_exit`` entry points used by the
registered step commands. The behavior now lives in
:mod:`specify_cli.workflows.step.installer`; these wrappers print the shared
error prefix and exit, while the domain module stays CLI-independent.
"""

from __future__ import annotations

from .. import _commands as cli
from .installer import (
    _MAX_STEP_PACKAGE_BYTES,
    _MAX_STEP_PACKAGE_DEPTH,
    _MAX_STEP_PACKAGE_FILES,
    StepInstallError,
    resolve_steps_base_dir,
    validate_step_id,
)

__all__ = [
    "_MAX_STEP_PACKAGE_BYTES",
    "_MAX_STEP_PACKAGE_DEPTH",
    "_MAX_STEP_PACKAGE_FILES",
    "StepInstallError",
    "resolve_steps_base_dir",
    "validate_step_id",
]


def _validate_step_id_or_exit(step_id: str) -> None:
    """Validate that ``step_id`` is a single safe path component.

    Exits with code 1 on failure.
    """
    try:
        validate_step_id(step_id)
    except StepInstallError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1) from exc


def _resolve_steps_base_dir_or_exit(project_root: cli.Path) -> cli.Path:
    """Resolve .specify/workflows/steps while refusing symlinked parent directories."""
    try:
        return resolve_steps_base_dir(project_root)
    except StepInstallError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1) from exc


===== ARQUIVO: src/specify_cli/workflows/step/catalog/__init__.py =====
"""Step catalog domain API and nested CLI registration."""

from __future__ import annotations

from importlib import import_module
from typing import Any

import typer

from ...._download_security import MAX_JSON_CATALOG_BYTES as MAX_JSON_CATALOG_BYTES

catalog_app = typer.Typer(
    name="catalog",
    help="Manage step catalogs",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the step catalog group to the step app."""
    from . import command_list  # noqa: F401 -- registers handler
    from . import command_add  # noqa: F401 -- registers handler
    from . import command_remove  # noqa: F401 -- registers handler

    app.add_typer(catalog_app, name="catalog")


_DOMAIN_EXPORTS = {
    "StepCatalog",
    "StepCatalogEntry",
    "StepCatalogError",
    "StepRegistry",
    "StepValidationError",
}
_COMPATIBILITY_EXPORTS = {"json", "os"}


def __getattr__(name: str) -> Any:
    """Load step catalog domain symbols only when requested."""
    if name not in _DOMAIN_EXPORTS | _COMPATIBILITY_EXPORTS:
        raise AttributeError(name)
    domain = import_module(f"{__name__}._domain")
    value = getattr(domain, name)
    globals()[name] = value
    return value


__all__ = sorted(_DOMAIN_EXPORTS)


===== ARQUIVO: src/specify_cli/workflows/step/catalog/_domain.py =====
"""Step catalog discovery, installation, and registry domain API."""

from __future__ import annotations

import hashlib
import json
import logging
import os
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import yaml

from ...._download_security import (
    read_response_limited,
)
from ..._catalog_cache import read_cache_json, write_cache_json
from ..._package_registry import PackageRegistry

logger = logging.getLogger(__name__)


def _max_json_catalog_bytes() -> int:
    """Read the step-catalog compatibility size limit at call time."""
    from . import MAX_JSON_CATALOG_BYTES as configured_limit

    return configured_limit


# ---------------------------------------------------------------------------
# Step catalog errors
# ---------------------------------------------------------------------------


class StepCatalogError(Exception):
    """Base error for step catalog operations."""


class StepValidationError(StepCatalogError):
    """Validation error for step catalog config or step data."""


class _DuplicateCatalogField(StepCatalogError):
    """An ambiguous JSON object in a step catalog."""


def _unique_json_fields(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise _DuplicateCatalogField(f"Duplicate field '{key}' in step catalog.")
        result[key] = value
    return result


# ---------------------------------------------------------------------------
# StepCatalogEntry
# ---------------------------------------------------------------------------


@dataclass
class StepCatalogEntry:
    """Represents a single step catalog source in the catalog stack."""

    url: str
    name: str
    priority: int
    install_allowed: bool
    description: str = ""


# ---------------------------------------------------------------------------
# StepRegistry
# ---------------------------------------------------------------------------


class StepRegistry(PackageRegistry):
    """Manages the registry of installed custom step types.

    Tracks installed step types and their metadata in
    ``.specify/workflows/steps/step-registry.json``. Persistence and record
    mutation are shared with function packages in
    :class:`~specify_cli.workflows._package_registry.PackageRegistry`.
    """

    REGISTRY_FILE = "step-registry.json"
    RECORDS_KEY = "steps"
    DIRECTORY = "steps"
    LABEL = "step"
    ERROR = StepValidationError

    @property
    def steps_dir(self) -> Path:
        return self.base_dir


# ---------------------------------------------------------------------------
# StepCatalog
# ---------------------------------------------------------------------------


class StepCatalog:
    """Manages step catalog fetching, caching, and searching.

    Resolution order for catalog sources:
    1. ``SPECKIT_STEP_CATALOG_URL`` env var (overrides all)
    2. Project-level ``.specify/step-catalogs.yml``
    3. User-level ``~/.specify/step-catalogs.yml``
    4. Built-in defaults (official + community)
    """

    DEFAULT_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/"
        "workflows/step-catalog.json"
    )
    COMMUNITY_CATALOG_URL = (
        "https://raw.githubusercontent.com/github/spec-kit/main/"
        "workflows/step-catalog.community.json"
    )
    CACHE_DURATION = 3600  # 1 hour

    def __init__(self, project_root: Path) -> None:
        self.project_root = project_root
        self.steps_dir = project_root / ".specify" / "workflows" / "steps"
        self.cache_dir = self.steps_dir / ".cache"

    # -- Catalog resolution -----------------------------------------------

    def _validate_catalog_url(self, url: str) -> None:
        """Validate that a catalog URL uses HTTPS, including local hosts."""
        from urllib.parse import urlparse

        # A malformed authority (e.g. an unterminated IPv6 bracket
        # "https://[::1") makes urlparse / hostname access raise ValueError.
        # This validator's contract is to raise StepValidationError for a bad
        # URL, so surface that rather than leaking a raw ValueError past the
        # command handler (which only catches StepValidationError). Mirrors
        # specify_cli.catalogs (#3435).
        try:
            parsed = urlparse(url)
            hostname = parsed.hostname
            _ = parsed.port
        except (TypeError, ValueError):
            raise StepValidationError(
                f"Catalog URL is malformed: {url}"
            ) from None
        if parsed.scheme != "https":
            # A scheme-less value (``example.com/catalog.json``) would otherwise read
            # "got ://". The value itself is not echoed: callers render errors as Rich markup.
            got = f"{parsed.scheme}://" if parsed.scheme else "a URL with no scheme"
            raise StepValidationError(
                f"Catalog URL must use HTTPS (got {got})."
            )
        if not hostname:
            raise StepValidationError(
                "Catalog URL must be a valid URL with a host."
            )

    def _load_catalog_config(
        self, config_path: Path
    ) -> list[StepCatalogEntry] | None:
        """Load catalog stack configuration from a YAML file."""
        if not config_path.exists():
            return None
        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError) as exc:
            raise StepValidationError(
                f"Failed to read catalog config {config_path}: {exc}"
            ) from exc
        indexed_entries = self._parse_catalog_config(data, config_path)
        if indexed_entries is None:
            return None
        return [entry for _, entry in indexed_entries]

    def _parse_catalog_config(
        self, data: Any, config_path: Path, *, validate_urls: bool = True
    ) -> list[tuple[int, StepCatalogEntry]] | None:
        """Validate and order sources, retaining their original YAML positions."""
        # Same two guards as WorkflowCatalog._load_catalog_config above, kept in
        # lockstep: this is the step-catalog twin of that loader and read the
        # same way. Dropping ``or {}`` stops a falsy non-mapping top level from
        # being coerced past the isinstance check, and the ``catalogs`` shape
        # check runs before the emptiness check for the same reason.
        if data is None:
            return None
        if not isinstance(data, dict):
            raise StepValidationError(
                f"Invalid catalog config: expected a mapping, "
                f"got {type(data).__name__}"
            )
        catalogs_data = data.get("catalogs")
        if catalogs_data is None:
            return None
        if not isinstance(catalogs_data, list):
            raise StepValidationError(
                f"Invalid catalog config: 'catalogs' must be a list, "
                f"got {type(catalogs_data).__name__}"
            )
        if not catalogs_data:
            return None

        entries: list[tuple[int, StepCatalogEntry]] = []
        for idx, item in enumerate(catalogs_data):
            if not isinstance(item, dict):
                raise StepValidationError(
                    f"Invalid catalog entry at index {idx}: "
                    f"expected a mapping, got {type(item).__name__}"
                )
            url = str(item.get("url", "")).strip()
            if not url:
                continue
            if validate_urls:
                self._validate_catalog_url(url)
            raw_priority = item.get("priority", idx + 1)
            # bool is an int subclass: reject ``priority: true`` explicitly rather
            # than silently coercing it to 1 (mirrors CatalogStackBase).
            if isinstance(raw_priority, bool):
                raise StepValidationError(
                    f"Invalid priority for catalog "
                    f"'{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            try:
                priority = int(raw_priority)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — a ``priority: .inf``.
                raise StepValidationError(
                    f"Invalid priority for catalog "
                    f"'{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            raw_install = item.get("install_allowed", False)
            if isinstance(raw_install, str):
                install_allowed = raw_install.strip().lower() in (
                    "true",
                    "yes",
                    "1",
                )
            else:
                install_allowed = bool(raw_install)
            entries.append(
                (
                    idx,
                    StepCatalogEntry(
                        url=url,
                        name=str(item.get("name", f"catalog-{idx + 1}")),
                        priority=priority,
                        install_allowed=install_allowed,
                        description=str(item.get("description", "")),
                    ),
                )
            )
        entries.sort(key=lambda item: item[1].priority)
        if not entries:
            raise StepValidationError(
                f"Catalog config {config_path} contains {len(catalogs_data)} "
                f"entries but none have valid URLs."
            )
        return entries

    def get_active_catalogs(self) -> list[StepCatalogEntry]:
        """Get the ordered list of active step catalogs."""
        # 1. Environment variable override
        env_url = os.environ.get("SPECKIT_STEP_CATALOG_URL", "").strip()
        if env_url:
            self._validate_catalog_url(env_url)
            return [
                StepCatalogEntry(
                    url=env_url,
                    name="env-override",
                    priority=1,
                    install_allowed=True,
                    description="From SPECKIT_STEP_CATALOG_URL",
                )
            ]

        # 2. Project-level config
        project_config = self.project_root / ".specify" / "step-catalogs.yml"
        project_entries = self._load_catalog_config(project_config)
        if project_entries is not None:
            return project_entries

        # 3. User-level config
        home = Path.home()
        user_config = home / ".specify" / "step-catalogs.yml"
        user_entries = self._load_catalog_config(user_config)
        if user_entries is not None:
            return user_entries

        # 4. Built-in defaults
        return [
            StepCatalogEntry(
                url=self.DEFAULT_CATALOG_URL,
                name="default",
                priority=1,
                install_allowed=True,
                description="Official step types",
            ),
            StepCatalogEntry(
                url=self.COMMUNITY_CATALOG_URL,
                name="community",
                priority=2,
                install_allowed=False,
                description="Community-contributed step types (discovery only)",
            ),
        ]

    # -- Caching ----------------------------------------------------------

    def _get_cache_paths(self, url: str) -> tuple[Path, Path]:
        """Get cache file paths for a URL (hash-based)."""
        url_hash = hashlib.sha256(url.encode()).hexdigest()[:16]
        cache_file = self.cache_dir / f"step-catalog-{url_hash}.json"
        meta_file = self.cache_dir / f"step-catalog-{url_hash}-meta.json"
        return cache_file, meta_file

    def _is_url_cache_valid(self, url: str) -> bool:
        """Check if cached data for a URL is still fresh."""
        _, meta_file = self._get_cache_paths(url)
        try:
            meta = read_cache_json(self.project_root, meta_file)
            if not isinstance(meta, dict):
                return False
            fetched_at = float(meta.get("fetched_at", 0))
            return (time.time() - fetched_at) < self.CACHE_DURATION
        except (UnicodeError, json.JSONDecodeError, OSError, TypeError, ValueError):
            return False

    def _fetch_single_catalog(
        self, entry: StepCatalogEntry, force_refresh: bool = False
    ) -> dict[str, Any]:
        """Fetch a single catalog, using cache when possible."""
        cache_file, meta_file = self._get_cache_paths(entry.url)

        if not force_refresh and self._is_url_cache_valid(entry.url):
            try:
                cached = read_cache_json(
                    self.project_root, cache_file, object_pairs_hook=_unique_json_fields,
                )
                if isinstance(cached, dict):
                    return cached
            except _DuplicateCatalogField:
                raise
            except (UnicodeDecodeError, json.JSONDecodeError, OSError):
                # Ignore invalid/unreadable cache and fall back to fetching from source.
                pass

        from urllib.parse import urlparse

        from specify_cli.authentication.http import URLPolicyError, open_url as _open_url

        def _validate_url(url: str) -> None:
            # A malformed authority (e.g. "https://[::1") makes urlparse /
            # hostname access raise ValueError; treat it as a refused fetch
            # rather than leaking a raw ValueError (this also validates the
            # post-redirect resp.geturl(), so a hostile redirect target cannot
            # crash the fetch either).
            try:
                parsed = urlparse(url)
                hostname = parsed.hostname
                _ = parsed.port
            except (TypeError, ValueError):
                raise URLPolicyError(
                    f"Refusing to fetch catalog from malformed URL: {url}"
                ) from None
            if parsed.scheme != "https":
                raise URLPolicyError(
                    f"Refusing to fetch catalog from non-HTTPS URL: {url}"
                )
            if not hostname:
                raise URLPolicyError(
                    f"Refusing to fetch catalog from URL with no hostname: {url}"
                )

        # Validate EVERY redirect hop, not just the final URL: _open_url follows
        # redirects, so an https:// entry that 30x-redirects through http:// (or
        # to a non-HTTPS host mid-chain) could otherwise let a network attacker
        # rewrite the next hop and slip a payload past a final-URL-only check.
        # redirect_validator runs before each hop; the geturl() check below is
        # retained as a defense-in-depth backstop. Mirrors the presets/extensions
        # catalog fix (#3523 / #3524).
        def _validate_redirect(_old_url: str, new_url: str) -> None:
            _validate_url(new_url)

        try:
            _validate_url(entry.url)
            with _open_url(
                entry.url, timeout=30, redirect_validator=_validate_redirect
            ) as resp:
                _validate_url(resp.geturl())
                data = json.loads(
                    read_response_limited(
                        resp,
                        max_bytes=_max_json_catalog_bytes(),
                        error_type=StepCatalogError,
                        label="step catalog",
                    ).decode("utf-8"),
                    object_pairs_hook=_unique_json_fields,
                )
        except _DuplicateCatalogField:
            raise
        except URLPolicyError as exc:
            raise StepCatalogError(
                f"Failed to fetch catalog from {entry.url}: {exc.reason}"
            ) from exc
        except Exception as exc:
            try:
                cached = read_cache_json(
                    self.project_root, cache_file, object_pairs_hook=_unique_json_fields,
                )
                if isinstance(cached, dict):
                    return cached
            except _DuplicateCatalogField:
                raise
            except (UnicodeError, json.JSONDecodeError, ValueError, OSError):
                # Stale-cache read failed; let the original fetch error propagate.
                pass
            raise StepCatalogError(
                f"Failed to fetch catalog from {entry.url}: {exc}"
            ) from exc

        if not isinstance(data, dict):
            raise StepCatalogError(
                f"Catalog from {entry.url} is not a valid JSON object."
            )

        try:
            write_cache_json(self.project_root, cache_file, data, indent=2)
            write_cache_json(
                self.project_root, meta_file,
                {"url": entry.url, "fetched_at": time.time()},
            )
        except OSError as exc:
            logger.warning("Could not safely cache step catalog %s: %s", entry.url, exc)

        return data

    def _get_merged_steps(
        self, force_refresh: bool = False
    ) -> dict[str, dict[str, Any]]:
        """Merge steps from all active catalogs (lower priority number wins)."""
        catalogs = self.get_active_catalogs()
        merged: dict[str, dict[str, Any]] = {}
        fetch_errors = 0

        for entry in reversed(catalogs):
            try:
                data = self._fetch_single_catalog(entry, force_refresh)
            except _DuplicateCatalogField:
                raise
            except StepCatalogError:
                fetch_errors += 1
                continue
            steps = data.get("steps", {})
            if isinstance(steps, dict):
                for step_id, step_data in steps.items():
                    if not isinstance(step_data, dict):
                        continue
                    step_data["_catalog_name"] = entry.name
                    step_data["_install_allowed"] = entry.install_allowed
                    merged[step_id] = step_data
            elif isinstance(steps, list):
                seen_in_source: set[str] = set()
                for step_data in steps:
                    if not isinstance(step_data, dict):
                        continue
                    raw_step_id = step_data.get("id")
                    if raw_step_id is None:
                        continue
                    step_id = str(raw_step_id).strip()
                    if step_id:
                        if step_id in seen_in_source:
                            raise StepCatalogError(
                                f"Duplicate step ID '{step_id}' in catalog '{entry.name}'."
                            )
                        seen_in_source.add(step_id)
                        step_data["id"] = step_id
                        step_data["_catalog_name"] = entry.name
                        step_data["_install_allowed"] = entry.install_allowed
                        merged[step_id] = step_data
        if fetch_errors == len(catalogs) and catalogs:
            raise StepCatalogError("All configured step catalogs failed to fetch.")
        return merged

    # -- Public API -------------------------------------------------------

    def search(
        self,
        query: str | None = None,
    ) -> list[dict[str, Any]]:
        """Search step types across all configured catalogs."""
        from ._versions import available_versions

        merged = self._get_merged_steps()
        results: list[dict[str, Any]] = []

        for step_id, step_data in merged.items():
            available_versions(step_data, step_id)
            step_data.setdefault("id", step_id)
            if query:
                q = query.lower()
                searchable = " ".join(
                    [
                        str(step_data.get("name") or ""),
                        str(step_data.get("description") or ""),
                        str(step_data.get("id") or ""),
                    ]
                ).lower()
                if q not in searchable:
                    continue
            results.append(step_data)
        return results

    def get_step_info(
        self, step_id: str, version: str | None = None
    ) -> dict[str, Any] | None:
        """Get the current or an exact release from the winning catalog."""
        from ._versions import select_release

        merged = self._get_merged_steps()
        step = merged.get(step_id)
        if step:
            step.setdefault("id", step_id)
            return select_release(step, step_id, version)
        return None

    def get_catalog_configs(self) -> list[dict[str, Any]]:
        """Return current catalog configuration as a list of dicts."""
        entries = self.get_active_catalogs()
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

    def add_catalog(self, url: str, name: str | None = None) -> str:
        """Add a catalog source to the project-level config."""
        url = url.strip()
        self._validate_catalog_url(url)
        config_path = self.project_root / ".specify" / "step-catalogs.yml"
        normalized_name = str(name).strip() if name is not None else ""

        data: dict[str, Any] = {"catalogs": []}
        if config_path.exists():
            try:
                raw = yaml.safe_load(config_path.read_text(encoding="utf-8"))
            except (yaml.YAMLError, OSError, UnicodeDecodeError) as exc:
                raise StepValidationError(
                    f"Catalog config file is unreadable or malformed: {exc}"
                ) from exc
            if raw is None:
                raw = {}
            elif not isinstance(raw, dict):
                raise StepValidationError(
                    "Catalog config file is corrupted (expected a mapping)."
                )
            data = raw

        catalogs = data.get("catalogs", [])
        if not isinstance(catalogs, list):
            raise StepValidationError(
                "Catalog config 'catalogs' must be a list."
            )
        for idx, cat in enumerate(catalogs):
            if (
                isinstance(cat, dict)
                and str(cat.get("url", "")).strip() == url
            ):
                generated_name = f"catalog-{idx + 1}"
                existing_name = str(cat.get("name") or generated_name).strip()
                if not normalized_name or existing_name == normalized_name:
                    self._load_catalog_config(config_path)
                    return "unchanged"
                raise StepValidationError(
                    f"Catalog URL already configured: {url}"
                )

        # Coerce existing priorities to int with a safe fallback so a user-edited
        # step-catalogs.yml with a non-integer priority (e.g. "1") doesn't blow up.
        def _coerce_priority(value: Any) -> int:
            try:
                return int(value)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — treat an uncoercible
                # existing priority as 0 rather than crashing 'catalog add'.
                return 0

        max_priority = max(
            (
                _coerce_priority(cat.get("priority", 0))
                for cat in catalogs
                if isinstance(cat, dict)
            ),
            default=0,
        )
        catalogs.append(
            {
                "name": normalized_name or f"catalog-{len(catalogs) + 1}",
                "url": url,
                "priority": max_priority + 1,
                "install_allowed": True,
                "description": "",
            }
        )
        data["catalogs"] = catalogs

        try:
            config_path.parent.mkdir(parents=True, exist_ok=True)
            with open(config_path, "w", encoding="utf-8") as f:
                yaml.dump(
                    data, f, default_flow_style=False, sort_keys=False, allow_unicode=True
                )
        except OSError as exc:
            raise StepValidationError(
                f"Failed to write catalog config {config_path}: {exc}"
            ) from exc
        return "added"

    def remove_catalog(self, index: int) -> str:
        """Remove a project source by its index in the active catalog list."""
        if os.environ.get("SPECKIT_STEP_CATALOG_URL", "").strip():
            raise StepValidationError(
                "The active catalog comes from SPECKIT_STEP_CATALOG_URL. "
                "Unset that variable to remove a project catalog source."
            )
        config_path = self.project_root / ".specify" / "step-catalogs.yml"
        if not config_path.exists():
            raise StepValidationError("No step catalog config file found.")

        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeDecodeError) as exc:
            raise StepValidationError(
                f"Catalog config file is unreadable or malformed: {exc}"
            ) from exc
        entries = self._parse_catalog_config(
            data, config_path, validate_urls=False
        ) or []

        if index < 0 or index >= len(entries):
            raise StepValidationError(
                f"Catalog index {index} out of range (0-{len(entries) - 1})."
            )

        source_index, entry = entries[index]
        data["catalogs"].pop(source_index)

        try:
            with open(config_path, "w", encoding="utf-8") as f:
                yaml.dump(
                    data, f, default_flow_style=False, sort_keys=False, allow_unicode=True
                )
        except OSError as exc:
            raise StepValidationError(
                f"Failed to write catalog config {config_path}: {exc}"
            ) from exc

        return entry.name


===== ARQUIVO: src/specify_cli/workflows/step/catalog/_versions.py =====
"""Release selection for step catalog entries."""

from __future__ import annotations

import re
from pathlib import PurePosixPath
from typing import Any

from packaging.version import InvalidVersion, Version

from ._domain import StepCatalogError

_DIGEST = re.compile(r"[0-9a-fA-F]{64}\Z")
_CURRENT_ONLY = frozenset(
    {
        "version",
        "url",
        "step_yml_url",
        "init_url",
        "extra_files",
        "sha256",
        "requires",
        "provides",
        "releases",
    }
)


def validate_checksums(entry: dict[str, Any], step_id: str, *, required: bool) -> None:
    """Check that a release pins exactly the files its installer downloads."""
    hashes = entry.get("sha256")
    if hashes is None and not required:
        return
    files = entry.get("extra_files", {})
    if not isinstance(files, dict) or any(
        not isinstance(path, str)
        or not path.strip()
        or "\\" in path
        or any(part in ("", ".", "..") for part in path.split("/"))
        or PurePosixPath(path).is_absolute()
        or path.casefold() in ("step.yml", "__init__.py")
        or not isinstance(url, str)
        or not url.strip()
        for path, url in files.items()
    ):
        raise StepCatalogError(f"Step '{step_id}' has invalid extra_files.")
    expected = {"step.yml", "__init__.py", *files}
    if (
        not isinstance(hashes, dict)
        or hashes.keys() != expected
        or any(
            not isinstance(value, str) or not _DIGEST.fullmatch(value)
            for value in hashes.values()
        )
    ):
        raise StepCatalogError(
            f"Step '{step_id}' needs SHA-256 digests for exactly {sorted(expected)}."
        )


def _validated_releases(
    entry: dict[str, Any], step_id: str
) -> dict[str, dict[str, Any]]:
    if "releases" not in entry:
        return {}
    releases = entry["releases"]
    if not isinstance(releases, dict):
        raise StepCatalogError(f"Step '{step_id}' has an invalid releases mapping.")
    if entry.get("id", step_id) != step_id:
        raise StepCatalogError(f"Step '{step_id}' has a mismatched catalog ID.")
    current = entry.get("version")
    if not isinstance(current, str) or not current.strip():
        raise StepCatalogError(f"Step '{step_id}' has releases but no current version.")
    try:
        seen = {Version(current)}
    except InvalidVersion:
        raise StepCatalogError(
            f"Step '{step_id}' has invalid current version '{current}'."
        ) from None
    for release_version, record in releases.items():
        if not isinstance(release_version, str) or not release_version.strip():
            raise StepCatalogError(
                f"Step '{step_id}' has an invalid release version key."
            )
        try:
            normalized = Version(release_version)
        except InvalidVersion:
            raise StepCatalogError(
                f"Step '{step_id}' has invalid release version '{release_version}'."
            ) from None
        if normalized in seen:
            raise StepCatalogError(
                f"Step '{step_id}' repeats release version '{release_version}'."
            )
        seen.add(normalized)
        if not isinstance(record, dict):
            raise StepCatalogError(
                f"Step '{step_id}' release '{release_version}' must be an object."
            )
        if any(
            key in record
            for key in (
                "id",
                "version",
                "releases",
                "_catalog_name",
                "_install_allowed",
            )
        ):
            raise StepCatalogError(
                f"Step '{step_id}' release '{release_version}' "
                "contains reserved fields."
            )
        url = record.get("step_yml_url", record.get("url"))
        if (
            not isinstance(url, str)
            or not url.strip()
            or (
                "url" in record
                and "step_yml_url" in record
                and record["url"] != record["step_yml_url"]
            )
        ):
            raise StepCatalogError(
                f"Step '{step_id}' release '{release_version}' needs a step.yml URL."
            )
        init_url = record.get("init_url")
        if (
            init_url is not None
            and (not isinstance(init_url, str) or not init_url.strip())
        ) or (init_url is None and not url.endswith("step.yml")):
            raise StepCatalogError(
                f"Step '{step_id}' release '{release_version}' "
                "needs an __init__.py URL."
            )
        for field in ("requires", "provides"):
            if field in record and not isinstance(record[field], dict):
                raise StepCatalogError(
                    f"Step '{step_id}' release '{release_version}' has invalid {field}."
                )
        validate_checksums(record, step_id, required=True)
    return releases


def select_release(
    entry: dict[str, Any], step_id: str, version: str | None
) -> dict[str, Any] | None:
    """Select a release from the winning entry; never consult another source."""
    releases = _validated_releases(entry, step_id)
    current = entry.get("version")
    if version is None or version == current:
        return entry
    try:
        requested = Version(version)
    except InvalidVersion:
        return None
    if isinstance(current, str):
        try:
            if requested == Version(current):
                return entry
        except InvalidVersion:
            pass  # Legacy versions still support exact spelling above.
    for advertised, record in releases.items():
        if requested == Version(advertised):
            common = {
                key: value for key, value in entry.items() if key not in _CURRENT_ONLY
            }
            return {**common, **record, "version": advertised}
    return None


def available_versions(entry: dict[str, Any], step_id: str) -> list[str]:
    """List the advertised current version before historical versions."""
    releases = _validated_releases(entry, step_id)
    current = entry.get("version")
    if not isinstance(current, str) or not current:
        return []
    return [current, *sorted(releases, key=Version, reverse=True)]


===== ARQUIVO: src/specify_cli/workflows/step/catalog/command_add.py =====
"""Command handler for ``specify workflow step catalog add``."""

from __future__ import annotations

from ... import _commands as cli
from . import catalog_app


@catalog_app.command("add")
def workflow_step_catalog_add(
    url: str = cli.typer.Argument(..., help="Catalog URL to add"),
    name: str | None = cli.typer.Option(None, "--name", help="Catalog name"),
):
    """Add a step catalog source."""
    from . import StepCatalog, StepValidationError

    project_root = cli._require_specify_project()

    catalog = StepCatalog(project_root)
    try:
        status = catalog.add_catalog(url, name)
    except StepValidationError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    safe_url = cli._escape_markup(url.strip())
    if status == "unchanged":
        cli.console.print(
            f"[green]✓[/green] Step catalog source already configured: {safe_url}"
        )
    else:
        cli.console.print(
            f"[green]✓[/green] Step catalog source added: {safe_url}"
        )


===== ARQUIVO: src/specify_cli/workflows/step/catalog/command_list.py =====
"""Command handler for ``specify workflow step catalog list``."""

from __future__ import annotations

from ... import _commands as cli
from . import catalog_app


@catalog_app.command("list")
def workflow_step_catalog_list():
    """List configured step catalog sources."""
    from . import StepCatalog, StepCatalogError

    project_root = cli._require_specify_project()
    catalog = StepCatalog(project_root)

    try:
        configs = catalog.get_catalog_configs()
    except StepCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {exc}")
        raise cli.typer.Exit(1)

    cli.console.print("\n[bold cyan]Step Catalog Sources:[/bold cyan]\n")
    for i, cfg in enumerate(configs):
        install_status = (
            "[green]install allowed[/green]"
            if cfg["install_allowed"]
            else "[yellow]discovery only[/yellow]"
        )
        cli.console.print(
            f"  [{i}] [bold]{cli._escape_markup(str(cfg['name']))}[/bold] — {install_status}"
        )
        cli.console.print(f"      {cli._escape_markup(str(cfg['url']))}")
        if cfg.get("description"):
            cli.console.print(
                f"      [dim]{cli._escape_markup(str(cfg['description']))}[/dim]"
            )
        cli.console.print()


===== ARQUIVO: src/specify_cli/workflows/step/catalog/command_remove.py =====
"""Command handler for ``specify workflow step catalog remove``."""

from __future__ import annotations

from ... import _commands as cli
from . import catalog_app


@catalog_app.command("remove")
def workflow_step_catalog_remove(
    index: int = cli.typer.Argument(
        ..., help="Catalog index to remove (from 'step catalog list')"
    ),
):
    """Remove a step catalog source by index."""
    from . import StepCatalog, StepValidationError

    project_root = cli._require_specify_project()

    catalog = StepCatalog(project_root)
    try:
        removed_name = catalog.remove_catalog(index)
    except StepValidationError as exc:
        cli.console.print(f"[red]Error:[/red] {exc}")
        raise cli.typer.Exit(1)

    safe_name = cli._escape_markup(removed_name)
    cli.console.print(f"[green]✓[/green] Step catalog source '{safe_name}' removed")


===== ARQUIVO: src/specify_cli/workflows/step/command/__init__.py =====
"""Command step — dispatches a Spec Kit command to an integration CLI."""

from __future__ import annotations

import inspect
import shutil
from pathlib import Path
from typing import Any

from specify_cli.integrations.base import (
    DispatchSettingsError,
    check_dispatch_settings,
    requested_dispatch_settings,
)
from specify_cli.integrations.installer import project_dispatch
from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression
from specify_cli.workflows.step._capture import (
    capture_errors,
    capture_failure,
    capture_limit,
    record_capture,
    timeout_error,
)
from specify_cli.workflows.step._dispatch_settings import (
    dispatch_setting_errors,
    dispatch_settings_failure,
    resolve_dispatch_settings,
)

_DEFAULT_CAPTURE_TIMEOUT = 600


class CommandStep(StepBase):
    """Default step type — invokes a Spec Kit command via the integration CLI.

    The command files (skills, markdown, TOML) are already installed in
    the integration's directory on disk.  This step tells the CLI to
    execute the command by name (e.g. ``/speckit.specify`` or
    ``/speckit-specify``) rather than reading the file contents.

    .. note::

        CLI output is streamed to the terminal for live progress.
        ``output.exit_code`` is always captured and can be referenced
        by later steps (e.g. ``{{ steps.specify.output.exit_code }}``).
        ``capture: true`` retains the CLI's textual stdout and stderr in
        ``output.stdout``/``output.stderr`` instead of streaming them,
        capped per stream by ``capture_max_bytes`` and bounded by
        ``timeout`` (default 600 seconds). ``timeout`` applies only to a
        captured step; a streaming step has none.
    """

    type_key = "command"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        command = config.get("command", "")
        # validate() rejects a non-string 'command', but the engine does not
        # auto-validate before execute(); an unvalidated run would pass the value
        # to build_command_invocation() (via _try_dispatch) and crash there with a
        # raw AttributeError (command_name.startswith(...) on a list/int/None).
        # Fail the step with the same contract error instead, mirroring the
        # 'input'/'options' guards below.
        if not isinstance(command, str):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Command step {config.get('id', '?')!r}: 'command' must be a "
                    f"string, got {type(command).__name__}."
                ),
            )

        input_data = config.get("input", {})
        # validate() rejects a non-mapping input, but the engine does not
        # auto-validate before execute(); a workflow that skipped validation can
        # still reach here. Fail the step with the same contract error rather
        # than silently coercing to {} and dispatching with empty args — that
        # would change the command's meaning, hide the config error, and report
        # COMPLETED, defeating the per-step FAILED / continue_on_error behavior.
        if not isinstance(input_data, dict):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Command step {config.get('id', '?')!r}: 'input' must be a "
                    f"mapping, got {type(input_data).__name__}."
                ),
            )

        # Resolve expressions in input
        resolved_input: dict[str, Any] = {}
        for key, value in input_data.items():
            resolved_input[key] = evaluate_expression(value, context)

        # Resolve integration (step → workflow default → project default).
        # Fall back to the workflow default ONLY for a genuinely-unset value
        # (missing / YAML-null / empty string). A ``config.get(...) or ...``
        # would also swallow a falsey *non-string* ([], {}, 0, False), coercing
        # it to the default before the guard below runs — so on an unvalidated
        # execute() such a step would silently dispatch with the configured
        # default instead of failing. Fall through instead, so every non-string
        # reaches the type guard.
        integration = config.get("integration")
        if integration is None or integration == "":
            integration = context.default_integration
        if integration and isinstance(integration, str) and "{{" in integration:
            integration = evaluate_expression(integration, context)

        # Resolve model (same fallback rationale as 'integration' above).
        model = config.get("model")
        if model is None or model == "":
            model = context.default_model
        if model and isinstance(model, str) and "{{" in model:
            model = evaluate_expression(model, context)

        # A non-string integration/model — a literal list/dict/number that
        # skipped validation, an unvalidated workflow-level default, or an
        # expression that resolved to one — crashes downstream: get_integration()
        # uses the value as a dict key (raw TypeError on an unhashable list/dict,
        # even on a *validated* run) and build_exec_args() feeds model into the
        # CLI argv. Fail the step with the contract error rather than taking down
        # the whole run, mirroring the 'input'/'options' guards above. ``None``
        # stays valid — it means "unset" and falls back to dispatch-not-possible.
        if integration is not None and not isinstance(integration, str):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Command step {config.get('id', '?')!r}: 'integration' must "
                    f"be a string, got {type(integration).__name__}."
                ),
            )
        if model is not None and not isinstance(model, str):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Command step {config.get('id', '?')!r}: 'model' must be a "
                    f"string, got {type(model).__name__}."
                ),
            )

        dispatch = resolve_dispatch_settings(config, context, "Command")
        if isinstance(dispatch, str):
            return StepResult(status=StepStatus.FAILED, error=dispatch)

        # Merge options (workflow defaults ← step overrides)
        options = dict(context.default_options)
        step_options = config.get("options", {})
        # Same rationale as 'input': a malformed options fails the step rather
        # than being silently ignored (which would let an invalid step run and
        # apparently complete).
        if not isinstance(step_options, dict):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Command step {config.get('id', '?')!r}: 'options' must be a "
                    f"mapping, got {type(step_options).__name__}."
                ),
            )
        options.update(step_options)

        runtime_config = self._resolve_runtime_config(config, context)
        if isinstance(runtime_config, str):
            return StepResult(status=StepStatus.FAILED, error=runtime_config)
        integration_args, integration_options = runtime_config

        # Same rationale as the guards above: an unvalidated run must fail the
        # step on a malformed capture/timeout rather than dispatch with a
        # coerced default or crash inside the subprocess wait. 'timeout' only
        # applies to a captured step, so it is only checked for one.
        capture_config_errors = capture_errors(config, "Command")
        if capture_config_errors:
            return StepResult(
                status=StepStatus.FAILED, error=capture_config_errors[0]
            )
        capture_max_bytes = capture_limit(config)
        timeout = _DEFAULT_CAPTURE_TIMEOUT
        if capture_max_bytes is not None:
            invalid_timeout = timeout_error(config, "Command")
            if invalid_timeout is not None:
                return StepResult(status=StepStatus.FAILED, error=invalid_timeout)
            timeout = config.get("timeout", _DEFAULT_CAPTURE_TIMEOUT)

        # A lone ``{{ }}`` block keeps its typed value, so an ``args`` reference
        # with nothing behind it (an optional input that was not supplied, an
        # output key the earlier step does not produce) is None. ``str()`` sent
        # that to the agent as the text "None"; send no arguments instead, as
        # for a missing 'args' key and as interpolation renders None in text.
        raw_args = resolved_input.get("args", "")
        args_str = "" if raw_args is None else str(raw_args)
        output: dict[str, Any] = {
            "command": command,
            "integration": integration,
            "model": model,
            **dispatch.outputs,
            "options": options,
            "input": resolved_input,
            "integration_args": integration_args,
            "integration_options": integration_options,
        }

        # Attempt CLI dispatch. Integration-specific runtime validation occurs
        # before executable detection so malformed options remain actionable
        # even when the selected CLI is not installed.
        try:
            dispatch_result = self._try_dispatch(
                command,
                integration,
                model,
                args_str,
                context,
                integration_args,
                integration_options,
                capture_max_bytes=capture_max_bytes,
                timeout=timeout,
                **dispatch.settings,
            )
        except DispatchSettingsError as exc:
            output["exit_code"] = 1
            output["dispatched"] = False
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=dispatch_settings_failure(
                    "Command", config, exc, dispatch.sources
                ),
            )
        except ValueError as exc:
            output["exit_code"] = 1
            output["dispatched"] = False
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=f"Command step {config.get('id', '?')!r}: {exc}",
            )

        if dispatch_result is not None:
            output["exit_code"] = dispatch_result["exit_code"]
            output["stdout"] = dispatch_result["stdout"]
            output["stderr"] = dispatch_result["stderr"]
            output["dispatched"] = True
            if capture_max_bytes is not None:
                record_capture(output, dispatch_result)
            if dispatch_result["exit_code"] != 0:
                if capture_max_bytes is not None:
                    error = capture_failure(
                        dispatch_result, subject="Command", timeout=timeout
                    )
                else:
                    error = (
                        dispatch_result["stderr"]
                        or f"Command exited with code {dispatch_result['exit_code']}"
                    )
                return StepResult(
                    status=StepStatus.FAILED,
                    output=output,
                    error=error,
                )
            return StepResult(
                status=StepStatus.COMPLETED,
                output=output,
            )
        else:
            output["exit_code"] = 1
            output["dispatched"] = False
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=(
                    f"Cannot dispatch command {command!r}: "
                    f"integration {integration!r} CLI not found or not installed, "
                    f"or the integration does not support CLI dispatch. "
                    f"If the CLI is missing, install it or check "
                    f"'specify integration list'; if the integration does not "
                    f"support CLI dispatch, set the step's 'integration' to one "
                    f"that does."
                ),
            )

    @staticmethod
    @project_dispatch
    def _try_dispatch(
        command: str,
        integration_key: str | None,
        model: str | None,
        args: str,
        context: StepContext,
        integration_args: list[str],
        integration_options: dict[str, Any],
        *,
        capture_max_bytes: int | None = None,
        timeout: float = _DEFAULT_CAPTURE_TIMEOUT,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> dict[str, Any] | None:
        """Invoke *command* by name through the integration CLI.

        The integration's ``dispatch_command`` builds the native
        slash-command invocation (e.g. ``/speckit.specify`` for
        markdown agents, ``/speckit-specify`` for skills agents),
        then executes the CLI non-interactively.

        With *capture_max_bytes* set, the CLI's textual output is captured
        (bounded by that limit and by *timeout*) instead of streamed.

        *reasoning_effort* and *context_size* are checked by
        ``check_dispatch_settings`` before executable detection and forwarded
        to ``dispatch_command`` only when set.

        Returns the dispatch result dict, or ``None`` if dispatch is
        not possible (integration not found, CLI not installed, or
        dispatch not supported). Raises ``ValueError`` if capture is
        requested from an integration whose ``dispatch_command`` predates
        the capture keywords, and ``DispatchSettingsError`` if the
        integration rejects a dispatch setting.
        """
        if not integration_key or not isinstance(integration_key, str):
            # A non-string integration (a list/dict/expression that resolved to
            # one) would raise TypeError: unhashable type from get_integration's
            # dict lookup below and abort the whole run. Treat it as "not
            # dispatchable" so execute() falls through to its FAILED StepResult.
            return None

        try:
            from specify_cli.integrations import get_integration
        except ImportError:
            return None

        impl = get_integration(integration_key)
        if impl is None:
            return None

        impl.validate_runtime_config(integration_args, integration_options)
        dispatch_settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if dispatch_settings:
            check_dispatch_settings(impl, dispatch_settings, via="dispatch_command")

        project_root = Path(context.project_root) if context.project_root else None

        # Build sample args for fallback executable detection when impl.key is not executable.
        exec_args = impl.build_exec_args(
            "test",
            integration_args=integration_args,
            integration_options=integration_options,
            project_root=project_root,
        )

        # Check if the CLI tool is actually installed.
        # Try the integration key first (covers most agents), then fall back
        # to exec_args[0] for agents whose executable differs.
        cli_path = shutil.which(impl.key)
        fallback_cli_path = shutil.which(exec_args[0]) if exec_args else None
        if cli_path is None and fallback_cli_path is None:
            return None

        capture_kwargs: dict[str, Any] = {}
        if capture_max_bytes is not None:
            capture_kwargs = {
                "stream": False,
                "output_json": False,
                "timeout": timeout,
                "capture_max_bytes": capture_max_bytes,
            }
            # An installed integration may override dispatch_command() with
            # the signature from before these keywords existed; calling it
            # would raise a raw TypeError and take down the run.
            parameters = inspect.signature(impl.dispatch_command).parameters
            if not any(
                parameter.kind is inspect.Parameter.VAR_KEYWORD
                for parameter in parameters.values()
            ) and not all(name in parameters for name in capture_kwargs):
                raise ValueError(
                    f"integration {integration_key!r} does not support "
                    f"'capture: true'."
                )

        try:
            return impl.dispatch_command(
                command,
                args=args,
                project_root=project_root,
                model=model,
                integration_args=integration_args,
                integration_options=integration_options,
                **capture_kwargs,
                **dispatch_settings,
            )
        except (NotImplementedError, OSError):
            return None

    @staticmethod
    def _resolve_runtime_config(
        config: dict[str, Any], context: StepContext
    ) -> tuple[list[str], dict[str, Any]] | str:
        """Resolve and validate this step's per-integration runtime config."""
        step_id = config.get("id", "?")

        raw_args = config.get("integration_args", [])
        if not isinstance(raw_args, list):
            return (
                f"Command step {step_id!r}: 'integration_args' must be a list."
            )

        resolved_args: list[str] = []
        for index, value in enumerate(raw_args):
            resolved = evaluate_expression(value, context)
            if not isinstance(resolved, str):
                return (
                    f"Command step {step_id!r}: 'integration_args[{index}]' "
                    f"must resolve to a string, got {type(resolved).__name__}."
                )
            resolved_args.append(resolved)

        raw_options = config.get("integration_options", {})
        if not isinstance(raw_options, dict):
            return (
                f"Command step {step_id!r}: 'integration_options' must be a "
                "mapping."
            )
        if not all(isinstance(key, str) for key in raw_options):
            return (
                f"Command step {step_id!r}: 'integration_options' keys must be "
                "strings."
            )

        resolved_options = {
            key: evaluate_expression(value, context)
            for key, value in raw_options.items()
        }
        return resolved_args, resolved_options

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "command" not in config:
            errors.append(
                f"Command step {config.get('id', '?')!r} is missing 'command' field."
            )
        elif not isinstance(config["command"], str):
            # execute() passes 'command' straight to the integration's
            # build_command_invocation(), which does command_name.startswith(...);
            # a non-string (null, list, int) crashes there with a raw
            # AttributeError once dispatch is attempted. Reject it at validation,
            # mirroring the prompt-step 'prompt' and shell-step 'run' type checks.
            # An expression like "{{ ... }}" is still a str, so it stays valid.
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'command' must be a "
                f"string, got {type(config['command']).__name__}."
            )
        # execute() iterates input.items() and options.update(step_options); a
        # non-mapping here would raise at run time. Validate the shape like the
        # sibling steps (switch 'cases', fan-out 'step') so it is reported, not
        # crashed on.
        if "input" in config and not isinstance(config["input"], dict):
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'input' must be a mapping."
            )
        if "options" in config and not isinstance(config["options"], dict):
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'options' must be a mapping."
            )
        if "integration_args" in config and not isinstance(
            config["integration_args"], list
        ):
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'integration_args' "
                "must be a list."
            )
        elif isinstance(config.get("integration_args"), list):
            for index, value in enumerate(config["integration_args"]):
                if not isinstance(value, str):
                    errors.append(
                        f"Command step {config.get('id', '?')!r}: "
                        f"'integration_args[{index}]' must be a string."
                    )
        if "integration_options" in config and not isinstance(
            config["integration_options"], dict
        ):
            errors.append(
                f"Command step {config.get('id', '?')!r}: "
                "'integration_options' must be a mapping."
            )
        elif isinstance(config.get("integration_options"), dict) and not all(
            isinstance(key, str) for key in config["integration_options"]
        ):
            errors.append(
                f"Command step {config.get('id', '?')!r}: "
                "'integration_options' keys must be strings."
            )
        # execute() passes 'integration' to get_integration(), which uses it as a
        # dict key — a non-string (list/dict) raises a raw TypeError (unhashable),
        # even on a validated run — and feeds 'model' into the CLI argv. Reject a
        # literal non-string here, mirroring the sibling type checks. ``None``
        # (an explicit ``integration:``/``model:`` YAML null) means "inherit the
        # workflow default" and stays valid; an expression like "{{ ... }}" is
        # still a str, so it stays valid too.
        integration = config.get("integration")
        if integration is not None and not isinstance(integration, str):
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'integration' must be a "
                f"string, got {type(integration).__name__}."
            )
        model = config.get("model")
        if model is not None and not isinstance(model, str):
            errors.append(
                f"Command step {config.get('id', '?')!r}: 'model' must be a "
                f"string, got {type(model).__name__}."
            )
        errors.extend(dispatch_setting_errors(config, "Command"))
        errors.extend(capture_errors(config, "Command"))
        # 'timeout' is only applied to a captured step, so a streaming step's
        # value is left unchecked as it always was.
        if config.get("capture") is True:
            invalid_timeout = timeout_error(config, "Command")
            if invalid_timeout is not None:
                errors.append(invalid_timeout)
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/command_add.py =====
"""Command handler for ``specify workflow step add``.

The registered handler stays a thin orchestrator: it parses options, validates
them, and dispatches to a per-source private helper (catalog, ``--dev`` local
directory, and ``--from`` archive URL). All three sources converge on
``step/installer.py``'s single validation + staged-commit path.
"""

from __future__ import annotations

import hashlib
import sys
from typing import Annotated

from .. import _commands as cli
from . import _helpers as step_helpers
from . import step_app

_MAX_STEP_CATALOG_RESPONSE_BYTES = 50 * 1024 * 1024


def _print_installed(step_id: str, entry: dict) -> None:
    step_name = entry.get("name") or step_id
    cli.console.print(
        "[green]✓[/green] Step type "
        f"'{cli._escape_markup(str(step_name))}' "
        f"({cli._escape_markup(str(step_id))}) installed"
    )
    cli.console.print(
        "  Use [cyan]specify workflow step list[/cyan] to verify the installation."
    )


def _install_from_dev(
    project_root: cli.Path, step_id: str, dev: str, *, force: bool
) -> None:
    """Install a complete step package from a local directory."""
    from . import installer

    dev_path = cli.Path(dev).expanduser()
    if dev_path.is_symlink():
        raise installer.StepInstallError(
            f"Refusing to install from a symlinked source directory: '{dev_path}'"
        )
    if not dev_path.is_dir():
        raise installer.StepInstallError(
            "--dev source must be a directory containing step.yml and "
            f"__init__.py: '{dev_path}'"
        )

    entry = installer.install_step_package(
        project_root, step_id, dev_path, source="local", force=force
    )
    _print_installed(step_id, entry)


def _install_from_url(
    project_root: cli.Path, step_id: str, from_url: str, *, force: bool
) -> None:
    """Install a step package archive from a direct URL."""
    from .. import _archive_install as archive
    from . import installer

    entry = archive.install_from_archive_url(
        archive.ArchiveRequest(project_root, step_id, from_url, force),
        installer._step_spec(),
        archive.ArchiveHooks(
            preflight=lambda root, sid, force: installer.check_installable(
                root, sid, force=force
            ),
            resolve_root=lambda extracted: installer.resolve_package_root(extracted),
            install=lambda root, sid, package, force: installer.install_step_package(
                root, sid, package, source="url", force=force
            ),
        ),
    )
    _print_installed(step_id, entry)


def _install_from_catalog(
    project_root: cli.Path, step_id: str, *, force: bool, version: str | None = None,
    selected_info: dict | None = None,
) -> None:
    """Install a step package from the step catalog.

    The catalog fetch (URL/derivation/count preflight) stays a catalog concern;
    the materialized files are then handed to the shared installer.
    """
    import tempfile

    from . import installer
    from .catalog import StepCatalog, StepCatalogError
    from .catalog._versions import validate_checksums

    if selected_info is not None:
        info = selected_info
    else:
        catalog = StepCatalog(project_root)
        try:
            info = (
                catalog.get_step_info(step_id, version=version)
                if version is not None
                else catalog.get_step_info(step_id)
            )
        except StepCatalogError as exc:
            raise installer.StepInstallError(str(exc)) from exc

    if not info:
        raise installer.StepInstallError(
            f"Step type '{step_id}' version '{version}' not found in the winning catalog"
            if version is not None
            else f"Step type '{step_id}' not found in catalog"
        )

    if not info.get("_install_allowed", True):
        cli.console.print(
            "[yellow]Warning:[/yellow] Step type "
            f"'{cli._escape_markup(step_id)}' is from a "
            "discovery-only catalog"
        )
        cli.console.print("Direct installation is not enabled for this catalog source.")
        raise cli.typer.Exit(1)

    try:
        validate_checksums(info, step_id, required=version is not None)
    except StepCatalogError as exc:
        raise installer.StepInstallError(str(exc)) from exc
    checksums = info.get("sha256")

    # Reject built-in collisions and duplicates before any download.
    installer.check_installable(project_root, step_id, force=force)

    declared_step_yml_url = info.get("step_yml_url")
    if declared_step_yml_url is not None and not isinstance(declared_step_yml_url, str):
        raise installer.StepInstallError(
            f"Catalog entry for '{step_id}' has a malformed step.yml URL; "
            "expected a non-empty string"
        )
    step_yml_url = declared_step_yml_url or info.get("url")
    if step_yml_url is None or (
        isinstance(step_yml_url, str) and not step_yml_url.strip()
    ):
        raise installer.StepInstallError(
            f"Catalog entry for '{step_id}' has no URL"
        )
    if not isinstance(step_yml_url, str):
        raise installer.StepInstallError(
            f"Catalog entry for '{step_id}' has a malformed step.yml URL; "
            "expected a non-empty string"
        )

    # Derive __init__.py URL: replace trailing step.yml with __init__.py or use
    # explicit init_url if provided.
    init_url = info.get("init_url")
    if init_url is not None and (not isinstance(init_url, str) or not init_url.strip()):
        raise installer.StepInstallError(
            f"Catalog entry for '{step_id}' has a malformed __init__.py URL; "
            "expected a non-empty string"
        )
    if not init_url:
        if step_yml_url.endswith("step.yml"):
            init_url = step_yml_url[: -len("step.yml")] + "__init__.py"
        else:
            raise installer.StepInstallError(
                f"Cannot derive __init__.py URL from '{step_yml_url}'. "
                "Catalog entry should provide 'init_url' or a 'url' ending in "
                "'step.yml'."
            )

    # Preflight the declared file count before creating a staging directory or
    # issuing any request. The two required files are always part of the
    # package; duplicate declarations for them in extra_files are ignored below
    # and do not count twice.
    extra_files = info.get("extra_files")
    if extra_files is not None and not isinstance(extra_files, dict):
        cli.console.print(
            "[yellow]Warning:[/yellow] Catalog entry 'extra_files' is not a mapping; "
            "additional package files will not be downloaded."
        )
        extra_files = {}

    def _is_required_package_file(rel_path: object) -> bool:
        """Match portable path/case aliases of the two required package files."""
        if not isinstance(rel_path, str):
            return False
        parts = cli.PurePosixPath(rel_path.replace("\\", "/")).parts
        return len(parts) == 1 and parts[0].casefold() in {
            "step.yml",
            "__init__.py",
        }

    declared_extra_count = sum(
        1 for rel_path in (extra_files or {}) if not _is_required_package_file(rel_path)
    )
    package_file_count = 2 + declared_extra_count
    if package_file_count > installer._MAX_STEP_PACKAGE_FILES:
        raise installer.StepInstallError(
            f"Step package declares {package_file_count} files, exceeding the "
            f"{installer._MAX_STEP_PACKAGE_FILES}-entry limit (files and "
            "directories combined)"
        )

    from specify_cli.authentication.http import open_url as _open_url

    def _safe_fetch(url: str) -> bytes:
        if not cli.is_https_or_localhost_http(url):
            raise ValueError(f"Refusing to fetch from non-HTTPS URL: {url}")
        with _open_url(
            url, timeout=30, redirect_validator=cli._reject_insecure_download_redirect
        ) as resp:
            final_url = resp.geturl()
            if not cli.is_https_or_localhost_http(final_url):
                raise ValueError(f"Redirect to non-HTTPS URL: {final_url}")
            return cli.read_response_limited(
                resp,
                max_bytes=_MAX_STEP_CATALOG_RESPONSE_BYTES,
                error_type=ValueError,
                label="step package response",
            )

    def _fetch_checked(url: str, name: str) -> bytes:
        content = _safe_fetch(url)
        if checksums and (
            hashlib.sha256(content).hexdigest().lower() != checksums[name].lower()
        ):
            raise installer.StepInstallError(f"SHA-256 checksum mismatch for '{name}'")
        return content

    try:
        package_tmp = tempfile.TemporaryDirectory(prefix="speckit-step-package-")
    except OSError as exc:
        raise installer.StepInstallError(
            f"Failed to create temporary step package directory: {exc}"
        ) from exc
    package_dir = cli.Path(package_tmp.name)
    committed = False
    try:
        try:
            step_yml_content = _fetch_checked(step_yml_url, "step.yml")
            init_py_content = _fetch_checked(init_url, "__init__.py")
        except Exception as exc:
            raise installer.StepInstallError(
                f"Failed to download step files: {exc}"
            ) from exc

        package_bytes = len(step_yml_content) + len(init_py_content)
        if package_bytes > installer._MAX_STEP_PACKAGE_BYTES:
            raise installer.StepInstallError(
                f"Step package exceeds the "
                f"{installer._MAX_STEP_PACKAGE_BYTES}-byte total size limit"
            )

        try:
            (package_dir / "step.yml").write_bytes(step_yml_content)
            (package_dir / "__init__.py").write_bytes(init_py_content)
        except OSError as exc:
            raise installer.StepInstallError(
                f"Failed to write step files to staging directory: {exc}"
            ) from exc

        # Optionally download additional package files declared in the catalog
        # entry (e.g. helper modules). Each entry in ``extra_files`` is a mapping
        # of relative-path → URL. Paths are validated to stay within the step
        # package directory to prevent path-traversal attacks.
        for rel_path, file_url in (extra_files or {}).items():
            if not isinstance(rel_path, str) or not rel_path.strip():
                raise installer.StepInstallError(
                    "Catalog entry 'extra_files' contains an empty or non-string "
                    "path key"
                )
            if _is_required_package_file(rel_path):
                continue  # already written above
            path_parts = cli.Path(rel_path).parts
            if not path_parts or any(seg in ("", ".", "..") for seg in path_parts):
                raise installer.StepInstallError(
                    f"extra_files path '{rel_path}' is not a valid relative file path"
                )
            if not isinstance(file_url, str) or not file_url.strip():
                raise installer.StepInstallError(
                    f"extra_files entry '{rel_path}' has an empty or non-string URL"
                )
            resolved_base = package_dir.resolve()
            dest = (package_dir / rel_path).resolve()
            try:
                dest.relative_to(resolved_base)
            except ValueError:
                raise installer.StepInstallError(
                    f"extra_files path '{rel_path}' is outside the step package "
                    "directory"
                ) from None
            try:
                file_content = _fetch_checked(file_url, rel_path)
            except Exception as exc:
                raise installer.StepInstallError(
                    f"Failed to download extra file '{rel_path}': {exc}"
                ) from exc
            package_bytes += len(file_content)
            if package_bytes > installer._MAX_STEP_PACKAGE_BYTES:
                raise installer.StepInstallError(
                    f"Step package exceeds the "
                    f"{installer._MAX_STEP_PACKAGE_BYTES}-byte total size limit"
                )
            try:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(file_content)
            except OSError as exc:
                raise installer.StepInstallError(
                    f"Failed to write extra file '{rel_path}': {exc}"
                ) from exc

        if version is not None or "releases" in info:
            from packaging.version import InvalidVersion, Version

            step_meta = installer.validate_step_package(package_dir, step_id)
            declared_version = step_meta.get("version")
            try:
                matches = (
                    isinstance(declared_version, str)
                    and Version(declared_version) == Version(info["version"])
                )
            except (InvalidVersion, TypeError, KeyError):
                matches = False
            if not matches:
                raise installer.StepInstallError(
                    f"step.yml version ({declared_version!r}) does not match "
                    f"catalog version ({info.get('version')!r})"
                )

        entry = installer.install_step_package(
            project_root,
            step_id,
            package_dir,
            source="catalog",
            catalog_name=info.get("_catalog_name", ""),
            catalog_metadata=info,
            force=force,
        )
        committed = True
    finally:
        primary_error = sys.exc_info()[1]
        try:
            package_tmp.cleanup()
        except OSError as cleanup_exc:
            if package_tmp.name and cli.Path(package_tmp.name).exists():
                detail = (
                    f"{cli._escape_markup(str(cleanup_exc))} "
                    f"(path: {cli._escape_markup(package_tmp.name)})"
                )
                cli.console.print(
                    "[yellow]Warning:[/yellow] Could not remove temporary "
                    f"step package directory: {detail}"
                )
            if primary_error is None and not committed:
                raise installer.StepInstallError(
                    "Failed to remove temporary step package directory: "
                    f"{cleanup_exc}"
                ) from cleanup_exc
            # Do not raise from cleanup: preserve a primary download/install
            # error, or report a successful install with a warning only.

    _print_installed(step_id, entry)


def _install_preselected_step(
    step_id: str, *, version: str | None, selected_info: dict,
) -> None:
    """Install a bundle-selected release with the normal step ID preflight."""
    project_root = cli._require_specify_project()
    step_helpers._validate_step_id_or_exit(step_id)
    _install_from_catalog(
        project_root, step_id, force=False, version=version,
        selected_info=selected_info,
    )


@step_app.command("add")
def workflow_step_add(
    step_id: str = cli.typer.Argument(..., help="Step type ID"),
    dev: Annotated[str | None, cli.typer.Option("--dev", help="Install from a local step package directory")] = None,
    from_url: Annotated[str | None, cli.typer.Option("--from", help="Install from a .zip/.tar.gz/.tgz archive URL")] = None,
    force: Annotated[bool, cli.typer.Option("--force", help="Replace an existing installation")] = False,
    version: Annotated[
        str | None,
        cli.typer.Option("--version", help="Install an exact catalog release"),
    ] = None,
):
    """Install a custom step type from the catalog, a local directory, or a URL."""
    from . import installer

    project_root = cli._require_specify_project()

    if dev is not None and from_url is not None:
        cli.console.print(
            "[red]Error:[/red] --dev and --from are mutually exclusive"
        )
        raise cli.typer.Exit(1)
    if dev is not None and not dev.strip():
        cli.console.print("[red]Error:[/red] --dev value must not be empty")
        raise cli.typer.Exit(1)
    if from_url is not None and not from_url.strip():
        cli.console.print("[red]Error:[/red] --from value must not be empty")
        raise cli.typer.Exit(1)
    if version is not None and (dev is not None or from_url is not None):
        cli.console.print("[red]Error:[/red] --version requires a catalog step ID")
        raise cli.typer.Exit(1)
    if version is not None and not version.strip():
        cli.console.print("[red]Error:[/red] --version value must not be empty")
        raise cli.typer.Exit(1)

    step_helpers._validate_step_id_or_exit(step_id)

    try:
        if dev is not None:
            _install_from_dev(project_root, step_id, dev, force=force)
        elif from_url is not None:
            _install_from_url(project_root, step_id, from_url, force=force)
        else:
            _install_from_catalog(project_root, step_id, force=force, version=version)
    except installer.StepInstallError as exc:
        cli._print_package_error(exc)
        raise cli.typer.Exit(1) from exc


===== ARQUIVO: src/specify_cli/workflows/step/command_info.py =====
"""Command handler for ``specify workflow step info``."""

from __future__ import annotations

from typing import Annotated

from .. import _commands as cli
from . import step_app


def _format_source(installed_meta: dict) -> str:
    """Render a registry entry's provenance as a human-facing source label.

    Local and URL installs deliberately store no path/URL, so only the source
    kind is shown.
    """
    source = installed_meta.get("source")
    if source == "catalog":
        catalog_name = installed_meta.get("catalog_name")
        if catalog_name:
            return f"catalog ({cli._escape_markup(str(catalog_name))})"
        return "catalog"
    if source in ("local", "url"):
        return str(source)
    return ""


@step_app.command("info")
def workflow_step_info(
    step_id: str = cli.typer.Argument(..., help="Step type ID"),
    versions: Annotated[
        bool,
        cli.typer.Option("--versions", help="List releases in the winning catalog"),
    ] = False,
):
    """Show details for a step type."""
    from .. import STEP_REGISTRY
    from .catalog import StepCatalog, StepCatalogError, StepRegistry

    project_root = cli._require_specify_project()
    safe_step_id = cli._escape_markup(str(step_id))

    registry = StepRegistry(project_root)
    installed_meta = registry.get(step_id)

    # Check if it's a built-in
    builtin_step = STEP_REGISTRY.get(step_id)
    is_builtin = builtin_step is not None and not installed_meta

    if is_builtin:
        if versions:
            cli.console.print(
                f"[red]Error:[/red] Built-in step type '{safe_step_id}' "
                "has no catalog releases"
            )
            raise cli.typer.Exit(1)
        cli.console.print(
            f"\n[bold cyan]{safe_step_id}[/bold cyan] [dim](built-in)[/dim]"
        )
        cli.console.print(f"  Type key: {safe_step_id}")
        cli.console.print("  [green]Built-in step type[/green]")
        return

    if versions:
        from .catalog._versions import available_versions

        catalog = StepCatalog(project_root)
        try:
            info = catalog.get_step_info(step_id)
            if info is None:
                cli.console.print(
                    f"[red]Error:[/red] Step type '{safe_step_id}' not found"
                )
                raise cli.typer.Exit(1)
            releases = available_versions(info, step_id)
        except StepCatalogError as exc:
            cli.console.print(f"[red]Error:[/red] {exc}")
            raise cli.typer.Exit(1)
        name = cli._escape_markup(str(info.get("name", step_id)))
        policy = (
            "" if info.get("_install_allowed", True)
            else " [dim](discovery only; not installable)[/dim]"
        )
        cli.console.print(f"\n[bold cyan]{name}[/bold cyan] ({safe_step_id}){policy}")
        for index, release in enumerate(releases):
            label = " (current)" if index == 0 else ""
            cli.console.print(f"  {cli._escape_markup(release)}{label}")
        return

    if installed_meta:
        name = cli._escape_markup(str(installed_meta.get("name", step_id)))
        version = cli._escape_markup(str(installed_meta.get("version", "?")))
        cli.console.print(f"\n[bold cyan]{name}[/bold cyan] ({safe_step_id})")
        cli.console.print(f"  Version:     {version}")
        if installed_meta.get("author"):
            cli.console.print(
                f"  Author:      {cli._escape_markup(str(installed_meta['author']))}"
            )
        if installed_meta.get("description"):
            cli.console.print(
                f"  Description: "
                f"{cli._escape_markup(str(installed_meta['description']))}"
            )
        source_label = _format_source(installed_meta)
        if source_label:
            cli.console.print(f"  Source:      {source_label}")
        cli.console.print("  [green]Installed[/green]")
        return

    # Try catalog
    catalog = StepCatalog(project_root)
    try:
        info = catalog.get_step_info(step_id)
    except StepCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {exc}")
        raise cli.typer.Exit(1)

    if info:
        name = cli._escape_markup(str(info.get("name", step_id)))
        version = cli._escape_markup(str(info.get("version", "?")))
        cli.console.print(f"\n[bold cyan]{name}[/bold cyan] ({safe_step_id})")
        cli.console.print(f"  Version:     {version}")
        if info.get("author"):
            cli.console.print(
                f"  Author:      {cli._escape_markup(str(info['author']))}"
            )
        if info.get("description"):
            cli.console.print(
                f"  Description: {cli._escape_markup(str(info['description']))}"
            )
        cli.console.print("  [yellow]Not installed[/yellow]")
        cli.console.print(
            f"\n  Install with: [cyan]specify workflow step add {safe_step_id}[/cyan]"
        )
    else:
        cli.console.print(f"[red]Error:[/red] Step type '{safe_step_id}' not found")
        raise cli.typer.Exit(1)


===== ARQUIVO: src/specify_cli/workflows/step/command_list.py =====
"""Command handler for ``specify workflow step list``."""

from __future__ import annotations

from .. import _commands as cli
from . import step_app


@step_app.command("list")
def workflow_step_list():
    """List installed step types (built-in and custom)."""
    from .. import STEP_REGISTRY
    from .catalog import StepRegistry

    project_root = cli._require_specify_project()
    specify_dir = project_root / ".specify"

    # Read installed custom steps from registry only — no dynamic imports
    installed: dict = {}
    if specify_dir.exists():
        registry = StepRegistry(project_root)
        installed = registry.list()

    cli.console.print("\n[bold cyan]Installed Step Types:[/bold cyan]\n")

    built_in = sorted(k for k in STEP_REGISTRY if k not in installed)
    if built_in:
        cli.console.print("  [bold]Built-in:[/bold]")
        for key in built_in:
            cli.console.print(f"    • {key}")
        cli.console.print()

    if installed:
        cli.console.print("  [bold]Custom (installed):[/bold]")
        for key in sorted(installed):
            meta = installed[key] or {}
            name = cli._escape_markup(str(meta.get("name", key)))
            safe_key = cli._escape_markup(str(key))
            version = cli._escape_markup(str(meta.get("version", "?")))
            cli.console.print(f"    • [bold]{name}[/bold] ({safe_key}) v{version}")
        cli.console.print()

    if not built_in and not installed:
        cli.console.print("[yellow]No step types found.[/yellow]")

    if specify_dir.exists():
        cli.console.print(
            "  Install a new step type with: [cyan]specify workflow step add <id>[/cyan]"
        )


===== ARQUIVO: src/specify_cli/workflows/step/command_remove.py =====
"""Command handler for ``specify workflow step remove``."""

from __future__ import annotations

from .. import _commands as cli
from . import step_app

from . import _helpers as step_helpers


def _step_remove_hooks(installer):
    from .. import _package_install as package_install

    return package_install.RemoveHooks(
        open_registry=lambda root: installer._open_registry(root),
        transaction=lambda root: installer._step_install_transaction(root),
    )


def _print_orphan_warning(step_id: str) -> None:
    from .. import _package_install as package_install

    cli.console.print(
        "[yellow]Warning:[/yellow] "
        f"{cli._escape_markup(package_install.orphan_warning(step_id))}"
    )


def _remove_step_locked(project_root: cli.Path, step_id: str) -> None:
    """Remove a step's registry entry and directory while the lock is held.

    The registry and step directory are resolved here, after the lock is
    acquired, so a concurrent install cannot be lost or resurrected by a stale
    registry snapshot. Domain failures are rendered and exit with code 1.
    """
    from .. import _package_install as package_install
    from . import installer

    try:
        outcome = package_install.remove_package_locked(
            package_install.RemoveRequest(project_root, step_id),
            installer._step_spec(),
            _step_remove_hooks(installer),
        )
    except installer.StepInstallError as exc:
        cli._print_package_error(exc)
        raise cli.typer.Exit(1) from exc
    if outcome.orphaned:
        _print_orphan_warning(step_id)


@step_app.command("remove")
def workflow_step_remove(
    step_id: str = cli.typer.Argument(..., help="Step type ID to uninstall"),
):
    """Uninstall a custom step type."""
    from .. import _package_install as package_install
    from . import installer

    project_root = cli._require_specify_project()

    step_helpers._validate_step_id_or_exit(step_id)

    # Removal mutates the same directory and registry as `step add`, so it
    # shares the install lock to prevent lost or resurrected registry entries.
    try:
        outcome = package_install.remove_package(
            package_install.RemoveRequest(project_root, step_id),
            installer._step_spec(),
            _step_remove_hooks(installer),
        )
    except installer.StepInstallError as exc:
        cli._print_package_error(exc)
        raise cli.typer.Exit(1) from exc

    if outcome.orphaned:
        _print_orphan_warning(step_id)
    cli.console.print(
        f"[green]✓[/green] Step type '{cli._escape_markup(step_id)}' uninstalled"
    )


===== ARQUIVO: src/specify_cli/workflows/step/command_search.py =====
"""Command handler for ``specify workflow step search``."""

from __future__ import annotations

from .. import _commands as cli
from . import step_app


@step_app.command("search")
def workflow_step_search(
    query: str | None = cli.typer.Argument(None, help="Search query"),
):
    """Search the step type catalog."""
    from .catalog import StepCatalog, StepCatalogError

    project_root = cli._require_specify_project()

    catalog = StepCatalog(project_root)

    try:
        results = catalog.search(query=query)
    except StepCatalogError as exc:
        cli.console.print(f"[red]Error:[/red] {cli._escape_markup(str(exc))}")
        raise cli.typer.Exit(1)

    if not results:
        if query:
            cli.console.print(
                f"[yellow]No step types found matching '{cli._escape_markup(query)}'.[/yellow]"
            )
        else:
            cli.console.print("[yellow]No step types found in catalog.[/yellow]")
        return

    cli.console.print(f"\n[bold cyan]Step Types ({len(results)}):[/bold cyan]\n")
    for step in results:
        install_note = (
            "" if step.get("_install_allowed", True) else " [dim](discovery only)[/dim]"
        )
        name = cli._escape_markup(str(step.get("name", step.get("id", "?"))))
        step_id = cli._escape_markup(str(step.get("id", "?")))
        version = cli._escape_markup(str(step.get("version", "?")))
        cli.console.print(f"  [bold]{name}[/bold] ({step_id}) v{version}{install_note}")
        desc = step.get("description", "")
        if desc:
            cli.console.print(f"    {cli._escape_markup(str(desc))}")
        cli.console.print()


===== ARQUIVO: src/specify_cli/workflows/step/do_while/__init__.py =====
"""Do-While loop step — execute at least once, then repeat while condition is truthy."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import (
    condition_has_malformed_expression_block,
    condition_is_interpolated_to_text,
    condition_is_never_evaluated,
    format_condition_remediation,
)


class DoWhileStep(StepBase):
    """Execute body at least once, then check condition.

    Continues while condition is truthy.  ``max_iterations`` is an
    optional safety cap (defaults to 10 if omitted).

    The first invocation always returns the nested steps for execution.
    The engine re-evaluates ``step_config['condition']`` after each
    iteration to decide whether to loop again.
    """

    type_key = "do-while"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        max_iterations = config.get("max_iterations")
        if max_iterations is None:
            max_iterations = 10
        nested_steps = config.get("steps", [])
        condition = config.get("condition", "false")

        # The engine does not auto-validate step config (see
        # ``WorkflowEngine.load_workflow``) and feeds ``next_steps`` straight
        # into ``_execute_steps``, which iterates them as step mappings. A
        # non-list ``steps`` (a single mapping or scalar authoring mistake)
        # would otherwise be iterated element-wise — a dict yields its string
        # keys, a str its characters — and crash the whole run with
        # AttributeError on ``.get()``. ``validate`` already rejects a non-list
        # ``steps``; fail this step loudly on an unvalidated run instead,
        # mirroring the if/switch/fan-out steps. The body always runs on the
        # first call, so unlike the while step this guard is unconditional.
        if not isinstance(nested_steps, list):
            return StepResult(
                status=StepStatus.FAILED,
                output={
                    "condition": condition,
                    "max_iterations": max_iterations,
                    "loop_type": "do-while",
                },
                error=(
                    f"Do-while step {config.get('id', '?')!r}: 'steps' must be "
                    f"a list of steps, got {type(nested_steps).__name__}."
                ),
            )

        # Always execute body at least once; the engine layer evaluates
        # `condition` after each iteration to decide whether to loop.
        return StepResult(
            status=StepStatus.COMPLETED,
            output={
                "condition": condition,
                "max_iterations": max_iterations,
                "loop_type": "do-while",
            },
            next_steps=nested_steps,
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "condition" not in config:
            errors.append(
                f"Do-while step {config.get('id', '?')!r} is missing "
                f"'condition' field."
            )
        elif not isinstance(config["condition"], (str, bool)):
            # The engine re-evaluates 'condition' via evaluate_condition() after
            # each iteration. That call first delegates to
            # evaluate_expression() -- which returns a non-string unchanged --
            # and then coerces the result with bool(). So a list/dict/number
            # condition silently resolves to its truthiness (e.g.
            # condition: [1, 2] is always truthy, looping to max_iterations)
            # with no error. Reject those at validation, mirroring the
            # prompt/shell/command 'must be a string' checks.
            #
            # A literal ``bool`` stays valid: an unquoted ``condition: false``
            # is idiomatic YAML and evaluate_condition() already resolves it
            # exactly (bool passthrough, then a no-op bool()). "true"/"false"
            # and an expression like "{{ ... }}" stay valid too.
            errors.append(
                f"Do-while step {config.get('id', '?')!r}: 'condition' must be a "
                f"string or boolean, got {type(config['condition']).__name__}."
            )
        elif condition_is_never_evaluated(config["condition"]):
            # A string condition with no ``{{ }}`` block is never evaluated:
            # evaluate_expression() returns it unchanged and bool() then makes
            # any non-empty text true. `condition: inputs.count > 100` reads as
            # a real comparison but always takes every iteration. This is the same
            # silent-truthiness mistake the list/dict branch above rejects, and
            # GitHub Actions accepts a bare expression in `if:`, so it is easy
            # to write by habit.
            errors.append(
                f"Do-while step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} is not a single complete '{{{{ }}}}' block, so "
                "it is never evaluated as an expression and is always true. "
                + format_condition_remediation(config["condition"])
            )
        elif condition_has_malformed_expression_block(config["condition"]):
            # Different fault, different advice. Here the block is *not* skipped:
            # _interpolate_expressions cannot close it with its quote-aware scan, so it
            # falls back to the first raw close and evaluates whatever that truncated.
            # `{{ inputs.missing | default('oops }}` reaches the filter parser and raises
            # ValueError at run time, so reporting it as "always true" would be wrong
            # twice over: it is evaluated, and it does not end up true.
            errors.append(
                f"Do-while step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} opens a '{{{{' the interpolator cannot "
                "close, so it falls back to the first raw '}}' and evaluates a "
                "truncated expression instead of the one written. Balance the "
                "delimiters and quotes."
            )
        elif condition_is_interpolated_to_text(config["condition"]):
            # Third fault, third message. The braces are here and they close, but they
            # do not cover the whole condition, so evaluate_expression takes its text
            # path rather than the typed one: each block is substituted into the
            # surrounding string and the result is coerced by bool(). Two blocks joined
            # by `and` render "False and False", which is true. No paste-ready
            # correction is offered: there is no single right rewrite, because only the
            # author knows which grouping the operators were meant to have.
            errors.append(
                f"Do-while step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} holds more than one '{{{{ }}}}' block, or "
                "text around one, so it is substituted into a string and coerced by "
                "bool() instead of being evaluated. Put the whole expression inside a "
                "single '{{ }}' block."
            )
        max_iter = config.get("max_iterations")
        if max_iter is not None:
            # bool is a subclass of int, so isinstance(True, int) is True and
            # True < 1 is False; reject bools explicitly so `max_iterations: true`
            # is a type error rather than a silent single iteration.
            if isinstance(max_iter, bool) or not isinstance(max_iter, int) or max_iter < 1:
                errors.append(
                    f"Do-while step {config.get('id', '?')!r}: "
                    f"'max_iterations' must be an integer >= 1."
                )
        if "steps" not in config:
            # This step's own docstring promises "The first invocation always
            # returns the nested steps for execution" -- with no body it
            # validated clean and then returned none, so the loop never ran even
            # once. See the matching guard in the ``while`` step.
            errors.append(
                f"Do-while step {config.get('id', '?')!r} is missing 'steps' field."
            )
        nested = config.get("steps", [])
        if not isinstance(nested, list):
            errors.append(
                f"Do-while step {config.get('id', '?')!r}: 'steps' must be a list."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/fan_in/__init__.py =====
"""Fan-in step — join point for parallel steps."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression


class FanInStep(StepBase):
    """Join point that aggregates results from ``wait_for:`` steps.

    Reads completed step outputs from ``context.steps`` and collects
    them into ``output.results``.  Does not block; relies on the
    engine executing steps sequentially.
    """

    type_key = "fan-in"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        wait_for = config.get("wait_for", [])
        output_config = config.get("output")
        if output_config is None:
            output_config = {}
        elif not isinstance(output_config, dict):
            # ``validate`` rejects a non-mapping ``output`` and its comment says
            # why: "execute() silently coerces a non-mapping output to {}, so the
            # author's declared aggregation keys would vanish with no error."
            # The engine does not auto-validate before ``execute``, so on an
            # unvalidated run that is exactly what happened -- and ``x or {}``
            # masked the falsy shapes ([], false, 0, '') before the isinstance
            # check even ran. Every declared key vanished while the step still
            # reported COMPLETED, so downstream ``steps.<id>.output.<key>``
            # resolved to None and interpolated as "": the same "silent empty
            # result + COMPLETED" wiring bug the ``wait_for`` guard below
            # rejects. Fail loudly with validate()'s own message instead. An
            # explicit ``output:`` (YAML null) stays valid, matching validate.
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-in step {config.get('id', '?')!r}: 'output' must be a "
                    f"mapping of key -> expression, got "
                    f"{type(output_config).__name__}."
                ),
                output={"results": []},
            )

        # The engine does not auto-validate step config, so an unvalidated run
        # with a non-list ``wait_for`` reaches here raw. Iterating it then
        # either crashes the whole run (a scalar like an int or None raises
        # TypeError) or, worse, silently iterates a string's characters and
        # yields a bogus join of empty results with a COMPLETED status — the
        # exact "silent empty result + COMPLETED" wiring bug the engine's
        # fan-in validation guards against. Fail this step loudly instead,
        # mirroring the fan-out step's non-list ``items`` handling.
        if not isinstance(wait_for, list):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-in step {config.get('id', '?')!r}: 'wait_for' must be "
                    f"a list of step IDs, got {type(wait_for).__name__}."
                ),
                output={"results": []},
            )

        # A non-string entry can never match a real step id. An unhashable one
        # (a list/dict from a YAML indentation slip like ``wait_for: [[a, b]]``)
        # crashes the whole run at ``context.steps.get(step_id, ...)`` below with
        # a raw TypeError; a hashable-but-non-string one (``wait_for: [123]``)
        # silently joins an empty ``{}`` and still reports COMPLETED — the exact
        # "silent empty result + COMPLETED" wiring bug the whole-list guard above
        # and the engine's fan-in validation (engine.py) both reject. The engine
        # does not auto-validate step config, so fail this step loudly on an
        # unvalidated run too, using the engine's phrasing.
        bad_entries = [w for w in wait_for if not isinstance(w, str)]
        if bad_entries:
            first = bad_entries[0]
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-in step {config.get('id', '?')!r}: 'wait_for' entries "
                    f"must be step-id strings, got {type(first).__name__} "
                    f"({first!r})."
                ),
                output={"results": []},
            )

        # Generated fan-out item aliases (``fan:template:0``) are reporting-only:
        # declared step IDs cannot contain ':' (engine validation rejects them),
        # so a ':' entry can never match a real step. The engine does not
        # auto-validate before ``execute``, so reject it loudly here too rather
        # than silently joining a stale or empty item result.
        aliased_entries = [w for w in wait_for if ":" in w]
        if aliased_entries:
            first = aliased_entries[0]
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-in step {config.get('id', '?')!r}: 'wait_for' entry "
                    f"{first!r} looks like a fan-out item alias; wait on the "
                    f"fan-out step id instead — its 'output.results' holds the "
                    f"ordered item results."
                ),
                output={"results": []},
            )

        # Collect results from referenced steps
        results = []
        for step_id in wait_for:
            step_data = context.steps.get(step_id, {})
            results.append(step_data.get("output", {}))

        # Resolve output expressions with fan_in in context
        prev_fan_in = getattr(context, "fan_in", None)
        context.fan_in = {"results": results}
        resolved_output: dict[str, Any] = {"results": results}

        try:
            for key, expr in output_config.items():
                if isinstance(expr, str) and "{{" in expr:
                    resolved_output[key] = evaluate_expression(expr, context)
                else:
                    resolved_output[key] = expr
        finally:
            # Restore previous fan_in state even if evaluation fails
            context.fan_in = prev_fan_in

        return StepResult(
            status=StepStatus.COMPLETED,
            output=resolved_output,
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        wait_for = config.get("wait_for", [])
        if not isinstance(wait_for, list) or not wait_for:
            errors.append(
                f"Fan-in step {config.get('id', '?')!r}: "
                f"'wait_for' must be a non-empty list of step IDs."
            )
        output = config.get("output")
        if output is not None and not isinstance(output, dict):
            # execute() silently coerces a non-mapping output to {}, so the
            # author's declared aggregation keys would vanish with no error.
            # Reject at validation, mirroring the command-step (#3262) fix.
            errors.append(
                f"Fan-in step {config.get('id', '?')!r}: 'output' must be a "
                f"mapping of key -> expression, got {type(output).__name__}."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/fan_out/__init__.py =====
"""Fan-out step — dispatch a step template over a collection."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression


class FanOutStep(StepBase):
    """Dispatch a step template for each item in a collection.

    The engine executes the nested ``step:`` template once per item,
    setting ``context.item`` for each iteration.  ``max_concurrency``
    controls parallelism: ``<= 1`` (the default) runs items
    sequentially, while ``> 1`` runs up to that many items concurrently
    on a bounded thread pool.
    """

    type_key = "fan-out"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        items_expr = config.get("items", "[]")
        items = evaluate_expression(items_expr, context)
        max_concurrency = config.get("max_concurrency", 1)
        step_template = config.get("step", {})

        # The engine does not auto-validate step config (see
        # ``WorkflowEngine.load_workflow``). On a COMPLETED fan-out it reads the
        # ``step_template`` back out and calls ``template.get("id", ...)`` while
        # expanding items. A truthy non-mapping ``step`` (a scalar or list
        # authoring mistake) would crash the whole run with AttributeError there.
        # ``validate`` already rejects a non-mapping ``step``; fail this step loudly on
        # unvalidated run instead, mirroring the ``items`` guard below. An empty
        # or absent ``step`` defaults to ``{}`` (falsy) and the engine's
        # ``if template and items`` skips fan-out, so it stays valid here.
        if not isinstance(step_template, dict):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-out step {config.get('id', '?')!r}: 'step' must be a "
                    f"mapping (nested step template), got "
                    f"{type(step_template).__name__}."
                ),
                output={
                    "items": [],
                    "max_concurrency": max_concurrency,
                    "step_template": {},
                    "item_count": 0,
                },
            )

        if not isinstance(items, list):
            # A non-list here is a wiring error (the expression did not
            # resolve to a collection); silently fanning out over zero
            # items hides it. An explicit empty list remains valid input.
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Fan-out step {config.get('id', '?')!r}: 'items' must "
                    f"resolve to a list, got {type(items).__name__} from "
                    f"{items_expr!r}."
                ),
                output={
                    "items": [],
                    "max_concurrency": max_concurrency,
                    "step_template": step_template,
                    "item_count": 0,
                },
            )

        return StepResult(
            status=StepStatus.COMPLETED,
            output={
                "items": items,
                "max_concurrency": max_concurrency,
                "step_template": step_template,
                "item_count": len(items),
            },
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "items" not in config:
            errors.append(
                f"Fan-out step {config.get('id', '?')!r} is missing "
                f"'items' field."
            )
        if "step" not in config:
            errors.append(
                f"Fan-out step {config.get('id', '?')!r} is missing "
                f"'step' field (nested step template)."
            )
        elif not isinstance(config["step"], dict):
            # A present-but-non-mapping ``step`` (including an explicit
            # ``step: null``) is an authoring mistake. ``config.get("step", {})``
            # in ``execute`` only substitutes the ``{}`` default for an *absent*
            # key, so an explicit ``None`` reaches the runtime guard and FAILS
            # the step. Reject it here too so a workflow cannot pass validation
            # and then fail during execution.
            errors.append(
                f"Fan-out step {config.get('id', '?')!r}: 'step' must be a mapping."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/gate/__init__.py =====
"""Gate step — human review gate."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression

#: Control characters except tab: C0 (incl. LF, so an embedded newline cannot
#: break the boxed layout), DEL, and C1 (incl. ``\x9b`` CSI). Stripped from
#: anything derived from a ``show_file`` before it is printed — the file's
#: contents and the path itself — so neither can inject ANSI/terminal escapes.
_CONTROL_CHARS = re.compile(r"[\x00-\x08\x0a-\x1f\x7f-\x9f]")


class GateStep(StepBase):
    """Interactive review gate.

    When running in an interactive terminal, prompts the user to choose
    an option (e.g. approve / reject).  Falls back to ``PAUSED`` when
    stdin is not a TTY (CI, piped input) so the run can be resumed
    later with ``specify workflow resume``.

    The user's choice is stored in ``output.choice``.  ``on_reject``
    controls abort / skip / retry behaviour.  ``verdict_input`` can name a
    workflow input to use as the choice when resuming non-interactively.
    """

    type_key = "gate"

    #: Maximum number of ``show_file`` lines rendered at the prompt, so a
    #: large file cannot flood the terminal before the choice.
    MAX_SHOW_FILE_LINES = 200

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        message = config.get("message", "Review required.")
        if isinstance(message, str) and "{{" in message:
            message = evaluate_expression(message, context)
        # Keep JSON values typed; only values the JSON checkpoint cannot
        # persist (e.g. native YAML dates) are stored as text.
        try:
            json.dumps(message)
        except (TypeError, ValueError):
            message = str(message)

        options = config.get("options", ["approve", "reject"])
        on_reject = config.get("on_reject", "abort")
        has_verdict_input = "verdict_input" in config
        verdict_input = config.get("verdict_input")

        # ``validate`` rejects a non-list (or empty) ``options``, and requires
        # every option to be a string, but the engine does not auto-validate
        # before ``execute``. An unvalidated run with a scalar/dict/None
        # ``options`` would otherwise reach ``_prompt`` and crash the whole run
        # with a raw ``TypeError`` (``enumerate``/``len`` on a non-iterable) or
        # ``KeyError`` (indexing a dict); a non-string option would crash at the
        # ``choice.lower()`` reject check with ``AttributeError``. Fail this step
        # loudly instead — mirroring the switch 'cases' and command 'input'
        # guards. Checked before the non-TTY short-circuit so the error surfaces
        # in CI too, rather than PAUSING and crashing later on interactive resume.
        if (
            not isinstance(options, list)
            or not options
            or not all(isinstance(o, str) for o in options)
        ):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Gate step {config.get('id', '?')!r}: 'options' must be a "
                    f"non-empty list of strings, got {type(options).__name__}."
                ),
                output={
                    "message": message,
                    "options": options,
                    "on_reject": on_reject,
                    "choice": None,
                },
            )

        # ``validate`` rejects an ``on_reject`` outside abort/skip/retry, but the
        # engine does not auto-validate before ``execute``. The reject branch
        # below handles only "abort" and "retry" and then falls through to its
        # ``on_reject == "skip"`` case, so on an unvalidated run any other value
        # makes a REJECTED gate report COMPLETED and the run walks straight past
        # the review the gate exists to enforce. Reachable by a capitalisation
        # slip ("Abort"), a guessed verb ("fail", "stop"), a non-string, or the
        # ``None`` that a bare ``on_reject:`` yields -- note ``config.get(k,
        # default)`` does NOT substitute the default for an explicit null. Fail
        # loudly instead, mirroring the ``options``/``verdict_input`` guards here.
        if on_reject not in ("abort", "skip", "retry"):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Gate step {config.get('id', '?')!r}: 'on_reject' must be "
                    f"'abort', 'skip', or 'retry', got {on_reject!r}."
                ),
                output={
                    "message": message,
                    "options": options,
                    "on_reject": on_reject,
                    "choice": None,
                },
            )

        if has_verdict_input and (
            not isinstance(verdict_input, str) or not verdict_input
        ):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Gate step {config.get('id', '?')!r}: 'verdict_input' must be "
                    "a non-empty string."
                ),
            )

        if has_verdict_input and context.inside_fan_out:
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Gate step {config.get('id', '?')!r}: 'verdict_input' is "
                    "not supported inside fan-out templates."
                ),
            )

        show_file = config.get("show_file")
        if isinstance(show_file, str) and "{{" in show_file:
            show_file = evaluate_expression(show_file, context)
        # ``evaluate_expression`` can return a non-string for a single
        # expression (e.g. a number from a prior step), and a literal
        # non-string is also possible; coerce so it is rendered rather
        # than silently skipped at the prompt.
        if show_file is not None:
            show_file = str(show_file)

        output = {
            "message": message,
            "options": options,
            "on_reject": on_reject,
            "show_file": show_file,
            "choice": None,
        }

        choice: str | None = None
        bound_verdict_input: str | None = None
        if verdict_input is not None:
            value = context.inputs.get(verdict_input)
            if value is not None and value != "":
                if not isinstance(value, str):
                    return StepResult(
                        status=StepStatus.FAILED,
                        output=output,
                        error=(
                            f"Gate step {config.get('id', '?')!r}: verdict input "
                            f"{verdict_input!r} must be a string, got "
                            f"{type(value).__name__}."
                        ),
                    )
                choice = next(
                    (option for option in options if option.lower() == value.lower()),
                    None,
                )
                if choice is None:
                    return StepResult(
                        status=StepStatus.FAILED,
                        output=output,
                        error=(
                            f"Gate step {config.get('id', '?')!r}: verdict input "
                            f"{verdict_input!r} value {value!r} does not match any "
                            "configured option."
                        ),
                    )
                bound_verdict_input = verdict_input

        if choice is None:
            # Non-interactive: pause for later resume (the file is not read here)
            if not sys.stdin.isatty():
                return StepResult(status=StepStatus.PAUSED, output=output)

            # Interactive: prompt the user. ``show_file`` contents are folded
            # into the displayed message so the operator can review the
            # referenced material before choosing. Composing the prompt text
            # here keeps ``_prompt`` to its ``(message, options)`` contract, so
            # adding review material never widens the interactive seam.
            choice = self._prompt(self._compose_prompt(message, show_file), options)
        output["choice"] = choice

        # Match rejection case-insensitively. ``_prompt`` echoes the option's
        # original casing, and ``validate`` accepts a reject option
        # case-insensitively (``o.lower() in {"reject", "abort"}``), so a gate
        # authored as ``options: [Approve, Reject]`` passes validation. Comparing
        # ``choice`` case-sensitively here would then treat a ``Reject`` pick as
        # approval and silently skip the abort — the reject path must agree with
        # the check that let the option through.
        if choice.lower() in ("reject", "abort"):
            if on_reject == "abort":
                output["aborted"] = True
                return StepResult(
                    status=StepStatus.FAILED,
                    output=output,
                    error=f"Gate rejected by user at step {config.get('id', '?')!r}",
                )
            if on_reject == "retry":
                # Pause so the next resume re-executes this gate
                if bound_verdict_input is not None:
                    context.inputs[bound_verdict_input] = ""
                return StepResult(status=StepStatus.PAUSED, output=output)
            # on_reject == "skip" → completed, downstream steps decide
            return StepResult(status=StepStatus.COMPLETED, output=output)

        return StepResult(status=StepStatus.COMPLETED, output=output)

    @classmethod
    def _compose_prompt(cls, message: object, show_file: str | None) -> str:
        """Build the gate's display text.

        ``message`` may be a non-string (e.g. a YAML numeric literal that
        ``execute`` does not coerce), so it is rendered through ``str``.
        When ``show_file`` names a file, its contents (read safely, see
        ``_read_show_file``) are appended below the message so the operator
        can review the referenced material before choosing. Always returns a
        ``str`` — possibly multi-line — for ``_prompt`` to render in the box.
        """
        text = str(message)
        if not show_file:
            return text
        # The path is opened with the original value but displayed stripped,
        # so a path that itself contains escapes cannot spoof the terminal.
        header = f"{_CONTROL_CHARS.sub('', show_file)}:"
        body = "\n".join(
            [header, *(f"  {line}" for line in cls._read_show_file(show_file))]
        )
        return f"{text}\n\n{body}"

    @staticmethod
    def _prompt(message: str, options: list[str]) -> str:
        """Display the gate message and prompt for a choice.

        ``message`` may span multiple lines (e.g. when review material has
        been folded in); each line is rendered inside the gate box.
        """
        print("\n  ┌─ Gate ─────────────────────────────────────")
        for line in message.split("\n"):
            print(f"  │ {line}" if line else "  │")
        print("  │")
        for i, opt in enumerate(options, 1):
            print(f"  │  [{i}] {opt}")
        print("  └────────────────────────────────────────────")

        while True:
            try:
                raw = input(f"  Choose [1-{len(options)}]: ").strip()
            except KeyboardInterrupt:
                # Ctrl+C is not a gate verdict at all. ``WorkflowEngine.execute``
                # and ``WorkflowEngine.resume`` turn a propagated
                # KeyboardInterrupt into ``RunStatus.PAUSED`` plus a
                # ``workflow_interrupted`` log event, so the operator can pick
                # the run back up with ``specify workflow resume``. Swallowing it here produced a
                # *decision* instead -- ``on_reject`` then fired, usually
                # aborting the whole run -- which is the one outcome an
                # interrupted reviewer did not choose. Re-raise so the gate
                # behaves like every other step under Ctrl+C.
                print()
                raise
            except EOFError:
                # EOF is different: stdin is closed, so there is no operator to
                # resume and pausing would strand the run. Fall back to a
                # rejection, which is the safe verdict for an unanswered review.
                #
                # ``options[-1]`` assumed the reject option is last, but
                # ``validate`` only requires that *some* option is
                # 'reject'/'abort' -- never that it is last. So
                # ``options: [approve, reject, request-changes]`` validated
                # clean and EOF resolved to 'request-changes', which
                # ``execute`` does not classify as a rejection: the gate
                # reported COMPLETED and the run walked past the human review.
                # Prefer the declared reject/abort option; for the documented
                # default ``[approve, reject]`` this is the previous behaviour.
                print()
                return next(
                    (o for o in options if o.lower() in ("reject", "abort")),
                    options[-1],
                )
            # isdecimal() (not isdigit()): int() accepts exactly the decimal-digit
            # set, whereas isdigit() also returns True for superscripts/subscripts
            # (e.g. "²") that int() then rejects with ValueError — crashing
            # this interactive loop.
            if raw.isdecimal() and 1 <= int(raw) <= len(options):
                return options[int(raw) - 1]
            # Also accept the option name directly
            if raw.lower() in [o.lower() for o in options]:
                return next(o for o in options if o.lower() == raw.lower())
            print(f"  Invalid choice. Enter 1-{len(options)} or an option name.")

    @staticmethod
    def _read_show_file(show_file: str) -> list[str]:
        """Return the lines of ``show_file`` for display.

        Reads at most ``MAX_SHOW_FILE_LINES`` lines so a large file cannot
        flood the prompt, and returns a short notice instead of raising
        when the file is missing, undecodable, or names an invalid path,
        so a misconfigured ``show_file`` never breaks the interactive
        prompt. ``ValueError`` covers paths the OS rejects outright (e.g.
        an embedded NUL byte), which ``Path.open`` raises before any I/O.

        Control characters are stripped from each line so file content
        cannot inject ANSI escape sequences into the terminal.
        """
        lines: list[str] = []
        truncated = False
        try:
            with Path(show_file).open(encoding="utf-8") as handle:
                for line in handle:
                    if len(lines) >= GateStep.MAX_SHOW_FILE_LINES:
                        truncated = True
                        break
                    lines.append(_CONTROL_CHARS.sub("", line.rstrip("\n")))
        except (OSError, UnicodeDecodeError, ValueError) as exc:
            # ``exc`` echoes the (possibly hostile) path, so strip it too.
            return [_CONTROL_CHARS.sub("", f"(could not read file: {exc})")]
        if not lines and not truncated:
            return ["(file is empty)"]
        if truncated:
            lines.append(
                f"… (output truncated at {GateStep.MAX_SHOW_FILE_LINES} lines)"
            )
        return lines

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "message" not in config:
            errors.append(
                f"Gate step {config.get('id', '?')!r} is missing 'message' field."
            )
        options = config.get("options", ["approve", "reject"])
        if not isinstance(options, list) or not options:
            errors.append(
                f"Gate step {config.get('id', '?')!r}: 'options' must be a non-empty list."
            )
        elif not all(isinstance(o, str) for o in options):
            errors.append(
                f"Gate step {config.get('id', '?')!r}: all options must be strings."
            )
        on_reject = config.get("on_reject", "abort")
        if on_reject not in ("abort", "skip", "retry"):
            errors.append(
                f"Gate step {config.get('id', '?')!r}: 'on_reject' must be "
                f"'abort', 'skip', or 'retry'."
            )
        if "verdict_input" in config and (
            not isinstance(config["verdict_input"], str) or not config["verdict_input"]
        ):
            errors.append(
                f"Gate step {config.get('id', '?')!r}: 'verdict_input' must be "
                "a non-empty string."
            )
        # Only inspect option text when every option is a string; otherwise the
        # `o.lower()` below would raise AttributeError on a non-string option
        # (already reported above) and break validate_workflow's never-raise contract.
        if (
            on_reject in ("abort", "retry")
            and isinstance(options, list)
            and all(isinstance(o, str) for o in options)
        ):
            reject_choices = {"reject", "abort"}
            if not any(o.lower() in reject_choices for o in options):
                errors.append(
                    f"Gate step {config.get('id', '?')!r}: on_reject={on_reject!r} "
                    f"but options has no 'reject' or 'abort' choice."
                )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/github/__init__.py =====
"""GitHub workflow step: add an explicit label to an issue or pull request."""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path
from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression

_NUMBER = re.compile(r"[1-9][0-9]*\Z")
_REPOSITORY = re.compile(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\Z")


def _run(args: list[str], root: Path, *, input_text: str | None = None) -> str:
    try:
        result = subprocess.run(
            args,
            cwd=root,
            input=input_text.encode("utf-8") if input_text is not None else None,
            capture_output=True,
            timeout=60,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise ValueError(f"{args[0]} request failed: {exc}") from exc
    if result.returncode:
        # CLI stderr may contain authentication details; never include it in run state.
        raise ValueError(f"{args[0]} request failed (exit code {result.returncode})")
    stdout = result.stdout
    if isinstance(stdout, bytes):
        try:
            stdout = stdout.decode("utf-8")
        except UnicodeDecodeError as exc:
            raise ValueError(f"{args[0]} returned non-UTF-8 output") from exc
    elif not isinstance(stdout, str):
        raise ValueError(f"{args[0]} returned no output")
    return stdout.strip()


def _api(root: Path, endpoint: str, *, labels: list[str] | None = None) -> Any:
    method = "POST" if labels is not None else "GET"
    args = ["gh", "api", "--method", method, endpoint]
    if labels is not None:
        args.extend(["--header", "Content-Type: application/json", "--input", "-"])
    raw = _run(
        args,
        root,
        input_text=json.dumps({"labels": labels}) if labels is not None else None,
    )
    try:
        return json.loads(raw)
    except json.JSONDecodeError as exc:
        raise ValueError(f"GitHub returned invalid JSON for {endpoint}") from exc


def _resolved(value: Any, context: StepContext) -> Any:
    if isinstance(value, str) and "{{" in value:
        return evaluate_expression(value, context)
    return value


def _number(value: Any) -> int:
    if isinstance(value, bool) or not (
        (isinstance(value, int) and value > 0)
        or (isinstance(value, str) and _NUMBER.fullmatch(value))
    ):
        raise ValueError("'number' must be a positive integer")
    return int(value)


def _repository(value: Any) -> str:
    if (
        not isinstance(value, str)
        or not _REPOSITORY.fullmatch(value)
        or any(part in (".", "..") for part in value.split("/"))
    ):
        raise ValueError("'repository' must be a GitHub owner/repo name")
    return value


def _label(value: Any) -> str:
    if (
        not isinstance(value, str)
        or not value.strip()
        or len(value) > 50
        or any(ord(char) < 32 or ord(char) == 127 for char in value)
    ):
        raise ValueError(
            "'label' must be a non-empty label name of at most 50 characters without control characters"
        )
    return value


def _label_names(value: Any) -> set[str]:
    if not isinstance(value, list) or not all(
        isinstance(entry, dict) and isinstance(entry.get("name"), str)
        for entry in value
    ):
        raise ValueError("GitHub returned an invalid label list")
    return {entry["name"].casefold() for entry in value}


class GitHubStep(StepBase):
    """Add only the label explicitly specified by a workflow author."""

    type_key = "github"

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if config.get("operation") != "add-label":
            errors.append("GitHub step 'operation' must be add-label.")
        if config.get("target") not in ("issue", "pull_request"):
            errors.append("GitHub step 'target' must be issue or pull_request.")
        for key in config.keys() - {
            "id",
            "type",
            "operation",
            "target",
            "repository",
            "number",
            "label",
            "continue_on_error",
        }:
            errors.append(f"GitHub step has unsupported field {key!r}.")
        if "number" not in config:
            errors.append("GitHub step requires 'number'.")
        elif not (isinstance(config["number"], str) and "{{" in config["number"]):
            try:
                _number(config["number"])
            except ValueError as exc:
                errors.append(str(exc))
        if "repository" not in config:
            errors.append("GitHub step requires 'repository'.")
        elif not (
            isinstance(config["repository"], str) and "{{" in config["repository"]
        ):
            try:
                _repository(config["repository"])
            except ValueError as exc:
                errors.append(str(exc))
        if "label" not in config:
            errors.append("GitHub step requires 'label'.")
        elif not (isinstance(config["label"], str) and "{{" in config["label"]):
            try:
                _label(config["label"])
            except ValueError as exc:
                errors.append(str(exc))
        return errors

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        try:
            errors = self.validate(config)
            if errors:
                raise ValueError("; ".join(errors))
            number = _number(_resolved(config["number"], context))
            label = _label(_resolved(config["label"], context))
            repository = _repository(_resolved(config["repository"], context))
            root = Path(context.project_root or ".").resolve()
            url = f"https://api.github.com/repos/{repository}"
            target = config["target"]
            kind = "pulls" if target == "pull_request" else "issues"
            resource = _api(root, f"{url}/{kind}/{number}")
            if (
                not isinstance(resource, dict)
                or resource.get("number") != number
                or (target == "issue" and "pull_request" in resource)
            ):
                raise ValueError(
                    f"GitHub {target} #{number} does not match the requested target"
                )
            existing = _label_names(resource.get("labels"))
            output = {
                "repository": repository,
                "target": target,
                "number": number,
                "label": label,
                "added": False,
            }
            if label.casefold() in existing:
                return StepResult(output=output)
            labels = _api(root, f"{url}/issues/{number}/labels", labels=[label])
            if label.casefold() not in _label_names(labels):
                raise ValueError(
                    f"GitHub did not apply label {label!r} to {target} #{number}"
                )
            output["added"] = True
            return StepResult(output=output)
        except (ValueError, OSError) as exc:
            return StepResult(status=StepStatus.FAILED, error=f"GitHub step: {exc}")


===== ARQUIVO: src/specify_cli/workflows/step/if_then/__init__.py =====
"""If/Then/Else step — conditional branching."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import (
    condition_has_malformed_expression_block,
    condition_is_interpolated_to_text,
    condition_is_never_evaluated,
    format_condition_remediation,
    evaluate_condition,
)


class IfThenStep(StepBase):
    """Branch based on a boolean condition expression.

    Both ``then:`` and ``else:`` contain inline step arrays — full step
    definitions, not ID references.
    """

    type_key = "if"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        condition = config.get("condition", False)
        result = evaluate_condition(condition, context)

        if result:
            branch_name = "then"
            branch = config.get("then", [])
        else:
            branch_name = "else"
            branch = config.get("else", [])

        # The engine does not auto-validate step config (see
        # ``WorkflowEngine.load_workflow``), and it feeds ``next_steps`` straight
        # into ``_execute_steps`` which iterates them as step mappings. A
        # non-list branch (a single mapping or scalar authoring mistake) would
        # otherwise be iterated element-wise — a dict yields its string keys, a
        # str its characters — and crash the whole run with AttributeError on
        # ``.get()``. ``validate`` already rejects a non-list branch; fail this
        # step loudly on an unvalidated run instead, mirroring the switch/fan-out
        # steps. A missing ``else`` defaults to ``[]`` and stays valid.
        if branch is None and branch_name == "else":
            branch = []
        elif not isinstance(branch, list):
            return StepResult(
                status=StepStatus.FAILED,
                output={"condition_result": result},
                error=(
                    f"If step {config.get('id', '?')!r}: {branch_name!r} must be "
                    f"a list of steps, got {type(branch).__name__}."
                ),
            )

        return StepResult(
            status=StepStatus.COMPLETED,
            output={"condition_result": result},
            next_steps=branch,
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "condition" not in config:
            errors.append(
                f"If step {config.get('id', '?')!r} is missing 'condition' field."
            )
        elif not isinstance(config["condition"], (str, bool)):
            # execute() feeds 'condition' to evaluate_condition(), which first
            # delegates to evaluate_expression() -- that returns a non-string
            # unchanged -- and then coerces the result with bool(). So a
            # list/dict/number condition silently resolves to its truthiness
            # (e.g. condition: [1, 2] is always True) with no error, branching
            # wrongly on an authoring mistake. Reject those at validation,
            # mirroring the prompt/shell/command 'must be a string' checks.
            #
            # A literal ``bool`` stays valid: an unquoted ``condition: false``
            # is idiomatic YAML, evaluate_condition() already resolves it
            # exactly (bool passthrough, then a no-op bool()), and this step
            # itself defaults ``condition`` to ``False``. "true"/"false" and an
            # expression like "{{ ... }}" are strings, so they stay valid too.
            errors.append(
                f"If step {config.get('id', '?')!r}: 'condition' must be a "
                f"string or boolean, got {type(config['condition']).__name__}."
            )
        elif condition_is_never_evaluated(config["condition"]):
            # A string condition with no ``{{ }}`` block is never evaluated:
            # evaluate_expression() returns it unchanged and bool() then makes
            # any non-empty text true. `condition: inputs.count > 100` reads as
            # a real comparison but always takes ``then``. This is the same
            # silent-truthiness mistake the list/dict branch above rejects, and
            # GitHub Actions accepts a bare expression in `if:`, so it is easy
            # to write by habit.
            errors.append(
                f"If step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} is not a single complete '{{{{ }}}}' block, so "
                "it is never evaluated as an expression and is always true. "
                + format_condition_remediation(config["condition"])
            )
        elif condition_has_malformed_expression_block(config["condition"]):
            # Different fault, different advice. Here the block is *not* skipped:
            # _interpolate_expressions cannot close it with its quote-aware scan, so it
            # falls back to the first raw close and evaluates whatever that truncated.
            # `{{ inputs.missing | default('oops }}` reaches the filter parser and raises
            # ValueError at run time, so reporting it as "always true" would be wrong
            # twice over: it is evaluated, and it does not end up true.
            errors.append(
                f"If step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} opens a '{{{{' the interpolator cannot "
                "close, so it falls back to the first raw '}}' and evaluates a "
                "truncated expression instead of the one written. Balance the "
                "delimiters and quotes."
            )
        elif condition_is_interpolated_to_text(config["condition"]):
            # Third fault, third message. The braces are here and they close, but they
            # do not cover the whole condition, so evaluate_expression takes its text
            # path rather than the typed one: each block is substituted into the
            # surrounding string and the result is coerced by bool(). Two blocks joined
            # by `and` render "False and False", which is true. No paste-ready
            # correction is offered: there is no single right rewrite, because only the
            # author knows which grouping the operators were meant to have.
            errors.append(
                f"If step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} holds more than one '{{{{ }}}}' block, or "
                "text around one, so it is substituted into a string and coerced by "
                "bool() instead of being evaluated. Put the whole expression inside a "
                "single '{{ }}' block."
            )
        if "then" not in config:
            errors.append(
                f"If step {config.get('id', '?')!r} is missing 'then' field."
            )
        then_branch = config.get("then", [])
        if not isinstance(then_branch, list):
            errors.append(
                f"If step {config.get('id', '?')!r}: 'then' must be a list of steps."
            )
        else_branch = config.get("else")
        if else_branch is not None and not isinstance(else_branch, list):
            errors.append(
                f"If step {config.get('id', '?')!r}: 'else' must be a list of steps."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/init/__init__.py =====
"""Init step — bootstrap a Spec Kit project from within a workflow.

Runs the same scaffolding as ``specify init`` so a workflow can create
(or merge into) a project before driving the rest of the spec-driven
process.  The step invokes the ``init`` command in-process and captures
its exit code and output.
"""

from __future__ import annotations

import os
from typing import Any

from specify_cli._agent_config import (
    SCRIPT_TYPE_CHOICES,
    resolve_default_init_integration,
)
from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression

#: Valid ``script`` values, derived from the canonical source in _agent_config.
VALID_SCRIPT_TYPES = tuple(SCRIPT_TYPE_CHOICES.keys())

#: Directories the workflow engine may create before steps run.
#: These are excluded from the "non-empty directory" fast-fail check so
#: that ``here: true`` works without requiring ``force: true`` when the
#: only pre-existing content is engine run-state.
_ENGINE_OWNED_DIRS = {".specify"}


class InitStep(StepBase):
    """Bootstrap a project, equivalent to running ``specify init``.

    The step runs the bundled ``specify init`` command non-interactively,
    scaffolding templates, scripts, shared infrastructure, and the
    selected coding agent integration into the target directory.

    Because workflows run unattended, the step defaults to
    ``--ignore-agent-tools`` (skip checks for an installed agent CLI) and
    resolves the integration from the step config, falling back to the
    workflow-level default integration.

    Example YAML::

        - id: bootstrap
          type: init
          here: true
          integration: copilot
          script: sh

    Supported config fields (all optional):

    ``project``
        Project name or path to create.  Use ``"."`` for the current
        directory.  Ignored when ``here`` is truthy.
    ``here``
        Initialize in the target directory instead of creating a new one.
    ``integration``
        Integration key (e.g. ``copilot``).  Defaults to the workflow's
        default integration, then to the resolved default init integration
        (``SPECKIT_INTEGRATION_DEFAULT`` env var, else ``copilot``).
    ``integration_options``
        Extra options for the integration (e.g. ``"--skills"`` or
        ``"--commands-dir .myagent/cmds"``).
    ``script``
        Script type, ``sh``, ``ps``, or ``py``.
    ``force``
        Merge/overwrite without confirmation when the directory is not
        empty.
    ``ignore_agent_tools``
        Skip checks for the coding agent CLI (defaults to ``true``).
    ``preset``
        Preset ID to install during initialization.
    """

    type_key = "init"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        project = self._resolve(config.get("project"), context)
        here = self._resolve_bool(config.get("here"), context)

        integration = self._resolve(config.get("integration"), context)
        if not integration:
            integration = self._resolve(context.default_integration, context)
        # Apply the same default that specify init uses in non-interactive mode
        # so that output.integration reflects the actual integration used.
        if not integration:
            integration = resolve_default_init_integration()

        integration_options = self._resolve(
            config.get("integration_options"), context
        )
        script = self._resolve(config.get("script"), context)
        preset = self._resolve(config.get("preset"), context)

        force = self._resolve_bool(config.get("force"), context)
        # Workflows run unattended; skip the agent CLI presence check by default.
        # ``config.get(key, True)`` applies that default only when the key is
        # ABSENT: a bare ``ignore_agent_tools:`` in YAML parses to None, which
        # ``_resolve_bool`` then turns into False -- flipping the documented
        # default and re-enabling the agent-CLI presence check this step promises
        # to skip, so an unattended run fails with "Agent Detection Error" for
        # any integration whose CLI is not installed. Normalize an explicit null
        # to the default, mirroring the while/do-while ``max_iterations`` handling.
        raw_ignore_agent_tools = config.get("ignore_agent_tools")
        if raw_ignore_agent_tools is None:
            raw_ignore_agent_tools = True
        ignore_agent_tools = self._resolve_bool(raw_ignore_agent_tools, context)

        argv: list[str] = ["init"]
        if here:
            argv.append("--here")
        elif project:
            argv.append(str(project))
        else:
            # No explicit target → initialize the current directory.
            argv.append(".")

        # Build the full argv (except --force, which may be set implicitly
        # below) so early-return outputs always reflect the complete command.
        if integration:
            argv.extend(["--integration", str(integration)])
        if integration_options:
            argv.extend(["--integration-options", str(integration_options)])
        if script:
            argv.extend(["--script", str(script)])
        if preset:
            argv.extend(["--preset", str(preset)])
        if ignore_agent_tools:
            argv.append("--ignore-agent-tools")

        # When the target is the current directory and ``force`` is not set,
        # ``specify init`` prompts for confirmation if the directory is not
        # empty.  Workflows run unattended (no stdin), so the prompt would
        # abort with a confusing error.  Fail fast with an actionable message.
        # Exception: if the only pre-existing content is engine-owned (e.g.
        # .specify/workflows/runs/), treat it as implicitly empty and auto-add
        # --force so init can proceed unattended.
        targets_current_dir = here or not project or str(project) == "."
        if targets_current_dir and not force:
            base = context.project_root or os.getcwd()
            has_engine_dirs = False
            try:
                with os.scandir(base) as it:
                    for entry in it:
                        if (
                            entry.name in _ENGINE_OWNED_DIRS
                            and entry.is_dir(follow_symlinks=False)
                        ):
                            has_engine_dirs = True
                        else:
                            # Non-engine content found — fail fast.
                            has_non_engine_content = True
                            break
                    else:
                        has_non_engine_content = False
            except OSError as exc:
                error_message = (
                    f"Cannot inspect target directory {base!r}: {exc}"
                )
                return StepResult(
                    status=StepStatus.FAILED,
                    output={
                        "argv": argv,
                        "project": project,
                        "here": here,
                        "integration": integration,
                        "integration_options": integration_options,
                        "script": script,
                        "preset": preset,
                        "force": force,
                        "ignore_agent_tools": ignore_agent_tools,
                        "exit_code": 1,
                        "stdout": "",
                        "stderr": error_message,
                    },
                    error=error_message,
                )
            if has_non_engine_content:
                error_message = (
                    f"Target directory {base!r} is not empty. Set "
                    "'force: true' to merge into a non-empty directory."
                )
                return StepResult(
                    status=StepStatus.FAILED,
                    output={
                        "argv": argv,
                        "project": project,
                        "here": here,
                        "integration": integration,
                        "integration_options": integration_options,
                        "script": script,
                        "preset": preset,
                        "force": force,
                        "ignore_agent_tools": ignore_agent_tools,
                        "exit_code": 1,
                        "stdout": "",
                        "stderr": error_message,
                    },
                    error=error_message,
                )
            else:
                # Only engine-owned dirs exist — implicitly force so specify
                # init doesn't prompt about the non-empty directory.
                # (Skip if the directory is completely empty — no force needed.)
                if has_engine_dirs:
                    force = True

        if force:
            argv.append("--force")

        exit_code, stdout, stderr = self._run_init(argv, context)

        output: dict[str, Any] = {
            "argv": argv,
            "project": project,
            "here": here,
            "integration": integration,
            "integration_options": integration_options,
            "script": script,
            "preset": preset,
            "force": force,
            "ignore_agent_tools": ignore_agent_tools,
            "exit_code": exit_code,
            "stdout": stdout,
            "stderr": stderr,
        }

        if exit_code != 0:
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=(
                    stderr.strip()
                    or stdout.strip()
                    or f"specify init exited with code {exit_code}."
                ),
            )

        from specify_cli._console import show_powershell_support_notice

        show_powershell_support_notice()

        return StepResult(status=StepStatus.COMPLETED, output=output)

    @staticmethod
    def _resolve(value: Any, context: StepContext) -> Any:
        """Resolve ``{{ ... }}`` expressions in string config values."""
        if isinstance(value, str) and "{{" in value:
            return evaluate_expression(value, context)
        return value

    @classmethod
    def _resolve_bool(cls, value: Any, context: StepContext) -> bool:
        """Coerce a config value (possibly an expression) to a boolean."""
        resolved = cls._resolve(value, context)
        if isinstance(resolved, str):
            return resolved.strip().lower() in ("true", "1", "yes")
        return bool(resolved)

    @staticmethod
    def _run_init(
        argv: list[str], context: StepContext
    ) -> tuple[int, str, str]:
        """Invoke ``specify init`` in-process and capture exit code/output.

        Runs with the working directory set to ``context.project_root`` so
        that ``--here`` and relative project paths target the right place.
        """
        from typer.testing import CliRunner

        from specify_cli import app

        runner = CliRunner()

        prev_cwd = os.getcwd()
        if context.project_root:
            try:
                os.chdir(context.project_root)
            except OSError as exc:
                return (1, "", f"Cannot enter project root: {exc}")
        try:
            result = runner.invoke(app, argv, catch_exceptions=True)
        finally:
            try:
                os.chdir(prev_cwd)
            except OSError:
                # Best-effort cleanup: avoid masking the init command result
                # if restoring the previous working directory fails.
                pass

        stdout = result.output or ""
        # click >= 8.2 captures stderr separately; older versions mix it into
        # stdout and raise when ``result.stderr`` is accessed.
        try:
            stderr = result.stderr or ""
        except (ValueError, AttributeError):
            # Older Click: stderr is mixed into stdout.  On failure, treat
            # stdout as stderr so workflows can consistently read
            # steps.<id>.output.stderr for error details.
            stderr = stdout if result.exit_code != 0 else ""

        # Record the exception only for an UNEXPECTED crash. ``typer.Exit(n)``
        # -- how ``specify init`` reports every ordinary failure -- surfaces
        # through ``CliRunner`` as ``result.exception = SystemExit(n)``, so this
        # branch used to fire on routine errors too. ``init`` prints its
        # diagnostics through Rich to stdout, leaving ``result.stderr`` empty,
        # so the synthesized "SystemExit: 1" became the whole of ``stderr`` and
        # preempted ``execute``'s ``stderr.strip() or stdout.strip()`` fallback.
        # Every failing init step then reported ``error: 'SystemExit: 1'`` while
        # init's real message -- e.g. the list of valid integrations for a
        # typo'd ``integration:`` -- sat unread in stdout.
        if (
            result.exit_code != 0
            and result.exception is not None
            and not isinstance(result.exception, SystemExit)
        ):
            detail = f"{type(result.exception).__name__}: {result.exception}"
            stderr = f"{stderr}\n{detail}".strip() if stderr else detail
        elif result.exit_code != 0 and not stderr.strip():
            # Ordinary failure with no real stderr: under click >= 8.2 the
            # streams are separate and ``init`` prints its diagnostics through
            # Rich to stdout, so ``result.stderr`` is genuinely empty. Merely
            # dropping the synthesized "SystemExit: 1" would leave
            # ``steps.<id>.output.stderr`` empty -- still no diagnostic for a
            # downstream step to read, and still contrary to the contract above
            # ("treat stdout as stderr so workflows can consistently read
            # steps.<id>.output.stderr for error details"). Carry the captured
            # output across, matching what the older-Click branch already does.
            stderr = stdout.strip()

        return (result.exit_code, stdout, stderr)

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        script = config.get("script")
        if script is not None and not isinstance(script, str):
            errors.append(
                f"Init step {config.get('id', '?')!r}: 'script' must be a string "
                f"({' or '.join(repr(s) for s in VALID_SCRIPT_TYPES)})."
            )
        elif (
            isinstance(script, str)
            and "{{" not in script
            and script not in VALID_SCRIPT_TYPES
        ):
            errors.append(
                f"Init step {config.get('id', '?')!r}: 'script' must be "
                f"{' or '.join(repr(s) for s in VALID_SCRIPT_TYPES)}."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/installer.py =====
"""Domain install/validation for custom workflow step packages.

This module owns the step-specific behavior shared by every
``specify workflow step add`` source mode (catalog, ``--dev`` local directory,
and ``--from`` archive URL): step-id validation, ``step.yml`` parsing,
registry entries and built-in collisions. The kind-independent mechanics
(directory and symlink safety, package-tree walking and copying, the staged
install flow, locking and replacement) live in
:mod:`specify_cli.workflows._package_install`; the functions below keep the
established step names as thin bindings to it so existing patch points and
messages are unchanged. It is deliberately CLI-independent -- it never prints
and never raises ``typer.Exit``. Callers receive :class:`StepInstallError` and
decide how to surface it.
"""

from __future__ import annotations

import contextlib
import os
import shutil  # noqa: F401 -- ``installer.shutil`` is an established patch point
from collections.abc import Mapping
from pathlib import Path
from typing import TYPE_CHECKING, Any

import yaml

if TYPE_CHECKING:
    from .._package_install import PackageLocation, PackageSpec

# Custom step packages contain executable Python, metadata, and optional helper
# files. These ceilings apply uniformly to catalog, local, and archive sources.
_MAX_STEP_PACKAGE_FILES = 512
_MAX_STEP_PACKAGE_BYTES = 50 * 1024 * 1024  # 50 MiB
_MAX_STEP_PACKAGE_DEPTH = 32

# Files/dirs never inspected, copied into, or counted as part of an installed
# step package; excluded directories are pruned without being entered. Mirrors
# ``bundles/packager.py`` ``EXCLUDE_NAMES``.
EXCLUDE_NAMES: frozenset[str] = frozenset({".git", "__pycache__", ".DS_Store"})

# Prefix for the private same-filesystem working directory created beneath the
# steps base directory. The leading dot keeps it out of the way, and because it
# contains only a ``staged/`` child (never ``step.yml``/``__init__.py`` at its
# root) the runtime loader never mistakes it for an installable package.
_WORK_DIR_PREFIX = ".speckit-step-install-"

_RESERVED_STEP_IDS: frozenset[str] = frozenset({".cache", "step-registry.json"})

_WINDOWS_RESERVED_NAMES: frozenset[str] = frozenset(
    {
        "con",
        "prn",
        "aux",
        "nul",
        "com1",
        "com2",
        "com3",
        "com4",
        "com5",
        "com6",
        "com7",
        "com8",
        "com9",
        "lpt1",
        "lpt2",
        "lpt3",
        "lpt4",
        "lpt5",
        "lpt6",
        "lpt7",
        "lpt8",
        "lpt9",
    }
)

_WINDOWS_INVALID_CHARS: frozenset[str] = frozenset('<>:"|?*')
_SOURCES: frozenset[str] = frozenset({"catalog", "local", "url"})

class StepInstallError(Exception):
    """User-facing step package install/validation failure."""



def _pi():
    """The shared install module, imported on use.

    ``.github/scripts/validate_community_workflow_step.py`` loads this file on
    its own (outside the package) to reuse the id validator and the limits, so
    nothing relative may be imported at module level.
    """
    from .. import _package_install

    return _package_install


def _step_spec() -> PackageSpec:
    """Build the step spec from the module limits at call time.

    Read at call time so a changed ``_MAX_STEP_PACKAGE_*`` is honored.
    """
    from .catalog import StepValidationError

    shared = _pi()
    return shared.PackageSpec(
        noun="Step",
        kind_label="Step type",
        error=StepInstallError,
        limits=shared.PackageLimits(
            _MAX_STEP_PACKAGE_FILES, _MAX_STEP_PACKAGE_BYTES, _MAX_STEP_PACKAGE_DEPTH
        ),
        registry_errors=(StepValidationError, OSError, TypeError, ValueError),
        excludes=EXCLUDE_NAMES,
    )


@contextlib.contextmanager
def _step_install_transaction(project_root: Path):
    """Serialize step directory and registry mutations (install and remove)."""
    with _pi().install_transaction(project_root, _step_spec()):
        yield


# ---------------------------------------------------------------------------
# Step id + base directory validation
# ---------------------------------------------------------------------------


def validate_step_id(step_id: str) -> None:
    """Validate that ``step_id`` is a single safe path component.

    Rejects empty strings, whitespace-only strings, leading/trailing
    whitespace, path separators, ``.``/``..`` components, dotfile prefixes,
    reserved names, Windows-invalid filename characters, trailing dots/spaces,
    and Windows reserved device names.
    """
    stem = step_id.split(".")[0].lower() if step_id else ""
    if (
        not step_id
        or not step_id.strip()
        or step_id != step_id.strip()
        or "/" in step_id
        or "\\" in step_id
        or step_id in (".", "..")
        or step_id.startswith(".")
        or step_id.endswith((".", " "))
        or step_id.lower() in _RESERVED_STEP_IDS
        or stem in _WINDOWS_RESERVED_NAMES
        or any(c in _WINDOWS_INVALID_CHARS for c in step_id)
        or any(ord(c) < 32 for c in step_id)
    ):
        raise StepInstallError(
            f"Invalid step id '{step_id}': must be a single safe "
            "path component (no separators, no leading dot, not a reserved name, "
            "no invalid filename characters)"
        )



def resolve_steps_base_dir(project_root: Path) -> Path:
    """Resolve ``.specify/workflows/steps`` refusing symlinked parent dirs."""
    return _pi().resolve_base_dir(project_root, _step_spec())


def _resolve_step_dir(steps_base_dir: Path, step_id: str) -> Path:
    """Return the canonical destination directory for ``step_id``."""
    return _pi().resolve_destination(steps_base_dir, step_id, _step_spec())


def _reject_unsafe_destination(step_dir: Path) -> None:
    """Refuse a symlink (including dangling) or non-directory destination."""
    _pi().reject_unsafe_destination(step_dir, _step_spec())


# ---------------------------------------------------------------------------
# Package shape + safety validation
# ---------------------------------------------------------------------------


def _entry_limit_error() -> StepInstallError:
    return _pi().entry_limit_error(_step_spec())


def _scan_retained_entries(directory: Path, budget: int) -> list[os.DirEntry]:
    return _pi().scan_retained_entries(directory, budget, _step_spec())


def _walk_package_tree(package_dir: Path):
    """Yield ``(path, is_dir)`` for every retained descendant of *package_dir*."""
    return _pi().walk_package_tree(package_dir, _step_spec())


def _parse_step_metadata(step_yml_text: str, step_id: str) -> dict[str, Any]:
    """Parse and validate ``step.yml``, returning the ``step`` mapping."""
    try:
        # ``safe_load`` returns None for BOTH an empty document and an explicit
        # null scalar (``null``, ``~``, ``NULL``), so it cannot tell them apart
        # on its own. ``compose`` yields no node only for a genuinely empty
        # document.
        node = yaml.compose(step_yml_text)
        meta = yaml.safe_load(step_yml_text)
        is_empty_document = node is None or (
            meta is None
            and isinstance(node, yaml.nodes.ScalarNode)
            and node.value == ""
            and node.start_mark.index == node.end_mark.index
        )
    except Exception as exc:
        raise StepInstallError(f"Invalid step.yml: {exc}") from exc

    # Do NOT coerce with ``or {}`` here: that also turns a FALSY non-mapping
    # (top-level ``[]``, ``false``, ``0``, ``''``, or an explicit ``null``)
    # into ``{}`` and silently bypasses this shape check. Only a genuinely
    # empty document defaults to ``{}``.
    if meta is None and is_empty_document:
        meta = {}
    elif not isinstance(meta, dict):
        raise StepInstallError("step.yml must be a YAML mapping")

    step_meta = meta.get("step", {})
    if not isinstance(step_meta, dict):
        raise StepInstallError("step.yml 'step' field must be a mapping")
    type_key = step_meta.get("type_key", "")
    if not type_key:
        raise StepInstallError("step.yml missing 'step.type_key' field")
    if type_key != step_id:
        raise StepInstallError(
            f"step.yml type_key ({type_key!r}) does not match step ID ({step_id!r})"
        )
    return step_meta


def validate_step_package(package_dir: Path, step_id: str) -> dict[str, Any]:
    """Validate a materialized step package directory.

    Returns the validated ``step.yml`` ``step`` mapping. Raises
    :class:`StepInstallError` on any shape, symlink, limit, path, or identity
    violation. Never imports or executes ``__init__.py``.
    """
    package_dir = Path(package_dir)
    _pi().check_package_shape(package_dir, _step_spec(), ("step.yml", "__init__.py"))

    try:
        step_yml_text = (package_dir / "step.yml").read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise StepInstallError(f"Invalid step.yml: {exc}") from exc

    return _parse_step_metadata(step_yml_text, step_id)


def resolve_package_root(extracted_root: Path) -> Path:
    """Resolve a root-level or single-nested step package directory."""
    return _pi().resolve_package_root(extracted_root, _step_spec(), "step.yml")


# ---------------------------------------------------------------------------
# Collision / duplicate preflight
# ---------------------------------------------------------------------------


def _reject_builtin_collision(step_id: str) -> None:
    from .. import BUILTIN_STEP_TYPES

    if step_id in BUILTIN_STEP_TYPES:
        raise StepInstallError(
            f"Step type '{step_id}' conflicts with a built-in step type"
        )



def _check_duplicate(
    registry: Any, step_id: str, step_dir: Path, *, force: bool
) -> None:
    _pi().check_duplicate(registry, step_id, step_dir, force=force, spec=_step_spec())


def _locate(project_root: Path, step_id: str) -> PackageLocation:
    """Validate the id and resolve its base directory and destination slot."""
    validate_step_id(step_id)
    steps_base_dir = resolve_steps_base_dir(project_root)
    step_dir = _resolve_step_dir(steps_base_dir, step_id)
    _reject_unsafe_destination(step_dir)
    return _pi().PackageLocation(steps_base_dir, step_dir)


def _open_registry(project_root: Path):
    from .catalog import StepRegistry

    return StepRegistry(project_root)


def _check_destination(
    registry: Any, step_id: str, location: PackageLocation, *, force: bool
) -> None:
    _reject_builtin_collision(step_id)
    _check_duplicate(registry, step_id, location.destination, force=force)


def check_installable(project_root: Path, step_id: str, *, force: bool = False) -> Path:
    """Advisory preflight shared by all sources.

    Validates the id, base directory, built-in collision, and
    duplicate/orphan-destination state without touching the package. The CLI
    uses this to reject before a download; :func:`install_step_package`
    re-runs the same checks as defense-in-depth.
    """
    location = _locate(project_root, step_id)
    _check_destination(_open_registry(project_root), step_id, location, force=force)
    return location.destination


# ---------------------------------------------------------------------------
# Staging + commit
# ---------------------------------------------------------------------------


def _build_entry(
    step_id: str,
    step_meta: Mapping[str, Any],
    *,
    source: str,
    catalog_name: str,
    catalog_metadata: Mapping[str, Any] | None,
) -> dict[str, Any]:
    if source not in _SOURCES:
        raise StepInstallError(
            "Step install source must be one of: catalog, local, url"
        )
    if source == "catalog" and not isinstance(catalog_name, str):
        raise StepInstallError("Catalog step install requires a string catalog name")
    if catalog_metadata is not None and not isinstance(catalog_metadata, Mapping):
        raise StepInstallError("Catalog step metadata must be a mapping")
    catalog_metadata = catalog_metadata or {}

    def _string_value(metadata: Mapping[str, Any], field: str) -> str | None:
        value = metadata.get(field)
        if value is None:
            return None
        if not isinstance(value, str):
            raise StepInstallError(
                f"step metadata '{field}' must be a string when present"
            )
        return value

    type_key = _string_value(step_meta, "type_key")
    if not type_key:
        raise StepInstallError("step.yml missing 'step.type_key' field")
    package_values = {
        field: _string_value(step_meta, field)
        for field in ("name", "version", "description", "author")
    }
    catalog_values = {
        field: _string_value(catalog_metadata, field)
        for field in ("name", "version", "description", "author")
    }
    entry: dict[str, Any] = {
        "name": catalog_values["name"] or package_values["name"] or step_id,
        "version": catalog_values["version"] or package_values["version"] or "0.0.0",
        "description": (
            catalog_values["description"]
            if catalog_values["description"] is not None
            else package_values["description"] or ""
        ),
        "author": (
            catalog_values["author"]
            if catalog_values["author"] is not None
            else package_values["author"] or ""
        ),
        "type_key": type_key,
        "source": source,
    }
    if source == "catalog":
        entry["catalog_name"] = catalog_name
    return entry



def _copy_package_tree(source_dir: Path, target_dir: Path) -> None:
    """Copy *source_dir* into *target_dir*, skipping excludes (never follows symlinks)."""
    _pi().copy_package_tree(
        source_dir,
        target_dir,
        _step_spec(),
        copy_file=lambda *args: _copy_regular_file(*args),
    )


def _copy_regular_file(
    source: str, target: Path, expected_mode: int, remaining_bytes: int
) -> int:
    """Copy an inspected regular file within the remaining package byte budget."""
    return _pi().copy_regular_file(
        source, target, expected_mode, remaining_bytes, _step_spec()
    )


def _replace_install(
    step_dir: Path,
    staged_dir: Path,
    registry: Any,
    step_id: str,
    entry: dict[str, Any],
    *,
    force: bool,
) -> None:
    """Publish the staged package and record its registry entry."""
    _pi().replace_install(
        step_dir, staged_dir, registry, step_id, entry, force=force, spec=_step_spec()
    )


def install_step_package(
    project_root: Path,
    step_id: str,
    package_dir: Path,
    *,
    source: str,
    catalog_name: str = "",
    catalog_metadata: Mapping[str, Any] | None = None,
    force: bool = False,
) -> dict[str, Any]:
    """Validate, stage, and commit a step package from any source.

    ``source`` is exactly ``"catalog"``, ``"local"``, or ``"url"``. Returns the
    registry entry that was persisted.
    """
    # Every member is looked up when called so the established patch points on
    # this module (``_copy_package_tree``, ``_replace_install``,
    # ``_step_install_transaction``, ``validate_step_package``, ...) still apply.
    shared = _pi()
    rules = shared.PackageRules(
        locate=lambda root, sid: _locate(root, sid),
        open_registry=lambda root: _open_registry(root),
        check_destination=lambda *a, **k: _check_destination(*a, **k),
        validate=lambda path, sid: validate_step_package(path, sid),
        build_entry=lambda step_meta: _build_entry(
            step_id,
            step_meta,
            source=source,
            catalog_name=catalog_name,
            catalog_metadata=catalog_metadata,
        ),
    )
    ops = shared.StagingOps(
        copy=lambda src, dst: _copy_package_tree(src, dst),
        publish=lambda *a, **k: _replace_install(*a, **k),
        transaction=lambda root: _step_install_transaction(root),
    )
    return shared.install_package(
        shared.InstallRequest(project_root, step_id, Path(package_dir), force),
        _step_spec(),
        rules,
        ops,
    )


===== ARQUIVO: src/specify_cli/workflows/step/prompt/__init__.py =====
"""Prompt step — sends an arbitrary prompt to an integration CLI."""

from __future__ import annotations

import math
import shutil
from pathlib import Path
from typing import Any

from specify_cli.integrations._capture import run_captured
from specify_cli.integrations.base import (
    DispatchSettingsError,
    check_dispatch_settings,
    requested_dispatch_settings,
)
from specify_cli.integrations.installer import project_dispatch
from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression
from specify_cli.workflows.step._capture import (
    capture_errors,
    capture_failure,
    capture_limit,
    record_capture,
)
from specify_cli.workflows.step._dispatch_settings import (
    dispatch_setting_errors,
    dispatch_settings_failure,
    resolve_dispatch_settings,
)


class PromptStep(StepBase):
    """Send a free-form prompt to an integration CLI.

    Unlike ``CommandStep`` which invokes an installed Spec Kit command
    by name (e.g. ``/speckit.specify`` or ``/speckit-specify``),
    ``PromptStep`` sends an arbitrary inline ``prompt:`` string
    directly to the CLI.  This is useful for ad-hoc instructions
    that don't map to a registered command.

    .. note::

        CLI output is streamed to the terminal for live progress.
        ``output.exit_code`` is always captured and can be referenced
        by later steps.  ``capture: true`` retains the CLI's textual
        stdout and stderr in ``output.stdout``/``output.stderr`` instead
        of streaming them, capped per stream by ``capture_max_bytes``.

    Example YAML::

        - id: review-security
          type: prompt
          prompt: "Review {{ inputs.file }} for security vulnerabilities"
          integration: claude
    """

    type_key = "prompt"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        prompt_template = config.get("prompt", "")
        prompt = evaluate_expression(prompt_template, context)
        if not isinstance(prompt, str):
            prompt = str(prompt)

        # Resolve integration (step → workflow default).
        # Fall back to the workflow default ONLY for a genuinely-unset value
        # (missing / YAML-null / empty string). A ``config.get(...) or ...``
        # would also swallow a falsey *non-string* ([], {}, 0, False), coercing
        # it to the default before the guard below runs — so on an unvalidated
        # execute() such a step would silently dispatch with the configured
        # default instead of failing. Fall through instead, so every non-string
        # reaches the type guard.
        integration = config.get("integration")
        if integration is None or integration == "":
            integration = context.default_integration
        if integration and isinstance(integration, str) and "{{" in integration:
            integration = evaluate_expression(integration, context)

        # Resolve model (same fallback rationale as 'integration' above).
        model = config.get("model")
        if model is None or model == "":
            model = context.default_model
        if model and isinstance(model, str) and "{{" in model:
            model = evaluate_expression(model, context)

        # A non-string integration/model — a literal list/dict/number that
        # skipped validation, an unvalidated workflow-level default, or an
        # expression that resolved to one — crashes downstream: get_integration()
        # uses the value as a dict key (raw TypeError on an unhashable list/dict,
        # even on a *validated* run) and build_exec_args() feeds model into the
        # CLI argv. Fail the step with the contract error rather than taking down
        # the whole run. ``None`` stays valid — it means "unset" and falls back
        # to dispatch-not-possible.
        if integration is not None and not isinstance(integration, str):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Prompt step {config.get('id', '?')!r}: 'integration' must "
                    f"be a string, got {type(integration).__name__}."
                ),
            )
        if model is not None and not isinstance(model, str):
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Prompt step {config.get('id', '?')!r}: 'model' must be a "
                    f"string, got {type(model).__name__}."
                ),
            )

        dispatch = resolve_dispatch_settings(config, context, "Prompt")
        if isinstance(dispatch, str):
            return StepResult(status=StepStatus.FAILED, error=dispatch)

        # An invalid timeout reaches subprocess.run() and raises a raw
        # TypeError ("unsupported operand type(s) for +: 'float' and 'str'")
        # or ValueError, which the engine re-raises — taking down the whole
        # run with a message that names neither the step nor 'timeout'. Fail
        # this step cleanly instead, mirroring the shell step.
        timeout_error = self._timeout_error(config)
        if timeout_error is not None:
            return StepResult(status=StepStatus.FAILED, error=timeout_error)

        # Same rationale: fail the step on a malformed capture config rather
        # than silently streaming or capturing with a coerced limit.
        capture_config_errors = capture_errors(config, "Prompt")
        if capture_config_errors:
            return StepResult(
                status=StepStatus.FAILED, error=capture_config_errors[0]
            )
        capture_max_bytes = capture_limit(config)

        output: dict[str, Any] = {
            "prompt": prompt,
            "integration": integration,
            "model": model,
            **dispatch.outputs,
        }

        # Attempt CLI dispatch. A rejected dispatch setting fails the step;
        # any other error propagates.
        timeout = config.get("timeout", 300)
        try:
            dispatch_result = self._try_dispatch(
                prompt,
                integration,
                model,
                context,
                timeout=timeout,
                capture_max_bytes=capture_max_bytes,
                **dispatch.settings,
            )
        except DispatchSettingsError as exc:
            output["exit_code"] = 1
            output["dispatched"] = False
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=dispatch_settings_failure(
                    "Prompt", config, exc, dispatch.sources
                ),
            )

        if dispatch_result is not None:
            output["exit_code"] = dispatch_result["exit_code"]
            output["stdout"] = dispatch_result["stdout"]
            output["stderr"] = dispatch_result["stderr"]
            output["dispatched"] = True
            if capture_max_bytes is not None:
                record_capture(output, dispatch_result)
            if dispatch_result["exit_code"] != 0:
                if capture_max_bytes is not None:
                    error = capture_failure(
                        dispatch_result, subject="Prompt", timeout=timeout
                    )
                else:
                    error = (
                        dispatch_result["stderr"]
                        or f"Prompt exited with code {dispatch_result['exit_code']}"
                    )
                return StepResult(
                    status=StepStatus.FAILED,
                    output=output,
                    error=error,
                )
            return StepResult(
                status=StepStatus.COMPLETED,
                output=output,
            )
        else:
            output["exit_code"] = 1
            output["dispatched"] = False
            return StepResult(
                status=StepStatus.FAILED,
                output=output,
                error=(
                    f"Cannot dispatch prompt: "
                    f"integration {integration!r} "
                    f"CLI not found or not installed, "
                    f"or the integration does not support CLI dispatch. "
                    f"If the CLI is missing, install it; if the integration "
                    f"does not support CLI dispatch, set the step's "
                    f"'integration' to one that does."
                ),
            )

    @staticmethod
    def _timeout_error(config: dict[str, Any]) -> str | None:
        """Return an error message if ``config['timeout']`` is invalid, else None.

        Shared by execute() and validate() so both paths reject the same
        values with the same message, mirroring the shell step. An absent
        ``timeout`` is valid (the default is used). bool is a subclass of int,
        but ``timeout: true`` is a config error rather than a duration, so it
        is rejected explicitly. Non-finite floats (YAML ``.inf``/``.nan``) pass
        a plain ``> 0`` check but would raise in subprocess.run(), and a
        non-positive timeout makes subprocess.run() report an immediate
        TimeoutExpired, so both are rejected too.
        """
        if "timeout" not in config:
            return None
        timeout = config["timeout"]
        try:
            valid_timeout = (
                not isinstance(timeout, bool)
                and isinstance(timeout, (int, float))
                and timeout > 0
                and math.isfinite(timeout)
            )
        except OverflowError:
            # An int too large to convert to float (e.g. a 400-digit YAML
            # scalar) clears every clause above and raises here — and would
            # raise the same from subprocess.run(timeout=...).
            valid_timeout = False
        if not valid_timeout:
            return (
                f"Prompt step {config.get('id', '?')!r}: 'timeout' must be a "
                f"positive number of seconds, got {timeout!r}."
            )
        return None

    @staticmethod
    @project_dispatch
    def _try_dispatch(
        prompt: str,
        integration_key: str | None,
        model: str | None,
        context: StepContext,
        timeout: int = 300,
        capture_max_bytes: int | None = None,
        *,
        reasoning_effort: str | None = None,
        context_size: str | None = None,
    ) -> dict[str, Any] | None:
        """Dispatch *prompt* directly through the integration CLI.

        With *capture_max_bytes* set, stdout and stderr are captured (bounded
        by that limit) and returned instead of streamed to the terminal.

        *reasoning_effort* and *context_size* are checked by
        ``check_dispatch_settings`` before executable detection and forwarded
        to ``build_exec_args`` only when set; a rejected setting raises
        ``DispatchSettingsError``.
        """
        if not integration_key or not isinstance(integration_key, str) or not prompt:
            # A non-string integration would raise TypeError: unhashable type
            # from get_integration's dict lookup and abort the run; treat it as
            # not dispatchable so execute() falls through to its FAILED result.
            return None

        try:
            from specify_cli.integrations import get_integration
        except ImportError:
            return None

        impl = get_integration(integration_key)
        if impl is None:
            return None

        dispatch_settings = requested_dispatch_settings(
            reasoning_effort=reasoning_effort, context_size=context_size
        )
        if dispatch_settings:
            check_dispatch_settings(impl, dispatch_settings, via="build_exec_args")

        project_root = (
            Path(context.project_root) if context.project_root else Path.cwd()
        )

        exec_args = impl.build_exec_args(
            prompt,
            model=model,
            output_json=False,
            project_root=project_root,
            **dispatch_settings,
        )

        # Check if the CLI tool is actually installed.
        # Try the integration key first (covers most agents), then fall back
        # to exec_args[0] for agents whose executable differs.
        cli_path = shutil.which(impl.key)
        fallback_cli_path = shutil.which(exec_args[0]) if exec_args else None
        if cli_path is None and fallback_cli_path is None:
            return None

        # Prompt dispatch executes exec_args directly; require a non-empty argv.
        if not exec_args:
            return None

        # Windows: ``subprocess.run`` calls ``CreateProcess``, which does not
        # consult ``PATHEXT``, so a bare command name like ``claude`` installed
        # as ``claude.cmd`` (the usual npm shim layout) fails with
        # ``WinError 2``. That OSError is swallowed below and reported as "CLI
        # not found or not installed" -- even though the preflight above just
        # found it. Reuse the already-resolved path so the shim is executed,
        # mirroring ``IntegrationBase.dispatch_command``, which the ``command``
        # step already goes through. On POSIX this is the same executable.
        if fallback_cli_path:
            exec_args = [fallback_cli_path, *exec_args[1:]]

        import subprocess

        if capture_max_bytes is not None:
            try:
                return run_captured(
                    exec_args,
                    cwd=str(project_root),
                    timeout=timeout,
                    max_bytes=capture_max_bytes,
                ).as_dispatch_result()
            except OSError:
                return None

        try:
            result = subprocess.run(
                exec_args,
                text=True,
                cwd=str(project_root),
                timeout=timeout,
            )
            return {
                "exit_code": result.returncode,
                "stdout": "",
                "stderr": "",
            }
        except KeyboardInterrupt:
            return {
                "exit_code": 130,
                "stdout": "",
                "stderr": "Interrupted by user",
            }
        except subprocess.TimeoutExpired:
            return {
                "exit_code": -1,
                "stdout": "",
                "stderr": f"Prompt timed out after {timeout} seconds.",
            }
        except OSError:
            return None

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "prompt" not in config:
            errors.append(
                f"Prompt step {config.get('id', '?')!r} is missing 'prompt' field."
            )
        elif not isinstance(config["prompt"], str):
            # execute() str()-coerces prompt and dispatches it to the
            # integration CLI, so a null or list 'prompt' would send the Python
            # repr ('None', "['review', 'this']") to the model as instructions —
            # silently wrong, with no error. Reject non-strings at validation,
            # mirroring the shell-step 'run' and command-step input/options type
            # checks. An expression like "{{ ... }}" is still a str, so it stays
            # valid.
            errors.append(
                f"Prompt step {config.get('id', '?')!r}: 'prompt' must be a "
                f"string, got {type(config['prompt']).__name__}."
            )
        # execute() passes 'integration' to get_integration(), which uses it as a
        # dict key — a non-string (list/dict) raises a raw TypeError (unhashable),
        # even on a validated run — and feeds 'model' into the CLI argv. Reject a
        # literal non-string here, mirroring the 'prompt' check above. ``None``
        # (an explicit ``integration:``/``model:`` YAML null) means "inherit the
        # workflow default" and stays valid; an expression like "{{ ... }}" is
        # still a str, so it stays valid too.
        integration = config.get("integration")
        if integration is not None and not isinstance(integration, str):
            errors.append(
                f"Prompt step {config.get('id', '?')!r}: 'integration' must be a "
                f"string, got {type(integration).__name__}."
            )
        model = config.get("model")
        if model is not None and not isinstance(model, str):
            errors.append(
                f"Prompt step {config.get('id', '?')!r}: 'model' must be a "
                f"string, got {type(model).__name__}."
            )
        errors.extend(dispatch_setting_errors(config, "Prompt"))
        timeout_error = self._timeout_error(config)
        if timeout_error is not None:
            errors.append(timeout_error)
        errors.extend(capture_errors(config, "Prompt"))
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/shell/__init__.py =====
"""Shell step — run a local shell command."""

from __future__ import annotations

import codecs
import io
import json
import locale
import math
import os
import re
import subprocess
from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression


def _reject_json_constant(value: str) -> Any:
    raise ValueError(f"Invalid JSON constant: {value}")


def _read_text(data: bytes, encoding: str) -> str:
    # TextIOWrapper applies the same universal-newline translation as text=True.
    with io.TextIOWrapper(io.BytesIO(data), encoding=encoding) as stream:
        return stream.read()


def _decode_output(data: bytes, encoding: str) -> str:
    """Decode captured output with *encoding*, as ``text=True`` would.

    In Python's UTF-8 mode (``PYTHONUTF8=1``, and the default from Python 3.15)
    the preferred encoding is always UTF-8, but cmd.exe and other native
    programs still write in the locale code page, e.g. cp936 on Chinese
    Windows. If the output is not valid in *encoding*, retry with the locale
    encoding that ``text=True`` used outside UTF-8 mode.
    """
    try:
        return _read_text(data, encoding)
    except UnicodeDecodeError as exc:
        fallback = locale.getencoding()
        try:
            same = codecs.lookup(fallback).name == codecs.lookup(encoding).name
        except LookupError:
            same = True
        if same:
            raise
        try:
            return _read_text(data, fallback)
        except UnicodeDecodeError:
            raise exc from None


class ShellStep(StepBase):
    """Run a local shell command (non-agent).

    Captures exit code and stdout/stderr.
    """

    type_key = "shell"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        binding_errors = self._binding_errors(config)
        if binding_errors:
            return StepResult(
                status=StepStatus.FAILED,
                error="; ".join(binding_errors),
                output={"exit_code": -1, "stdout": "", "stderr": "invalid shell bindings"},
            )
        run_cmd = config.get("run", "")
        if isinstance(run_cmd, str) and "{{" in run_cmd:
            run_cmd = evaluate_expression(run_cmd, context)
        run_cmd = str(run_cmd)

        cwd = context.project_root or "."
        # Per-step execution timeout in seconds; defaults to 300 for backward
        # compatibility. The engine does not auto-validate step config, so
        # validate here as well — a caller that skips WorkflowEngine.validate()
        # must fail the step cleanly rather than crash subprocess.run() with a
        # TypeError (or silently coerce ``timeout: true`` to a 1s duration,
        # since bool is an int subclass).
        timeout = config.get("timeout", 300)
        timeout_error = self._timeout_error(config)
        if timeout_error is not None:
            return StepResult(
                status=StepStatus.FAILED,
                error=timeout_error,
                output={"exit_code": -1, "stdout": "", "stderr": "invalid timeout"},
            )

        output_encoding = config.get("output_encoding")
        encoding_error = self._output_encoding_error(config)
        if encoding_error is not None:
            return StepResult(
                status=StepStatus.FAILED,
                error=encoding_error,
                output={"exit_code": -1, "stdout": "", "stderr": "invalid output encoding"},
            )

        env = {**os.environ}
        for name, template in config.get("env", {}).items():
            try:
                value = evaluate_expression(template, context)
            except (ValueError, IndexError, TypeError) as exc:
                return StepResult(
                    status=StepStatus.FAILED,
                    error=f"Shell step {config.get('id', '?')!r}: env {name!r}: {exc}",
                    output={"exit_code": -1, "stdout": "", "stderr": "invalid environment expression"},
                )
            value_error = self._environment_value_error(name, value)
            if value_error is not None:
                return StepResult(
                    status=StepStatus.FAILED,
                    error=f"Shell step {config.get('id', '?')!r}: {value_error}",
                    output={"exit_code": -1, "stdout": "", "stderr": "invalid environment value"},
                )
            env[name.upper() if os.name == "nt" else name] = value
        if context.workflow_dir:
            env["SPECKIT_WORKFLOW_DIR"] = context.workflow_dir
        else:
            env.pop("SPECKIT_WORKFLOW_DIR", None)

        # NOTE: shell=True is required to support pipes, redirects, and
        # multi-command expressions in workflow YAML.  Workflow authors
        # control commands. strict=True rejects expression interpolation in
        # run; dynamic data can instead be bound through env without becoming
        # shell source. Neither mode sandboxes authored shell commands.
        try:
            proc = subprocess.run(  # noqa: S602 -- intentional shell=True (see NOTE above)
                run_cmd,
                shell=True,
                capture_output=True,
                cwd=cwd,
                env=env,
                timeout=timeout,
            )
            # Decode in this thread so malformed output becomes a step
            # failure on Windows too, where subprocess uses reader threads.
            # An explicit output_encoding is strict; otherwise keep the
            # locale-first decoding and fallback of text mode, and preserve
            # universal newlines.
            output = {"exit_code": proc.returncode, "stdout": "", "stderr": ""}
            encoding = locale.getpreferredencoding(False)
            decode_errors = []
            for name in ("stdout", "stderr"):
                try:
                    data = getattr(proc, name)
                    output[name] = (
                        _decode_output(data, encoding)
                        if output_encoding is None
                        else _read_text(data, output_encoding)
                    )
                except UnicodeDecodeError as exc:
                    decode_errors.append(f"Shell command {name} could not be decoded: {exc}")
            if decode_errors:
                return StepResult(
                    status=StepStatus.FAILED,
                    error="; ".join(decode_errors),
                    output=output,
                )
            if proc.returncode != 0:
                return StepResult(
                    status=StepStatus.FAILED,
                    error=f"Shell command exited with code {proc.returncode}.",
                    output=output,
                )
            if config.get("output_format") == "json":
                # Opt-in structured output: expose the parsed stdout under
                # ``output.data`` so later steps can consume typed values
                # (e.g. a fan-out's ``items:``). A parse failure fails the
                # step — declaring ``output_format: json`` is a contract.
                try:
                    output["data"] = json.loads(output["stdout"], parse_constant=_reject_json_constant)
                except ValueError as exc:
                    return StepResult(
                        status=StepStatus.FAILED,
                        error=(
                            f"Shell step {config.get('id', '?')!r} declared "
                            f"output_format: json but stdout is not valid "
                            f"JSON: {exc}"
                        ),
                        output=output,
                    )
            return StepResult(
                status=StepStatus.COMPLETED,
                output=output,
            )
        except subprocess.TimeoutExpired:
            return StepResult(
                status=StepStatus.FAILED,
                error=f"Shell command timed out after {timeout} seconds.",
                output={"exit_code": -1, "stdout": "", "stderr": "timeout"},
            )
        except OSError as exc:
            return StepResult(
                status=StepStatus.FAILED,
                error=f"Shell command failed: {exc}",
                output={"exit_code": -1, "stdout": "", "stderr": str(exc)},
            )

    @staticmethod
    def _environment_value_error(name: str, value: Any) -> str | None:
        if not isinstance(value, str):
            return f"env {name!r} must be a string, got {type(value).__name__}."
        if "\x00" in value:
            return f"env {name!r} must not contain NUL characters."
        if os.name == "posix":
            try:
                os.fsencode(value)
            except UnicodeEncodeError:
                return f"env {name!r} cannot be encoded for the process environment."
        return None

    @classmethod
    def _binding_errors(cls, config: dict[str, Any]) -> list[str]:
        errors: list[str] = []
        prefix = f"Shell step {config.get('id', '?')!r}: "
        strict = config.get("strict", False)
        if not isinstance(strict, bool):
            errors.append(prefix + "'strict' must be a boolean.")
        elif strict:
            run = config.get("run")
            if not isinstance(run, str):
                errors.append(prefix + "'run' must be a string in strict mode.")
            elif "{{" in run:
                errors.append(
                    prefix + "strict mode forbids expressions in 'run'; "
                    "bind dynamic values through 'env' instead."
                )

        bindings = config.get("env", {})
        if not isinstance(bindings, dict):
            errors.append(prefix + "'env' must be a mapping.")
            return errors
        for name, template in bindings.items():
            if not isinstance(name, str) or re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name) is None:
                errors.append(prefix + f"invalid environment variable name {name!r}.")
                continue
            if name.upper() == "SPECKIT_WORKFLOW_DIR":
                errors.append(prefix + f"environment variable {name!r} is reserved.")
            value_error = cls._environment_value_error(name, template)
            if value_error is not None:
                errors.append(prefix + value_error)
        return errors

    @staticmethod
    def _output_encoding_error(config: dict[str, Any]) -> str | None:
        """Return an error message if ``config['output_encoding']`` is invalid, else None.

        Shared by execute() and validate() so an unknown or non-string codec
        fails before a process is launched instead of raising LookupError from
        the decoder.
        """
        if "output_encoding" not in config:
            return None
        encoding = config["output_encoding"]
        prefix = f"Shell step {config.get('id', '?')!r}: "
        if not isinstance(encoding, str):
            return prefix + (
                f"'output_encoding' must be a string, got {type(encoding).__name__}."
            )
        try:
            info = codecs.lookup(encoding)
        except (LookupError, ValueError):
            return prefix + f"'output_encoding' {encoding!r} is not a known text encoding."
        if not getattr(info, "_is_text_encoding", True):
            return prefix + f"'output_encoding' {encoding!r} is not a known text encoding."
        return None

    @staticmethod
    def _timeout_error(config: dict[str, Any]) -> str | None:
        """Return an error message if ``config['timeout']`` is invalid, else None.

        Shared by execute() and validate() so both paths reject the same
        values with the same message. An absent ``timeout`` is valid (the
        default is used). bool is a subclass of int, but ``timeout: true`` is a
        config error rather than a duration, so it is rejected explicitly.
        Non-finite floats (YAML ``.inf``/``.nan``) pass a plain ``> 0`` check
        but would raise in subprocess.run(), so they are rejected too.
        """
        if "timeout" not in config:
            return None
        timeout = config["timeout"]
        try:
            invalid_timeout = (
                isinstance(timeout, bool)
                or not isinstance(timeout, (int, float))
                or not math.isfinite(timeout)
                or timeout <= 0
            )
        except OverflowError:
            # An int too large to convert to float (e.g. a 400-digit YAML
            # scalar) is not a bool and *is* an int, so it clears every clause
            # before ``isfinite()`` and raises there — and would raise the same
            # from subprocess.run(timeout=...). Mirrors the prompt step.
            invalid_timeout = True
        if invalid_timeout:
            return (
                f"Shell step {config.get('id', '?')!r}: 'timeout' must be a "
                f"positive number of seconds, got {timeout!r}."
            )
        return None

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        errors.extend(self._binding_errors(config))
        # Strict run errors are already reported by _binding_errors().
        if config.get("strict") is not True:
            if "run" not in config:
                errors.append(
                    f"Shell step {config.get('id', '?')!r} is missing 'run' field."
                )
            elif not isinstance(config["run"], str):
                # Legacy execution coerces run to shell source; validation
                # must still reject non-strings without changing that path.
                errors.append(
                    f"Shell step {config.get('id', '?')!r}: 'run' must be a string, "
                    f"got {type(config['run']).__name__}."
                )
        output_format = config.get("output_format")
        if output_format is not None and output_format != "json":
            errors.append(
                f"Shell step {config.get('id', '?')!r}: 'output_format' must "
                f"be 'json' when present, got {output_format!r}."
            )
        output_encoding_error = self._output_encoding_error(config)
        if output_encoding_error is not None:
            errors.append(output_encoding_error)
        timeout_error = self._timeout_error(config)
        if timeout_error is not None:
            errors.append(timeout_error)
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/slot/__init__.py =====
"""Slot step — a named, no-op workflow slot.

An upstream workflow declares a slot at the position where a downstream
project may extend it. The step ``id`` is the overlay anchor; ``name`` is only
the human-readable slot label. A project overlay fills the slot with the
standard ``replace`` operation on the slot step's ``id``. Unfilled slots are
skipped when the workflow runs.

Example YAML::

    # Upstream workflow
    - id: post-implement
      type: slot
      name: post-implement

    # .specify/workflows/overlays/my-workflow/fill-post-implement.yml
    id: fill-post-implement
    extends: my-workflow
    edits:
      - replace: post-implement
        step:
          id: post-implement
          type: shell
          run: echo "Run project-specific checks"
"""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus


class SlotStep(StepBase):
    """Provide a named workflow slot that skips when unfilled."""

    type_key = "slot"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        if context.inside_fan_out:
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Slot step {config.get('id', '?')!r} is not supported "
                    "inside fan-out templates because overlays cannot address "
                    "runtime-multiplied templates."
                ),
            )
        return StepResult(
            status=StepStatus.SKIPPED,
            output={"slot": config.get("name")},
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        name = config.get("name")
        if name is None:
            errors.append(
                f"Slot step {config.get('id', '?')!r} requires a 'name' field "
                "(the slot label)."
            )
        elif not isinstance(name, str) or not name.strip():
            errors.append(
                f"Slot step {config.get('id', '?')!r}: 'name' must be a "
                "non-blank string."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/switch/__init__.py =====
"""Switch step — multi-branch dispatch."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import evaluate_expression


class SwitchStep(StepBase):
    """Multi-branch dispatch on an expression.

    Evaluates ``expression:`` once, matches against ``cases:`` keys
    (exact match; the resolved value is string-coerced and stripped of
    surrounding whitespace first).  Falls through to ``default:`` if
    no case matches.
    """

    type_key = "switch"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        expression = config.get("expression", "")
        value = evaluate_expression(expression, context)

        # String-coerce for matching, stripping surrounding whitespace first.
        # The value a switch dispatches on is most often captured command
        # output, and a ``shell`` step stores ``proc.stdout`` verbatim, so
        # ``run: echo approve`` resolves to ``"approve\n"`` and matches no
        # ``approve:`` case -- the switch silently falls through to ``default:``
        # while still reporting COMPLETED. A workflow cannot strip it itself:
        # no registered filter trims whitespace (there is no ``trim``).
        # ``evaluate_condition`` and ``InitStep._resolve_bool``
        # already strip before matching a resolved string against declared
        # literals, and case keys are exactly such literals. ``expression_value``
        # below still reports the raw value, so nothing downstream loses it.
        str_value = str(value).strip() if value is not None else ""

        cases = config.get("cases", {})
        if not isinstance(cases, dict):
            # The engine does not auto-validate step config, so an unvalidated
            # run with a non-mapping ``cases`` (a list/scalar authoring mistake)
            # would otherwise raise AttributeError from ``.items()`` below and
            # crash the whole run. Fail this step loudly instead, mirroring the
            # fan-out step's non-list ``items`` handling.
            return StepResult(
                status=StepStatus.FAILED,
                error=(
                    f"Switch step {config.get('id', '?')!r}: 'cases' must be a "
                    f"mapping, got {type(cases).__name__}."
                ),
                output={"matched_case": None, "expression_value": value},
            )
        for case_key, case_steps in cases.items():
            if str(case_key) == str_value:
                if not isinstance(case_steps, list):
                    return self._non_list_branch_failure(
                        config, f"case {str(case_key)!r}", case_steps, value
                    )
                return StepResult(
                    status=StepStatus.COMPLETED,
                    output={"matched_case": str(case_key), "expression_value": value},
                    next_steps=case_steps,
                )

        # Default fallback
        default_steps = config.get("default", [])
        if default_steps is None:
            default_steps = []
        elif not isinstance(default_steps, list):
            return self._non_list_branch_failure(
                config, "'default'", default_steps, value
            )
        return StepResult(
            status=StepStatus.COMPLETED,
            output={"matched_case": "__default__", "expression_value": value},
            next_steps=default_steps,
        )

    @staticmethod
    def _non_list_branch_failure(
        config: dict[str, Any], branch_label: str, branch: Any, value: Any
    ) -> StepResult:
        """Fail the step for a non-list branch instead of crashing the run.

        ``validate`` rejects a non-list case/default branch, but the engine does
        not auto-validate and feeds ``next_steps`` straight into
        ``_execute_steps``, which iterates them as step mappings. A non-list
        branch would be iterated element-wise (a dict yields its keys, a str its
        characters) and crash the whole run with AttributeError on ``.get()``.
        Fail this step loudly on an unvalidated run instead, mirroring the
        non-mapping ``cases`` guard above.
        """
        return StepResult(
            status=StepStatus.FAILED,
            output={"matched_case": None, "expression_value": value},
            error=(
                f"Switch step {config.get('id', '?')!r}: {branch_label} must be "
                f"a list of steps, got {type(branch).__name__}."
            ),
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "expression" not in config:
            errors.append(
                f"Switch step {config.get('id', '?')!r} is missing "
                f"'expression' field."
            )
        # Every other control-flow step requires its branch payload: ``if``
        # requires ``then``, ``fan-out`` requires ``items`` and ``step``,
        # ``fan-in`` a non-empty ``wait_for``, ``gate`` a ``message``. Without
        # the same check, a switch whose ``cases:`` block is missing or mistyped
        # (``case:`` is the obvious slip) validates clean and then reports
        # COMPLETED with ``matched_case: "__default__"`` -- a default it may not
        # even declare -- having dispatched nothing. That is the "silent empty
        # result + COMPLETED" wiring bug the fan-in guard exists to prevent.
        if "cases" not in config:
            errors.append(
                f"Switch step {config.get('id', '?')!r} is missing "
                f"'cases' field."
            )
        cases = config.get("cases", {})
        if not isinstance(cases, dict):
            errors.append(
                f"Switch step {config.get('id', '?')!r}: 'cases' must be a mapping."
            )
        else:
            for key, val in cases.items():
                if not isinstance(val, list):
                    errors.append(
                        f"Switch step {config.get('id', '?')!r}: "
                        f"case {key!r} must be a list of steps."
                    )
        default = config.get("default")
        if default is not None and not isinstance(default, list):
            errors.append(
                f"Switch step {config.get('id', '?')!r}: "
                f"'default' must be a list of steps."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/while_loop/__init__.py =====
"""While loop step — repeat while condition is truthy."""

from __future__ import annotations

from typing import Any

from specify_cli.workflows.base import StepBase, StepContext, StepResult, StepStatus
from specify_cli.workflows.expressions import (
    condition_has_malformed_expression_block,
    condition_is_interpolated_to_text,
    condition_is_never_evaluated,
    format_condition_remediation,
    evaluate_condition,
)


class WhileStep(StepBase):
    """Repeat nested steps while condition is truthy.

    Evaluates condition *before* each iteration.  If falsy on first
    check, the body never runs.  ``max_iterations`` is an optional
    safety cap (defaults to 10 if omitted).
    """

    type_key = "while"

    def execute(self, config: dict[str, Any], context: StepContext) -> StepResult:
        condition = config.get("condition", False)
        max_iterations = config.get("max_iterations")
        if max_iterations is None:
            max_iterations = 10
        nested_steps = config.get("steps", [])

        result = evaluate_condition(condition, context)

        # The engine does not auto-validate step config (see
        # ``WorkflowEngine.load_workflow``) and feeds ``next_steps`` straight
        # into ``_execute_steps``, which iterates them as step mappings. A
        # non-list ``steps`` (a single mapping or scalar authoring mistake)
        # would otherwise be iterated element-wise — a dict yields its string
        # keys, a str its characters — and crash the whole run with
        # AttributeError on ``.get()``. ``validate`` already rejects a non-list
        # ``steps``; fail this step loudly on an unvalidated run instead,
        # mirroring the if/switch/fan-out steps. The guard fires only when the
        # body would actually be dispatched (condition truthy). The condition is
        # still evaluated first, so its result is surfaced for downstream context.
        if result and not isinstance(nested_steps, list):
            return StepResult(
                status=StepStatus.FAILED,
                output={
                    "condition_result": True,
                    "max_iterations": max_iterations,
                    "loop_type": "while",
                },
                error=(
                    f"While step {config.get('id', '?')!r}: 'steps' must be a "
                    f"list of steps, got {type(nested_steps).__name__}."
                ),
            )

        if result:
            return StepResult(
                status=StepStatus.COMPLETED,
                output={
                    "condition_result": True,
                    "max_iterations": max_iterations,
                    "loop_type": "while",
                },
                next_steps=nested_steps,
            )

        return StepResult(
            status=StepStatus.COMPLETED,
            output={
                "condition_result": False,
                "max_iterations": max_iterations,
                "loop_type": "while",
            },
        )

    def validate(self, config: dict[str, Any]) -> list[str]:
        errors = super().validate(config)
        if "condition" not in config:
            errors.append(
                f"While step {config.get('id', '?')!r} is missing "
                f"'condition' field."
            )
        elif not isinstance(config["condition"], (str, bool)):
            # execute() feeds 'condition' to evaluate_condition(), which first
            # delegates to evaluate_expression() -- that returns a non-string
            # unchanged -- and then coerces the result with bool(). So a
            # list/dict/number condition silently resolves to its truthiness
            # (e.g. condition: [1, 2] is always truthy, spinning the loop to
            # max_iterations) with no error. Reject those at validation,
            # mirroring the prompt/shell/command 'must be a string' checks.
            #
            # A literal ``bool`` stays valid: an unquoted ``condition: false``
            # is idiomatic YAML, evaluate_condition() already resolves it
            # exactly (bool passthrough, then a no-op bool()), and this step
            # itself defaults ``condition`` to ``False``. "true"/"false" and an
            # expression like "{{ ... }}" are strings, so they stay valid too.
            errors.append(
                f"While step {config.get('id', '?')!r}: 'condition' must be a "
                f"string or boolean, got {type(config['condition']).__name__}."
            )
        elif condition_is_never_evaluated(config["condition"]):
            # A string condition with no ``{{ }}`` block is never evaluated:
            # evaluate_expression() returns it unchanged and bool() then makes
            # any non-empty text true. `condition: inputs.count > 100` reads as
            # a real comparison but always takes every iteration. This is the same
            # silent-truthiness mistake the list/dict branch above rejects, and
            # GitHub Actions accepts a bare expression in `if:`, so it is easy
            # to write by habit.
            errors.append(
                f"While step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} is not a single complete '{{{{ }}}}' block, so "
                "it is never evaluated as an expression and is always true. "
                + format_condition_remediation(config["condition"])
            )
        elif condition_has_malformed_expression_block(config["condition"]):
            # Different fault, different advice. Here the block is *not* skipped:
            # _interpolate_expressions cannot close it with its quote-aware scan, so it
            # falls back to the first raw close and evaluates whatever that truncated.
            # `{{ inputs.missing | default('oops }}` reaches the filter parser and raises
            # ValueError at run time, so reporting it as "always true" would be wrong
            # twice over: it is evaluated, and it does not end up true.
            errors.append(
                f"While step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} opens a '{{{{' the interpolator cannot "
                "close, so it falls back to the first raw '}}' and evaluates a "
                "truncated expression instead of the one written. Balance the "
                "delimiters and quotes."
            )
        elif condition_is_interpolated_to_text(config["condition"]):
            # Third fault, third message. The braces are here and they close, but they
            # do not cover the whole condition, so evaluate_expression takes its text
            # path rather than the typed one: each block is substituted into the
            # surrounding string and the result is coerced by bool(). Two blocks joined
            # by `and` render "False and False", which is true. No paste-ready
            # correction is offered: there is no single right rewrite, because only the
            # author knows which grouping the operators were meant to have.
            errors.append(
                f"While step {config.get('id', '?')!r}: 'condition' "
                f"{config['condition']!r} holds more than one '{{{{ }}}}' block, or "
                "text around one, so it is substituted into a string and coerced by "
                "bool() instead of being evaluated. Put the whole expression inside a "
                "single '{{ }}' block."
            )
        max_iter = config.get("max_iterations")
        if max_iter is not None:
            # bool is a subclass of int, so isinstance(True, int) is True and
            # True < 1 is False; reject bools explicitly so `max_iterations: true`
            # is a type error rather than a silent single iteration.
            if isinstance(max_iter, bool) or not isinstance(max_iter, int) or max_iter < 1:
                errors.append(
                    f"While step {config.get('id', '?')!r}: "
                    f"'max_iterations' must be an integer >= 1."
                )
        if "steps" not in config:
            # A loop with no body is never what the author meant, but it used to
            # validate clean and then report COMPLETED at run time while
            # returning no next_steps -- so the engine's ``if result.next_steps:``
            # block never fired and the loop the workflow is built around never
            # ran once. The mistype is easy: fan-out's payload key is the
            # singular ``step:``, so writing ``step:`` on a ``while`` produced a
            # silent no-op. ``if`` already requires ``then`` and fan-out already
            # requires both ``items`` and ``step``; require a body here too.
            errors.append(
                f"While step {config.get('id', '?')!r} is missing 'steps' field."
            )
        nested = config.get("steps", [])
        if not isinstance(nested, list):
            errors.append(
                f"While step {config.get('id', '?')!r}: 'steps' must be a list."
            )
        return errors


===== ARQUIVO: src/specify_cli/workflows/step/workflow/__init__.py =====
"""Installed workflow calls are scoped execution handled by the engine."""

from ...base import StepBase, StepResult, StepStatus
from ...composition import validate_call


class WorkflowStep(StepBase):
    type_key = "workflow"

    def validate(self, config):
        return [*super().validate(config), *validate_call(config)]

    def execute(self, config, context):
        return StepResult(
            status=StepStatus.FAILED,
            error="Workflow calls require the workflow engine",
        )

